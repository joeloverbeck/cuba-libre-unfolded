//! #58 story 53, found false by #75: a disabled choice's hint says what in this task
//! would make it available, and never offers a remedy that is impossible here. The
//! panel's hover card says "Nothing in this task can make it available" exactly when
//! the authority names no remedy, so the authority's remedies must be honest in both
//! directions:
//! - no remedy: no sequence of offered decisions from here makes the choice
//!   supported;
//! - a remedy: some sequence does, and each remedy named does it.
//!
//! The oracle is reachability through the authority's own offered decisions, not the
//! remedies' wording; the states explored are `support/explore.rs`'s. A disabled
//! choice is judged where that path's one transfer is still unused.
//!
//! `no_offered_choice_denies_the_committed_special_activity` holds what Syndicate is
//! offered to the same states.
use crate::explore::{
    Action, Explored, Node, action, all_explored, explored, parallel, parallel_chunks,
    predecessors, reaching,
};
use cuba_libre_unfolded::{CardActionKind, Choice, Faction, Game, TransferChoice};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Every dishonest hint among the explored states, by label.
fn dishonest(nodes: &[Node]) -> BTreeSet<String> {
    let judged = || nodes.iter().filter(|n| !n.transferred);
    let refused: HashSet<&Action> = judged()
        .flat_map(|n| n.disabled.iter().map(|(action, ..)| action))
        .collect();
    let refused: Vec<_> = refused.into_iter().collect();
    let before = predecessors(nodes);
    let states = parallel(&refused, |_, action| reaching(nodes, &before, action));
    let can_reach: HashMap<_, _> = refused.into_iter().zip(states).collect();
    let mut found = BTreeSet::new();
    for node in judged() {
        for (action, label, remedies) in &node.disabled {
            let possible = node.next.iter().any(|&j| can_reach[action][j]);
            if remedies.is_empty() == possible {
                let (owner, name) = action;
                found.insert(format!(
                    "{}: {label} ({name}): remedies {remedies:?}, but it {} become available",
                    owner.name(),
                    if possible { "can" } else { "cannot" }
                ));
            }
        }
    }
    found
}

#[test]
fn every_disabled_choice_s_remedies_are_exactly_what_this_task_allows() {
    for Explored { start, nodes } in explored() {
        let found = dishonest(nodes);
        assert!(
            found.is_empty(),
            "{start}:\n{}",
            found.into_iter().collect::<Vec<_>>().join("\n")
        );
    }
}

/// The words by which a choice says that the Operation took no Special Activity.
const DENIALS: [&str; 2] = ["without a Special Activity", "Operation Only"];

/// While Syndicate's Operation is open with a Special Activity committed, no supported
/// choice says one of [`DENIALS`] in its explanation or rule notes. Finish Rally said the
/// first after Muscle until #558's review, though its record was right.
///
/// Finish Rally writes that sentence only after the 1st Eligible's Event, so each Finish
/// must be reached with and without one, after each activity. Otherwise this could pass
/// without reading the position that was wrong.
#[test]
fn no_offered_choice_denies_the_committed_special_activity() {
    let mut offered = BTreeSet::new();
    let mut denials = BTreeSet::new();
    for Explored { start, nodes } in all_explored() {
        let open: Vec<&Node> = nodes
            .iter()
            .filter(|node| node.executing == Some(Faction::Syndicate))
            .collect();
        for (activity, after_event, action, words) in parallel(&open, |_, node| {
            let view = node.game.observe();
            let Some(activity) = view.special_activity else {
                return vec![];
            };
            let after_event = view
                .eligibility
                .card_actions
                .iter()
                .any(|action| matches!(action.kind, CardActionKind::Event(_)));
            view.choices
                .iter()
                .filter(|choice| choice.supported)
                .map(|choice| {
                    let words = format!("{} {}", choice.explanation, choice.rule_notes.join(" "));
                    let action = choice.action().to_owned();
                    (activity.clone(), after_event, action, words)
                })
                .collect()
        })
        .into_iter()
        .flatten()
        {
            if DENIALS.iter().any(|denial| words.contains(denial)) {
                denials.insert(format!("{start}: {action} after {activity}: {words}"));
            }
            offered.insert((activity, action, after_event));
        }
    }
    assert!(denials.is_empty(), "{denials:#?}");
    for activity in ["Bribe", "Muscle", "Profit"] {
        for finish in ["end-construct", "paid-rally:finish"] {
            for after_event in [false, true] {
                let reached = (activity.to_owned(), finish.to_owned(), after_event);
                assert!(offered.contains(&reached), "{reached:?} not reached");
            }
        }
    }
}

/// Submits `wanted` if it is currently supported, observing once.
fn try_choose(game: &mut Game, wanted: &str) -> bool {
    let view = game.observe();
    let Some(choice) = view
        .choices
        .iter()
        .find(|c| c.supported && c.action() == wanted)
    else {
        return false;
    };
    game.submit(choice.owner, view.revision, &choice.id)
        .unwrap_or_else(|e| panic!("{}: {e}", choice.id));
    true
}

/// Submits the supported choice `wanted`, panicking if it is absent or unsupported.
fn choose_supported(game: &mut Game, wanted: &str) {
    assert!(try_choose(game, wanted), "{wanted}: not offered");
}

/// Supported choices in `game`, mapped to explored actions.
fn supported_actions(game: &Game) -> HashSet<Action> {
    game.observe()
        .choices
        .iter()
        .filter(|c| c.supported)
        .map(action)
        .collect()
}

/// Whether a supported choice with exactly this action, as its id names it, is
/// offered in `game`: a decision that can be submitted now.
fn choice_offered(game: &Game, wanted: &str) -> bool {
    game.observe()
        .choices
        .iter()
        .any(|c: &Choice| c.supported && c.action() == wanted)
}

/// The decisions that empty Muscle's selection.
fn muscle_drops(game: &Game) -> Vec<String> {
    offered_with(game, "muscle:drop:").concat()
}

/// A remedy and its timing: "Resolve Santiago's Terror once Directorio has decided"
/// is the remedy "Resolve Santiago's Terror", which waits on Directorio's decision on
/// the pending request. A remedy without timing can be started at once.
fn timing(remedy: &str) -> (&str, Option<&str>) {
    match remedy.rsplit_once(" once ") {
        Some((base, rest)) => match rest.strip_suffix(" has decided") {
            Some(giver) => (base, Some(giver)),
            None => (remedy, None),
        },
        None => (remedy, None),
    }
}

/// The decisions that perform a remedy, as alternatives: each is tried from a copy of
/// `game`. A Resource transfer is requested from each faction that can give, for its
/// limit, which it authorizes in full.
fn performances(game: &Game, remedy: &str) -> Vec<Vec<String>> {
    match remedy {
        // R 3.3.3: a Base comes after its faction's cubes or Guerrillas, and a Casino after
        // Syndicate's Guerrillas and Government's cubes. One removal is left for it.
        _ if remedy.starts_with("Remove ") && remedy.ends_with(" there first") => {
            offered_with(game, "attack:remove:")
        }
        // A roll of 1 or an Ambush places a Guerrilla, and none is Available (R 1.4.1).
        "Return a Guerrilla from the map" => {
            let mut removing = game.clone();
            choose_supported(&mut removing, "remove");
            offered_with(&removing, "remove:")
                .into_iter()
                .filter(|act| act[0].contains("active") || act[0].contains("underground"))
                .map(|act| vec!["remove".into(), act[0].clone(), "done-removal".into()])
                .collect()
        }
        "Choose Attack and pay for a space" => {
            let open = ["attack", "directorio:attack"]
                .into_iter()
                .find(|open| choice_offered(game, open))
                .expect("an Attack to choose");
            let mut opened = game.clone();
            choose_supported(&mut opened, open);
            paid_attack_spaces(&opened)
                .into_iter()
                .map(|paid| [vec![open.to_owned()], paid].concat())
                .collect()
        }
        // Finish waits for one space that is paid and resolved.
        "Pay for one Attack space" => paid_attack_spaces(game)
            .into_iter()
            .filter_map(|mut decisions| {
                let mut resolving = game.clone();
                for decision in &decisions {
                    choose_supported(&mut resolving, decision);
                }
                while !choice_offered(&resolving, "attack:finish") {
                    let next = ["attack:roll", "attack:remove", "attack:place"]
                        .into_iter()
                        .find_map(|step| offered_with(&resolving, step).into_iter().next())?;
                    choose_supported(&mut resolving, &next[0]);
                    decisions.extend(next);
                }
                Some(decisions)
            })
            .collect(),
        // An Infiltrate that would leave no March to pay for (#791).
        "Go back and request a Resource transfer" => {
            let (back, open) = ("infiltrate:cancel", "infiltrate");
            let mut left = game.clone();
            choose_supported(&mut left, back);
            performances(&left, "Request a Resource transfer")
                .into_iter()
                .map(|funding| [vec![back.into()], funding, vec![open.into()]].concat())
                .collect()
        }
        // Directorio's Subvert is chosen inside its Rally or March (#548).
        "Choose Rally or March" => vec![
            vec!["directorio:rally".into()],
            vec!["directorio:march".into()],
        ],
        // Syndicate's Special Activities are chosen inside its Rally or Construct (#558, #559).
        "Choose Rally or Construct" => vec![
            vec!["syndicate:rally".into()],
            vec!["syndicate:construct".into()],
        ],
        // Government's Transport is chosen inside its Train, Garrison, Sweep or Assault (#553).
        "Choose Train, Garrison, Sweep or Assault" => vec![
            vec!["government:train".into()],
            vec!["government:garrison".into()],
            vec!["government:sweep".into()],
            vec!["government:assault".into()],
        ],
        // Government's Air Strike and Reprisal are chosen inside its Garrison, Sweep or
        // Assault (#554, #555).
        "Choose Garrison, Sweep or Assault" => vec![
            vec!["government:garrison".into()],
            vec!["government:sweep".into()],
            vec!["government:assault".into()],
        ],
        "Go back and choose Garrison, Sweep or Assault" => [
            "government:garrison",
            "government:sweep",
            "government:assault",
        ]
        .into_iter()
        .map(|operation| vec!["back-to-choice".into(), operation.into()])
        .collect(),
        "Plan a March group" => {
            let at = |game: &Game, prefix: &str| -> Vec<String> {
                game.observe()
                    .choices
                    .into_iter()
                    .filter(|c| c.supported && c.action().starts_with(prefix))
                    .map(|c| c.action().to_owned())
                    .collect()
            };
            for origin in at(game, "march:origin:") {
                let mut from = game.clone();
                choose_supported(&mut from, &origin);
                for destination in at(&from, "march:destination:") {
                    let mut to = from.clone();
                    choose_supported(&mut to, &destination);
                    let group = at(&to, "march:group:").pop().unwrap();
                    choose_supported(&mut to, &group);
                    if choice_offered(&to, "march:finish") {
                        return vec![vec![origin, destination, group]];
                    }
                }
            }
            Vec::new()
        }
        // 26July's Kidnap waits for its Terror, and Directorio's Assassinate for its own, not a
        // Limited one, which may need a transfer for the space that Assassinate accompanies.
        "Choose Terror" => {
            let open = ["terror", "directorio:terror"]
                .into_iter()
                .find(|open| choice_offered(game, open))
                .expect("a Terror to choose");
            let mut opened = game.clone();
            choose_supported(&mut opened, open);
            std::iter::once(vec![])
                .chain(performances(&opened, "Request a Resource transfer"))
                .map(|mut funding| {
                    funding.insert(0, open.to_owned());
                    funding
                })
                .collect()
        }
        "Choose March" => vec![vec!["march".into()]],
        "Select a Sweep destination" => {
            let add = |g: &Game| {
                g.observe()
                    .choices
                    .into_iter()
                    .find(|c| c.supported && c.action().starts_with("sweep:dest:add:"))
                    .map(|c| c.action().to_owned())
            };
            if let Some(first) = add(game) {
                let mut picked = game.clone();
                choose_supported(&mut picked, &first);
                if choice_offered(&picked, "sweep:commit") {
                    vec![vec![first]]
                } else {
                    performances(&picked, "Request a Resource transfer")
                        .into_iter()
                        .map(|mut funded| {
                            funded.insert(0, first.clone());
                            funded
                        })
                        .collect()
                }
            } else {
                Vec::new()
            }
        }
        // Fewer planned groups, down to none; or, from none, a cheaper group than those planned.
        "Remove a planned move" => {
            let mut bare = game.clone();
            let mut undone = vec![];
            let mut sequences = vec![];
            while try_choose(&mut bare, "march:undo:0") {
                undone.push("march:undo:0".to_owned());
                sequences.push(undone.clone());
            }
            let replaced = performances(&bare, "Plan a March group");
            sequences.extend(
                replaced
                    .into_iter()
                    .map(|plan| [undone.clone(), plan].concat()),
            );
            sequences
        }
        "Remove a Sweep destination" => {
            let mut trimmed = game.clone();
            let mut steps = vec![];
            while !choice_offered(&trimmed, "sweep:commit") {
                let Some(rem) = trimmed
                    .observe()
                    .choices
                    .into_iter()
                    .find(|c| c.supported && c.action().starts_with("sweep:dest:remove:"))
                    .map(|c| c.action().to_owned())
                else {
                    break;
                };
                choose_supported(&mut trimmed, &rem);
                steps.push(rem);
            }
            if steps.is_empty() {
                Vec::new()
            } else {
                vec![steps]
            }
        }
        "Choose Rally and fund its first space" => {
            let mut opened = game.clone();
            choose_supported(&mut opened, "rally");
            if choice_offered(&opened, "infiltrate") {
                vec![vec!["rally".into()]]
            } else {
                performances(&opened, "Request a Resource transfer")
                    .into_iter()
                    .map(|funding| std::iter::once("rally".into()).chain(funding).collect())
                    .collect()
            }
        }
        "Resolve Santiago's Terror" => vec![vec!["terror:santiago".into()]],
        // #524: a Limited Assault's Finish waits for its one paid space, funded first
        // by a Resource transfer when Government cannot pay. #525: so does a Limited
        // Construct's, and a Construct's after Profit is committed.
        "Pay for one space" => {
            let pays = |c: &Choice| {
                c.supported
                    && (c.action().starts_with("assault:")
                        || c.action().starts_with("construct:")
                        || c.action().starts_with("train:select:"))
            };
            let steps_for = |c: &Choice| {
                if c.action().starts_with("train:select:") && c.label.contains("choose cubes") {
                    vec![c.action().to_owned(), "train:place:confirm".into()]
                } else {
                    vec![c.action().to_owned()]
                }
            };
            let paid: Vec<Vec<String>> = game
                .observe()
                .choices
                .iter()
                .filter(|c| pays(c))
                .map(steps_for)
                .collect();
            if !paid.is_empty() {
                return paid;
            }
            performances(game, "Request a Resource transfer")
                .into_iter()
                .map(|mut funded| {
                    let mut after = game.clone();
                    for decision in &funded {
                        if !try_choose(&mut after, decision) {
                            return funded;
                        }
                    }
                    if let Some(first) = after.observe().choices.into_iter().find(|c| pays(c)) {
                        funded.extend(steps_for(&first));
                    } else {
                        funded.push("assault:havana:none".into());
                    }
                    funded
                })
                .collect()
        }
        // #525: Profit mode's selection. Each selected space's removal is an
        // alternative, as is each selectable item for an empty commit.
        "Remove a space from Profit's selection" => offered_with(game, "profit:unselect:"),
        "Choose a piece to hold the Cash" => offered_with(game, "profit:place:"),
        // Muscle (#558).
        "Choose cubes to move" => offered_with(game, "muscle:take:"),
        "Remove a space from Muscle's selection" => offered_with(game, "muscle:drop:"),
        "Remove both spaces from Muscle's selection" => vec![muscle_drops(game)],
        // Any other selection to the same destination: 1 or 2 cubes from one space, or 1
        // from each of two.
        "Choose other cubes to move" => {
            let drops = muscle_drops(game);
            let mut empty = game.clone();
            for decision in &drops {
                choose_supported(&mut empty, decision);
            }
            let mut sequences = vec![];
            for first in offered_with(&empty, "muscle:take:").concat() {
                let mut one = empty.clone();
                choose_supported(&mut one, &first);
                let so_far = [drops.clone(), vec![first]].concat();
                for second in offered_with(&one, "muscle:take:").concat() {
                    sequences.push([so_far.clone(), vec![second]].concat());
                }
                sequences.push(so_far);
            }
            sequences
        }
        // Bribe (#559).
        "Clear Bribe's selection" => vec![vec!["bribe:clear".into()]],
        "Choose a second piece for Bribe" => {
            let mut seconds = offered_with(game, "bribe:remove:");
            seconds.extend(offered_with(game, "bribe:flip:"));
            seconds
        }
        "Choose a Casino or Cash to close" | "Choose another Casino or Cash to close" => {
            offered_with(game, "profit:close:")
        }
        // Two or more further Close items: every order of that many offered items.
        // Limit (#525 re-review, K2 residual): the search only adds Close items to the
        // current selection and never drops one, so on cards 17 and 20 a commit that only
        // a smaller or different selection reaches is not searched.
        _ if remedy.ends_with(" Casinos or Cash to close") => {
            let n: usize = remedy
                .trim_start_matches("Choose ")
                .split(' ')
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or_else(|| panic!("no count in the remedy {remedy:?}"));
            let mut sequences = vec![vec![]];
            for _ in 0..n {
                sequences = sequences
                    .into_iter()
                    .flat_map(|done: Vec<String>| {
                        let mut after = game.clone();
                        for decision in &done {
                            choose_supported(&mut after, decision);
                        }
                        offered_with(&after, "profit:close:")
                            .into_iter()
                            .map(move |next| [done.clone(), next].concat())
                    })
                    .collect();
            }
            sequences
        }
        "Kidnap here first" => vec![vec!["kidnap".into(), "kidnap:roll".into()]],
        // End Terror before a resolved space (#563): one supported Terror space now, or
        // one a remedy of its own makes supported.
        "Resolve Terror in one space" => {
            let view = game.observe();
            let targets: Vec<_> = view
                .choices
                .into_iter()
                .filter(|c| {
                    (c.action().starts_with("terror:")
                        || c.action().starts_with("directorio:terror:"))
                        && c.space().is_some_and(|id| {
                            view.owed_terror.as_deref().is_none_or(|owed| id == owed)
                        })
                })
                .collect();
            let now: Vec<_> = targets
                .iter()
                .filter(|c| c.supported)
                .map(|c| vec![c.action().to_owned()])
                .collect();
            if !now.is_empty() {
                return now;
            }
            targets
                .iter()
                .flat_map(|target| {
                    target.remedies.iter().flat_map(|remedy| {
                        performances(game, remedy)
                            .into_iter()
                            .filter_map(|mut decisions| {
                                let mut after = game.clone();
                                for decision in &decisions {
                                    if !try_choose(&mut after, decision) {
                                        return None;
                                    }
                                }
                                choice_offered(&after, target.action()).then(|| {
                                    decisions.push(target.action().to_owned());
                                    decisions
                                })
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect()
        }
        // Limited Rally's Finish (#523): one supported paid space, after a transfer
        // when no space is payable yet.
        "Pay for one Rally space" => {
            let spaces = |game: &Game| -> Vec<String> {
                game.observe()
                    .choices
                    .iter()
                    .filter(|c| {
                        c.supported
                            && c.action().starts_with("paid-rally:")
                            && c.action() != "paid-rally:finish"
                    })
                    .map(|c| c.action().to_owned())
                    .collect()
            };
            let now = spaces(game);
            if !now.is_empty() {
                return now.into_iter().map(|space| vec![space]).collect();
            }
            performances(game, "Request a Resource transfer")
                .into_iter()
                .filter_map(|mut decisions| {
                    let mut after = game.clone();
                    for decision in &decisions {
                        if !try_choose(&mut after, decision) {
                            return None;
                        }
                    }
                    decisions.push(spaces(&after).into_iter().next()?);
                    Some(decisions)
                })
                .collect()
        }
        "Request a Resource transfer" => {
            let mut opened = game.clone();
            if !try_choose(&mut opened, "transfer") {
                return vec![];
            }
            let view = opened.observe();
            [Faction::Government, Faction::Directorio, Faction::Syndicate]
                .into_iter()
                .filter_map(|giver| {
                    let limit = view
                        .choices
                        .iter()
                        .filter_map(|c| match c.transfer()? {
                            TransferChoice::Ask { giver: g, amount } if g == giver => Some(amount),
                            _ => None,
                        })
                        .max()
                        .filter(|&n| n > 0)?;
                    Some(vec![
                        "transfer".into(),
                        format!("ask:{}:{limit}", giver.index()),
                        format!("authorize:{limit}"),
                    ])
                })
                .collect()
        }
        other => panic!("no performance is known for the remedy {other:?}"),
    }
}

/// The decisions that pay for each Attack space, after a transfer where none is payable yet.
fn paid_attack_spaces(game: &Game) -> Vec<Vec<String>> {
    let payable = |game: &Game| -> Vec<Vec<String>> {
        let view = game.observe();
        let paying = view
            .choices
            .iter()
            .filter(|c| c.supported && c.space().is_some());
        paying
            .filter(|c| c.action().starts_with("attack:"))
            .map(|c| vec![c.action().to_owned()])
            .collect()
    };
    let now = payable(game);
    if !now.is_empty() {
        return now;
    }
    let mut sequences = vec![];
    for funding in performances(game, "Request a Resource transfer") {
        let mut funded = game.clone();
        if funding.iter().all(|step| try_choose(&mut funded, step)) {
            let paid = payable(&funded);
            sequences.extend(paid.into_iter().map(|pay| [funding.clone(), pay].concat()));
        }
    }
    sequences
}

/// Each supported choice whose action starts with `prefix`, as one decision.
fn offered_with(game: &Game, prefix: &str) -> Vec<Vec<String>> {
    game.observe()
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with(prefix))
        .map(|c| vec![c.action().to_owned()])
        .collect()
}

/// Lazily evaluated performance outcomes for one base remedy from a fixed `Game`,
/// shared across disabled choices on the same node that name the same remedy.
struct LazyBase {
    sequences: Vec<Vec<String>>,
    outcomes: Vec<Option<HashSet<Action>>>,
}

impl LazyBase {
    fn new(game: &Game, base: &str) -> Self {
        Self {
            sequences: performances(game, base),
            outcomes: vec![],
        }
    }

    fn performs(&mut self, game: &Game, wanted: &Action) -> bool {
        if self
            .outcomes
            .iter()
            .flatten()
            .any(|supported| supported.contains(wanted))
        {
            return true;
        }
        while self.outcomes.len() < self.sequences.len() {
            let decisions = &self.sequences[self.outcomes.len()];
            let mut after = game.clone();
            let ok = decisions
                .iter()
                .all(|decision| try_choose(&mut after, decision));
            if ok {
                let supported = supported_actions(&after);
                let matched = supported.contains(wanted);
                self.outcomes.push(Some(supported));
                if matched {
                    return true;
                }
            } else {
                self.outcomes.push(None);
            }
        }
        false
    }
}

struct RemedyCache {
    game: Game,
    bases: HashMap<String, LazyBase>,
}

impl RemedyCache {
    fn new(game: Game) -> Self {
        Self {
            game,
            bases: HashMap::new(),
        }
    }

    fn performs(&mut self, wanted: &Action, base: &str) -> bool {
        let entry = match self.bases.get_mut(base) {
            Some(entry) => entry,
            None => {
                let built = LazyBase::new(&self.game, base);
                self.bases.entry(base.to_owned()).or_insert(built)
            }
        };
        entry.performs(&self.game, wanted)
    }
}

struct TimedDecision {
    decision: String,
    after: Option<RemedyCache>,
}

struct TimedState {
    awaiting: Option<Faction>,
    decisions: Vec<TimedDecision>,
}

/// Per-node cache of remedy executions, so several disabled choices on one node naming
/// the same remedy reuse its performance sequences, giver decisions, and resulting
/// supported sets without weakening any check.
struct NodeRemedyCache {
    now: RemedyCache,
    timed: Option<TimedState>,
}

impl NodeRemedyCache {
    fn new(game: &Game) -> Self {
        Self {
            now: RemedyCache::new(game.clone()),
            timed: None,
        }
    }

    fn timed_state(&mut self) -> &mut TimedState {
        let game = &self.now.game;
        self.timed.get_or_insert_with(|| {
            let view = game.observe();
            let awaiting = match view.transfer {
                Some(cuba_libre_unfolded::Transfer::Authorizing { giver, .. }) => Some(giver),
                _ => None,
            };
            let mut decisions = vec![];
            if awaiting.is_some() {
                let mut names = vec!["decline".to_owned()];
                names.extend(
                    view.choices
                        .iter()
                        .filter_map(|c| match c.transfer()? {
                            TransferChoice::Authorize { amount } => Some(amount),
                            _ => None,
                        })
                        .filter(|&n| {
                            n == 0 || Some(n) == view.transfer_terms.first().map(|t| t.limit)
                        })
                        .map(|n| format!("authorize:{n}")),
                );
                for decision in names {
                    let mut decided = game.clone();
                    let after =
                        try_choose(&mut decided, &decision).then(|| RemedyCache::new(decided));
                    decisions.push(TimedDecision { decision, after });
                }
            }
            TimedState {
                awaiting,
                decisions,
            }
        })
    }

    /// Whether `remedy`, named in this node's game, makes `wanted` available at the time
    /// it states. A remedy without timing must start now. One timed "once {giver} has
    /// decided" is named while a request awaits that giver: it cannot start before the
    /// decision, and works after each decision the giver may make (decline, nothing or
    /// its limit).
    fn works(&mut self, wanted: &Action, remedy: &str) -> Result<(), String> {
        let (base, giver) = timing(remedy);
        let Some(giver) = giver else {
            return if self.now.performs(wanted, base) {
                Ok(())
            } else {
                Err("does not make it available from here, now".into())
            };
        };
        if !self
            .timed_state()
            .awaiting
            .is_some_and(|g| g.name() == giver)
        {
            return Err(format!(
                "names {giver}'s decision, but no request awaits {giver}"
            ));
        }
        if self.now.performs(wanted, base) {
            return Err(format!("can start before {giver} has decided"));
        }
        let timed = self.timed_state();
        for entry in &mut timed.decisions {
            let Some(after) = &mut entry.after else {
                return Err(format!("{giver} cannot {}", entry.decision));
            };
            if !after.performs(wanted, base) {
                return Err(format!(
                    "does not make it available after {giver}'s {}",
                    entry.decision
                ));
            }
        }
        Ok(())
    }
}

/// Story 53's depth: not only does some remedy exist, each remedy a hint names works
/// when it says. Performing it from the state that names it reaches a state where the
/// refused choice is supported: at once, or, for a remedy timed "once {giver} has
/// decided", only after that giver's decision, whichever it is.
#[test]
fn every_named_remedy_makes_its_choice_available() {
    let mut timed = BTreeSet::new();
    for Explored { start, nodes } in explored() {
        let chunks = parallel_chunks(
            nodes,
            || (0usize, BTreeSet::<String>::new(), BTreeSet::<String>::new()),
            |(count, chunk_timed, chunk_failed), _, node| {
                if node
                    .disabled
                    .iter()
                    .all(|(_, _, remedies)| remedies.is_empty())
                {
                    return;
                }
                let mut cache = NodeRemedyCache::new(&node.game);
                for (wanted, label, remedies) in &node.disabled {
                    for remedy in remedies {
                        *count += 1;
                        if let Some(giver) = timing(remedy).1
                            && !chunk_timed.contains(giver)
                        {
                            chunk_timed.insert(giver.to_owned());
                        }
                        if let Err(why) = cache.works(wanted, remedy) {
                            let (owner, name) = wanted;
                            chunk_failed.insert(format!(
                                "{}: {label} ({name}): {remedy:?} {why}",
                                owner.name()
                            ));
                        }
                    }
                }
            },
        );
        let mut total = 0usize;
        let mut failed = BTreeSet::new();
        for (count, chunk_timed, chunk_failed) in chunks {
            total += count;
            timed.extend(chunk_timed);
            failed.extend(chunk_failed);
        }
        assert!(total > 0, "{start}: no remedy was named");
        assert!(
            failed.is_empty(),
            "{start}:\n{}",
            failed.into_iter().collect::<Vec<_>>().join("\n")
        );
    }
    // A request can await each faction that may give, and the timed remedy was
    // checked for each, so the timing check is not vacuous.
    assert_eq!(
        timed.into_iter().collect::<Vec<_>>(),
        ["Directorio", "Government", "Syndicate"]
    );
}
