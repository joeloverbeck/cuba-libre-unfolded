//! Whole games of 48 Events from the printed standard set-up, played at random to the last card
//! (#794, the check of #785's first stage). A game's seed is its deck, its rolls and its choices.
//!
//! `card_17_whole`'s reader follows every decision and holds the game to the Living Rules: the
//! menu each role leaves, the spaces, prices and results that `card_17_legal` works out, the
//! action recorded, and the pieces, Cash and Resources that no decision may create or lose. What
//! each action does is asserted there by the rules' names; here every action that this stage
//! plays has to be played, by each faction in each role that the rules give it.
use super::{
    card_17_whole::{Built, Cell, Never, Reader, Role, TEXTS, activity_of, menu, table},
    explore::{self, Picks},
    persistence::{record, reseal},
    session::act,
    shuffled_deck::{events, order},
};
use cuba_libre_unfolded::{Faction, Game, Observation, Start, save::Session};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    thread::panicking,
};

use Faction::{Directorio, M26, Syndicate};

/// The texts of the Events that this build plays, as `card_17_whole` names them.
fn built_texts(card: u8) -> &'static [&'static str] {
    match card {
        17 | 21 => &TEXTS,
        19 => &["Event"],
        20 => &["Event, shaded"],
        _ => &[],
    }
}

/// The Operations that stage 2 of #785 brings to every card.
const LATER: &[(Faction, &str)] = &[
    (M26, "Attack"),
    (M26, "Terror"),
    (Directorio, "Attack"),
    (Syndicate, "March"),
    (Syndicate, "Terror"),
];

/// The actions this stage plays: a Pass, an Event, and an Operation with each Special Activity
/// that may accompany it or none, by each faction in each role that the rules give it.
fn actions() -> BTreeSet<Cell> {
    // The four cards whose Events are built, 17 and 19 to 21, print 26July first. It is their 1st
    // Eligible unless it Passed or was Ineligible, and so never follows a built Event.
    let never = [Never {
        faction: M26,
        roles: &[Role::AfterEvent],
        families: &["*"],
        reason: "R 2.3.2–2.3.3: no faction acts before 26July on the cards whose Events are built.",
    }];
    let built = |name: &str, faction| {
        let operation = name.trim_start_matches("Limited ").split(" with ").next();
        !LATER.contains(&(faction, operation.unwrap()))
    };
    let mut cells: BTreeSet<Cell> = table(&never, true)
        .into_iter()
        .filter(|(_, closed)| closed.is_none())
        .map(|(cell, _)| cell)
        // A name with a colon or a time is a part of an action (`card_17_whole`).
        .filter(|(_, _, name)| !name.contains(": ") && !name.ends_with("space"))
        .filter(|(_, _, name)| !name.ends_with("spaces"))
        .filter(|(by, _, name)| {
            built(
                name,
                Faction::ALL.into_iter().find(|f| f.name() == *by).unwrap(),
            )
        })
        .collect();
    // The one text of card 19, which that table of card 17 does not name.
    for faction in Faction::ALL {
        for role in [Role::First, Role::AfterActivity] {
            cells.insert((faction.name(), role, "Event".to_owned()));
        }
    }
    cells.retain(|(by, role, name)| {
        !(*by == M26.name() && *role == Role::AfterActivity && name.starts_with("Event"))
    });
    cells
}

/// Names the game that fails, with what a session needs to play it again.
struct Told {
    seed: u64,
    decisions: Vec<String>,
}

impl Drop for Told {
    fn drop(&mut self) {
        if panicking() {
            let Self { seed, decisions } = self;
            eprintln!(
                "The game of seed {seed} failed after {} decisions: {}",
                decisions.len(),
                decisions.join(" ")
            );
        }
    }
}

/// What the factions of one game set out to do, so that few games do much: free choices would
/// seldom follow an Event, take a Special Activity or finish what they began. It steers which of
/// the offered choices is taken and never what is offered.
struct Plan {
    seed: u64,
    /// The actions of each faction and role in the order in which it tries them.
    tries: BTreeMap<(&'static str, Role), Vec<String>>,
    /// The missing actions that only a card whose Event is built gives.
    rare: Vec<Cell>,
    /// The one of them that the factions of this card aim at.
    card: Option<Cell>,
    /// What the faction that acts now set out to do.
    aim: String,
    /// The decisions of this action so far.
    spent: usize,
}

/// How many decisions an action takes before it is brought to its end.
const LONG: usize = 40;

impl Plan {
    /// The plan of the game of `seed`, which aims at the `missing` actions.
    fn new(seed: u64, missing: &BTreeSet<Cell>) -> Self {
        let mut tries: BTreeMap<_, Vec<String>> = BTreeMap::new();
        for (faction, role, name) in actions() {
            if name != "Pass" && !name.starts_with("Event") {
                tries.entry((faction, role)).or_default().push(name);
            }
        }
        for names in tries.values_mut() {
            let first = seed as usize % names.len();
            names.rotate_left(first);
        }
        Self {
            seed,
            tries,
            rare: (missing.iter())
                .filter(|(_, role, name)| *role == Role::AfterEvent || name.starts_with("Event"))
                .cloned()
                .collect(),
            card: None,
            aim: String::new(),
            spent: 0,
        }
    }

    /// Aims at one of the rare actions that this card can bring about, another in each game.
    fn turns(&mut self, card: u8, order: &[Faction]) {
        let texts = built_texts(card);
        let possible = |(by, role, name): &&Cell| {
            let acts = order.iter().position(|faction| faction.name() == *by);
            let after = usize::from(*role != Role::First);
            let event = name.starts_with("Event");
            // Card 19 alone has an Event of one text. Elsewhere the Event of a 1st Eligible comes
            // with each action that follows it, except Syndicate's, which acts last.
            let here = if texts == ["Event"] {
                event
            } else {
                *role != Role::First || *by == Syndicate.name()
            };
            here && acts.is_some_and(|at| at >= after) && (!event || texts.contains(&name.as_str()))
        };
        let possible: Vec<&Cell> = self.rare.iter().filter(possible).collect();
        // On cards 20, 21 and 17 a third of the list apart.
        let first = self.seed as usize + usize::from(card % 5) * possible.len() / 3;
        self.card = (!texts.is_empty() && !possible.is_empty())
            .then(|| possible[first % possible.len()].clone());
    }

    fn pick(&mut self, now: &Observation, reader: &Reader, picks: &mut Picks) -> Option<String> {
        let steered = match &reader.turn {
            None => self.opens(now, reader, picks),
            Some(turn) => {
                self.spent += 1;
                self.continues(now, turn.activity.is_some(), picks)
            }
        };
        steered.or_else(|| explore::pick_any(now, picks))
    }

    /// At its menu, a faction does what this card aims at or prepares it for the next faction.
    /// Otherwise it takes the next of its actions, or Passes, more often when it has few Resources.
    fn opens(&mut self, now: &Observation, reader: &Reader, picks: &mut Picks) -> Option<String> {
        self.spent = 0;
        self.aim.clear();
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
        let names = self.tries.get_mut(&(owner, role))?;
        for _ in 0..names.len() {
            names.rotate_left(1);
            let aim = names.last().unwrap();
            let action = named(aim.split(" with ").next().unwrap());
            if action.is_some() && (!activity || aim.contains(" with ")) {
                self.aim.clone_from(aim);
                return action;
            }
        }
        None
    }

    /// Inside its action, a faction opens the Special Activity it set out to use and no other. It
    /// seldom goes back, and gives up pieces, Cash and Resources less often than it does the
    /// rest. Past `LONG` it finishes, or goes back to do so.
    fn continues(&self, now: &Observation, used: bool, picks: &mut Picks) -> Option<String> {
        let wanted = self.aim.split(" with ").nth(1).filter(|_| !used);
        let ends = |action: &str| {
            let word = action.rsplit(':').next().unwrap();
            ["finish", "commit", "commit-moves", "resolve-plan"].contains(&word)
                || action.starts_with("end-")
        };
        let backs =
            |action: &str| action == "back-to-choice" || action.starts_with("sweep:dest:remove:");
        if self.spent > LONG {
            return explore::pick_any_of(now, picks, ends)
                .or_else(|| explore::pick_any_of(now, picks, backs));
        }
        if wanted.is_some() && picks.below(2) == 0 {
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
                || ["cash-transfer:", "give:"]
                    .iter()
                    .any(|word| action.starts_with(word));
            (activity.is_none() || activity == wanted)
                && (goes_back || action != "back-to-choice")
                && (gives_up || !aside)
                && !(wanted.is_some() && ends(action) && activity.is_none())
        })
    }
}

/// A game played to its last Event.
struct Played {
    seed: u64,
    decisions: Vec<String>,
    actions: BTreeSet<Cell>,
    /// The position at each card's opening and at the end, after how many decisions.
    stands: Vec<(usize, Game)>,
}

/// Plays the game of `seed` to its last Event, aims at the `missing` actions and reads each
/// decision.
fn play(seed: u64, missing: &BTreeSet<Cell>) -> Played {
    let mut game = Start::standard(seed).game().unwrap();
    let mut picks = Picks(seed);
    let mut plan = Plan::new(seed, missing);
    let mut told = Told {
        seed,
        decisions: vec![],
    };
    let mut actions = BTreeSet::new();
    let turned = |now: &Observation, plan: &mut Plan| {
        let printed = order(now.current_card).into_iter();
        let acting = printed.filter(|faction| now.eligible[faction.index()]);
        let acting: Vec<Faction> = acting.collect();
        plan.turns(now.current_card, &acting);
        let built = Built {
            events: built_texts(now.current_card),
            later: LATER,
            moves_cash: false,
        };
        Reader::new(acting, built)
    };
    let mut now = game.observe();
    let mut reader = turned(&now, &mut plan);
    let mut stands = vec![(0, game.clone())];
    reader.conserves(&now);
    while !now.ended {
        let action = plan
            .pick(&now, &reader, &mut picks)
            .expect("somebody has a choice");
        let choice = now.choices.iter().find(|c| c.action() == action).unwrap();
        told.decisions.push(action.clone());
        game.submit(choice.owner, now.revision, &choice.id).unwrap();
        let after = game.observe();
        // Only the Events of other cards than 17 are not read by the rules' names.
        let mut turns = reader.turn.iter();
        let event = turns.any(|turn| turn.name.starts_with("Event"));
        if action == "advance-card" {
            actions.append(&mut reader.played);
            reader = turned(&after, &mut plan);
            stands.push((told.decisions.len(), game.clone()));
        } else if event && now.current_card != 17 {
            reader.records(&now, &after);
        } else {
            reader.offers(&now);
            reader.decides(&now, &action, &after);
        }
        reader.conserves(&after);
        assert!(reader.wrong.is_empty(), "{:#?}", reader.wrong);
        now = after;
        assert!(told.decisions.len() < 20_000, "the game does not end");
    }
    actions.append(&mut reader.played);
    assert_eq!(usize::from(now.piles.played), events().count());
    stands.push((told.decisions.len(), game));
    Played {
        seed,
        decisions: std::mem::take(&mut told.decisions),
        actions,
        stands,
    }
}

/// Opens a save of `game` at the opening of its card `at`, plays that card in it and opens it
/// again, then opens a save of the whole game. A save of the decisions one by one would write each
/// of them after all those before it, so these are filled in.
fn saves(game: &Played, at: usize) {
    let dir = tempfile::tempdir().unwrap();
    let saved = |name: &str, (made, position): &(usize, Game)| {
        let path = dir.path().join(name);
        let start = Start::standard(game.seed);
        drop(Session::create_from(&path, start).unwrap());
        let mut record = record(&path);
        record["payload"]["decisions"] = json!(game.decisions[..*made]);
        record["payload"]["position"] = json!(position);
        fs::write(&path, reseal(&record)).unwrap();
        path
    };
    let opens = |path: &Path, position: &Game| {
        let session = Session::open(path, None).unwrap();
        assert_eq!(session.game(), position, "seed {}", game.seed);
        assert_eq!(session.observe(), position.observe(), "seed {}", game.seed);
        session
    };
    let [before, after] = [&game.stands[at], &game.stands[at + 1]];
    let path = saved("card.json", before);
    let mut session = opens(&path, &before.1);
    for action in &game.decisions[before.0..after.0] {
        act(&mut session, action);
    }
    drop(session);
    opens(&path, &after.1);
    let whole = game.stands.last().unwrap();
    opens(&saved("whole.json", whole), &whole.1);
}

/// The games played at once, and how many times. Each time aims at what no game has played yet.
const GAMES: u64 = 24;
const BATCHES: u64 = 6;
/// The card that each of the first games plays in a save, early since a save reads all the
/// decisions before it again at each one.
const SAVED: [usize; 3] = [3, 4, 5];

#[test]
fn whole_games_reach_every_action_by_the_rules_and_reopen_as_they_were() {
    let mut missing = actions();
    for batch in 0..BATCHES {
        let seeds: Vec<u64> = (batch * GAMES..(batch + 1) * GAMES).collect();
        let games = explore::parallel(&seeds, |_, &seed| {
            let game = play(seed, &missing);
            if let Some(&card) = SAVED.get(seed as usize) {
                saves(&game, card);
            }
            game
        });
        for game in &games {
            missing.retain(|action| !game.actions.contains(action));
        }
        if missing.is_empty() {
            return;
        }
    }
    panic!("no game played these actions: {missing:#?}");
}
