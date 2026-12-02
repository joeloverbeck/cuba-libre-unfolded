//! The seat reference's Choices and Observation fields tables
//! (`docs/agents/seat.md`) against what the rules authority offers (#94, #398
//! retrospective). Agents name choices and observation fields from those tables;
//! a missing or stale entry can mislead them. The oracle is `Game::observe` at
//! every explored card 17 state and along checked paths through the Manifesto's
//! execution, all four declines and Directorio's resulting paid recruitment menu
//! on card 19, and on card 20 the action choice, The Twelve's shaded Event,
//! Syndicate's options and the return of a Cash holder on the played Havana tie
//! route, plus card 21 Fangio's unshaded and shaded Event paths.
//!
//! Not covered: states the explorer does not reach. It follows at most one Resource
//! transfer per path, of 1 or of the direction's limit, from the starts it names.
//! Card 18 visits the open Assault on the inherited board, with one paid space and
//! representative side choices. A family appearing only in another state will
//! fail the stale check if the table lists it.
use crate::explore::{self, Explored, parallel};
use cuba_libre_unfolded::{Choice, Faction, Game, Observation, TransferChoice};
use std::collections::BTreeSet;

/// A choice's id family, as the table writes it without `<revision>:`. Only the
/// authority's own id parsers place a placeholder, so an id they do not parse stays
/// literal: `terror:kidnap`, a Special Activity listed at the action choice, has no
/// space and stays apart from `terror:<space>`.
fn family(choice: &Choice) -> String {
    if let Some(transfer) = choice.transfer() {
        return match transfer {
            TransferChoice::Give { .. } => "give:<faction>:<amount>",
            TransferChoice::Ask { .. } => "ask:<faction>:<amount>",
            TransferChoice::Authorize { .. } => "authorize:<amount>",
        }
        .into();
    }
    if choice.cash_destination().is_some() {
        return "remove:<space>:<group>:<n>:holder:<k>:cash:<destination>".into();
    }
    if choice.returns_holder() {
        return "remove:<space>:<group>:<n>:holder:<k>".into();
    }
    if choice.removal().is_some() {
        return "remove:<space>:<group>:<n>".into();
    }
    if choice.casino_closure().is_some() {
        return "close-casino:<space>:open-casino:<n>".into();
    }
    let action = choice.action();
    if action
        .strip_prefix("terror:")
        .is_some_and(|space| choice.space() == Some(space))
    {
        return "terror:<space>".into();
    }
    // An Assault plan: the authority states its space, the id's second part.
    if action
        .strip_prefix("assault:")
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(space, _)| choice.space() == Some(space))
    {
        return "assault:<space>:<plan>".into();
    }
    if let Some((space, plan)) = action
        .strip_prefix("construct:")
        .and_then(|rest| rest.split_once(':'))
        && choice.space() == Some(space)
    {
        return format!("construct:<space>:{plan}");
    }
    if action
        .strip_prefix("manifesto:place:")
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(space, mix)| !mix.is_empty() && choice.space() == Some(space))
    {
        return "manifesto:place:<space>:<mix>".into();
    }
    if let Some((space, rest)) = action
        .strip_prefix("paid-rally:")
        .and_then(|rest| rest.split_once(':'))
        && choice.space() == Some(space)
        && let Some((procedure, count)) = rest.split_once(':')
        && matches!(procedure, "place" | "base" | "flip")
        && count.parse::<u8>().is_ok()
    {
        return format!("paid-rally:<space>:{procedure}:<n>");
    }
    if action
        .strip_prefix("the-twelve:remove:")
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(space, mix)| !mix.is_empty() && choice.space() == Some(space))
    {
        return "the-twelve:remove:<space>:<mix>".into();
    }
    if action
        .strip_prefix("fangio:shift:")
        .is_some_and(|space| choice.space() == Some(space))
    {
        return "fangio:shift:<space>".into();
    }
    if action
        .strip_prefix("profit:place:")
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(space, _)| choice.space() == Some(space))
    {
        return "profit:place:<space>:<faction>:<group>[:<n>]".into();
    }
    if action.starts_with("profit:unselect:") {
        return "profit:unselect:<space>".into();
    }
    if action.starts_with("profit:close:") {
        return "profit:close:<space>:<item>".into();
    }
    if action
        .strip_prefix("fangio:shaded:open:")
        .is_some_and(|space| choice.space() == Some(space))
    {
        return "fangio:shaded:open:<space>".into();
    }
    if action
        .strip_prefix("fangio:shaded:cash:")
        .and_then(|rest| rest.split_once(':'))
        .is_some_and(|(space, _)| choice.space() == Some(space))
    {
        return "fangio:shaded:cash:<space>:<faction>:<group>[:<n>]".into();
    }
    if action.starts_with("fangio:shaded:unselect:") {
        return "fangio:shaded:unselect:<space>".into();
    }
    action.into()
}

/// The families offered in `game`'s current state.
fn families(game: &Game) -> BTreeSet<String> {
    view_families(&game.observe())
}

fn view_families(view: &Observation) -> BTreeSet<String> {
    view.choices.iter().map(family).collect()
}

fn view_observation_keys(view: &Observation) -> BTreeSet<String> {
    serde_json::to_value(view)
        .unwrap()
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}

fn observation_keys(game: &Game) -> BTreeSet<String> {
    view_observation_keys(&game.observe())
}

/// Every family offered in every explored state.
fn offered() -> BTreeSet<String> {
    let mut offered = BTreeSet::new();
    for Explored { nodes, .. } in explore::all_explored() {
        offered.extend(
            parallel(nodes, |_, node| families(&node.game))
                .into_iter()
                .flatten(),
        );
    }
    offered.extend(continuation_families());
    offered
}

/// Every top-level key serialized on `Observation` across explored states and
/// continuation routes (including unfunded Limited Construct for `construct_funding`).
fn serialized_observation_keys() -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for Explored { nodes, .. } in explore::all_explored() {
        keys.extend(
            parallel(nodes, |_, node| observation_keys(&node.game))
                .into_iter()
                .flatten(),
        );
    }
    keys.extend(continuation_observation_keys());
    keys
}

fn continuation_observation_keys() -> BTreeSet<String> {
    let [mut opening, _] = explore::event_starts();
    let mut keys = observation_keys(&opening);
    for action in ["resolve-shaded", "advance-card"] {
        explore::choose(&mut opening, action);
        keys.extend(observation_keys(&opening));
    }
    let mut passed = opening.clone();
    explore::choose(&mut passed, "government:pass");
    keys.extend(observation_keys(&passed));

    let mut assault = opening;
    explore::choose(&mut assault, "government:assault");
    keys.extend(observation_keys(&assault));

    // Unfunded Limited Construct exercises `observation.construct_funding`.
    let mut unfunded = assault.clone();
    for action in [
        "transfer",
        "ask:3:12",
        "authorize:12",
        "assault:havana:syndicate",
        "end-assault",
        "syndicate:limited-operation",
    ] {
        explore::choose(&mut unfunded, action);
        keys.extend(observation_keys(&unfunded));
    }

    let mut construct = assault;
    for action in [
        "assault:havana:syndicate",
        "end-assault",
        "syndicate:limited-operation",
        "construct:havana:open",
        "end-construct",
        "advance-card",
        "m26:event",
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
        "directorio:rally",
        "paid-rally:finish",
        "advance-card",
        "event:shaded",
    ] {
        explore::choose(&mut construct, action);
        keys.extend(observation_keys(&construct));
    }
    let mix = construct.observe().choices[0].action().to_owned();
    explore::choose(&mut construct, &mix);
    keys.extend(observation_keys(&construct));

    let mut passed_syndicate = construct.clone();
    explore::choose(&mut passed_syndicate, "syndicate:pass");
    keys.extend(observation_keys(&passed_syndicate));

    let mut profit = construct.clone();
    for action in ["syndicate:construct-profit", "profit"] {
        explore::choose(&mut profit, action);
        keys.extend(observation_keys(&profit));
    }

    let mut card_21 = construct;
    for action in [
        "syndicate:construct",
        "construct:las-villas:place",
        "end-construct",
        "advance-card",
    ] {
        explore::choose(&mut card_21, action);
        keys.extend(observation_keys(&card_21));
    }
    let mut card_21_unshaded = card_21.clone();
    explore::choose(&mut card_21_unshaded, "event:unshaded");
    keys.extend(observation_keys(&card_21_unshaded));
    explore::choose(&mut card_21, "event:shaded");
    keys.extend(observation_keys(&card_21));
    keys
}

fn continuation_families() -> BTreeSet<String> {
    let [mut opening, _] = explore::event_starts();
    for action in ["resolve-shaded", "advance-card"] {
        explore::choose(&mut opening, action);
    }
    let mut passed = opening.clone();
    explore::choose(&mut passed, "government:pass");
    let mut offered = families(&opening);
    offered.extend(families(&passed));

    // An open Assault offers every unpaid space's plans at once (#169).
    let mut assault = opening;
    explore::choose(&mut assault, "government:assault");
    let root = assault.observe();
    offered.extend(families(&assault));

    for actions in [&["transfer", "ask:1:1", "wait"][..], &["remove"]] {
        if root
            .choices
            .iter()
            .any(|choice| choice.action() == actions[0])
        {
            let mut side = assault.clone();
            for action in actions {
                explore::choose(&mut side, action);
                offered.extend(families(&side));
            }
        }
    }
    let mut construct = assault.clone();
    for action in [
        "assault:havana:syndicate",
        "end-assault",
        "syndicate:limited-operation",
        "construct:havana:open",
        "remove",
        "close-casino:pinar-del-rio:open-casino:1",
        "done-removal",
        "end-construct",
    ] {
        explore::choose(&mut construct, action);
        offered.extend(families(&construct));
    }

    explore::choose(&mut assault, "assault:santiago:26july");
    offered.extend(families(&assault));
    explore::choose(&mut assault, "end-assault");
    offered.extend(families(&assault));
    explore::choose(&mut construct, "advance-card");
    offered.extend(families(&construct));
    explore::choose(&mut construct, "m26:event");
    offered.extend(families(&construct));
    for action in [
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
    ] {
        explore::choose(&mut construct, action);
        offered.extend(families(&construct));
    }
    explore::choose(&mut construct, "directorio:rally");
    offered.extend(families(&construct));
    for action in ["transfer", "give:0:1", "transfer", "ask:0:1"] {
        explore::choose(&mut construct, action);
        offered.extend(families(&construct));
    }
    // Card 20 (#300): The Twelve's shaded Event, its mixes and Syndicate's options.
    for action in [
        "paid-rally:withdraw",
        "paid-rally:finish",
        "advance-card",
        "event:shaded",
    ] {
        explore::choose(&mut construct, action);
        offered.extend(families(&construct));
    }
    let mix = construct.observe().choices[0].action().to_owned();
    explore::choose(&mut construct, &mix);
    offered.extend(families(&construct));
    // Syndicate's Pass hands the 2nd Eligible role to Government (#344).
    let mut passed = construct.clone();
    explore::choose(&mut passed, "syndicate:pass");
    offered.extend(families(&passed));
    // Construct with Profit, and Profit mode with a selection (#346).
    let mut profit = construct.clone();
    for action in ["syndicate:construct-profit", "profit"] {
        explore::choose(&mut profit, action);
        offered.extend(families(&profit));
    }
    let place = profit
        .observe()
        .choices
        .iter()
        .find(|c| c.action().starts_with("profit:place:"))
        .unwrap()
        .action()
        .to_owned();
    explore::choose(&mut profit, &place);
    offered.extend(families(&profit));
    // Profit's Close side and a selected +3 tag (#347).
    explore::choose(&mut profit, "profit:side:close");
    let tag = profit
        .observe()
        .choices
        .iter()
        .find(|c| c.action().starts_with("profit:close:"))
        .unwrap()
        .action()
        .to_owned();
    explore::choose(&mut profit, &tag);
    offered.extend(families(&profit));
    // Card 20 Construct completion advances to card 21 Fangio (#399), then Government
    // executes either unshaded (#400) or shaded (#401) Fangio and hands play to Directorio.
    let mut card_21 = construct.clone();
    for action in [
        "syndicate:construct",
        "construct:las-villas:place",
        "end-construct",
        "advance-card",
    ] {
        explore::choose(&mut card_21, action);
        offered.extend(families(&card_21));
    }
    let mut card_21_unshaded = card_21.clone();
    for action in [
        "event:unshaded",
        "transfer",
        "ask:2:1",
        "authorize:1",
        "remove",
        "done-removal",
        "fangio:shift:havana",
    ] {
        explore::choose(&mut card_21_unshaded, action);
        offered.extend(families(&card_21_unshaded));
    }
    for action in [
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "remove",
        "remove:havana:troops:1",
        "done-removal",
        "fangio:shaded:commit",
    ] {
        explore::choose(&mut card_21, action);
        offered.extend(families(&card_21));
    }
    offered.extend(cash_transfer_families());
    offered
}

/// A removed holder's Cash and the voluntary transfer's inspection (#348), on the
/// played Havana tie route: Profit places Cash under Syndicate's Guerrilla in Havana,
/// then Syndicate manages its own pieces.
fn cash_transfer_families() -> BTreeSet<String> {
    let dir = tempfile::tempdir().unwrap();
    let mut session = super::persistence::havana_tie(&dir.path().join("cash.json"));
    let mut offered = BTreeSet::new();
    for action in super::persistence::holder_route(super::persistence::SPLIT)
        .into_iter()
        .chain(["remove:havana:underground:1:holder:1:cash:available"])
    {
        super::persistence::act(&mut session, action);
        offered.extend(view_families(&session.observe()));
    }
    offered
}

/// The ids in the first cell of each row of the Choices table, without their
/// `<revision>:` prefix. An id listed twice fails, as a set would hide it.
fn documented() -> BTreeSet<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/agents/seat.md");
    let doc = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let table = doc
        .split_once("\n## Choices\n")
        .map(|(_, rest)| rest)
        .unwrap_or_else(|| panic!("{path} has no Choices section"));
    let table = table.split("\n#").next().unwrap_or(table);
    let mut families = BTreeSet::new();
    for row in table.lines().filter(|l| l.starts_with("| `")) {
        let first = row.split('|').nth(1).unwrap_or_default();
        for id in first.split('`').skip(1).step_by(2) {
            let family = id
                .strip_prefix("<revision>:")
                .unwrap_or_else(|| panic!("Choices table id `{id}` lacks `<revision>:`"));
            assert!(
                families.insert(family.to_owned()),
                "Choices table lists `{id}` twice"
            );
        }
    }
    assert!(
        !families.is_empty(),
        "found no choice ids in {path}'s Choices table"
    );
    families
}

/// The top-level `observation.<field>` names in the Observation fields table of
/// `docs/agents/seat.md`. A field listed twice fails.
fn documented_observation_fields() -> BTreeSet<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/agents/seat.md");
    let doc = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let table = doc
        .split_once("\n### Observation fields\n")
        .map(|(_, rest)| rest)
        .unwrap_or_else(|| panic!("{path} has no Observation fields section"));
    let table = table.split("\n#").next().unwrap_or(table);
    let mut fields = BTreeSet::new();
    for row in table.lines().filter(|l| l.starts_with("| `")) {
        let first = row.split('|').nth(1).unwrap_or_default();
        for name in first.split('`').skip(1).step_by(2) {
            let field = name
                .strip_prefix("observation.")
                .unwrap_or_else(|| panic!("Observation table field `{name}` lacks `observation.`"));
            assert!(
                fields.insert(field.to_owned()),
                "Observation table lists `{name}` twice"
            );
        }
    }
    assert!(
        !fields.is_empty(),
        "found no fields in {path}'s Observation fields table"
    );
    fields
}

#[test]
fn the_seat_reference_lists_every_offered_choice_family() {
    let offered = offered();
    let documented = documented();
    let missing: Vec<_> = offered.difference(&documented).collect();
    let stale: Vec<_> = documented.difference(&offered).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "docs/agents/seat.md's Choices table differs from the offered choices.\n\
         Offered but not listed: {missing:?}\nListed but never offered: {stale:?}"
    );
}

#[test]
fn the_seat_reference_lists_every_observation_field() {
    let serialized = serialized_observation_keys();
    let documented = documented_observation_fields();
    let missing: Vec<_> = serialized.difference(&documented).collect();
    let stale: Vec<_> = documented.difference(&serialized).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "docs/agents/seat.md's Observation fields table differs from serialized Observation keys.\n\
         Serialized but not listed: {missing:?}\nListed but never serialized: {stale:?}"
    );
}

/// The reduction keeps `terror:kidnap` apart from `terror:<space>`, and places
/// Terror, transfer and authorization placeholders by the authority's own reading.
/// Removal ids are left to the table check, which reaches removal mode.
#[test]
fn choice_ids_reduce_to_their_table_families() {
    let mut game = Game::opening_with_seed(19);
    let opening = families(&game);
    assert!(opening.contains("terror:kidnap"), "{opening:?}");
    assert!(!opening.contains("terror:<space>"), "{opening:?}");
    explore::choose(&mut game, "terror");
    let terror = families(&game);
    assert!(terror.contains("terror:<space>"), "{terror:?}");
    assert!(terror.contains("kidnap"), "{terror:?}");
    explore::choose(&mut game, "transfer");
    let transfer = families(&game);
    assert!(transfer.contains("give:<faction>:<amount>"), "{transfer:?}");
    assert!(transfer.contains("ask:<faction>:<amount>"), "{transfer:?}");
    explore::choose(&mut game, &format!("ask:{}:1", Faction::Syndicate.index()));
    let deciding = families(&game);
    assert!(deciding.contains("authorize:<amount>"), "{deciding:?}");
}
