//! Whole games of 48 Events from the printed standard set-up, played at random to the last card
//! (#794, #799, #809). Reproduce a game's choices by running the batches from seed 0, since each
//! batch aims for what earlier games missed. C-prefixed games then favour Cash holders.
//!
//! `card_17_whole`'s reader follows the decisions and holds the game to the Living Rules: the
//! menu each role leaves, the spaces, prices and results that `card_17_legal` works out, the
//! action recorded, who is Eligible for the next card, and the pieces, Cash, markers and Resources
//! that no decision may create or lose. Every action that this stage plays has to be played, by
//! each faction in each role that the rules give it, and so has every part of one that card 17's
//! positions keep shut in each role (`NEVER`), once by the faction.
//!
//! Not read: which choices the Events of cards 19 to 21 offer, and what they do to the map. Tests
//! of their own assert that.
mod cash;
use super::{
    card_17_whole::{
        Built, CASH_DECLINED, CASH_REQUESTS, CASH_SPENT, CASH_WITHDRAWN, Cell, NEVER, Never,
        PAYS_AHEAD, Positions, Reader, Role, TEXTS, Turn, activity_of, menu, pieces, space, table,
    },
    explore::{self, Picks},
    persistence::{record, reseal},
    session::act,
    shuffled_deck::{events, order},
};
use cuba_libre_unfolded::{
    BribeEffect, CashHolder, CashQuestionAction, Faction, Game, Kind, LaunderPhase, Observation,
    Refusal, Space, Start, State, Terrain, save::Session,
};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    thread::panicking,
};

use Faction::{Government, M26};

/// The texts of the Events that this build plays, as `card_17_whole` names them.
fn built_texts(card: u8) -> &'static [&'static str] {
    match card {
        17 | 21 => &TEXTS,
        19 => &["Event"],
        20 => &["Event, shaded"],
        _ => &[],
    }
}

/// What the games have to play.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Wanted {
    /// A Pass, or an Operation with a Special Activity or none, by a faction in a role.
    Action(Cell),
    /// The Event that a card prints, by a faction in a role.
    Event(u8, Cell),
    /// A part of an Operation, by a faction in any role: it is the same in a Limited one.
    Part(&'static str, String),
}

impl Wanted {
    /// What `cell` is, played on `card`.
    fn on(card: u8, cell: Cell) -> Self {
        let (by, _, name) = &cell;
        // A name with a colon or a time is a part of an action (`card_17_whole`).
        let part = name.contains(": ") || name.ends_with("space") || name.ends_with("spaces");
        if name.starts_with("Event") {
            Self::Event(card, cell)
        } else if part {
            Self::Part(by, name.trim_start_matches("Limited ").to_owned())
        } else {
            Self::Action(cell)
        }
    }
}

/// The actions this stage plays: a Pass, an Event, and an Operation with each Special Activity
/// that may accompany it or none, by each faction in each role that the rules give it. With them
/// go the parts of an Operation that no match of card 17 can play.
fn wanted() -> BTreeSet<Wanted> {
    // The four cards whose Events are built, 17 and 19 to 21, print 26July first. It is their 1st
    // Eligible unless it Passed or was Ineligible, and so never follows a built Event.
    let never = [Never {
        faction: M26,
        roles: &[Role::AfterEvent],
        families: &["*"],
        reason: "R 2.3.2–2.3.3: no faction acts before 26July on the cards whose Events are built.",
    }];
    let playable = |never: &[Never], positions| -> Vec<Cell> {
        let cells = table(never, positions).into_iter();
        cells
            .filter(|(_, closed)| closed.is_none())
            .map(|(cell, _)| cell)
            .collect()
    };
    let on_17 = playable(NEVER, Positions::Card17).into_iter();
    let on_17: BTreeSet<Wanted> = on_17.map(|cell| Wanted::on(17, cell)).collect();
    let cells = playable(&never, Positions::WholeDeck).into_iter();
    let mut wanted: BTreeSet<Wanted> = cells
        .filter(|(_, _, name)| !name.starts_with("Event"))
        .map(|cell| Wanted::on(17, cell))
        .filter(|wanted| !matches!(wanted, Wanted::Part(..)) || !on_17.contains(wanted))
        .collect();
    for card in events() {
        for (text, faction) in
            (built_texts(card).iter()).flat_map(|text| Faction::ALL.map(|faction| (text, faction)))
        {
            wanted.insert(Wanted::on(
                card,
                (faction.name(), Role::First, (*text).into()),
            ));
            if faction != M26 {
                let cell = (faction.name(), Role::AfterActivity, (*text).into());
                wanted.insert(Wanted::on(card, cell));
            }
        }
    }
    wanted
}

/// What the factions of one game set out to do, so that few games do much: free choices would
/// seldom follow an Event, take a Special Activity or finish what they began. It steers which of
/// the offered choices is taken and never what is offered.
struct Plan {
    seed: u64,
    /// The actions of each faction and role in the order in which it tries them: still-missing
    /// actions and actions with still-missing parts first, then the rest.
    needed: BTreeMap<(&'static str, Role), Vec<String>>,
    tries: BTreeMap<(&'static str, Role), Vec<String>>,
    /// The missing actions that only a card whose Event is built gives.
    rare: Vec<Wanted>,
    /// The missing parts that only a removal of the faction's own pieces plays (R 1.4.1).
    returns: BTreeSet<(&'static str, String)>,
    /// `(faction, aim)` pairs that still need their Special Activity after the first space.
    late_activity: BTreeSet<(&'static str, String)>,
    /// Whether any `places 2 Cash` Profit part is still missing.
    two_cash: bool,
    /// Whether `Terror with Kidnap: takes Cash` is still missing.
    kidnap_cash: bool,
    /// Whether no game has Trained in a Province with a Government Base yet.
    trains_at_base: bool,
    /// Whether any Cash-removal or Cash-transfer part for Syndicate still needs Cash on the map.
    syndicate_cash_parts: bool,
    /// Whether Profit should still prefer closing Syndicate Cash when offered.
    profit_removes_cash: bool,
    /// Missing Launder parts by `(faction, base operation)`: free Limited Operation names or
    /// `"ahead"` for pay-ahead Launder, and whether any non-Launder part of that operation is
    /// still missing (so Launder steering does not starve Construct Cash transfers or similar).
    launders: BTreeMap<(&'static str, String), (Vec<String>, bool)>,
    /// The rare action that the factions of this card aim at.
    card: Option<Cell>,
    /// What the faction that acts now set out to do.
    aim: String,
    /// Choices with an open turn, including those steered towards Cash.
    spent: usize,
}

/// After this many choices, stop pursuing targets and prefer finishing.
const LONG: usize = 40;

impl Plan {
    /// The plan of the game of `seed`, which aims at the `missing` actions. Most of their parts
    /// come by chance.
    fn new(seed: u64, missing: &BTreeSet<Wanted>) -> Self {
        let mut needed: BTreeMap<_, Vec<String>> = BTreeMap::new();
        let mut tries: BTreeMap<_, Vec<String>> = BTreeMap::new();
        let wants = |faction: &str, role: Role, name: &str| {
            missing.iter().any(|item| match item {
                Wanted::Action((by, r, n)) => *by == faction && *r == role && n == name,
                Wanted::Part(by, part) => {
                    *by == faction
                        && part
                            .strip_prefix(name)
                            .is_some_and(|rest| rest.starts_with(' ') || rest.starts_with(':'))
                }
                Wanted::Event(..) => false,
            })
        };
        for wanted in wanted() {
            if let Wanted::Action((faction, role, name)) = wanted
                && name != "Pass"
            {
                if wants(faction, role, &name) {
                    needed
                        .entry((faction, role))
                        .or_default()
                        .push(name.clone());
                }
                tries.entry((faction, role)).or_default().push(name);
            }
        }
        for names in needed.values_mut().chain(tries.values_mut()) {
            let first = seed as usize % names.len();
            names.rotate_left(first);
        }
        let late_activity = missing
            .iter()
            .filter_map(|item| match item {
                Wanted::Part(by, part) => part
                    .strip_suffix(" between two spaces")
                    .or_else(|| part.strip_suffix(" after the last space"))
                    .map(|aim| (*by, aim.to_owned())),
                _ => None,
            })
            .collect();
        let two_cash = missing
            .iter()
            .any(|item| matches!(item, Wanted::Part(_, part) if part.ends_with(": places 2 Cash")));
        let kidnap_cash = missing.contains(&Wanted::Part(
            M26.name(),
            "Terror with Kidnap: takes Cash".into(),
        ));
        let syndicate_cash_parts = missing.iter().any(|item| {
            matches!(
                item,
                Wanted::Part("Syndicate", part) if part.contains("Cash")
            )
        });
        let profit_removes_cash = missing.iter().any(|item| {
            matches!(
                item,
                Wanted::Part("Syndicate", part) if part.ends_with(": removes Syndicate Cash")
            )
        });
        let mut launders: BTreeMap<(&'static str, String), (Vec<String>, bool)> = BTreeMap::new();
        for item in missing {
            if let Wanted::Part(by, part) = item
                && let Some((op, rest)) = part.split_once(": ")
            {
                if let Some(free) = rest.strip_prefix("launders a free ") {
                    launders
                        .entry((*by, op.to_owned()))
                        .or_default()
                        .0
                        .push(free.to_owned());
                } else if rest == PAYS_AHEAD || CASH_REQUESTS.contains(&rest) {
                    launders
                        .entry((*by, op.to_owned()))
                        .or_default()
                        .0
                        .push(rest.to_owned());
                }
            }
        }
        for ((by, op), (_, has_other)) in &mut launders {
            let prefix = format!("{op}: ");
            *has_other = missing.iter().any(|item| match item {
                Wanted::Part(f, part) if *f == *by => {
                    part.strip_prefix(&prefix).is_some_and(|rest| {
                        !rest.starts_with("launders a free ")
                            && rest != PAYS_AHEAD
                            && !CASH_REQUESTS.contains(&rest)
                    })
                }
                _ => false,
            });
        }
        Self {
            seed,
            needed,
            tries,
            rare: (missing.iter())
                .filter(|wanted| {
                    matches!(
                        wanted,
                        Wanted::Event(..) | Wanted::Action((_, Role::AfterEvent, _))
                    )
                })
                .cloned()
                .collect(),
            returns: (missing.iter())
                .filter_map(|wanted| match wanted {
                    Wanted::Part(by, part) if part.contains(": returns ") => {
                        Some((*by, part.clone()))
                    }
                    _ => None,
                })
                .collect(),
            late_activity,
            two_cash,
            kidnap_cash,
            syndicate_cash_parts,
            profit_removes_cash,
            trains_at_base: missing.contains(&Wanted::Part(
                Government.name(),
                "Train: in a Province with a Government Base".into(),
            )),
            launders,
            card: None,
            aim: String::new(),
            spent: 0,
        }
    }

    /// Aims at one of the rare actions that this card can bring about, another in each game.
    fn aims_at_card(&mut self, card: u8, order: &[Faction]) {
        let texts = built_texts(card);
        let possible = |wanted: &Wanted| {
            let (by, role, name) = match wanted {
                Wanted::Event(of, cell) if *of == card => cell,
                // Card 19 alone has an Event of one text, and keeps to that.
                Wanted::Action(cell) if texts != ["Event"] => cell,
                _ => return None,
            };
            let acts = order.iter().position(|faction| faction.name() == *by)?;
            let after = usize::from(*role != Role::First);
            (acts >= after).then(|| (*by, *role, name.clone()))
        };
        let possible: Vec<Cell> = self.rare.iter().filter_map(possible).collect();
        // On cards 20, 21 and 17 a third of the list apart.
        let first = self.seed as usize + usize::from(card % 5) * possible.len() / 3;
        self.card = (!texts.is_empty() && !possible.is_empty())
            .then(|| possible[first % possible.len()].clone());
    }

    /// Keep Cash in circulation. Prefer placing it and choosing spaces and pieces
    /// with holders, with occasional ordinary play to start and finish moves.
    fn prefer_cash(&self, now: &Observation, picks: &mut Picks) -> Option<String> {
        if self.spent > LONG || picks.below(5) == 0 {
            return None;
        }
        let pick =
            |picks: &mut Picks, accept: fn(&str) -> bool| explore::pick_any_of(now, picks, accept);
        if now.cash_question.is_some() {
            return pick(picks, |id| {
                id.ends_with(":cash:remove") || id.contains(":seize:") || id.contains(":take:")
            });
        }
        if now.cash_available > 0 {
            let places = pick(picks, |id| {
                matches!(id, "profit" | "profit:commit" | "fangio:shaded:commit")
            })
            .or_else(|| {
                pick(picks, |id| {
                    id.starts_with("profit:place:") || id.starts_with("fangio:shaded:cash:")
                })
            });
            if places.is_some() {
                return places;
            }
        }
        if now.cash_available == 4 {
            return None;
        }
        if matches!(now.current_card, 20 | 21)
            && let Some(id) = pick(picks, |id| id == "event:shaded")
        {
            return Some(id);
        }
        pick(picks, |id| {
            !id.starts_with("cash-transfer:")
                && (id.contains(":holder:")
                    || id.contains(":holders:")
                    || id.contains(":h:")
                    || id.contains(":cash:")
                    || id.starts_with("kidnap:ransom:")
                    || id.ends_with(":exchange:commit"))
        })
        .or_else(|| {
            explore::pick_any_of(now, picks, |id| {
                !id.starts_with("cash-transfer:")
                    && !id.starts_with("launder")
                    && !id.contains(":undo:")
                    && !id.contains(":remove:")
                    && id.split(':').any(|word| {
                        now.spaces
                            .iter()
                            .any(|s| s.id == word && !s.cash.is_empty())
                    })
            })
        })
    }

    fn pick(
        &mut self,
        now: &Observation,
        reader: &Reader,
        picks: &mut Picks,
        focus_cash: bool,
    ) -> Option<String> {
        if reader.turn.is_some() {
            self.spent += 1;
        } else if reader.interrupted.is_none() {
            self.spent = 0;
            self.aim.clear();
        }
        if focus_cash && let Some(choice) = self.prefer_cash(now, picks) {
            return Some(choice);
        }
        let steered = match &reader.turn {
            // The marker and the free Operation of a Launder: prefer a still-missing request,
            // answer or free type, or back out once the turn has already spent more than LONG steps.
            None if reader.interrupted.is_some() => {
                if self.spent > LONG {
                    explore::pick_any_of(now, picks, |action| action == "launder:back")
                } else {
                    let interrupted = reader.interrupted.as_ref().unwrap();
                    let op = interrupted.name.trim_start_matches("Limited ");
                    self.launders
                        .get(&(interrupted.actor.name(), op.to_owned()))
                        .and_then(|(wants, _)| {
                            let wants = |what: &str| wants.iter().any(|want| want == what);
                            let asked = now.launder.as_ref().and_then(|l| l.asked).is_some();
                            explore::pick_any_of(now, picks, |action| match action {
                                "launder:decline" => wants(CASH_DECLINED),
                                "withdraw-request" => wants(CASH_WITHDRAWN),
                                _ if action.starts_with("launder:ask:") => {
                                    CASH_REQUESTS.into_iter().any(wants)
                                }
                                _ if action.starts_with("launder:cash:") => {
                                    asked && wants(CASH_SPENT)
                                }
                                _ => menu(Role::AfterOperation, action)
                                    .is_ok_and(|name| wants(&name)),
                            })
                        })
                }
            }
            None => self.opens(now, reader, picks),
            Some(turn) => self
                .returns(now, turn, picks)
                .or_else(|| self.trains(now, picks))
                .or_else(|| self.continues(now, turn, picks)),
        };
        steered.or_else(|| explore::pick_any(now, picks))
    }

    /// At its menu, a faction does what this card aims at or prepares it for the next faction.
    /// Otherwise it takes the next of its actions, or Passes, more often when it has few Resources.
    fn opens(&mut self, now: &Observation, reader: &Reader, picks: &mut Picks) -> Option<String> {
        let role = reader.role;
        let owner = now.owner.name();
        let named = |name: &str| {
            let mut offered = now.choices.iter().filter(|c| c.supported);
            let found = offered.find(|c| menu(role, c.action()).is_ok_and(|n| n == name));
            found.map(|c| c.action().to_owned())
        };
        let mut activity = false;
        match &self.card {
            Some((by, wanted, name)) if *by == owner && *wanted == role => {
                self.aim.clone_from(name);
                self.card = None;
                return named(self.aim.split(" with ").next().unwrap());
            }
            Some((by, wanted, _)) if *by != owner && role == Role::First => {
                let next = reader.following().is_some_and(|next| next.name() == *by);
                match wanted {
                    Role::AfterEvent if next => {
                        let first = picks.below(2);
                        let texts = [TEXTS[first], TEXTS[1 - first], "Event"];
                        return texts.into_iter().find_map(named);
                    }
                    Role::AfterActivity if next => activity = true,
                    _ => return named("Pass"),
                }
            }
            _ => {}
        }
        let poor = now.resources[now.owner.index()] < 3;
        let passes = match (poor, activity) {
            (true, _) => 8,
            (false, false) => 4,
            (false, true) => 1,
        };
        if picks.below(16) < passes {
            return named("Pass");
        }
        // Syndicate starts with no Guerrillas and no Cash; if a Syndicate Launder part is still
        // missing and Syndicate holds no Cash yet, open Rally with Profit to put Cash on a
        // Syndicate Guerrilla instead of starving Profit behind plain Operations.
        if now.owner == Faction::Syndicate
            && now.cash_available > 0
            && !matches!(role, Role::AfterOperation | Role::AfterActivity)
            && self.launders.keys().any(|(by, _)| *by == owner)
            && !now
                .spaces
                .iter()
                .flat_map(|s| &s.cash)
                .any(|h| h.faction == Faction::Syndicate)
            && let Some(rally) = named("Rally")
        {
            self.aim = "Rally with Profit".into();
            return Some(rally);
        }
        for list in [
            self.needed.get_mut(&(owner, role)),
            self.tries.get_mut(&(owner, role)),
        ]
        .into_iter()
        .flatten()
        {
            for _ in 0..list.len() {
                list.rotate_left(1);
                let aim = list.last().unwrap();
                let action = named(aim.split(" with ").next().unwrap());
                if action.is_some() && (!activity || aim.contains(" with ")) {
                    self.aim.clone_from(aim);
                    return action;
                }
            }
        }
        None
    }

    /// Returns what a missing part of this Operation returns, now and then.
    fn returns(&self, now: &Observation, turn: &Turn, picks: &mut Picks) -> Option<String> {
        let operation = turn.name.trim_start_matches("Limited ");
        let missing = |what: &str| {
            let part = (turn.actor.name(), format!("{operation}: returns {what}"));
            self.returns.contains(&part)
        };
        let base = missing("its Base");
        let casino = missing("an open Casino");
        let cash = missing("a Guerrilla that holds Cash");
        if !(base || casino || cash) || picks.below(4) > 0 {
            return None;
        }
        explore::pick_any_of(now, picks, |action| {
            let words: Vec<&str> = action.split(':').collect();
            match words[..] {
                ["remove"] => true,
                ["remove", _, "base", ..] => base,
                ["remove", _, "open-casino", ..] => casino,
                // The words after the count say where the Cash goes.
                ["remove", _, "underground" | "active", _, _, ..] => cash,
                _ => false,
            }
        })
    }

    /// Selects a Province with a Government Base for Train while no game has: of all the spaces that
    /// Train may select, few games have one, and only where an earlier Train built the Base.
    fn trains(&self, now: &Observation, picks: &mut Picks) -> Option<String> {
        if !self.trains_at_base {
            return None;
        }
        explore::pick_any_of(now, picks, |action| {
            action.strip_prefix("train:select:").is_some_and(|id| {
                let space = space(now, id);
                space.terrain != Terrain::City && pieces(space, Government, Kind::Base, None) > 0
            })
        })
    }

    /// Inside its action, a faction opens the Special Activity it set out to use and no other. It
    /// seldom goes back, and gives up pieces, Cash and Resources less often than it does the
    /// rest. Past `LONG` it finishes, or goes back to do so.
    fn continues(&self, now: &Observation, turn: &Turn, picks: &mut Picks) -> Option<String> {
        let used = turn.activity.is_some();
        let wanted = self.aim.split(" with ").nth(1).filter(|_| !used);
        let finishes = |action: &str| {
            let word = action.rsplit(':').next().unwrap();
            ["finish", "commit", "commit-moves"].contains(&word) || action.starts_with("end-")
        };
        let ends = |action: &str| finishes(action) || action == "march:resolve-plan";
        let backs =
            |action: &str| action == "back-to-choice" || action.starts_with("sweep:dest:remove:");
        if self.spent > LONG {
            return explore::pick_any_of(now, picks, ends)
                .or_else(|| explore::pick_any_of(now, picks, backs));
        }
        let wait_for_space = turn.paid == 0
            && self
                .late_activity
                .contains(&(turn.actor.name(), self.aim.clone()));
        if wait_for_space
            && now
                .choices
                .iter()
                .any(|c| c.supported && c.action() == "march:resolve-plan")
        {
            return Some("march:resolve-plan".into());
        }
        if self.kidnap_cash
            && (wanted == Some("Kidnap") || (wanted.is_none() && turn.name == "Terror"))
            && let Some(ransom) = explore::pick_any_of(now, picks, |action| {
                action.starts_with("kidnap:ransom:")
                    || (action.starts_with("kidnap")
                        && now.choices.iter().any(|c| {
                            c.action() == action && c.explanation.contains("takes 1 Cash marker")
                        }))
            })
        {
            return Some(ransom);
        }
        if wanted == Some("Profit")
            && self.profit_removes_cash
            && let Some(close) = explore::pick_any_of(now, picks, |action| {
                action.starts_with("profit:close:") && action.contains(":cash:")
            })
        {
            return Some(close);
        }
        if wanted == Some("Profit")
            && (self.launders.keys().any(|(by, _)| *by == "Syndicate") || self.syndicate_cash_parts)
            && !now
                .spaces
                .iter()
                .flat_map(|s| &s.cash)
                .any(|h| h.faction == Faction::Syndicate)
            && let Some(place) = explore::pick_any_of(now, picks, |action| {
                action.starts_with("profit:place:") && action.contains(":syndicate:")
            })
        {
            return Some(place);
        }
        if wanted == Some("Profit")
            && self.kidnap_cash
            && picks.below(3) > 0
            && let Some(place) = explore::pick_any_of(now, picks, |action| {
                action.starts_with("profit:place:")
                    && (action.contains(":havana:")
                        || action.contains(":santiago:")
                        || action.contains(":camaguey-city:"))
                    && !action.contains(":26july:")
            })
        {
            return Some(place);
        }
        if self.two_cash
            && wanted == Some("Profit")
            && picks.below(4) > 0
            && let Some(place) =
                explore::pick_any_of(now, picks, |action| action.starts_with("profit:place:"))
        {
            return Some(place);
        }
        if wanted.is_none()
            && !turn.free
            && !turn.laundered
            && let Some((wants, has_other)) = self.launders.get(&(
                turn.actor.name(),
                turn.name.trim_start_matches("Limited ").to_owned(),
            ))
            && (!*has_other || picks.below(4) == 0)
        {
            let ahead_only = wants.iter().all(|w| w == PAYS_AHEAD);
            let open_launder = explore::pick_any_of(now, picks, |action| {
                if ahead_only {
                    (action == "launder"
                        && now
                            .choices
                            .iter()
                            .any(|c| c.action() == "launder" && c.label.contains("pay")))
                        || action.starts_with("launder:assault:")
                        || action.starts_with("launder:rally:")
                        || action.starts_with("launder:terror:")
                        || action.starts_with("launder:construct:")
                } else {
                    action == "launder"
                        || action.starts_with("launder:assault:")
                        || action.starts_with("launder:rally:")
                        || action.starts_with("launder:terror:")
                        || action.starts_with("launder:construct:")
                }
            });
            if open_launder.is_some() {
                return open_launder;
            }
        }
        if wanted.is_some() && !wait_for_space && picks.below(2) == 0 {
            let opened = |action: &str| activity_of(action) == wanted;
            let opened = explore::pick_any_of(now, picks, opened);
            if opened.is_some() {
                return opened;
            }
        }
        let (goes_back, gives_up) = (picks.below(16) == 0, picks.below(4) == 0);
        explore::pick_any_of(now, picks, |action| {
            let activity = activity_of(action);
            let aside = ["remove", "executor:remove"].contains(&action)
                || ["cash-transfer:", "give:", "launder"]
                    .iter()
                    .any(|word| action.starts_with(word));
            (activity.is_none() || (!wait_for_space && activity == wanted))
                && (goes_back || action != "back-to-choice")
                && (gives_up || !aside)
                // A Launder leaves no Special Activity (R 2.3.6).
                && !(wanted.is_some() && action.starts_with("launder"))
                && !(wanted.is_some() && finishes(action) && activity.is_none())
        })
    }
}

/// Names the game that fails, with what a session needs to play it again.
struct NamesFailure {
    seed: u64,
    decisions: Vec<String>,
}

impl Drop for NamesFailure {
    fn drop(&mut self) {
        if panicking() {
            eprintln!(
                "The game of seed {} failed after {} decisions: {}",
                self.seed,
                self.decisions.len(),
                self.decisions.join(" ")
            );
        }
    }
}

/// What a game played to its last Event leaves.
struct Played {
    actions: BTreeSet<Wanted>,
    cash: BTreeSet<cash::CashCase>,
    /// The position at each card's opening and at the end, after how many decisions.
    stands: Vec<(usize, Game)>,
}

/// What a decision inside the Events of cards 19 to 21 does to Resources: their texts give and
/// take none, so only a transfer moves them, from the faction that decides it to the one that it
/// names or that asked (R 1.5.1).
fn event_moves_resources(before: &Observation, by: Faction, action: &str, after: &Observation) {
    let mut expected = before.resources;
    let mut moves = |to: usize, amount: &str| {
        let amount: u8 = amount.parse().unwrap();
        expected[by.index()] -= amount;
        expected[to] += amount;
    };
    match action.split(':').collect::<Vec<_>>()[..] {
        ["give", to, amount] => moves(to.parse().unwrap(), amount),
        ["authorize", amount] => {
            let asked = before.transfer.as_ref().expect("a request is pending");
            moves(asked.opener().index(), amount);
        }
        _ => {}
    }
    assert_eq!(after.resources, expected, "Resources after {action}");
}

/// The board of `before`, without the marker that pays for a Launder where the decision that leads
/// to `after` is the first effect of its free Operation (R 2.3.6, #806).
fn without_laundered_cash(before: &Observation, after: &Observation) -> Observation {
    let mut without = before.clone();
    let playing_unspent = before
        .launder
        .as_ref()
        .is_some_and(|launder| launder.phase == LaunderPhase::Playing && !launder.spent);
    let spent = |view: &Observation| view.launder.as_ref().is_some_and(|launder| launder.spent);
    if !playing_unspent || !spent(after) {
        return without;
    }
    let launder = before.launder.as_ref().expect("a Launder in progress");
    let cash = launder.cash.clone().expect("a chosen marker");
    let space = without.spaces.iter_mut().find(|s| s.id == cash.from.space);
    let held = &mut space.unwrap().cash;
    let holder = |h: &CashHolder| {
        (h.faction, h.kind, h.state, h.cash)
            == (
                cash.from.faction,
                cash.from.kind,
                cash.from.state,
                cash.held,
            )
    };
    let at = held.iter().position(holder).expect("a holder there");
    held[at].cash -= 1;
    held.retain(|holder| holder.cash > 0);
    without.cash_available += 1;
    without
}

/// A piece that only turns over keeps its Cash (R 4.5.2): the actions that turn pieces leave under
/// each faction's pieces of a kind, in each space, what they held. Moving actions conserve the
/// exact multiset of Cash on the moving piece kind(s) across the map, keep ownership intact
/// (including Government's ownership under Syndicate's Muscle, R 4.5.2, 4.5.3), leave every other
/// piece's Cash in place, and leave `cash_available` unchanged.
fn keeps_cash_with_its_piece(before: &Observation, action: &str, after: &Observation) {
    let words: Vec<_> = action.split(':').collect();
    let moving: Option<(Faction, &'static [Kind])> = match words[..] {
        ["march", "finish" | "resolve-plan"] => Some((
            before.march.as_ref().expect("open March").faction(),
            &[Kind::Guerrilla][..],
        )),
        ["reprisal", "move", _, faction, ..] => {
            Some((Faction::named(faction).unwrap(), &[Kind::Guerrilla][..]))
        }
        ["garrison", "commit-moves"] => {
            Some((Faction::Government, &[Kind::Troops, Kind::Police][..]))
        }
        ["sweep", "commit"] | ["transport", "move", ..] => {
            Some((Faction::Government, &[Kind::Troops][..]))
        }
        ["muscle", "commit"] => {
            let kind = before
                .muscle
                .as_ref()
                .expect("open Muscle")
                .kind
                .expect("Muscle destination kind");
            let kinds: &'static [Kind] = match kind {
                Kind::Troops => &[Kind::Troops],
                Kind::Police => &[Kind::Police],
                _ => unreachable!("Muscle moves only Government cubes"),
            };
            Some((Faction::Government, kinds))
        }
        _ => None,
    };
    if let Some((owner, kinds)) = moving {
        let is_moving = |h: &&CashHolder| h.faction == owner && kinds.contains(&h.kind);
        let held_other = |view: &Observation| {
            view.spaces
                .iter()
                .map(|space| {
                    let mut held: Vec<_> = space
                        .cash
                        .iter()
                        .filter(|h| !is_moving(h))
                        .map(|h| (h.faction.index(), h.kind as u8, h.cash))
                        .collect();
                    held.sort_unstable();
                    (space.id.clone(), held)
                })
                .collect::<Vec<_>>()
        };
        let moving_cash = |view: &Observation| {
            let mut amounts: Vec<(u8, u8)> = view
                .spaces
                .iter()
                .flat_map(|space| &space.cash)
                .filter(is_moving)
                .map(|h| (h.kind as u8, h.cash))
                .collect();
            amounts.sort_unstable();
            amounts
        };
        assert_eq!(
            held_other(before),
            held_other(after),
            "other Cash after {action}"
        );
        assert_eq!(
            moving_cash(before),
            moving_cash(after),
            "moving piece Cash multiset after {action}"
        );
        assert_eq!(
            before.cash_available, after.cash_available,
            "Cash Available after {action}"
        );
        return;
    }
    // A removal may take a holder, unless its choice says that its piece has no Cash.
    let mut chosen = before.choices.iter().filter(|c| c.action() == action);
    let bare = chosen.any(|c| c.pick.as_deref() == Some("no Cash"));
    let mut bribed = before.bribe.iter().flat_map(|bribe| &bribe.pieces);
    let bribes_a_holder = bribed.any(|p| p.effect == BribeEffect::Remove && p.cash > 0);
    let turns = match words[..] {
        // These say where the Cash of a removed piece goes (`cash_goes_by_the_rules`).
        [_, "cash" | "take", ..] => false,
        ["attack", "remove", ..] | ["infiltrate", _, _, ..] => bare,
        ["bribe", "commit"] => !bribes_a_holder,
        ["terror" | "attack", ..] | ["resolve-shaded"] => true,
        ["garrison" | "sweep", "activate", ..] | ["march", ..] => true,
        ["paid-rally" | "rally", _, how, ..] => how == "flip",
        _ => false,
    };
    if !turns {
        return;
    }
    let held = |view: &Observation| {
        let under = |space: &Space| {
            let holders = space.cash.iter();
            let mut held: Vec<_> = holders
                .map(|h| (h.faction.index(), h.kind as u8, h.cash))
                .collect();
            held.sort_unstable();
            (space.id.clone(), held)
        };
        view.spaces.iter().map(under).collect::<Vec<_>>()
    };
    assert_eq!(held(before), held(after), "the Cash after {action}");
}

/// A question about the Cash of pieces that `acting` removes: their owners may give it to a Guerrilla
/// or cube in the space (R 4.5.2). 26July and Directorio place what is let go with a Guerrilla of
/// their own there (R 3.3.3, 4.3.1, 4.4.3), Government by Assault with its cube (R 3.2.2, 3.2.4), and
/// Syndicate with any Guerrilla or cube, or nowhere (R 4.5.4). No answer moves Cash in another space.
fn cash_goes_by_the_rules(
    before: &Observation,
    acting: Faction,
    action: &str,
    after: &Observation,
) {
    let Some(question) = &before.cash_question else {
        return;
    };
    let holds = [Kind::Guerrilla, Kind::Troops, Kind::Police];
    let answers = before.choices.iter().filter(|c| c.supported);
    for choice in answers.filter(|c| !c.action().starts_with("cash-transfer:")) {
        let words: Vec<_> = choice.action().split(':').collect();
        let named = |at: usize| {
            let faction = Faction::ALL.into_iter().find(|f| f.slug() == words[at + 1]);
            let kind = match words.get(at + 2) {
                Some(&"troops") => Kind::Troops,
                Some(&"police") => Kind::Police,
                _ => Kind::Guerrilla,
            };
            (faction.unwrap(), kind)
        };
        let at = |word| words.iter().position(|w| *w == word);
        let allowed = if let Some(at) = at("transfer") {
            let (faction, kind) = named(at);
            let there = space(before, &question.space);
            holds.contains(&kind) && pieces(there, faction, kind, None) > 0
        } else if let Some(at) = at("seize") {
            let (faction, kind) = named(at);
            let assaults = [
                CashQuestionAction::Assault,
                CashQuestionAction::GarrisonAssault,
            ];
            assaults.contains(&question.action)
                && faction == Faction::Government
                && kind != Kind::Guerrilla
        } else if words.ends_with(&["take", "available"]) {
            acting == Faction::Syndicate
        } else if let Some(at) = at("take") {
            let (faction, kind) = named(at);
            acting == Faction::Syndicate || (faction, kind) == (acting, Kind::Guerrilla)
        } else {
            words.ends_with(&["cash", "remove"])
        };
        assert!(allowed, "{} for {acting:?}", choice.action());
    }
    let elsewhere = |view: &Observation| {
        let others = view.spaces.iter().filter(|s| s.id != question.space);
        others.map(|s| s.cash.clone()).collect::<Vec<_>>()
    };
    if !action.starts_with("cash-transfer:") {
        assert_eq!(
            elsewhere(before),
            elsewhere(after),
            "other Cash after {action}"
        );
    }
}

/// Terror and Ambush turn the one Guerrilla that `by` picked (R 3.3.4, 4.3.2): the `k`-th of the
/// Underground ones there that hold Cash, or one without Cash. Where every one there holds the same,
/// there is nothing to pick.
fn turns_the_holder_picked(before: &Observation, by: Faction, action: &str, after: &Observation) {
    let words: Vec<_> = action.split(':').collect();
    let picks = match words[..] {
        ["terror", space, ..] => before.spaces.iter().any(|s| s.id == space),
        ["attack", "ambush", ..] => true,
        _ => false,
    };
    if !picks {
        return;
    }
    let hidden = (by, Kind::Guerrilla, State::Underground);
    let held = |space: &Space| -> Vec<u8> {
        let holders = space.cash.iter().filter(|held| held.piece() == hidden);
        holders.map(|held| held.cash).collect()
    };
    let turned = before.spaces.iter().zip(&after.spaces);
    let turned = turned.filter(|(was, is)| held(was) != held(is));
    let turned: Vec<_> = turned.collect();
    let mut picked = words.iter().skip_while(|word| **word != "holder").skip(1);
    match (picked.next(), &turned[..]) {
        (Some(k), [(was, is)]) => {
            let mut left = held(was);
            left.remove(k.parse::<usize>().unwrap() - 1);
            assert_eq!(held(is), left, "the holders after {action}");
        }
        (None, []) => {}
        (None, [(was, _)]) => {
            let holders = held(was);
            let pieces = was.pieces.iter().find(|group| group.piece() == hidden);
            let all = usize::from(pieces.unwrap().count) == holders.len();
            assert!(
                all && holders.iter().all(|cash| *cash == holders[0]),
                "{action}"
            );
        }
        (picked, turned) => panic!("{action}: {picked:?} turned in {} spaces", turned.len()),
    }
}

/// Plays the game of `route.seed` to its last Event, aims at the `missing` actions, reads each
/// decision and adds it to `route`.
fn play(route: &mut NamesFailure, missing: &BTreeSet<Wanted>) -> Played {
    let seed = route.seed;
    let mut game = Start::standard(seed).game().unwrap();
    let mut picks = Picks(seed);
    let mut plan = Plan::new(seed, missing);
    let mut played = Played {
        actions: BTreeSet::new(),
        cash: BTreeSet::new(),
        stands: vec![(0, game.clone())],
    };
    let reads_card = |now: &Observation, plan: &mut Plan| {
        let printed = order(now.current_card).into_iter();
        let acting = printed.filter(|faction| now.eligible[faction.index()]);
        let acting: Vec<Faction> = acting.collect();
        plan.aims_at_card(now.current_card, &acting);
        let built = Built {
            events: built_texts(now.current_card),
        };
        Reader::new(acting, built)
    };
    let mut now = game.observe();
    let mut reader = reads_card(&now, &mut plan);
    reader.conserves(&now);
    while !now.ended {
        for choice in &now.choices {
            if choice.refusal == Some(Refusal::NotBuilt) {
                let id = choice.action();
                let unbuilt_event = match id {
                    "event" => built_texts(now.current_card).is_empty(),
                    "event:unshaded" => !built_texts(now.current_card).contains(&TEXTS[0]),
                    "event:shaded" => !built_texts(now.current_card).contains(&TEXTS[1]),
                    _ => false,
                };
                assert!(
                    unbuilt_event,
                    "card {}: {id} says not built yet: {}",
                    now.current_card, choice.explanation
                );
            }
        }
        let ids: BTreeSet<_> = now.choices.iter().map(|choice| &choice.id).collect();
        assert_eq!(ids.len(), now.choices.len(), "a choice is offered twice");
        let action = plan
            .pick(&now, &reader, &mut picks, missing.is_empty())
            .expect("somebody has a choice");
        let choice = now.choices.iter().find(|c| c.action() == action).unwrap();
        route.decisions.push(action.clone());
        let by = choice.owner;
        game.submit(by, now.revision, &choice.id).unwrap();
        let after = game.observe();
        let before_cash = without_laundered_cash(&now, &after);
        played.cash_changes(&now, &before_cash, &action, &after);
        keeps_cash_with_its_piece(&before_cash, &action, &after);
        if let Some(turn) = &reader.turn {
            cash_goes_by_the_rules(&before_cash, turn.actor, &action, &after);
        }
        turns_the_holder_picked(&before_cash, by, &action, &after);
        // Only the Events of other cards than 17 are not read by the rules' names.
        let mut turns = reader.turn.iter();
        let event = turns.any(|turn| turn.name.starts_with("Event"));
        let advances = action == "advance-card";
        if advances {
            reader.advances(&now, &after);
        } else if event && now.current_card != 17 {
            event_moves_resources(&now, by, &action, &after);
            reader.records(&now, &after);
        } else {
            reader.offers(&now);
            reader.decides(&now, &action, &after);
        }
        reader.conserves(&after);
        assert!(reader.wrong.is_empty(), "{:#?}", reader.wrong);
        if advances || after.ended {
            let cells = std::mem::take(&mut reader.played).into_iter();
            let card = now.current_card;
            (played.actions).extend(cells.map(|cell| Wanted::on(card, cell)));
            played.stands.push((route.decisions.len(), game.clone()));
        }
        if advances {
            reader = reads_card(&after, &mut plan);
        }
        now = after;
        assert!(route.decisions.len() < 20_000, "the game does not end");
    }
    assert_eq!(usize::from(now.piles.played), events().count());
    played
}

/// Opens a save of `game` at the opening of its card `at`, plays that card in it and opens it
/// again, then opens a save of the whole game. A save of the decisions one by one would write each
/// of them after all those before it, so these are filled in.
fn saves(route: &NamesFailure, game: &Played, at: usize) {
    let dir = tempfile::tempdir().unwrap();
    let saved = |name: &str, (made, position): &(usize, Game)| {
        let path = dir.path().join(name);
        drop(Session::create_from(&path, Start::standard(route.seed)).unwrap());
        let mut record = record(&path);
        record["payload"]["decisions"] = json!(route.decisions[..*made]);
        record["payload"]["position"] = json!(position);
        fs::write(&path, reseal(&record)).unwrap();
        path
    };
    let opens = |path: &Path, position: &Game| {
        let session = Session::open(path, None).unwrap();
        assert_eq!(session.game(), position);
        assert_eq!(session.observe(), position.observe());
        session
    };
    let [before, after] = [&game.stands[at], &game.stands[at + 1]];
    let path = saved("card.json", before);
    let mut session = opens(&path, &before.1);
    for action in &route.decisions[before.0..after.0] {
        act(&mut session, action);
    }
    drop(session);
    opens(&path, &after.1);
    let whole = game.stands.last().unwrap();
    opens(&saved("whole.json", whole), &whole.1);
}

/// The card that each of the first games plays through `Session` and reopens.
const SAVED: [usize; 3] = [3, 4, 5];

/// Run one group with the same targets, then count the first witnesses in seed order.
fn batch(
    seeds: &[u64],
    missing: &mut BTreeSet<Wanted>,
    cash: &mut BTreeSet<cash::CashCase>,
) -> usize {
    let focus = missing.is_empty();
    let games = explore::parallel(seeds, |_, &seed| {
        let mut route = NamesFailure {
            seed,
            decisions: vec![],
        };
        let game = play(&mut route, missing);
        if !focus && let Some(&card) = SAVED.get(seed as usize) {
            saves(&route, &game, card);
        }
        game
    });
    let mut decisions = 0;
    for (seed, game) in seeds.iter().zip(games) {
        decisions += game.stands.last().unwrap().0;
        for effect in game.cash {
            if cash.remove(&effect) {
                println!("Cash | {effect:?} | {}{seed}", if focus { "C" } else { "" });
            }
        }
        for played in game.actions {
            if missing.remove(&played)
                && let Wanted::Action((by, role, name)) = played
            {
                println!("{by} | {role:?} | {name} | {seed}");
            }
        }
    }
    decisions
}

#[test]
fn whole_games_reach_every_action_by_the_rules_and_reopen_as_they_were() {
    // At most ten batches of 24. Each aims for what its predecessors missed.
    let mut missing = wanted();
    let mut cash = cash::required();
    let mut decisions = 0;
    let mut games = 0;
    while !missing.is_empty() && games < 240 {
        let seeds: Vec<_> = (games..games + 24).collect();
        decisions += batch(&seeds, &mut missing, &mut cash);
        games += 24;
    }
    assert!(
        missing.is_empty(),
        "no game played these actions: {missing:#?}"
    );

    // A second series for rare encounters with holders. C59 uses the same standard
    // shuffle as 59 but favours Cash when picking among legal choices.
    let seeds = [0, 2, 5, 7, 8, 24, 25, 29, 55, 59, 65, 80, 98];
    decisions += batch(&seeds, &mut missing, &mut cash);
    println!(
        "{} whole games, {decisions} decisions",
        games + seeds.len() as u64
    );
    assert!(cash.is_empty(), "no game played these Cash cases: {cash:?}");
}
