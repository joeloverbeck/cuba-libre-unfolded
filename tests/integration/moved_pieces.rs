//! #754: what a commit that moves pieces between spaces says before it is made.
//!
//! Forces are placed only from Available Forces, and a removed piece returns to them (R 1.4.1).
//! Garrison, Sweep, March, Transport, Reprisal and Muscle move pieces that stay on the map
//! (R 3.2.2, 3.2.3, 3.3.2, 4.2.1, 4.2.3, 4.5.3), so their lists name each move and call no moved
//! piece placed, returned or flipped. What a commit really does is read from the board after it.
//!
//! March's groups that go both ways between two spaces are in `src/game/march.rs`, on a prepared
//! board: none of the 55,205 March previews that #754 compared holds such a plan. They come from
//! explored states and from random matches, most of them steered to Operations that move pieces.
use super::card_17_muscle::{offered, on_commit};
use super::explore::{Explored, all_explored, parallel_chunks};
use super::random_play::Match;
use cuba_libre_unfolded::{Choice, Faction, Game, Group, Kind, Observation};
use std::collections::{BTreeMap, BTreeSet};

use Faction::{Directorio, Government, M26};

const KINDS: [Kind; 5] = [
    Kind::Troops,
    Kind::Police,
    Kind::Guerrilla,
    Kind::Base,
    Kind::Casino,
];

/// A faction's pieces of one kind, as a failure names them.
type Pieces = (&'static str, String);

fn count(groups: &[Group], faction: Faction, kind: Kind) -> i32 {
    groups
        .iter()
        .filter(|group| group.faction == faction && group.kind == kind)
        .map(|group| i32::from(group.count))
        .sum()
}

/// How many of `faction`'s pieces of `kind` an ON COMMIT item lists with the words `does`:
/// 1 for "La Habana: 1 Government Troop placed" and " placed".
fn listed(items: &[String], does: &[&str], faction: Faction, kind: Kind) -> i32 {
    let piece = match kind {
        Kind::Troops => "Troop",
        Kind::Police => "Police cube",
        Kind::Guerrilla => "Guerrilla",
        Kind::Base => "Base",
        Kind::Casino => "Casino",
    };
    items
        .iter()
        .filter_map(|item| {
            let said = does.iter().find_map(|does| item.strip_suffix(does))?;
            let (number, mut named) = said.rsplit_once(": ")?.1.split_once(' ')?;
            for face in ["Underground ", "Active ", "open ", "closed "] {
                named = named.strip_prefix(face).unwrap_or(named);
            }
            let named = named.strip_prefix(faction.name())?.strip_prefix(' ')?;
            (named.trim_end_matches('s') == piece).then(|| number.parse::<i32>().ok())?
        })
        .sum()
}

/// What `choice`'s preview says of pieces that its commit does not do, and the pieces that the
/// commit moves from one space to another.
fn read(game: &Game, view: &Observation, choice: &Choice) -> (Vec<String>, BTreeSet<Pieces>) {
    let Some(preview) = &choice.preview else {
        return Default::default();
    };
    let mut after = game.clone();
    after
        .submit(choice.owner, view.revision, &choice.id)
        .unwrap_or_else(|error| panic!("{}: {error}", choice.id));
    let after = after.observe();
    let items: Vec<String> = preview.on_commit.iter().map(|i| i.text.clone()).collect();
    let (mut wrong, mut moved) = (vec![], BTreeSet::new());
    for faction in Faction::ALL {
        for kind in KINDS {
            let named = format!("{} {kind:?}", faction.name());
            let returned = listed(
                &items,
                &[" returns to Available", " return to Available"],
                faction,
                kind,
            );
            let placed = listed(&items, &[" placed"], faction, kind);
            let removed: i32 = preview
                .removed
                .iter()
                .filter(|r| r.faction == faction && r.kind == kind)
                .map(|r| i32::from(r.count))
                .sum();
            let gained =
                count(&after.available, faction, kind) - count(&view.available, faction, kind);
            if returned - placed != gained {
                wrong.push(format!(
                    "{named}: {returned} listed as returned and {placed} as placed, but \
                     Available Forces change by {gained}"
                ));
            }
            if removed != returned {
                wrong.push(format!(
                    "{named}: `removed` holds {removed}, and ON COMMIT returns {returned}"
                ));
            }
            let changes: Vec<i32> = view
                .spaces
                .iter()
                .zip(&after.spaces)
                .map(|(was, is)| {
                    count(&is.pieces, faction, kind) - count(&was.pieces, faction, kind)
                })
                .collect();
            if changes.iter().any(|n| *n < 0) && changes.iter().any(|n| *n > 0) {
                moved.insert((faction.name(), format!("{kind:?}")));
                let flips = preview
                    .flips
                    .iter()
                    .filter(|flip| flip.faction == faction && flip.kind == kind)
                    .count();
                if (returned, placed, flips) != (0, 0, 0) {
                    wrong.push(format!(
                        "{named} move: {returned} listed as returned, {placed} as placed, \
                         {flips} flips"
                    ));
                }
            }
        }
    }
    (wrong, moved)
}

/// A commit that moves pieces, played from the opening to its offer.
struct Row {
    route: &'static [&'static str],
    commit: &'static str,
    /// The pieces that go from one space to another.
    moves: &'static [(Faction, Kind)],
    /// Its whole ON COMMIT list, worked from the opening's pieces and Resources.
    list: &'static [&'static str],
}

const MARCH_TO_A_CENTER: [&str; 4] = [
    "march",
    "march:origin:oriente",
    "march:destination:ec-oriente-sierra",
    "march:group:1:0",
];

const ROWS: [Row; 9] = [
    Row {
        route: &MARCH_TO_A_CENTER,
        commit: "march:finish",
        moves: &[(M26, Kind::Guerrilla)],
        list: &[
            "Oriente → Oriente–Sierra Maestra EC · 1 Underground",
            "Oriente: 26July Control → none",
            "Records Operation Only (R 2.3.4)",
            "26July becomes Ineligible for card 18",
        ],
    },
    Row {
        route: &MARCH_TO_A_CENTER,
        commit: "march:resolve-plan",
        moves: &[(M26, Kind::Guerrilla)],
        list: &[
            "Oriente → Oriente–Sierra Maestra EC · 1 Underground",
            "Oriente: 26July Control → none",
        ],
    },
    Row {
        route: &[
            "pass",
            "directorio:march",
            "march:origin:camaguey-province",
            "march:destination:oriente",
            "march:group:1:0",
        ],
        commit: "march:resolve-plan",
        moves: &[(Directorio, Kind::Guerrilla)],
        list: &[
            "Directorio Resources 5 → 4",
            "Camagüey Province → Oriente · 1 Underground",
            "Camagüey Province: Directorio Control → none",
            "Oriente: 26July Control → none",
            "Directorio 1 → 0 (margin -8 → -9)",
        ],
    },
    // The Guerrilla turns Active as it arrives: with the 3 cubes of Camagüey City, which has
    // Support, its group exceeds 3 (R 3.3.2).
    Row {
        route: &[
            "pass",
            "directorio:march",
            "march:origin:camaguey-province",
            "march:destination:camaguey-city",
            "march:group:1:0",
        ],
        commit: "march:finish",
        moves: &[(Directorio, Kind::Guerrilla)],
        list: &[
            "Directorio Resources 5 → 4",
            "Camagüey Province → Camagüey City · 1 Active",
            "Camagüey Province: Directorio Control → none",
            "Directorio 1 → 0 (margin -8 → -9)",
            "Records Operation Only (R 2.3.4)",
            "Directorio becomes Ineligible for card 18",
        ],
    },
    Row {
        route: &[
            "pass",
            "directorio:pass",
            "government:garrison",
            "garrison:origin:havana",
            "garrison:destination:ec-las-villas-camaguey",
            "garrison:quantity:troops:add",
            "garrison:quantity:police:add",
            "garrison:plan-move",
        ],
        commit: "garrison:commit-moves",
        moves: &[(Government, Kind::Troops), (Government, Kind::Police)],
        list: &[
            "Government Resources 6 → 4",
            "Move Havana → Las Villas–Camagüey EC · 1 Troop and 1 Police cube",
        ],
    },
    Row {
        route: &[
            "pass",
            "directorio:pass",
            "government:sweep",
            "sweep:dest:add:la-habana",
            "sweep:move:la-habana",
            "sweep:origin:havana",
            "sweep:quantity:troops:add",
            "sweep:plan-move",
        ],
        commit: "sweep:commit",
        moves: &[(Government, Kind::Troops)],
        list: &[
            "Government Resources 6 → 4",
            "La Habana: Syndicate Control → none",
            "Sweep La Habana",
            "Move Havana → La Habana · 1 Troop",
        ],
    },
    Row {
        route: &[
            "pass",
            "directorio:pass",
            "government:garrison",
            "transport",
            "transport:origin:havana",
        ],
        commit: "transport:move:sierra-maestra:2",
        moves: &[(Government, Kind::Troops)],
        list: &[
            "Transport 2 Government Troops: Havana (6 → 4) → Sierra Maestra (0 → 2)",
            "Sierra Maestra: 26July Control → Government Control",
        ],
    },
    Row {
        route: &[
            "pass",
            "directorio:pass",
            "government:garrison",
            "reprisal",
            "reprisal:space:santiago",
        ],
        commit: "reprisal:move:sierra-maestra:26july:underground",
        moves: &[(M26, Kind::Guerrilla)],
        list: &[
            "Reprisal · Santiago de Cuba · Terror marker · 26July Underground Guerrilla → Sierra Maestra",
            "Santiago de Cuba: Terror marker placed",
        ],
    },
    Row {
        route: &[
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:construct",
            "muscle",
            "muscle:to:havana",
            "muscle:take:camaguey-city:1",
            "muscle:take:santiago:1",
        ],
        commit: "muscle:commit",
        moves: &[(Government, Kind::Police)],
        list: &[
            "Muscle moves 1 Police from Camagüey City (2 → 1)",
            "Muscle moves 1 Police from Santiago de Cuba (1 → 0)",
            "Havana: Government Police 4 → 6",
            "Santiago de Cuba: Government Control → none",
        ],
    },
];

#[test]
fn a_commit_that_moves_pieces_lists_each_move_and_nothing_of_available_forces() {
    let mut wrong = vec![];
    for row in &ROWS {
        let commit = row.commit;
        let played = Match::played(5, row.route);
        let view = played.now();
        let items = on_commit(view, commit);
        if items != row.list {
            wrong.push(format!("{commit}: {items:#?}"));
        }
        let (told, moved) = read(&played.now, view, offered(view, commit));
        wrong.extend(told.into_iter().map(|told| format!("{commit}: {told}")));
        let moves: BTreeSet<Pieces> = row
            .moves
            .iter()
            .map(|(faction, kind)| (faction.name(), format!("{kind:?}")))
            .collect();
        assert_eq!(moved, moves, "what {commit} moves");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The pieces that a commit's preview lists as returned, less those it lists as placed, are
/// what Available Forces gain. It reads every preview in each explored state that offers one of
/// the commits named here, and in every tenth of the other states. A commit offered without a
/// preview is not read. These five are all the previewed commits that move pieces in the states
/// it reads; the explored graph reaches neither Transport's nor Reprisal's.
#[test]
fn every_preview_read_lists_what_available_forces_give_and_take() {
    const MOVING: [&str; 5] = [
        "garrison:commit-moves",
        "march:finish",
        "march:resolve-plan",
        "muscle:commit",
        "sweep:commit",
    ];
    #[derive(Default)]
    struct Tally {
        /// By commit: how often its list is wrong, and how it is the first time.
        wrong: BTreeMap<String, (usize, String)>,
        moving: BTreeSet<String>,
    }
    let mut all = Tally::default();
    for Explored { start, nodes } in all_explored() {
        for part in parallel_chunks(nodes, Tally::default, |tally, at, node| {
            let moves = |(_, action): &(Faction, String)| MOVING.contains(&action.as_str());
            if at % 10 != 0 && !node.supported.iter().any(moves) {
                return;
            }
            let view = node.game.observe();
            for choice in view.choices.iter().filter(|choice| choice.supported) {
                let (told, moved) = read(&node.game, &view, choice);
                if !moved.is_empty() {
                    tally.moving.insert(choice.action().to_owned());
                }
                if !told.is_empty() {
                    let told = format!("{start}, state {at}: {}", told.join("; "));
                    let wrong = &mut tally.wrong;
                    wrong
                        .entry(choice.action().to_owned())
                        .or_insert((0, told))
                        .0 += 1;
                }
            }
        }) {
            all.moving.extend(part.moving);
            for (commit, (times, told)) in part.wrong {
                all.wrong.entry(commit).or_insert((0, told)).0 += times;
            }
        }
    }
    assert!(all.wrong.is_empty(), "{:#?}", all.wrong);
    assert_eq!(all.moving, MOVING.map(str::to_owned).into());
}
