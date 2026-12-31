//! Cash stays with the piece that holds it, whatever that piece does, and every choice means the
//! holder that the player picked (R 4.5.2, #800). Expected results are worked by hand from the
//! Living Rules, never taken from the game's own output.
use super::{
    m26_march::{board, playing},
    random_play::Match,
};
use cuba_libre_unfolded::{CashHolder, Faction, Kind, Start, State};

use Faction::*;
use Kind::*;
use State::*;

type Piece = (Faction, Kind, State);

const TROOP: Piece = (Government, Troops, Ordinary);

/// Gives one Cash holder in `space` for each entry of `cash`, in that order.
fn holding(mut start: Start, space: &str, held: &[(Piece, u8)]) -> Start {
    let space = start.spaces.iter_mut().find(|s| s.id == space).unwrap();
    let holder = |&((faction, kind, state), cash): &(Piece, u8)| CashHolder {
        faction,
        kind,
        state,
        cash,
    };
    space.cash = held.iter().map(holder).collect();
    start
}

/// The Cash of each holder in `space`, sorted, with the piece that holds it.
fn cash(played: &Match, space: &str) -> Vec<String> {
    let space = played.now().spaces.iter().find(|s| s.id == space).unwrap();
    let holder = |held: &CashHolder| {
        format!(
            "{} {:?} {:?} {}",
            held.faction.name(),
            held.kind,
            held.state,
            held.cash
        )
    };
    let mut found: Vec<String> = space.cash.iter().map(holder).collect();
    found.sort();
    found
}

/// Government replaces a Troop holding 1 Cash with a Base (R 3.2.1), and before it answers where
/// that Cash goes it transfers the same Cash to Directorio (R 1.5.1, 4.5.2). The Troop now holds
/// none, so the exchange takes nobody's Cash: the 2 and the 1 of the other Troops stay with them.
#[test]
fn a_transfer_while_train_replaces_a_holder_leaves_the_other_holders_their_cash() {
    let start = board(
        &[5, 40],
        &[(
            "santiago",
            0,
            &[
                (Government, Troops, Ordinary, 3),
                (Government, Police, Ordinary, 1),
                (Directorio, Guerrilla, Underground, 1),
            ],
        )],
    );
    let held = [(TROOP, 1), (TROOP, 2), (TROOP, 1)];
    let mut played = playing(holding(start, "santiago", &held));
    played.play(&[
        "government:train",
        "train:select:santiago",
        "train:place:confirm",
        "train:followup:base",
        "train:base:space:santiago",
        "train:base:mix:1t1p:h:t1",
        "cash-transfer:santiago:government:troops:1:to:directorio:underground",
        "train:base:commit",
    ]);
    assert_eq!(
        cash(&played, "santiago"),
        [
            "Directorio Guerrilla Underground 1",
            "Government Troops Ordinary 1",
            "Government Troops Ordinary 2",
        ]
    );
    assert_eq!(played.now().cash_available, 0);
}
