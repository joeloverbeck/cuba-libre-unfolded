//! #561: what the March 2019 Living Rules allow on card 17, worked from the board and the
//! decisions so far, and compared with the game in each position that `card_17_whole` plays.
//! A legal choice that the game does not offer is a defect, and so is one it offers that is
//! not legal.
//!
//! These expected answers follow local policy (`docs/local-rule-policies.md`) and not the
//! rules alone. The comment at each names its policy.
//! - A Special Activity before the Operation's first space must leave what that space needs:
//!   its cost, Santiago's Terror after a Kidnap, and for Construct a Controlled space.
//! - Transport moves at least 1 Troop.
//! - Reprisal may choose a space where no Guerrilla stands.
//! - Air Strike has no target where only a closed Casino stands.
//! - Profit stays shut once no open Casino is left, though a Close of nothing would be legal.
//! - Sweep pays for all its spaces together.
//!
//! Compared, wherever a play reaches it:
//! - The menu of actions, for each faction in each role (R 2.3.3–2.3.5).
//! - The next space of Rally with its result there, Terror, Attack, Train, Assault and
//!   Construct; the first origin and destination of March and Garrison, and the first origin
//!   of Sweep; Sweep's destinations; the spaces for Train's Base and Civic Action.
//! - The space of each Special Activity, and its button before, between and after the
//!   Operation's spaces (R 4.1); where Transport and Reprisal move which pieces.
//! - The Resources that each decision leaves, and the cube that Infiltrate takes.
//! - Which factions may open a removal or a Resource transfer while the Event is open, and which
//!   pieces each may return or close (R 1.4.1, 1.4.5, 1.5.1).
//!
//! Not compared here: what follows the first planned move of March, Garrison or Sweep; how
//! many pieces or which faces move, except in Transport and Reprisal; how many cubes Train
//! places; which pieces an Attack, Assault, Bribe or Activation affects, and how many; Muscle's
//! origins; which piece Profit puts Cash under, and the Cash transfers offered after it; the
//! limits of Resource transfers, and removals during an Operation. Other tests assert much of this in positions of
//! their own.
use super::card_17_whole::{Side, Turn, is_ec, on_map, pieces, space};
use cuba_libre_unfolded::{
    Faction, GarrisonPhaseView, Kind, Observation, Space, State, SweepPhaseView, Terrain,
    TrainPhaseView,
};
use std::collections::{BTreeMap, BTreeSet};

use Faction::{Directorio, Government, M26, Syndicate};
use Kind::{Base, Casino, Guerrilla, Police, Troops};
use State::{Active, Open, Underground};

/// The Provinces and Cities that touch on the printed board, and each Economic Center with the
/// two Provinces whose boundary it covers (R 1.3), checked one by one against the board's
/// picture. The game's own list, `BORDERS` in `src/game/march.rs`, has the same 15.
const ADJACENT: [(&str, &str); 15] = [
    ("havana", "la-habana"),
    ("pinar-del-rio", "la-habana"),
    ("la-habana", "matanzas"),
    ("matanzas", "las-villas"),
    ("las-villas", "camaguey-province"),
    ("camaguey-province", "camaguey-city"),
    ("camaguey-province", "oriente"),
    ("oriente", "sierra-maestra"),
    ("sierra-maestra", "santiago"),
    ("ec-pinar-la-habana", "pinar-del-rio"),
    ("ec-pinar-la-habana", "la-habana"),
    ("ec-las-villas-camaguey", "las-villas"),
    ("ec-las-villas-camaguey", "camaguey-province"),
    ("ec-oriente-sierra", "oriente"),
    ("ec-oriente-sierra", "sierra-maestra"),
];

pub(super) fn beside(a: &str, b: &str) -> bool {
    ADJACENT.contains(&(a, b)) || ADJACENT.contains(&(b, a))
}

fn all(space: &Space, faction: Faction, kind: Kind) -> u32 {
    pieces(space, faction, kind, None)
}
fn cubes(space: &Space) -> u32 {
    all(space, Government, Troops) + all(space, Government, Police)
}
/// Pieces that count for Control: closed Casinos do not (R 1.7).
fn strength(space: &Space, faction: Faction) -> u32 {
    match faction {
        Government => cubes(space) + all(space, Government, Base),
        Syndicate => {
            all(space, Syndicate, Guerrilla) + pieces(space, Syndicate, Casino, Some(Open))
        }
        _ => all(space, faction, Guerrilla) + all(space, faction, Base),
    }
}
/// R 1.7: more pieces than every other faction together, in a City or Province.
fn controls(space: &Space, faction: Faction) -> bool {
    let others = Faction::ALL.into_iter().filter(|&f| f != faction);
    !is_ec(&space.id) && strength(space, faction) > others.map(|f| strength(space, f)).sum::<u32>()
}
fn bases(space: &Space) -> u32 {
    all(space, Government, Base) + all(space, M26, Base) + all(space, Directorio, Base)
}
fn available(view: &Observation, faction: Faction, kind: Kind) -> u32 {
    let groups = view.available.iter();
    groups
        .filter(|g| g.faction == faction && g.kind == kind)
        .map(|g| u32::from(g.count))
        .sum()
}

/// What `start` is followed by among the choices that can be made now, up to `keep` words.
fn offered(view: &Observation, start: &str, keep: usize) -> BTreeSet<String> {
    let choices = view.choices.iter().filter(|c| c.supported);
    choices
        .filter_map(|c| c.action().strip_prefix(start))
        .map(|rest| rest.split(':').take(keep).collect::<Vec<_>>().join(":"))
        .collect()
}

fn spaces(view: &Observation, legal: impl Fn(&Space) -> bool) -> BTreeSet<String> {
    let spaces = view.spaces.iter().filter(|space| legal(space));
    spaces.map(|space| space.id.clone()).collect()
}

/// Every number of each group of its own pieces that `faction` may return to Available while it
/// executes (R 1.4.1), and for the Syndicate also each open Casino it may close (R 1.4.5). No
/// piece holds Cash while card 17's Event is open: only Syndicate's Profit places any, and the
/// Syndicate acts last.
fn returns(view: &Observation, faction: Faction) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for space in &view.spaces {
        for group in space.pieces.iter().filter(|g| g.faction == faction) {
            let name = match (group.kind, group.state) {
                (Troops, _) => "troops",
                (Police, _) => "police",
                (Base, _) => "base",
                (Guerrilla, Active) => "active",
                (Guerrilla, _) => "underground",
                (Casino, Open) => "open-casino",
                (Casino, _) => "closed-casino",
            };
            for n in 1..=group.count {
                found.insert(format!("remove:{}:{name}:{n}", space.id));
                if name == "open-casino" {
                    found.insert(format!("close-casino:{}:{name}:{n}", space.id));
                }
            }
        }
    }
    found
}

/// One comparison between the game and the rules, or the local policy cited at its place.
pub(super) struct Compared {
    /// What is compared.
    pub(super) what: String,
    /// What the game offers, or for `follows` what a decision left in the game.
    pub(super) offered: BTreeSet<String>,
    /// What it should offer or leave.
    pub(super) legal: BTreeSet<String>,
}

/// R 3.3.1's results in `space` for `faction`, named `place:<n>`, `base:<Underground
/// replaced>` and `flip`. Placing or flipping none changes nothing and is left out.
fn rally_results(view: &Observation, faction: Faction, space: &Space) -> BTreeSet<String> {
    let own = all(space, faction, Guerrilla);
    let active = pieces(space, faction, Guerrilla, Some(Active));
    let bases_here = all(space, faction, Base);
    let population = u32::from(space.population);
    let most = match faction {
        M26 if bases_here > 0 => 2 * bases_here + 2 * population,
        Directorio if bases_here > 0 => bases_here + population,
        _ => 1,
    };
    let mut results: BTreeSet<String> = (1..=most.min(available(view, faction, Guerrilla)))
        .map(|n| format!("place:{n}"))
        .collect();
    let insurgent = matches!(faction, M26 | Directorio);
    if insurgent && own >= 2 && bases(space) < 2 && available(view, faction, Base) > 0 {
        let (least, most) = (2u32.saturating_sub(active), (own - active).min(2));
        results.extend((least..=most).map(|underground| format!("base:{underground}")));
    }
    let may_flip = if faction == Syndicate {
        pieces(space, Syndicate, Casino, Some(Open)) > 0
    } else {
        bases_here > 0
    };
    if may_flip && active > 0 {
        results.insert("flip".into());
    }
    results
}

/// The same results as the game offers them after `start`, by space.
fn offered_results(view: &Observation, start: &str) -> BTreeSet<String> {
    let mut results = BTreeSet::new();
    for rest in offered(view, start, 3) {
        match *rest.split(':').collect::<Vec<_>>().as_slice() {
            [_, "place" | "flip", "0"] => {}
            [space, "flip", ..] => {
                results.insert(format!("{space}:flip"));
            }
            [space, how, n] => {
                results.insert(format!("{space}:{how}:{n}"));
            }
            _ => {}
        }
    }
    results
}

fn results_in(
    view: &Observation,
    faction: Faction,
    legal: impl Fn(&Space) -> bool,
) -> BTreeSet<String> {
    let spaces = view.spaces.iter().filter(|space| legal(space));
    spaces
        .flat_map(|space| {
            let results = rally_results(view, faction, space).into_iter();
            results.map(|result| format!("{}:{result}", space.id))
        })
        .collect()
}

/// What `faction` may choose at its menu, by the rules' names, the Event aside: a Pass, and
/// each Operation of its aid sheet that the board gives a space (R 2.3.3–2.3.5, 3.1). Its
/// Resources close none, since it may ask for more once it executes (R 1.5.1).
pub(super) fn legal_menu(faction: Faction, limited: bool, view: &Observation) -> Vec<String> {
    let guerrilla = |state| on_map(view, faction, Guerrilla, state) > 0;
    let march = ("March", guerrilla(None));
    let terror = ("Terror", guerrilla(Some(Underground)));
    let meets_enemy = |s: &Space| {
        all(s, faction, Guerrilla) > 0 && s.pieces.iter().any(|group| group.faction != faction)
    };
    // Or that Government would Control once Syndicate, executing, "may remove its own pieces
    // (including Casinos)" there (R 1.4.1).
    let constructs = |s: &Space| {
        let rebels = strength(s, M26) + strength(s, Directorio);
        let government = !is_ec(&s.id) && strength(s, Government) > rebels;
        government || controls(s, Syndicate)
    };
    let operations = match faction {
        Government => ["Train", "Garrison", "Sweep", "Assault"].map(|name| (name, true)),
        Syndicate => [
            ("Rally", true),
            march,
            terror,
            ("Construct", view.spaces.iter().any(constructs)),
        ],
        _ => [
            ("Rally", true),
            march,
            ("Attack", view.spaces.iter().any(meets_enemy)),
            terror,
        ],
    };
    let limited = if limited { "Limited " } else { "" };
    let operations = operations.into_iter().filter(|(_, open)| *open);
    let mut legal = vec!["Pass".to_owned()];
    legal.extend(operations.map(|(name, _)| format!("{limited}{name}")));
    legal
}

/// What the decision `action` does at once by the rules, `before` and `after` it: the
/// Resources it leaves, and the cube Infiltrate takes. `card_17_whole` checks what a Resource
/// transfer moves.
pub(super) fn follows(
    turn: Option<&Turn>,
    before: &Observation,
    action: &str,
    after: &Observation,
) -> Vec<Compared> {
    let words: Vec<&str> = action.split(':').collect();
    if matches!(words[0], "give" | "authorize") {
        return vec![];
    }
    let cost = i32::from(before.alliance.coin_cost());
    let entry = |id: &str| i32::from(!is_ec(id));
    let actor = turn.map_or(before.owner, |turn| turn.actor);
    let name = turn.map_or_else(|| actor.name(), |turn| &turn.name);
    let mut worked = before.resources.map(i32::from);
    // What is paid or received for, and how much.
    let (what, change) = match (turn, words.as_slice()) {
        // R 2.3.3.
        (None, [.., "pass"]) => ("a Pass", if actor == Government { 3 } else { 1 }),
        (None, _) => ("a decision without a price", 0),
        // R 3.3.1–3.3.5.
        (Some(_), ["paid-rally", _, _, _]) => ("a Rally space", -1),
        (Some(turn), ["march", "finish" | "resolve-plan"]) => {
            let to: BTreeSet<&String> = turn.groups.iter().map(|(_, to)| to).collect();
            let new = to.into_iter().filter(|to| !turn.entered.contains(*to));
            (
                "March's destinations",
                -new.map(|to| entry(to)).sum::<i32>(),
            )
        }
        (Some(_), ["attack", id]) if before.spaces.iter().any(|s| s.id == *id) => {
            ("an Attack space", -1)
        }
        (Some(_), ["terror", id] | ["directorio", "terror", id]) if *id != "finish" => {
            ("a Terror space", -entry(id))
        }
        (Some(_), ["construct", _, _]) => ("a Construct space", -5),
        // R 3.2.1–3.2.4 and the US Alliance track (R 6.3.1). This build takes a Train space's
        // payment once its cubes are placed, or at once where it takes none.
        (Some(_), ["train", "select", id]) => {
            let there = space(before, id);
            let takes_cubes = there.terrain == Terrain::City || all(there, Government, Base) > 0;
            let cubes =
                available(before, Government, Troops) + available(before, Government, Police);
            let waits = takes_cubes && cubes > 0;
            ("a Train space", if waits { 0 } else { -cost })
        }
        (Some(_), ["train", "place", "confirm"]) => ("a Train space", -cost),
        (Some(_), ["garrison", "commit-moves"]) => ("Garrison", -cost),
        // R 3.2.3 prices each space. That all are paid for together is local policy, "Mid-Sweep
        // Transport does not add new Sweep destinations after commitment".
        (Some(_), ["sweep", "commit"]) => {
            let destinations = before
                .sweep
                .as_ref()
                .map_or(0, |sweep| sweep.destinations.len());
            ("Sweep's spaces", -cost * destinations as i32)
        }
        (Some(_), ["assault", _, _]) => ("an Assault space", -cost),
        // R 6.3.2.
        (Some(_), ["train", "civic", "step"] | ["train", "civic", "space", _]) => {
            ("Civic Action", -4)
        }
        // R 4.3.3: the roll, as far as Government has it.
        (Some(_), ["kidnap", "roll"]) => {
            let die = after
                .kidnap
                .as_ref()
                .map_or(0, |kidnap| i32::from(kidnap.die));
            let taken = die.min(worked[Government.index()]);
            worked[Government.index()] -= taken;
            ("Kidnap", taken)
        }
        // R 4.4.1.
        (Some(_), ["subvert", id]) if *id != "cancel" => {
            ("Subvert", i32::from(space(before, id).population))
        }
        // R 4.5.1: 3 for each Casino closed and each Cash marker removed.
        (Some(_), ["profit", "commit"]) => {
            let casinos = |view| on_map(view, Syndicate, Casino, Some(Open)) as i32;
            let closed = casinos(before) - casinos(after);
            let removed = i32::from(after.cash_available) - i32::from(before.cash_available);
            ("Profit", 3 * (closed + removed.max(0)))
        }
        // R 4.5.4.
        (Some(_), ["bribe", "commit"]) => ("Bribe", -3),
        (Some(_), _) => ("a decision without a price", 0),
    };
    // R 1.8: Resources stop at 49.
    let own = &mut worked[actor.index()];
    *own = (*own + change).min(49);
    let mut compared = vec![Compared {
        what: format!("{name}: Resources after {what}"),
        offered: BTreeSet::from([format!("{:?}", after.resources)]),
        legal: BTreeSet::from([format!("{worked:?}")]),
    }];
    // R 4.3.1: "Police, if any there, otherwise Troops". A replaced cube leaves an Underground
    // 26July Guerrilla.
    if let ["infiltrate", id, how @ ("remove" | "replace")] = *words.as_slice() {
        let count = |view, more: [u32; 3]| {
            let there = space(view, id);
            let [police, troops, placed] = more;
            format!(
                "{} Police, {} Troops, {} Underground",
                all(there, Government, Police) + police,
                all(there, Government, Troops) + troops,
                pieces(there, M26, Guerrilla, Some(Underground)) + placed
            )
        };
        let police = u32::from(all(space(before, id), Government, Police) > 0);
        let replaced = u32::from(how == "replace");
        compared.push(Compared {
            what: format!("{name}: the cube that Infiltrate takes"),
            offered: BTreeSet::from([count(after, [police, 1 - police, 0])]),
            legal: BTreeSet::from([count(before, [0, 0, replaced])]),
        });
    }
    compared
}

/// The comparisons of `view` in `turn`. A faction selects its Operation's next space
/// where the menu of that Operation is open: `transfer` is listed there and in no panel.
pub(super) fn compare(turn: &Turn, view: &Observation) -> Vec<Compared> {
    let mut compared = vec![];
    let mut add = |what: &str, offered: BTreeSet<String>, legal: BTreeSet<String>| {
        compared.push(Compared {
            what: format!("{}: {what}", turn.name),
            offered,
            legal,
        });
    };
    let has = |action: &str| view.choices.iter().any(|c| c.action() == action);
    let lists = |start: &str| view.choices.iter().any(|c| c.action().starts_with(start));
    let balance = u32::from(view.resources[turn.actor.index()]);
    let limited = turn.name.starts_with("Limited");
    let operation = turn.name.trim_start_matches("Limited ");
    let open_spaces = !(limited && turn.paid > 0);
    let unselected = |space: &Space| !turn.selected.contains(&space.id);
    let province = |space: &Space| !is_ec(&space.id) && space.terrain != Terrain::City;
    let open = has("transfer") && !has("back") && !has("done-removal");
    // No Resource transfer or removal stands before the Operation's own selection.
    let selecting = view.transfer.is_none() && view.removal.is_none();
    // A group of March, Garrison or Sweep half selected: finish or cancel it first.
    let half = [
        "march:cancel-selection",
        "garrison:cancel-move",
        "sweep:cancel-move",
    ];
    let top = open && !half.into_iter().any(has);
    let cost = u32::from(view.alliance.coin_cost());
    // What a Kidnap before Santiago's Terror still owes it: local policy, "Owed Terror after an
    // early Kidnap" (`docs/local-rule-policies.md`), not R 4.3.3.
    let owes_santiago =
        matches!(turn.activity, Some(("Kidnap", _))) && !turn.selected.contains("santiago");

    if turn.name.starts_with("Event") {
        let during = match turn.free_rally {
            Some(_) => "the free Rally",
            None => "the Event",
        };
        // R 1.4.1, 1.5.1: each executing faction opens both, once.
        if turn.side.is_none() {
            let opens = ["transfer", "remove"];
            let mut times: BTreeMap<(&str, &str), usize> = BTreeMap::new();
            for choice in view.choices.iter().filter(|c| c.supported) {
                let word = choice.action().rsplit(':').next().unwrap();
                if opens.contains(&word) {
                    *times.entry((choice.owner.name(), word)).or_default() += 1;
                }
            }
            let said = |((by, word), n): ((&str, &str), usize)| format!("{by} {word} x{n}");
            let legal = turn.executing().into_iter();
            add(
                &format!("side decisions during {during}"),
                times.into_iter().map(said).collect(),
                legal
                    .flat_map(|by| opens.map(|word| said(((by.name(), word), 1))))
                    .collect(),
            );
        }
        if let (Some(Side::Removal), Some(opener)) = (turn.side, turn.opener) {
            let removals = ["remove:", "close-casino:"];
            let allowed = view.choices.iter().filter(|c| c.supported);
            let listed = allowed.map(|c| c.action());
            add(
                &format!("own pieces to return during {during}"),
                listed
                    .filter(|action| removals.iter().any(|start| action.starts_with(start)))
                    .map(str::to_owned)
                    .collect(),
                returns(view, opener),
            );
        }
        if turn.free_rally.is_some() && turn.side.is_none() {
            add(
                "the free Rally",
                offered_results(view, "rally:"),
                results_in(view, M26, |s| all(s, M26, Base) > 0 && unselected(s)),
            );
        }
        return compared;
    }
    if open && operation == "March" && turn.paid == 0 && turn.groups.is_empty() {
        let (from, to) = (&turn.origin, &turn.destination);
        if !from.is_empty() && to.is_empty() {
            add(
                "March's destination",
                offered(view, "march:destination:", 1),
                spaces(view, |s| beside(from, &s.id)),
            );
        }
    }
    if top {
        match operation {
            "Rally" => {
                let paid = open_spaces && balance >= 1;
                add(
                    "Rally",
                    offered_results(view, "paid-rally:"),
                    results_in(view, turn.actor, |s| {
                        let support = match turn.actor {
                            M26 => s.support <= 0,
                            Directorio => s.support.abs() < 2,
                            _ => true,
                        };
                        paid && !is_ec(&s.id) && support && unselected(s)
                    }),
                );
            }
            "Terror" => {
                let start = if turn.actor == M26 {
                    "terror:"
                } else {
                    "directorio:terror:"
                };
                let mut found = offered(view, start, 1);
                found.remove("finish");
                add(
                    "Terror",
                    found,
                    spaces(view, |s| {
                        let price = u32::from(!is_ec(&s.id));
                        let owed = u32::from(owes_santiago && s.id != "santiago");
                        open_spaces
                            && unselected(s)
                            && balance >= price + owed
                            && pieces(s, turn.actor, Guerrilla, Some(Underground)) > 0
                    }),
                );
            }
            "Attack"
                if ![
                    "attack:roll",
                    "attack:troop",
                    "attack:police",
                    "attack:guerrilla",
                ]
                .into_iter()
                .any(has) =>
            {
                let mut found = offered(view, "attack:", 1);
                found.remove("finish");
                add(
                    "Attack",
                    found,
                    spaces(view, |s| {
                        let enemy = Faction::ALL
                            .into_iter()
                            .filter(|&f| f != turn.actor)
                            .any(|f| s.pieces.iter().any(|g| g.faction == f));
                        open_spaces
                            && unselected(s)
                            && balance >= 1
                            && enemy
                            && all(s, turn.actor, Guerrilla) > 0
                    }),
                );
            }
            "March" if turn.paid == 0 && turn.groups.is_empty() => {
                // Moves are planned before their payment, so none is refused for its cost.
                add(
                    "March's origin",
                    offered(view, "march:origin:", 1),
                    spaces(view, |s| all(s, turn.actor, Guerrilla) > 0),
                );
            }
            "Train" if !has("train:place:confirm") => add(
                "Train",
                offered(view, "train:select:", 1),
                spaces(view, |s| {
                    open_spaces
                        && !turn.followed_up
                        && !is_ec(&s.id)
                        && unselected(s)
                        && balance >= cost
                }),
            ),
            "Assault" => add(
                "Assault",
                offered(view, "assault:", 1),
                spaces(view, |s| open_spaces && unselected(s) && balance >= cost),
            ),
            "Construct" => {
                let paid = open_spaces && balance >= 5;
                let mut legal = BTreeSet::new();
                for s in &view.spaces {
                    if paid && unselected(s) && (controls(s, Government) || controls(s, Syndicate))
                    {
                        if all(s, Syndicate, Casino) < 2 && available(view, Syndicate, Casino) > 0 {
                            legal.insert(format!("{}:place", s.id));
                        }
                        if pieces(s, Syndicate, Casino, Some(State::Closed)) > 0 {
                            legal.insert(format!("{}:open", s.id));
                        }
                    }
                }
                add("Construct", offered(view, "construct:", 2), legal);
            }
            _ => {}
        }
    }
    if let Some(sweep) = view.sweep.as_ref().filter(|s| s.paid.is_none()) {
        let chosen = &sweep.destinations;
        if top {
            add(
                "Sweep",
                offered(view, "sweep:dest:add:", 1),
                spaces(view, |s| {
                    !is_ec(&s.id) && !chosen.contains(&s.id) && !(limited && !chosen.is_empty())
                }),
            );
        }
        if let Some(to) = &sweep.destination
            && sweep.moves.is_empty()
            && sweep.phase == SweepPhaseView::PlanningOrigin
            && selecting
        {
            add(
                "Sweep's origin",
                offered(view, "sweep:origin:", 1),
                spaces(view, |s| {
                    beside(&s.id, to) && all(s, Government, Troops) > 0
                }),
            );
        }
    }
    if let Some(garrison) = view.garrison.as_ref().filter(|g| g.paid.is_none())
        && garrison.moves.is_empty()
    {
        if let Some(from) = &garrison.origin {
            if garrison.phase == GarrisonPhaseView::PlanningDestination && selecting {
                add(
                    "Garrison's destination",
                    offered(view, "garrison:destination:", 1),
                    spaces(view, |s| {
                        (is_ec(&s.id) || s.terrain == Terrain::City) && s.id != *from
                    }),
                );
            }
        } else if top {
            add(
                "Garrison's origin",
                offered(view, "garrison:origin:", 1),
                spaces(view, |s| cubes(s) > 0),
            );
        }
    }
    let training = |phase| {
        view.train
            .as_ref()
            .is_some_and(|train| train.phase == phase)
    };
    if training(TrainPhaseView::ChoosingBaseSpace) {
        add(
            "Train's Base",
            offered(view, "train:base:space:", 1),
            spaces(view, |s| {
                turn.selected.contains(&s.id)
                    && cubes(s) >= 2
                    && bases(s) < 2
                    && available(view, Government, Base) > 0
            }),
        );
    }
    if training(TrainPhaseView::ChoosingCivicSpace) {
        add(
            "Civic Action",
            offered(view, "train:civic:space:", 1),
            spaces(view, |s| {
                turn.selected.contains(&s.id)
                    && all(s, Government, Troops) > 0
                    && all(s, Government, Police) > 0
                    && controls(s, Government)
                    && balance >= 4
                    && (s.terror > 0 || s.support < 2)
            }),
        );
    }

    // R 4.2.1: up to 3 Troops go to any 1 other space. That at least 1 goes is local policy,
    // "Transport requires moving 1 to 3 Troops".
    if has("transport:change-origin") {
        let most = all(space(view, &turn.from), Government, Troops).min(3);
        let others = view.spaces.iter().filter(|s| s.id != turn.from);
        add(
            "where Transport moves how many Troops",
            offered(view, "transport:move:", 2),
            others
                .flat_map(|s| (1..=most).map(|n| format!("{}:{n}", s.id)))
                .collect(),
        );
    }
    // R 4.2.3: 1 Guerrilla of any faction goes to an adjacent space.
    if has("reprisal:change-space") {
        let from = space(view, &turn.from);
        let groups = from
            .pieces
            .iter()
            .filter(|g| g.kind == Guerrilla && g.count > 0);
        let groups: Vec<String> = groups
            .map(|g| {
                let face = if g.state == Active {
                    "active"
                } else {
                    "underground"
                };
                format!("{}:{face}", g.faction.slug())
            })
            .collect();
        let beside = view.spaces.iter().filter(|s| beside(&s.id, &from.id));
        add(
            "where Reprisal moves which Guerrilla",
            offered(view, "reprisal:move:", 3),
            beside
                .flat_map(|s| groups.iter().map(|group| format!("{}:{group}", s.id)))
                .collect(),
        );
    }

    // R 4.3.2, 4.4.2: Ambush replaces the roll in the space just selected.
    if has("attack:roll") {
        let open = turn.activity.is_none()
            && !limited
            && pieces(
                space(view, &turn.placing),
                turn.actor,
                Guerrilla,
                Some(Underground),
            ) > 0;
        add(
            "Ambush",
            offered(view, "attack:", 1)
                .into_iter()
                .filter(|w| w == "ambush")
                .collect(),
            open.then(|| "ambush".to_owned()).into_iter().collect(),
        );
    }
    // R 4.3.3: Kidnap is in Santiago, the only City with a 26July Guerrilla, where Terror was
    // or will be selected. That a Terror still to come can be paid for is local policy, "Owed
    // Terror after an early Kidnap": by 26July's balance, or by the Kidnap, which takes at least
    // 1 from a Government that has any. "If a targeted Faction runs out of Resources, no more is
    // transferred", so by the rules Government may have none.
    if top && turn.name == "Terror" && turn.actor == M26 {
        let santiago = space(view, "santiago");
        let terror = turn.selected.contains("santiago")
            || pieces(santiago, M26, Guerrilla, Some(Underground)) > 0;
        let open = turn.activity.is_none()
            && terror
            && all(santiago, M26, Guerrilla) > all(santiago, Government, Police)
            && (turn.selected.contains("santiago")
                || balance > 0
                || view.resources[Government.index()] > 0);
        let yes = |open: bool| -> BTreeSet<String> {
            open.then(|| "open".to_owned()).into_iter().collect()
        };
        let kidnap = view
            .choices
            .iter()
            .any(|c| c.supported && c.action() == "kidnap");
        add("Kidnap's button", yes(kidnap), yes(open));
    }
    // R 4.5.1, before anything is selected in its panel.
    let casinos = |s: &Space| pieces(s, Syndicate, Casino, Some(Open)) > 0;
    let holds_cash = |s: &Space| {
        s.pieces
            .iter()
            .any(|g| g.count > 0 && !matches!(g.kind, Base | Casino))
    };
    if lists("profit:") && has("profit:leave") && !lists("profit:unselect:") {
        if lists("profit:place:") {
            add(
                "Profit places Cash",
                offered(view, "profit:place:", 1),
                spaces(view, |s| {
                    casinos(s) && holds_cash(s) && view.cash_available > 0
                }),
            );
        } else if lists("profit:close:") {
            add(
                "Profit closes Casinos",
                offered(view, "profit:close:", 1),
                spaces(view, |s| {
                    casinos(s) || s.cash.iter().any(|holder| holder.faction == Syndicate)
                }),
            );
        }
    }

    // Special Activities: each one's legal spaces, its panel's prefixes and its button.
    let near_underground = |s: &Space| {
        let underground = |s: &Space| pieces(s, M26, Guerrilla, Some(Underground)) > 0;
        underground(s)
            || view
                .spaces
                .iter()
                .any(|by| beside(&by.id, &s.id) && underground(by))
    };
    let mut activities: BTreeMap<&str, (&[&str], BTreeSet<String>)> = BTreeMap::new();
    // The Special Activities that would leave the Operation no space.
    let mut closed = BTreeSet::new();
    match (turn.actor, operation) {
        (M26, "Rally" | "March") => {
            // R 4.3.1. It names no cube as a condition of the space; that one must be there is read
            // from its procedure, "Remove or replace 1 cube in the space".
            let legal = spaces(view, |s| {
                (is_ec(&s.id) || s.support <= 0) && cubes(s) > 0 && near_underground(s)
            });
            activities.insert("infiltrate", (&["infiltrate:"], legal));
        }
        (Directorio, "Rally" | "March") => {
            // R 4.4.1.
            let legal = spaces(view, |s| province(s) && controls(s, Directorio));
            activities.insert("subvert", (&["subvert:"], legal));
        }
        (Government, _) => {
            // R 4.2.1, with a Troop to move ("Transport requires moving 1 to 3 Troops").
            let legal = spaces(view, |s| {
                (s.terrain == Terrain::City || all(s, Government, Base) > 0)
                    && all(s, Government, Troops) > 0
            });
            activities.insert("transport", (&["transport:origin:"], legal));
            if operation != "Train" {
                // R 4.2.2; US Alliance stays Firm on card 17. That a closed Casino is no target is
                // local policy, "Air Strike offers no closed Casino as its only target".
                let legal = spaces(view, |s| {
                    s.terrain != Terrain::City
                        && Faction::ALL.into_iter().any(|f| {
                            let own = all(s, f, Guerrilla);
                            pieces(s, f, Guerrilla, Some(Active)) > 0
                                || (f != Government
                                    && own == 0
                                    && (all(s, f, Base) > 0
                                        || pieces(s, f, Casino, Some(Open)) > 0))
                        })
                });
                activities.insert("air-strike", (&["air-strike:strike:"], legal));
                // R 4.2.3 names only Control. That a space without a Guerrilla qualifies is local
                // policy, "Reprisal without a Guerrilla there".
                let legal = spaces(view, |s| controls(s, Government));
                activities.insert("reprisal", (&["reprisal:space:", "reprisal:here:"], legal));
            }
        }
        (Syndicate, _) => {
            // Before Construct pays for a space, Profit and Muscle must leave it one that
            // Government or Syndicate Controls after they have changed the pieces there. The
            // rules set no such condition. It is local policy, "Profit before Construct on card
            // 20", which its paragraph "Muscle on card 17" extends to Muscle. Only their buttons
            // are checked for it here, not the destinations that Muscle lists. It covers Bribe
            // too, whose button stays open while a Guerrilla can be turned over: that changes no
            // Control.
            let leaves_construct = |changes: &dyn Fn(&Space) -> [i32; 2]| {
                let controlled = |s: &Space| {
                    let [mut government, m26, directorio, mut syndicate] =
                        Faction::ALL.map(|f| strength(s, f) as i32);
                    let [cubes, casinos] = changes(s);
                    government += cubes;
                    syndicate += casinos;
                    let rebels = m26 + directorio;
                    !is_ec(&s.id) && (government - syndicate).abs() > rebels
                };
                operation != "Construct" || turn.paid > 0 || view.spaces.iter().any(controlled)
            };
            // R 4.5.3: a City takes Police, a Province or Economic Center Troops.
            let taken = |to: &Space| {
                if to.terrain == Terrain::City {
                    Police
                } else {
                    Troops
                }
            };
            let elsewhere = |to: &Space| {
                on_map(view, Government, taken(to), None) > all(to, Government, taken(to))
            };
            let legal = spaces(view, |s| {
                (is_ec(&s.id) || pieces(s, Syndicate, Casino, Some(Open)) > 0) && elsewhere(s)
            });
            // One cube, or two, from any other spaces.
            let moves_and_leaves = |to: &String| {
                let kind = taken(space(view, to));
                let others = view.spaces.iter().filter(|s| s.id != *to);
                let cubes: Vec<&String> = others
                    .flat_map(|s| (0..all(s, Government, kind).min(2)).map(move |_| &s.id))
                    .collect();
                let moves = |first: usize, second: usize| {
                    let moved = [first, second];
                    let moved = &moved[..if first == second { 1 } else { 2 }];
                    let changes = |at: &Space| {
                        let left = moved.iter().filter(|&&cube| *cubes[cube] == at.id).count();
                        let came = if at.id == *to { moved.len() } else { 0 };
                        [came as i32 - left as i32, 0]
                    };
                    leaves_construct(&changes)
                };
                (0..cubes.len())
                    .any(|first| (first..cubes.len()).any(|second| moves(first, second)))
            };
            if !legal.iter().any(moves_and_leaves) {
                closed.insert("muscle");
            }
            activities.insert("muscle", (&["muscle:to:"], legal));
            // R 4.5.1: placing Cash needs a piece to hold it, and closing a Casino does not. A
            // closed one gives no Control. That one open Casino is needed at all is local policy,
            // "An empty Profit Close": Syndicate has no Cash on the map before its Profit here.
            let legal = spaces(view, |s| {
                let places = holds_cash(s) && view.cash_available > 0;
                let closed = |at: &Space| [0, -i32::from(at.id == s.id)];
                casinos(s) && (places || leaves_construct(&closed))
            });
            activities.insert("profit", (&[], legal));
            // R 4.5.4: 3 Resources.
            let legal = spaces(view, |s| {
                balance >= 3
                    && s.pieces
                        .iter()
                        .any(|g| g.kind != Casino && !(g.faction == Syndicate && g.kind == Base))
            });
            activities.insert("bribe", (&["bribe:remove:", "bribe:flip:"], legal));
        }
        _ => {}
    }
    // What the first space costs, which must still be affordable after an earlier Special
    // Activity. The rules set no such condition. It is local policy: for Infiltrate and Subvert
    // "An ordinary Operation needs an executed space", for Government's three "Leaving Limited
    // Construct on card 18", and for Syndicate's three "Profit before Construct on card 20".
    let by_an_ec = |s: &Space| {
        let beside_it = |ec: &Space| is_ec(&ec.id) && beside(&ec.id, &s.id);
        view.spaces.iter().any(beside_it)
    };
    let first_space = match operation {
        "Rally" => 1,
        "March" => {
            let leaves = |s: &Space| all(s, turn.actor, Guerrilla) > 0 && by_an_ec(s);
            u32::from(!view.spaces.iter().any(leaves))
        }
        "Construct" => 5,
        _ => cost,
    };
    for (name, (panel, mut legal)) in activities {
        let left = match name {
            // R 4.4.1 adds a Province's Population to the balance.
            "subvert" => {
                let earns = legal.iter().map(|id| u32::from(space(view, id).population));
                balance + earns.max().unwrap_or(0)
            }
            // R 4.5.4.
            "bribe" => balance.saturating_sub(3),
            // R 4.5.1: +3 for each Casino closed.
            "profit" => balance + 3 * on_map(view, Syndicate, Casino, Some(Open)),
            _ => balance,
        };
        let mut affordable = turn.paid > 0 || left >= first_space;
        // The Guerrilla that Infiltrate places can March to an economic center for nothing
        // (R 3.3.2, 4.3.1), so there it may come first without Resources.
        if name == "infiltrate" && operation == "March" && !affordable {
            legal.retain(|id| by_an_ec(space(view, id)) && available(view, M26, Guerrilla) > 0);
            affordable = true;
        }
        // Open whenever it has a legal space, at any one time around the Operation's (R 4.1).
        let open = turn.activity.is_none()
            && !limited
            && affordable
            && !legal.is_empty()
            && !closed.contains(name);
        if panel.iter().any(|start| lists(start)) {
            if name == "bribe" && !turn.bribed.is_empty() {
                continue;
            }
            let found = panel.iter().flat_map(|start| offered(view, start, 1));
            let is_space = |word: &String| view.spaces.iter().any(|s| s.id == *word);
            add(name, found.filter(is_space).collect(), legal);
        } else if top && view.choices.iter().any(|c| c.action() == name) {
            let yes = |open: bool| -> BTreeSet<String> {
                open.then(|| "open".to_owned()).into_iter().collect()
            };
            let supported = view
                .choices
                .iter()
                .any(|c| c.supported && c.action() == name);
            add(&format!("{name}'s button"), yes(supported), yes(open));
        } else if top && open {
            let open = BTreeSet::from(["open".to_owned()]);
            add(&format!("{name}'s button, unlisted"), BTreeSet::new(), open);
        }
    }
    compared
}
