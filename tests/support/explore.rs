//! The task's reachable states through the authority's own offered decisions, included
//! via `#[path]` from `tests/integration/main.rs` and `src/tabletop/discovery.rs`. The includer brings `Choice`, `Faction`, `Game` and `TransferChoice` into
//! scope.
//!
//! From each start, offered decisions are explored with at most one Resource
//! transfer on any path (every Terror remedy here needs at most one), of 1 or of
//! the direction's limit. The Terror starts:
//! - the opening position under Kidnap roll 1 (#8's seed 19), which leaves the owed
//!   Terror's reserve exactly paid, and under roll 3 (seed 5), which funds Oriente too;
//! - Government and 26July both at 0 (Government gave 26July 6, which 26July gave
//!   Directorio): Kidnap would take nothing, so only a transfer can fund Terror or
//!   guarantee Kidnap's commitment.
//!
//! The Event's side decisions are explored from its two texts so the graph does
//! not multiply their paths by every earlier Terror and transfer permutation.
//! Likewise, after 26July's Terror+Kidnap, replacement 2nd Eligible Events for
//! Government and Syndicate are pruned from the Terror permutation graph (those
//! routes are covered on the Pass branches and in `card_17_{shaded,unshaded}`).
//! Inside an Operation that #521 makes playable on card 17, the graph keeps one
//! representative path from its choice through a funded space and Finish to
//! settlement, and prunes the rest (`pruned_in_card_17_operation` gives the rule for
//! each: 26July's and Directorio's paid Rally from #522 and #523, Government's Assault
//! from #524, Syndicate's Construct from #525). The pruning hides every paid space but
//! the first, every non-first payable plan, Voluntary removal inside these Operations
//! and, in a 2nd Eligible Rally and once something is payable in Assault or Construct,
//! the transfer limits. The tests that reach what it hides are named there and in
//! `card_17_assault`'s module; the rest is unproven by this graph.
//! Syndicate's Limited Construct and Limited Rally are not opened after 26July's
//! Terror: both are reached after 26July's Rally, and Construct after Government's
//! Assault. `card_17_construct` and `card_17_syndicate_rally` play them after Terror.
//! Syndicate's Rally is followed only after three Passes or 26July's Event, and its
//! Limited Rally after 26July's Rally or March (#556).
//!
//! At `a13ee39` (spec #521's review fixes) the graph held 81,194, 97,250 and 28,840
//! states from the three Terror starts and 1,242 and 28,122 from the two Event starts;
//! with #530's transfers that commit no Limited Operation and Back after one followed
//! only to a known state, it holds 80,200, 96,256, 28,816, 1,242 and 28,122 (#530's
//! merge, `0d69def`). #531's transfers that commit no Operation, with Back from every
//! Operation followed only to a known state, leave the five counts unchanged
//! (measured by a temporary count on #531's tests before its commit), within
//! `explore`'s cap a start, then 100,000; the integration tests ran within
//! `scripts/heavy`'s 6 GB `MemoryHigh` scope. With every transfer and plan followed,
//! the two roll starts grew from 59,563 and 73,315 states to 444,001 and 643,761
//! (before #522 merged). During #524 the integration tests were killed for memory
//! with two causes changed together: the graph following every plan that removes a
//! piece (76,700 and 92,756 states), and #522's
//! `the_explored_graph_keeps_a_paid_rally_through_settlement` holding every node's
//! observation at once. Which one alone exceeded the scope was not measured.
//! With Syndicate's Rally (#556) the five starts hold 88,522, 100,038, 32,510, 1,242 and
//! 28,122 states, counted by a temporary probe over this tree; the cap went from 100,000
//! to 110,000 with it.
//! Every settled card 17 offers the advance, so each ending adds its Pact of Caracas
//! opening decision (#545). The graph stops there and follows no card-18 choice: random
//! games (`shuffled`) and the tests of any card play those instead. On the tree #545
//! first committed as `0254c988`, the five starts held 76,331, 86,503, 28,486, 1,242 and 28,122
//! states, of which 12,101, 13,879, 3,884, 78 and 6,126 were card-18 openings: counted
//! by a temporary, uncommitted test printing each start's node count and its nodes on
//! card 18, run once with `scripts/heavy cargo test --locked --test integration`.
//!
//! Exploring dominates these tests, so a test process explores each start once, in
//! parallel (`explored`, `all_explored`), and the tests read the same graphs.
#![allow(dead_code)]
use super::{Choice, Faction, Game, Observation, Operation, Start, TransferChoice};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    sync::{
        LazyLock,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

/// A state's identity: the digest of its decision's key, which is far shorter than the
/// key, and whether its path's one Resource transfer has been made.
type StateId = ([u8; 32], bool);

fn state_id(game: &Game, transferred: bool) -> StateId {
    (state_digest(game), transferred)
}

/// The SHA-256 digest of `game`'s current decision without its revision.
pub fn state_digest(game: &Game) -> [u8; 32] {
    Sha256::digest(key(game)).into()
}

/// The current decision without its revision. Reopening and cancelling a side
/// decision reaches the same choices.
pub fn key(game: &Game) -> String {
    let serialized = serde_json::to_string(game).unwrap();
    let (revision, decision) = serialized.split_once(',').unwrap();
    assert!(
        revision.starts_with("{\"revision\":"),
        "a serialized game starts with its revision, not {revision}"
    );
    decision.into()
}

/// `work` on every item, shared among this machine's CPUs: the results in item order.
/// Delegates to [`parallel_chunks`] for dynamic load balance across uneven per-item costs.
pub fn parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(usize, &T) -> R + Sync) -> Vec<R> {
    let parts = parallel_chunks(items, Vec::new, |out, i, item| out.push((i, work(i, item))));
    let mut ordered: Vec<Option<R>> = (0..items.len()).map(|_| None).collect();
    for part in parts {
        for (i, value) in part {
            ordered[i] = Some(value);
        }
    }
    ordered.into_iter().map(Option::unwrap).collect()
}

/// Folds `work` over every item, shared among this machine's CPUs: one accumulator per
/// worker, claiming small batches dynamically for load balance. Use this instead of
/// `parallel` when each item would otherwise allocate a set or vector that only gets
/// merged afterward.
pub fn parallel_chunks<T: Sync, A: Send>(
    items: &[T],
    init: impl Fn() -> A + Sync,
    work: impl Fn(&mut A, usize, &T) + Sync,
) -> Vec<A> {
    if items.is_empty() {
        return vec![];
    }
    let threads = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(items.len());
    let stride = (items.len() / (threads * 8)).clamp(1, 128);
    let next = AtomicUsize::new(0);
    let init = &init;
    let work = &work;
    thread::scope(|scope| {
        let running: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut acc = init();
                    loop {
                        let start = next.fetch_add(stride, Ordering::Relaxed);
                        if start >= items.len() {
                            break;
                        }
                        let end = (start + stride).min(items.len());
                        for (i, item) in (start..end).zip(&items[start..end]) {
                            work(&mut acc, i, item);
                        }
                    }
                    acc
                })
            })
            .collect();
        running
            .into_iter()
            .map(|thread| {
                thread
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    })
}

pub type Action = (Faction, String);

/// The action and the faction entitled to take it. Both factions can be shown
/// the same Event text, and each has its own decision. Kidnap is listed under
/// another id before Terror is chosen (R 4.1), and each way of 26July's Terror under the space's,
/// which one refused choice stands for.
pub fn action(choice: &Choice) -> Action {
    let name = match choice.action() {
        "terror:kidnap" => "kidnap",
        "rally:infiltrate" | "march:infiltrate" => "infiltrate",
        "directorio:subvert" => "subvert",
        "directorio:ambush" => "attack:ambush",
        "government:transport" => "transport",
        "government:air-strike" => "air-strike",
        "government:reprisal" => "reprisal",
        "syndicate:profit" => "profit",
        "syndicate:muscle" => "muscle",
        "syndicate:bribe" => "bribe",
        other => [":opposition", ":neutral"]
            .into_iter()
            .find_map(|way| other.strip_suffix(way))
            .unwrap_or(other),
    };
    (choice.owner, name.into())
}

/// Submits the offered choice as the faction that owns it.
pub fn choose(game: &mut Game, action: &str) {
    let view = game.observe();
    let id = format!("{}:{action}", view.revision);
    let owner = view
        .choices
        .iter()
        .find(|c| c.id == id)
        .map_or(view.owner, |c| c.owner);
    game.submit(owner, view.revision, &id)
        .unwrap_or_else(|e| panic!("{id}: {e}"));
}

/// Finishes 26July's open card-22 Rally after one paid Sierra Maestra space that places
/// nothing: Finish needs a paid space (R 2.3.4, 3.1, 4.1; #563). With no Resource,
/// Government gives 1 first; with Cash on the map, 26July declines the R 2.3.6 Launder.
pub fn finish_rally_placing_nothing(game: &mut Game) {
    if game.observe().resources[Faction::M26.index()] == 0 {
        for action in ["transfer", "ask:0:1", "authorize:1"] {
            choose(game, action);
        }
    }
    choose(game, "paid-rally:sierra-maestra:place:0");
    choose(game, "paid-rally:finish");
    if game
        .observe()
        .choices
        .iter()
        .any(|c| c.action() == "paid-rally:decline-launder")
    {
        choose(game, "paid-rally:decline-launder");
    }
    while game.observe().cash_ask.is_some() {
        choose(game, "keep-cash");
    }
}

/// The choices explored. Of the transfer amounts: 1 and the largest offered in each
/// direction.
fn followed(choices: &[Choice]) -> Vec<&Choice> {
    let amount = |c: &Choice| c.transfer().map(|t| (t.direction(), t.amount()));
    let mut largest: HashMap<TransferChoice, u8> = HashMap::new();
    for (direction, n) in choices.iter().filter_map(amount) {
        let top = largest.entry(direction).or_default();
        *top = (*top).max(n);
    }
    choices
        .iter()
        .filter(|c| c.supported)
        .filter(|c| amount(c).is_none_or(|(d, n)| n == 1 || (n > 0 && n == largest[&d])))
        // 26July's Terror is followed one way: both cost the same and open the same.
        .filter(|c| !c.action().ends_with(":neutral"))
        .collect()
}

/// The pruning rule for the Operations #521 makes playable on card 17. Each keeps its
/// opening choice, Back and Finish, and the transfers its bullet below allows, so it
/// keeps a representative path from its choice through a funded space and Finish to
/// settlement.
/// - A paid Rally (26July's from #522, Directorio's from #523) follows at most one
///   paid space and no Voluntary removal. A 2nd Eligible Rally, entered from every end
///   state of the 1st Eligible's action, also follows no Resource transfer and only
///   the first space offered, so each end state adds a handful of states.
/// - Syndicate's Construct (#525) and Government's Assault (#524) follow no removal or
///   piece management, a transfer only while nothing is paid and no space can be paid,
///   and one paid space, the first payable; Construct's Profit mode follows its current
///   side and first selection. Limited Construct is not opened after 26July's Terror.
///
/// What it hides is examined only where a played test reaches it:
/// - removal in 26July's Rally: `card_17_rally`'s
///   `removing_the_sierra_maestra_base_recomputes_its_recruitment`; a second paid
///   space, `place:0`, `flip:0` and the Santiago Base exchange: its
///   `place_zero_flip_zero_and_the_santiago_base_exchange_each_pay_for_one_space`;
/// - transfers in Directorio's 2nd Eligible Rally: after 26July's Rally in
///   `card_17_directorio_rally`'s
///   `limited_rally_funding_back_and_giving_follow_the_limited_construct_policies`;
///   after the Event in its
///   `back_from_the_rally_after_the_event_keeps_a_transfer_and_passes`; none after
///   Terror;
/// - Assault's other plans, transfers, short incoming funding, a Voluntary removal
///   and every role's Assault: `card_17_assault`;
/// - Construct's other spaces, Profit and Limited Construct after Terror:
///   `card_17_construct`;
/// - Transport, Air Strike and Reprisal inside Government's Operations (only their
///   opener's space reasons, one step, through `pruned_openers`): `card_17_transport`,
///   `card_17_air_strike` and `card_17_reprisal`.
fn pruned_in_card_17_operation(view: &Observation, choice: &Choice) -> bool {
    // Every settled card 17 turns to its Pact of Caracas opening (#545): one successor,
    // which the graph does not expand.
    if view.current_card != 17 || view.removal.is_some() || choice.action() == "advance-card" {
        return false;
    }
    // Its first payable space: the one representative paid space a path follows where
    // the rule takes only one.
    let first_payable = view
        .choices
        .iter()
        .find(|c| c.supported && c.space().is_some());
    // #543 plays each die face, Ambush, removal choice and reopen separately.
    // The survey follows both resolutions through Directorio's offer. Its replies
    // are already explored after Terror with or without Kidnap.
    if view
        .eligibility
        .card_actions
        .iter()
        .any(|a| a.kind.operation() == Some(Operation::Attack))
    {
        return true;
    }
    // The checked #544 routes play Limited Attack after both first-operation kinds,
    // including the case in which a finished Rally still has a record. Repeating
    // the same paid Havana decision after each prerequisite permutation adds no
    // further coverage here. Keep normal Attack to exercise Directorio Ambush.
    if choice.action() == "directorio:attack"
        && view
            .eligibility
            .card_actions
            .iter()
            .any(|a| a.faction == Faction::M26 && a.kind.operation().is_some())
    {
        return true;
    }
    // The ordinary first-Eligible route represents Sweep here. The checked
    // card_17_sweep routes cover ordinary and Limited play as second Eligible,
    // multi-origin/multi-destination moves, Forest rounding, Activation and removals
    // without multiplying every preceding Operation.
    if choice.action() == "government:sweep" && view.eligibility.first != Faction::Government {
        return true;
    }
    if let Some(sweep) = &view.sweep {
        return match choice.action() {
            "remove" | "transport" | "air-strike" | "reprisal" => true,
            "transfer" => {
                sweep.paid.is_some()
                    || sweep.destinations.is_empty()
                    || view
                        .choices
                        .iter()
                        .any(|c| c.action() == "sweep:commit" && c.supported)
            }
            "sweep:quantity:troops:remove" | "sweep:cancel-move" => true,
            "sweep:quantity:troops:add" => sweep.planning.as_ref().is_some_and(|p| p.troops > 1),
            act if act.starts_with("sweep:undo:") || act.starts_with("sweep:dest:remove:") => true,
            act if act.starts_with("sweep:dest:add:") => {
                !sweep.destinations.is_empty() || act != "sweep:dest:add:camaguey-province"
            }
            act if act.starts_with("sweep:move:") => !sweep.moves.is_empty(),
            act if act.starts_with("sweep:origin:") => act != "sweep:origin:las-villas",
            act if act.starts_with("sweep:activate:") => {
                first_payable.is_none_or(|first| first.id != choice.id)
            }
            _ => false,
        };
    }
    // The full first-Eligible route represents Garrison here. The checked
    // card_17_garrison routes cover full and Limited play as second Eligible,
    // multi-origin/multi-destination moves, Activation, free Assault and removals
    // without multiplying every preceding Operation.
    if choice.action() == "government:garrison" && view.eligibility.first != Faction::Government {
        return true;
    }
    if let Some(garrison) = &view.garrison {
        return match choice.action() {
            "remove" | "transport" | "air-strike" | "reprisal" => true,
            "transfer" => {
                garrison.paid.is_some()
                    || view
                        .choices
                        .iter()
                        .any(|c| c.action() == "garrison:commit-moves" && c.supported)
            }
            "garrison:quantity:troops:remove"
            | "garrison:quantity:police:add"
            | "garrison:quantity:police:remove"
            | "garrison:cancel-move" => true,
            "garrison:quantity:troops:add" => {
                garrison.planning.as_ref().is_some_and(|p| p.troops > 0)
            }
            act if act.starts_with("garrison:undo:") => true,
            act if act.starts_with("garrison:origin:") => {
                !garrison.moves.is_empty() || act != "garrison:origin:havana"
            }
            act if act.starts_with("garrison:destination:") => {
                act != "garrison:destination:ec-las-villas-camaguey"
            }
            act if act.starts_with("garrison:activate:") => {
                first_payable.is_none_or(|first| first.id != choice.id)
            }
            act if act.starts_with("garrison:assault:") => {
                first_payable.is_none_or(|first| first.id != choice.id)
            }
            _ => false,
        };
    }
    // The full first-Eligible route represents Train here. The checked
    // card_17_train routes cover full and Limited play as second Eligible,
    // multi-space placement, Base exchange and Civic Action without multiplying
    // every preceding Operation.
    if choice.action() == "government:train" && view.eligibility.first != Faction::Government {
        return true;
    }
    if let Some(train) = &view.train {
        return match choice.action() {
            "remove" | "transport" | "air-strike" | "reprisal" => true,
            "transfer" => !train.paid.is_empty() || first_payable.is_some(),
            "train:place:troops:add"
            | "train:place:troops:remove"
            | "train:place:police:add"
            | "train:place:police:remove"
            | "train:place:cancel"
            | "train:followup:base"
            | "train:followup:civic-action" => true,
            _ if choice.space().is_some() => {
                !train.paid.is_empty() || first_payable.is_none_or(|first| first.id != choice.id)
            }
            _ => false,
        };
    }
    // The full first-Eligible route represents Terror here. The checked
    // card_17_terror routes cover full and Limited play as second Eligible
    // without adding the same resolution to every preceding Operation.
    if choice.action() == "directorio:terror" && view.eligibility.first != Faction::Directorio {
        return true;
    }
    if view.march.is_some() {
        return representative_march_step(view).is_none_or(|picked| picked.id != choice.id);
    }
    // Directorio's Terror resolves one space, the first that it can pay for. `card_17_terror`
    // plays several spaces and the Limited boundary, and Assassinate and Sabotage need worked
    // positions outside this graph's opening.
    let terror = view.terror.as_ref();
    if let Some(terror) = terror.filter(|terror| terror.faction == Faction::Directorio) {
        let resolved = &terror.resolved;
        return match choice.action() {
            "remove" => true,
            "transfer" => !resolved.is_empty() || first_payable.is_some(),
            _ if choice.space().is_some() => {
                !resolved.is_empty() || first_payable.is_none_or(|first| first.id != choice.id)
            }
            _ => false,
        };
    }
    // Attack resolves one paid space, the first that it can pay for. `attack` and the card-17
    // tests play several.
    if let Some(attack) = &view.attack {
        let paid = !attack.spaces().is_empty();
        return match choice.action() {
            "remove" => true,
            "transfer" => paid || first_payable.is_some(),
            _ if choice.space().is_some() => {
                paid || first_payable.is_none_or(|first| first.id != choice.id)
            }
            _ => false,
        };
    }
    if let Some(rally) = view.paid_rally.as_ref().filter(|r| r.payment_open()) {
        // Syndicate's Rally (#556), as its Construct below: no piece management, one paid
        // space, the first payable, a transfer only while nothing is paid or payable, and
        // in Profit mode the current side's first offered selection, in Muscle mode (#558)
        // the first destination and the first cubes, and in Bribe mode (#559) the first
        // pieces. `card_17_muscle`, `card_17_bribe` and `card_17_syndicate_rally` play the
        // rest.
        if rally.faction == Faction::Syndicate {
            let first = view
                .choices
                .iter()
                .find(|c| c.supported && c.space().is_some());
            let other = first.is_some_and(|f| f.id != choice.id);
            if view.profit.as_ref().is_some_and(|p| p.mode) {
                return choice.action().starts_with("profit:side:")
                    || (choice.space().is_some() && other);
            }
            if view.muscle.as_ref().is_some_and(|m| m.mode)
                || view.bribe.as_ref().is_some_and(|b| b.mode)
            {
                return choice.space().is_some() && other;
            }
            let paid = !rally.resolutions.is_empty();
            return choice.action() == "remove"
                || (choice.action() == "transfer" && (paid || first.is_some()))
                || (choice.space().is_some() && (paid || other));
        }
        // A 2nd Eligible Rally (#523): another faction's action is already recorded.
        let second = view
            .eligibility
            .card_actions
            .iter()
            .any(|a| a.faction != rally.faction && !a.kind.is_pass());
        let representative = first_payable.is_some_and(|first| first.id == choice.id);
        // The played #547 and #548 routes (`card_17_infiltrate`, `card_17_subvert`)
        // exercise Infiltrate and Subvert. This graph follows plain Rally; their
        // target choices' space reasons are checked one step past (`pruned_openers`).
        return matches!(choice.action(), "remove" | "infiltrate" | "subvert")
            || (!rally.resolutions.is_empty() && choice.space().is_some())
            || (second
                && (choice.action() == "transfer"
                    || (choice.space().is_some() && !representative)));
    }
    // Syndicate's Rally (#556) is followed after three Passes and after 26July's Event,
    // and as a Limited Rally after 26July's Rally or March.
    // `card_17_syndicate_rally` plays it after Terror, with and without Kidnap.
    if matches!(
        choice.action(),
        "syndicate:rally" | "syndicate:limited-rally"
    ) && view
        .eligibility
        .card_actions
        .iter()
        .any(|a| a.faction != Faction::M26 && !a.kind.is_pass())
    {
        return true;
    }
    // Syndicate's Limited Construct (#525) and Limited Rally (#556) after 26July's Terror
    // are not opened: every Terror permutation would add their paths. The graph reaches
    // both after 26July's Rally, and Construct after Government's 1st Eligible Assault;
    // `card_17_construct` and `card_17_syndicate_rally` play them after Terror.
    if matches!(
        choice.action(),
        "syndicate:limited-operation" | "syndicate:limited-rally"
    ) && view.eligibility.card_actions.iter().any(|a| {
        (a.faction == Faction::M26 && a.kind.operation().is_some_and(|o| o.name() == "Terror"))
            || (a.faction == Faction::Government
                && matches!(
                    a.kind.operation(),
                    Some(Operation::Train | Operation::Garrison | Operation::Sweep)
                ))
    }) {
        return true;
    }
    // Syndicate's open card-17 Construct (#525), as Assault below: no piece
    // management, a transfer only while nothing is paid and no space can be paid, and
    // one paid space, the first payable. In Profit mode, Profit's current side and its
    // first offered selection only; in Muscle mode (#558) the first destination and cubes;
    // in Bribe mode (#559) the first pieces.
    if view.construct_box.is_some() {
        let first = view
            .choices
            .iter()
            .find(|c| c.supported && c.space().is_some());
        if view.profit.as_ref().is_some_and(|p| p.mode) {
            return choice.action().starts_with("profit:side:")
                || (choice.space().is_some() && first.is_some_and(|f| f.id != choice.id));
        }
        if view.muscle.as_ref().is_some_and(|m| m.mode)
            || view.bribe.as_ref().is_some_and(|b| b.mode)
        {
            return choice.space().is_some() && first.is_some_and(|f| f.id != choice.id);
        }
        let paid = !view.construct_paid.is_empty();
        return choice.action() == "remove"
            || (choice.action() == "transfer" && (paid || first.is_some()))
            || (choice.space().is_some() && (paid || first.is_some_and(|f| f.id != choice.id)));
    }
    // Government's open card-17 Assault (#524): no removal, a transfer only while
    // nothing is paid and no space can be paid, and one paid plan, the first payable.
    if !view.choices.iter().any(|c| c.action() == "end-assault") {
        return false;
    }
    let paid = !view.assault_paid.is_empty();
    matches!(
        choice.action(),
        "remove" | "transport" | "air-strike" | "reprisal"
    ) || (choice.action() == "transfer" && (paid || first_payable.is_some()))
        || (choice.space().is_some()
            && (paid || first_payable.is_some_and(|first| first.id != choice.id)))
}

/// The choices at `view` that `followed` keeps and `pruned_in_card_17_operation` skips,
/// and that name no space, such as opening Subvert or Infiltrate: the graph does not
/// follow them, so an invariant over the state one step past (its space reasons)
/// applies them itself (#548's retrospective: Subvert's refusal reason wrapped out of
/// its tag). One step only: a selection opened after another pruned choice, such as
/// Infiltrate after a March move, is not reached. Kept out of `Node`: storing those
/// states' reasons in every node exhausted the integration tests' memory.
pub fn pruned_openers(view: &Observation) -> Vec<&Choice> {
    followed(&view.choices)
        .into_iter()
        .filter(|choice| choice.space().is_none() && pruned_in_card_17_operation(view, choice))
        .collect()
}

/// A representative group selection followed through settlement. The played March tests
/// cover the paid, free, multi-group, quantity-change and reopen paths separately.
pub fn representative_march_step(view: &Observation) -> Option<&Choice> {
    let march = view.march.as_ref()?;
    let empty_balance = view.resources[march.faction().index()] == 0;
    let supported = || view.choices.iter().filter(|c| c.supported);
    supported()
        .find(|c| c.action() == "march:finish")
        .or_else(|| {
            empty_balance
                .then(|| {
                    supported().find(|c| {
                        c.action() == "march:origin:oriente"
                            || c.action().starts_with("march:destination:ec-")
                    })
                })
                .flatten()
        })
        .or_else(|| {
            supported().find(|c| {
                ["march:origin:", "march:destination:", "march:group:"]
                    .iter()
                    .any(|prefix| c.action().starts_with(prefix))
            })
        })
}

/// Whether `choice` makes a Resource transfer: a nonzero give or authorization.
pub fn transfers(choice: &Choice) -> bool {
    matches!(
        choice.transfer(),
        Some(TransferChoice::Give { amount, .. } | TransferChoice::Authorize { amount }) if amount > 0
    )
}

pub struct Node {
    pub game: Game,
    pub current_card: u8,
    pub executing: Option<Faction>,
    /// The disabled choices here: (action, label, remedies).
    pub disabled: Vec<(Action, String, Vec<String>)>,
    pub supported: HashSet<Action>,
    pub next: Vec<usize>,
    /// Whether this path's one Resource transfer has been made.
    pub transferred: bool,
}

/// The states explored from `start`, in the order found, breadth first.
fn explore(start: Game) -> Vec<Node> {
    /// States expanded at a time, which bounds the successors held before merging.
    const BATCH: usize = 1024;
    /// A successor: its state's index where it was already found, else the state.
    enum Next {
        Known(usize),
        Found(StateId, Box<Game>),
    }
    let starts_during_event = start.observe().event_executor.is_some();
    let mut index = HashMap::from([(state_id(&start, false), 0)]);
    let mut waiting = VecDeque::from([(start, false)]);
    let mut nodes = vec![];
    while !waiting.is_empty() {
        let batch: Vec<_> = waiting.drain(..waiting.len().min(BATCH)).collect();
        let expanded = parallel(&batch, |_, (game, transferred)| {
            let view = game.observe();
            let current_card = view.current_card;
            let executing = view.executing;
            // The graph follows card 17 alone, so it judges nothing that card 18 offers.
            if current_card == 18 {
                return (current_card, executing, vec![], HashSet::new(), vec![]);
            }
            let disabled = view
                .choices
                .iter()
                .filter(|c| !c.supported)
                .map(|c| (action(c), c.label.clone(), c.remedies.clone()))
                .collect();
            let supported = view
                .choices
                .iter()
                .filter(|c| c.supported)
                .map(action)
                .collect();
            let mut next = vec![];
            for choice in followed(&view.choices) {
                if !starts_during_event
                    && view.event_executor.is_some()
                    && matches!(
                        choice.action(),
                        "transfer" | "remove" | "executor:transfer" | "executor:remove"
                    )
                {
                    continue;
                }
                // After 26July's Terror+Kidnap, every earlier Terror/transfer permutation
                // would multiply by Government's and Syndicate's replacement Events; those
                // Events are covered on the Pass branches and in `card_17_{shaded,unshaded}`.
                if !starts_during_event
                    && view.finished
                    && !view.passed[Faction::M26.index()]
                    && view.owner != Faction::Directorio
                    && matches!(choice.action(), "event:unshaded" | "event:shaded")
                {
                    continue;
                }
                if *transferred && transfers(choice) {
                    continue;
                }
                if pruned_in_card_17_operation(&view, choice) {
                    continue;
                }
                let mut after = game.clone();
                after
                    .submit(choice.owner, view.revision, &choice.id)
                    .unwrap_or_else(|e| {
                        let same_id: Vec<_> = view.choices.iter()
                            .filter(|c| c.id == choice.id)
                            .map(|c| (c.owner, c.label.as_str()))
                            .collect();
                        panic!("{} ({:?}) on card {} with {:?} executing, Attack {:?}, transfer {:?}, actions {:?}, matches {:?}: {e}",
                            choice.id, choice.owner, view.current_card, view.executing,
                            view.attack, view.transfer, view.eligibility.card_actions, same_id);
                    });
                let id = state_id(&after, *transferred || transfers(choice));
                // Back from an Operation is followed only to a state already found:
                // the action choice it opened from. A transfer leaves Back offered
                // (#530, #531), and the action choice it returns to after one, with
                // Resources moved, would open every card-17 branch again.
                // `back_after_transfer`, `card_17_assault`, `card_17_construct` and
                // `card_17_directorio_rally` play Back after a transfer.
                if choice.action() == "back-to-choice" && !index.contains_key(&id) {
                    continue;
                }
                next.push(match index.get(&id) {
                    Some(&at) => Next::Known(at),
                    None => Next::Found(id, Box::new(after)),
                });
            }
            (current_card, executing, disabled, supported, next)
        });
        for ((game, transferred), (current_card, executing, disabled, supported, next)) in
            batch.into_iter().zip(expanded)
        {
            let next = next
                .into_iter()
                .map(|next| match next {
                    Next::Known(at) => at,
                    Next::Found(id, after) => {
                        let at = index.len();
                        *index.entry(id).or_insert_with(|| {
                            waiting.push_back((*after, id.1));
                            at
                        })
                    }
                })
                .collect();
            nodes.push(Node {
                game,
                current_card,
                executing,
                disabled,
                supported,
                next,
                transferred,
            });
        }
        assert!(nodes.len() < 110_000, "the explored task grew unexpectedly");
    }
    nodes
}

/// For each state, the states whose choices lead to it.
pub fn predecessors(nodes: &[Node]) -> Vec<Vec<usize>> {
    let mut before = vec![vec![]; nodes.len()];
    for (i, node) in nodes.iter().enumerate() {
        for &j in &node.next {
            before[j].push(i);
        }
    }
    before
}

/// For each state, whether `action` is supported there or in any state reachable from
/// it. `before` is the states' `predecessors`.
pub fn reaching(nodes: &[Node], before: &[Vec<usize>], action: &Action) -> Vec<bool> {
    let mut reaching = vec![false; nodes.len()];
    let mut found: Vec<usize> = (0..nodes.len())
        .filter(|&i| nodes[i].supported.contains(action))
        .collect();
    while let Some(i) = found.pop() {
        if !std::mem::replace(&mut reaching[i], true) {
            found.extend(&before[i]);
        }
    }
    reaching
}

pub fn drained() -> Game {
    let mut game = Game::opening_with_seed(19);
    choose(&mut game, "terror");
    choose(&mut game, "transfer");
    choose(&mut game, &format!("ask:{}:6", Faction::Government.index()));
    choose(&mut game, "authorize:6");
    choose(&mut game, "transfer");
    choose(
        &mut game,
        &format!("give:{}:6", Faction::Directorio.index()),
    );
    assert_eq!(game.observe().resources, [0, 0, 11, 15]);
    game
}

/// The explored starts, by name.
fn starts() -> [(&'static str, Game); 3] {
    [
        ("opening, roll 1", Game::opening_with_seed(19)),
        ("opening, roll 3", Game::opening_with_seed(5)),
        ("Government and 26July at 0", drained()),
    ]
}

pub fn event_starts() -> [Game; 2] {
    let mut handoff = Game::opening_with_seed(5);
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
    ] {
        choose(&mut handoff, action);
    }
    let mut shaded = handoff.clone();
    choose(&mut shaded, "event:shaded");
    choose(&mut handoff, "event:unshaded");
    [shaded, handoff]
}

/// The states explored from one start.
pub struct Explored {
    pub start: &'static str,
    pub nodes: Vec<Node>,
}
impl Explored {
    fn new((start, game): (&'static str, Game)) -> Self {
        let nodes = explore(game);
        Self { start, nodes }
    }
}

/// What is explored from each of `starts`, in their order.
pub fn explored() -> &'static [Explored] {
    static EXPLORED: LazyLock<Vec<Explored>> = LazyLock::new(|| starts().map(Explored::new).into());
    &EXPLORED
}

/// What is explored from each of `event_starts`, in their order.
fn event_explored() -> &'static [Explored] {
    static EXPLORED: LazyLock<Vec<Explored>> = LazyLock::new(|| {
        let [shaded, unshaded] = event_starts();
        [("shaded Event", shaded), ("unshaded Event", unshaded)]
            .map(Explored::new)
            .into()
    });
    &EXPLORED
}

/// What is explored from each of `starts` and `event_starts`, in their order.
pub fn all_explored() -> impl Iterator<Item = &'static Explored> {
    explored().iter().chain(event_explored())
}

/// A deterministic source of picks.
pub struct Picks(pub u64);

impl Picks {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % n
    }
}

/// A choice among what the rules offer: first the kind of decision, as `kind` reads it from
/// the action, so that the many amounts of a transfer do not crowd out the rest, and a kind
/// in `rarely` more rarely. Only choices that `keep` keeps; `None` where there is none.
pub fn pick_by_kind(
    view: &Observation,
    picks: &mut Picks,
    kind: impl Fn(&str) -> String,
    keep: impl Fn(&str) -> bool,
    rarely: &[&str],
) -> Option<String> {
    let mut kinds: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for choice in view.choices.iter().filter(|choice| choice.supported) {
        let action = choice.action().to_owned();
        if !keep(&action) {
            continue;
        }
        kinds.entry(kind(&action)).or_default().push(action);
    }
    for ending in rarely {
        if kinds.len() > 1 && picks.below(4) > 0 {
            kinds.remove(*ending);
        }
    }
    if kinds.is_empty() {
        return None;
    }
    let of = picks.below(kinds.len());
    let actions = kinds.into_values().nth(of).unwrap();
    Some(actions[picks.below(actions.len())].clone())
}

/// The positions of random games ([`shuffled_start`]). They reach what the prepared position
/// does not: any faction in any role, on any card (#790).
pub fn shuffled() -> &'static [Game] {
    static PLAYED: LazyLock<Vec<Game>> = LazyLock::new(|| {
        let seeds: Vec<u64> = (0..SHUFFLED_GAMES).collect();
        parallel(&seeds, |_, &seed| {
            let mut game = shuffled_start(seed).game().unwrap();
            let mut picks = Picks(seed);
            let mut played = vec![];
            for _ in 0..SHUFFLED_DECISIONS {
                played.push(game.clone());
                let Some(action) = pick_any(&game.observe(), &mut picks) else {
                    break;
                };
                choose(&mut game, &action);
            }
            played
        })
        .concat()
    });
    &PLAYED
}

/// How many random games are played, and for how many decisions each at most.
pub const SHUFFLED_GAMES: u64 = 60;
pub const SHUFFLED_DECISIONS: usize = 400;

/// The standard set-up with five cards. One deck in three has *Alberto Bayo*, and another
/// starts with poor factions.
pub fn shuffled_start(seed: u64) -> Start {
    let mut start = Start::standard(seed);
    let mut deck = vec![start.current_card];
    deck.append(&mut start.draw_deck);
    deck.retain(|card| *card != 17);
    deck.truncate(5);
    match seed % 3 {
        0 => deck[seed as usize / 3 % 5] = 17,
        1 => start.resources = [2, 1, 1, 2],
        _ => {}
    }
    start.current_card = deck.remove(0);
    start.draw_deck = deck;
    start
}

/// A choice for a random game: each Operation counts as a kind of its own, and what ends or
/// leaves one is chosen less often.
pub fn pick_any(view: &Observation, picks: &mut Picks) -> Option<String> {
    pick_any_of(view, picks, |_| true)
}

/// The same among the choices that `keep` keeps.
pub fn pick_any_of(
    view: &Observation,
    picks: &mut Picks,
    keep: impl Fn(&str) -> bool,
) -> Option<String> {
    let kind = |action: &str| {
        let named = Faction::ALL.iter().any(|f| action.starts_with(f.slug()));
        let parts = action.split(':').take(if named { 2 } else { 1 });
        parts.collect::<Vec<_>>().join(":")
    };
    let rarely = [
        "pass",
        "government:pass",
        "directorio:pass",
        "syndicate:pass",
        "back-to-choice",
        "transfer",
        "remove",
        "back",
    ];
    pick_by_kind(view, picks, kind, keep, &rarely)
}
