//! Rule fixtures for Syndicate's paid Rally with Profit on card 17 (#556, R 3.3.1,
//! 4.5.1–4.5.2). Each starts from the prepared opening after three Passes; most then
//! change pieces, Cash or Resources directly, keeping inventories.

use super::*;

const SYNDICATE: Faction = Faction::Syndicate;
const LA_HABANA: &str = "la-habana";

fn rally() -> Game {
    let mut game = Game::opening_with_seed(5);
    for action in ["pass", "directorio:pass", "government:pass"] {
        game.apply(action).unwrap();
    }
    game
}

/// Moves Syndicate Guerrillas of one face from Available Forces to a space.
fn deploy(game: &mut Game, space: &str, state: State, count: u8) {
    game.available
        .iter_mut()
        .find(|p| p.faction == SYNDICATE && p.kind == Kind::Guerrilla)
        .unwrap()
        .count -= count;
    let space = game.spaces.iter_mut().find(|s| s.id == space).unwrap();
    space.pieces.push(Group {
        faction: SYNDICATE,
        kind: Kind::Guerrilla,
        state,
        count,
    });
}

fn guerrillas(game: &Game, space: &str) -> (u8, u8) {
    let space = game.spaces.iter().find(|s| s.id == space).unwrap();
    (
        space.count(guerrilla(SYNDICATE, State::Underground)),
        space.count(guerrilla(SYNDICATE, State::Active)),
    )
}

fn supported(game: &Game, action: &str) -> bool {
    game.observe()
        .choices
        .iter()
        .any(|c| c.action() == action && c.supported)
}

/// The supported choices of paid Rally in one space.
fn here(game: &Game, space: &str) -> Vec<String> {
    game.observe()
        .choices
        .iter()
        .filter(|c| c.supported && c.space() == Some(space))
        .map(|c| c.action().to_owned())
        .collect()
}

fn submit(game: &mut Game, action: &str) -> Result<(), String> {
    let revision = game.observe().revision;
    game.submit(SYNDICATE, revision, &format!("{revision}:{action}"))
        .map_err(|error| error.to_string())
}

fn refused(game: &mut Game, action: &str) -> String {
    let before = game.clone();
    let error = submit(game, action).unwrap_err();
    assert_eq!(*game, before, "{action} changed the position");
    error
}

/// Two Active Guerrillas beside an open Casino, one holding 1 Cash: the flip turns both
/// Underground for 1 Resource, and the Cash stays with its holder (R 3.3.1, 4.5.2).
#[test]
fn an_open_casino_flips_all_guerrillas_there_and_they_keep_their_cash() {
    let mut game = rally();
    deploy(&mut game, LA_HABANA, State::Active, 2);
    crate::game::cash::fixture::hold(
        &mut game,
        LA_HABANA,
        (SYNDICATE, Kind::Guerrilla, State::Active),
        1,
    );
    submit(&mut game, SYNDICATE_START).unwrap();
    assert_eq!(
        here(&game, LA_HABANA),
        [
            "paid-rally:la-habana:place:1",
            "paid-rally:la-habana:flip:2",
            "launder:rally:la-habana",
        ]
    );
    submit(&mut game, "paid-rally:la-habana:flip:2").unwrap();
    assert_eq!(guerrillas(&game, LA_HABANA), (2, 0));
    assert_eq!(game.resources[SYNDICATE.index()], 14);
    let space = game.spaces.iter().find(|s| s.id == LA_HABANA).unwrap();
    assert_eq!(space.cash.len(), 1);
    assert_eq!(
        (
            space.cash[0].faction,
            space.cash[0].state,
            space.cash[0].cash
        ),
        (SYNDICATE, State::Underground, 1)
    );
    assert_eq!(game.cash_violation(), None);
}

/// A closed Casino is no Base for Rally (R 1.4.4): with the only Casino there closed,
/// the space takes a Guerrilla but no flip. Two Guerrillas never become a Casino: the
/// Base exchange belongs to the insurgents (R 3.3.1).
#[test]
fn a_closed_casino_gives_no_flip_and_syndicate_never_exchanges_for_a_base() {
    let mut game = rally();
    deploy(&mut game, LA_HABANA, State::Active, 2);
    submit(&mut game, SYNDICATE_START).unwrap();
    submit(&mut game, "remove").unwrap();
    submit(&mut game, "close-casino:la-habana:open-casino:1").unwrap();
    submit(&mut game, "done-removal").unwrap();
    assert_eq!(here(&game, LA_HABANA), ["paid-rally:la-habana:place:1"]);
    refused(&mut game, "paid-rally:la-habana:flip:2");
    for exchange in ["base:0", "base:1", "base:2"] {
        refused(&mut game, &format!("paid-rally:la-habana:{exchange}"));
    }
}

/// With no Guerrilla in Available Forces, Rally places none (R 1.4.1, 3.3.1) until
/// Syndicate returns one of its own; that one may then be placed elsewhere.
#[test]
fn placement_waits_for_a_guerrilla_syndicate_returns_to_available_forces() {
    let mut game = rally();
    deploy(&mut game, "havana", State::Underground, 6);
    submit(&mut game, SYNDICATE_START).unwrap();
    refused(&mut game, "paid-rally:las-villas:place:1");
    submit(&mut game, "remove").unwrap();
    submit(&mut game, "remove:havana:underground:1").unwrap();
    submit(&mut game, "done-removal").unwrap();
    submit(&mut game, "paid-rally:las-villas:place:1").unwrap();
    assert_eq!(guerrillas(&game, "las-villas"), (1, 0));
    assert_eq!(guerrillas(&game, "havana"), (5, 0));
}

/// With every Guerrilla on the map, only an open Casino leaves Rally a space to pay
/// for. Closing the last one before the first payment is refused (local policy, #556);
/// after a paid space Syndicate may close it.
#[test]
fn the_last_open_casino_stays_open_until_rally_pays_when_no_guerrilla_is_available() {
    let mut game = rally();
    deploy(&mut game, "havana", State::Underground, 6);
    submit(&mut game, SYNDICATE_START).unwrap();
    submit(&mut game, "remove").unwrap();
    submit(&mut game, "close-casino:la-habana:open-casino:1").unwrap();
    submit(&mut game, "close-casino:pinar-del-rio:open-casino:1").unwrap();
    assert!(!supported(&game, "close-casino:havana:open-casino:1"));
    let reason = refused(&mut game, "close-casino:havana:open-casino:1");
    assert!(
        reason.contains("Unpaid Rally must keep a space it can pay for"),
        "{reason}"
    );
    submit(&mut game, "done-removal").unwrap();
    submit(&mut game, "paid-rally:havana:flip:0").unwrap();
    submit(&mut game, "remove").unwrap();
    submit(&mut game, "close-casino:havana:open-casino:1").unwrap();
}

/// The same limit after an early Profit, under that policy's own reason (#556): Cash
/// placed before any payment leaves a space owed, so the last open Casino stays open
/// until Rally pays.
#[test]
fn after_an_early_profit_the_last_open_casino_stays_open_until_rally_pays() {
    let mut game = rally();
    deploy(&mut game, "havana", State::Underground, 6);
    for action in [
        SYNDICATE_START,
        "profit",
        "profit:place:havana:syndicate:underground",
        "profit:commit",
        "remove",
        "close-casino:la-habana:open-casino:1",
        "close-casino:pinar-del-rio:open-casino:1",
    ] {
        submit(&mut game, action).unwrap_or_else(|e| panic!("{action}: {e}"));
    }
    let reason = refused(&mut game, "close-casino:havana:open-casino:1");
    assert!(
        reason.contains("Profit is committed, so Rally must still pay for a space"),
        "{reason}"
    );
    submit(&mut game, "done-removal").unwrap();
    submit(&mut game, "paid-rally:havana:flip:0").unwrap();
    submit(&mut game, "remove").unwrap();
    submit(&mut game, "close-casino:havana:open-casino:1").unwrap();
}

/// Close removes only Cash Syndicate owns, by who holds it (R 4.5.1–4.5.2): 2 Cash
/// under its Guerrilla gain 3 each, and Government's Cash under a cube stays.
#[test]
fn close_during_rally_removes_syndicate_s_cash_and_leaves_government_s() {
    let mut game = rally();
    deploy(&mut game, "havana", State::Underground, 1);
    for (holder, cash) in [
        ((SYNDICATE, Kind::Guerrilla, State::Underground), 2),
        ((Faction::Government, Kind::Troops, State::Ordinary), 1),
    ] {
        crate::game::cash::fixture::hold(&mut game, "havana", holder, cash);
    }
    submit(&mut game, SYNDICATE_START).unwrap();
    submit(&mut game, "paid-rally:las-villas:place:1").unwrap();
    submit(&mut game, "profit").unwrap();
    submit(&mut game, "profit:side:close").unwrap();
    for n in [1, 2] {
        submit(
            &mut game,
            &format!("profit:close:havana:cash:underground:1:{n}"),
        )
        .unwrap();
    }
    submit(&mut game, "profit:commit").unwrap();
    assert_eq!(game.resources[SYNDICATE.index()], 20);
    assert_eq!(game.cash_available(), 3);
    let havana = game.spaces.iter().find(|s| s.id == "havana").unwrap();
    assert_eq!(havana.cash.len(), 1);
    assert_eq!(havana.cash[0].faction, Faction::Government);
    assert_eq!(game.cash_violation(), None);
}

/// Profit's gains stop at 49 Resources (R 1.5, 4.5.1): from 45, one paid space leaves
/// 44 and two Casinos closed for +6 reach 49.
#[test]
fn close_during_rally_stops_at_49_resources() {
    let mut game = rally();
    game.resources[SYNDICATE.index()] = 45;
    submit(&mut game, SYNDICATE_START).unwrap();
    submit(&mut game, "paid-rally:las-villas:place:1").unwrap();
    submit(&mut game, "profit").unwrap();
    submit(&mut game, "profit:side:close").unwrap();
    for space in [LA_HABANA, "pinar-del-rio"] {
        submit(&mut game, &format!("profit:close:{space}:casino:1")).unwrap();
    }
    submit(&mut game, "profit:commit").unwrap();
    assert_eq!(game.resources[SYNDICATE.index()], 49);
}

/// An empty Close cannot be committed (local policy, #556); one selected Casino can.
#[test]
fn an_empty_close_during_rally_is_refused() {
    let mut game = rally();
    submit(&mut game, SYNDICATE_START).unwrap();
    submit(&mut game, "profit").unwrap();
    submit(&mut game, "profit:side:close").unwrap();
    refused(&mut game, "profit:commit");
    submit(&mut game, "profit:close:la-habana:casino:1").unwrap();
    assert!(supported(&game, "profit:commit"));
}
