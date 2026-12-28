//! #845: how many pieces Syndicate's Bribe takes in its one space, and from whom, on any card
//! (R 1.4.1, 3.1, 4.5.4). Each position is described here on its own terms, and what is legal in
//! it is read from the rules and from the developer's answer that the tests name.
use super::{
    any_role::{count, offered},
    m26_march::{board, playing},
    random_play::Match,
};
use cuba_libre_unfolded::{Faction, Kind, State};

use Faction::*;
use Kind::*;
use State::*;

const SPACE: &str = "las-villas";

/// Bribe mode in an open Rally that has paid for nothing yet, on card 40, *Ambassador Smith*,
/// which prints Syndicate first. Only `pieces` are in Las Villas.
fn bribing(pieces: &[(Faction, Kind, State, u8)]) -> Match {
    let mut played = playing(board(&[40, 5], &[(SPACE, 0, pieces)]));
    played.play(&["syndicate:rally", "bribe"]);
    played
}

/// What Bribe may do to a Guerrilla of `faction` on each face.
fn picks(faction: &str) -> [String; 4] {
    ["remove", "flip"]
        .map(|effect| {
            ["underground", "active"].map(|face| format!("bribe:{effect}:{SPACE}:{faction}-{face}"))
        })
        .concat()
        .try_into()
        .unwrap()
}

/// Whether a player may target another faction "only when there is no other targetable piece of
/// that faction", for Bribe too: "It works this way for all actions" (Oerjan Ariander, developer,
/// 8 Aug 2025: <https://boardgamegeek.com/thread/3555816>).
#[test]
fn two_enemy_factions_that_each_have_another_guerrilla_are_not_split() {
    let mut mode = bribing(&[
        (M26, Guerrilla, Underground, 1),
        (M26, Guerrilla, Active, 1),
        (Directorio, Guerrilla, Underground, 1),
        (Directorio, Guerrilla, Active, 1),
    ]);
    for (first, second, named) in [
        ("26july", "directorio", "26July and Directorio"),
        ("directorio", "26july", "Directorio and 26July"),
    ] {
        for pick in picks(first) {
            mode.play(&[&pick]);
            for other in picks(second) {
                let row = offered(&mode, &other);
                assert!(!row.supported, "{pick}, {other}");
                assert!(
                    row.explanation.contains(&format!(
                        "{named} each have another Guerrilla in Las Villas"
                    )) && row.explanation.contains("R 1.4.1, 3.1"),
                    "{pick}, {other}: {}",
                    row.explanation
                );
                assert_eq!(row.remedies, ["Clear Bribe's selection"], "{pick}, {other}");
                let (before, revision) = (mode.now.clone(), mode.revision());
                let submitted = format!("{revision}:{other}");
                let refusal = mode.now.submit(Syndicate, revision, &submitted);
                assert!(refusal.is_err(), "{pick}, {other}");
                assert_eq!(mode.now, before, "{pick}, {other}");
            }
            mode.play(&["bribe:clear"]);
        }
    }
}

/// How many Guerrillas of `faction` are Underground and Active in the space.
fn faces(played: &Match, faction: Faction) -> [u8; 2] {
    [Underground, Active].map(|face| count(played, SPACE, (faction, Guerrilla, face)))
}

/// "Up to 2" (R 4.5.4) lets Bribe take one piece though that faction has more there: "you can
/// remove fewer pieces than the maximum number of pieces from the selected target Faction"
/// (Oerjan Ariander, developer, 12 Mar 2021, on the same words of *Andean Abyss*'s Attack:
/// <https://boardgamegeek.com/thread/2618423>).
#[test]
fn one_piece_is_enough_though_its_faction_has_more_there() {
    let start = [
        (Government, Troops, Ordinary, 2),
        (Government, Police, Ordinary, 2),
        (M26, Guerrilla, Underground, 2),
        (M26, Guerrilla, Active, 2),
    ];
    // What stays: Troops, Police, and 26July's Underground and Active Guerrillas.
    let [remove_hidden, remove_seen, expose, hide] = picks("26july");
    for (pick, left) in [
        (format!("bribe:remove:{SPACE}:troops"), [1, 2, 2, 2]),
        (format!("bribe:remove:{SPACE}:police"), [2, 1, 2, 2]),
        (remove_hidden, [2, 2, 1, 2]),
        (remove_seen, [2, 2, 2, 1]),
        (expose, [2, 2, 1, 3]),
        (hide, [2, 2, 3, 1]),
    ] {
        let mut mode = bribing(&start);
        mode.play(&[&pick]);
        assert_eq!(mode.now().bribe.as_ref().unwrap().unselected, None);
        mode.play(&["bribe:commit"]);
        let cubes = [Troops, Police].map(|kind| count(&mode, SPACE, (Government, kind, Ordinary)));
        assert_eq!([cubes, faces(&mode, M26)].concat(), left, "{pick}");
        assert_eq!(mode.now().resources[Syndicate.index()], 12, "{pick}");
    }
}

/// Two factions' Guerrillas go together where one of the two has no other there: Syndicate may
/// target that faction first, and turn to the other with what is left. Its own may go with an
/// enemy's, since R 1.4.1 binds "an enemy Faction": Volko Ruhnke (designer) names the case of
/// removing "an enemy Guerrilla from a space and also flip one of its own Underground" (7 Sep 2013:
/// <https://boardgamegeek.com/thread/1034449/bribe>). That it may however many that enemy has is
/// this build's reading.
#[test]
fn a_lone_guerrilla_or_syndicate_s_own_goes_with_one_of_several() {
    for (other, slug, more) in [(Directorio, "directorio", 0), (Syndicate, "syndicate", 1)] {
        let start = [
            (M26, Guerrilla, Underground, 3),
            (other, Guerrilla, Active, 1 + more),
        ];
        let from_26july = format!("bribe:remove:{SPACE}:26july-underground");
        for (effect, left) in [("remove", [0, more]), ("flip", [1, more])] {
            let from_other = format!("bribe:{effect}:{SPACE}:{slug}-active");
            for order in [[&from_26july, &from_other], [&from_other, &from_26july]] {
                let mut mode = bribing(&start);
                mode.play(&order.map(String::as_str));
                mode.play(&["bribe:commit"]);
                assert_eq!(faces(&mode, M26), [2, 0], "{order:?}");
                assert_eq!(faces(&mode, other), left, "{order:?}");
            }
        }
    }
}
