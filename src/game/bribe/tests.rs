//! Rule fixtures for Bribe (#559, R 4.5.4) at prepared positions, for which no played card-17
//! route was found: each starts from the prepared opening after three Passes, then changes
//! pieces, Cash or Resources directly, keeping the pieces' inventories.

use super::super::muscle::tests::{
    CASINO, POLICE, TROOPS, bare, count, deploy, payable, play, refused, submit, three_passes,
};
use super::*;

type Piece = (Faction, Kind, State);

const M26: Faction = Faction::M26;
const DIRECTORIO: Faction = Faction::Directorio;
const UNDERGROUND: State = State::Underground;
const ACTIVE: State = State::Active;

fn guerrilla(faction: Faction, state: State) -> Piece {
    (faction, Kind::Guerrilla, state)
}

fn base(faction: Faction) -> Piece {
    (faction, Kind::Base, State::Ordinary)
}

/// How many of exactly this group `space` has.
fn group(game: &Game, space: &str, piece: Piece) -> u8 {
    game.space_named(space)
        .pieces
        .iter()
        .filter(|p| (p.faction, p.kind, p.state) == piece)
        .map(|p| p.count)
        .sum()
}

fn hold(game: &mut Game, space: &str, piece: Piece) {
    crate::game::cash::fixture::hold(game, space, piece, 1);
}

/// Every selection of one or two pieces from a space that holds each kind of target, in
/// either order, against R 4.5.4 and the reading of R 1.4.1 (#845) as computed here from the
/// space alone. An accepted one changes exactly its pieces and Available Forces; a refused one
/// changes nothing. 26July has 3 Guerrillas there. Directorio has another beside the one taken,
/// so that no two of theirs go together, or only one, so that any two do.
#[test]
fn every_selection_is_accepted_or_refused_as_the_rules_say() {
    for (directorio_active, together) in [(1, 0), (0, 16)] {
        let (accepted, refused) = every_selection(directorio_active);
        // 26July's 2 faces with 2 effects each, beside each face that Directorio has with its 2,
        // in either order.
        assert_eq!(accepted, together);
        assert_eq!(refused, if together == 0 { 32 } else { 0 });
    }
}

/// Plays them where Directorio has 1 Underground Guerrilla and this many Active ones. How many
/// pairs of a 26July and a Directorio Guerrilla were accepted, and how many refused.
fn every_selection(directorio_active: u8) -> (usize, usize) {
    const SPACE: &str = "las-villas";
    // Cubes: 3 Troops and 1 Police. Guerrillas: 26July 2 Underground and 1 Active, Syndicate 1
    // and 1. Bases: 26July's and Directorio's.
    let groups: [(Piece, u8, &str); 10] = [
        (TROOPS, 3, "troops"),
        (POLICE, 1, "police"),
        (guerrilla(M26, UNDERGROUND), 2, "26july-underground"),
        (guerrilla(M26, ACTIVE), 1, "26july-active"),
        (
            guerrilla(DIRECTORIO, UNDERGROUND),
            1,
            "directorio-underground",
        ),
        (
            guerrilla(DIRECTORIO, ACTIVE),
            directorio_active,
            "directorio-active",
        ),
        (
            guerrilla(SYNDICATE, UNDERGROUND),
            1,
            "syndicate-underground",
        ),
        (guerrilla(SYNDICATE, ACTIVE), 1, "syndicate-active"),
        (base(M26), 1, "26july-base"),
        (base(DIRECTORIO), 1, "directorio-base"),
    ];
    let mut start = three_passes();
    for (piece, wanted, _) in groups {
        let have = group(&start, SPACE, piece);
        deploy(
            &mut start,
            SPACE,
            piece,
            i16::from(wanted) - i16::from(have),
        );
    }
    // A space is paid already, so the early-commit policy asks nothing.
    play(
        &mut start,
        &["syndicate:rally", "paid-rally:havana:place:1", "bribe"],
    );

    // What may happen to one piece of each group: removal, and a flip for a Guerrilla.
    let mut rows: Vec<(usize, bool)> = vec![];
    for (n, ((_, kind, _), there, _)) in groups.iter().enumerate() {
        if *there == 0 {
            continue;
        }
        rows.push((n, false));
        if *kind == Kind::Guerrilla {
            rows.push((n, true));
        }
    }
    let guerrillas = |faction: Faction| -> u8 {
        let of_it = |((f, k, _), ..): &&(Piece, u8, &str)| *f == faction && *k == Kind::Guerrilla;
        groups.iter().filter(of_it).map(|(_, n, _)| n).sum()
    };
    let cubes = [Kind::Troops, Kind::Police];
    let faction = |&(n, _): &(usize, bool)| groups[n].0.0;
    let kind = |&(n, _): &(usize, bool)| groups[n].0.1;
    let split = |chosen: &[(usize, bool)]| -> bool {
        let has = |f| {
            let of_it = |row| faction(row) == f && kind(row) == Kind::Guerrilla;
            chosen.iter().any(of_it)
        };
        has(M26) && has(DIRECTORIO)
    };
    // "Up to 2", so any one is enough. Two are of one sort, and different pieces. Two enemy
    // factions' go together only where one of them has no other Guerrilla there.
    let allowed = |chosen: &[(usize, bool)]| -> bool {
        let [first, second] = chosen else {
            return chosen.len() == 1;
        };
        let both = |kinds: &[Kind]| kinds.contains(&kind(first)) && kinds.contains(&kind(second));
        (both(&cubes) || both(&[Kind::Guerrilla]))
            && (first.0 != second.0 || groups[first.0].1 >= 2)
            && !(split(chosen) && guerrillas(M26) > 1 && guerrillas(DIRECTORIO) > 1)
    };

    let mut selections: Vec<Vec<(usize, bool)>> = rows.iter().map(|&row| vec![row]).collect();
    for &first in &rows {
        selections.extend(rows.iter().map(|&second| vec![first, second]));
    }
    let mut accepted = 0;
    let mut splits = (0, 0);
    for chosen in &selections {
        let mut game = start.clone();
        let words = |&(n, flips): &(usize, bool)| {
            let effect = if flips { "flip" } else { "remove" };
            format!("bribe:{effect}:{SPACE}:{}", groups[n].2)
        };
        let actions: Vec<String> = chosen.iter().map(words).collect();
        let took = actions
            .iter()
            .map(String::as_str)
            .chain([COMMIT])
            .all(|action| {
                let before = game.clone();
                let done = submit(&mut game, action).is_ok();
                assert!(done || game == before, "{actions:?}: {action} changed it");
                done
            });
        assert_eq!(took, allowed(chosen), "{actions:?}");
        if split(chosen) {
            *(if took { &mut splits.0 } else { &mut splits.1 }) += 1;
        }
        if !took {
            continue;
        }
        accepted += 1;
        for (n, &(piece, had, slug)) in groups.iter().enumerate() {
            let left = chosen.iter().filter(|row| row.0 == n).count();
            // A flipped Guerrilla joins its faction's other face.
            let joined = chosen
                .iter()
                .filter(|&&(m, flips)| {
                    let (faction, _, state) = groups[m].0;
                    flips && faction == piece.0 && piece.1 == Kind::Guerrilla && state != piece.2
                })
                .count();
            assert_eq!(
                usize::from(group(&game, SPACE, piece)),
                usize::from(had) - left + joined,
                "{actions:?}: {slug}"
            );
        }
        for (faction, kind) in groups
            .iter()
            .map(|((faction, kind, _), ..)| (*faction, *kind))
        {
            let returned = chosen
                .iter()
                .filter(|&&(n, flips)| !flips && (groups[n].0.0, groups[n].0.1) == (faction, kind))
                .count();
            assert_eq!(
                usize::from(total(&game.available, faction, kind)),
                usize::from(total(&start.available, faction, kind)) + returned,
                "{actions:?}: {faction:?} {kind:?} Available"
            );
        }
        assert_eq!(game.resources[3], start.resources[3] - COST, "{actions:?}");
    }
    assert!(accepted > rows.len(), "one piece and two");
    splits
}

/// A Base goes alone, whatever stands beside it: Government's beside its cubes, and
/// Directorio's beside its Guerrilla (R 4.5.4).
#[test]
fn a_base_of_government_or_directorio_is_removed_beside_its_defenders() {
    for (space, faction, defenders) in [
        ("santiago", GOVERNMENT, TROOPS),
        (
            "camaguey-province",
            DIRECTORIO,
            guerrilla(DIRECTORIO, UNDERGROUND),
        ),
    ] {
        let mut game = three_passes();
        deploy(&mut game, space, base(faction), 1);
        let (beside, available) = (
            group(&game, space, defenders),
            total(&game.available, faction, Kind::Base),
        );
        assert!(beside > 0);
        play(&mut game, &["syndicate:rally", "bribe"]);
        play(
            &mut game,
            &[
                &format!("bribe:remove:{space}:{}-base", faction.slug()),
                "bribe:commit",
            ],
        );
        assert_eq!(group(&game, space, base(faction)), 0);
        assert_eq!(group(&game, space, defenders), beside);
        assert_eq!(total(&game.available, faction, Kind::Base), available + 1);
    }
}

/// Any space qualifies, economic centers included (R 4.5.4).
#[test]
fn bribe_may_occur_in_an_economic_center() {
    const CENTER: &str = "ec-pinar-la-habana";
    let mut game = three_passes();
    deploy(&mut game, CENTER, TROOPS, 1);
    deploy(&mut game, CENTER, guerrilla(M26, UNDERGROUND), 1);
    for (picks, left) in [
        (&["bribe:remove:ec-pinar-la-habana:troops"][..], (0, 1)),
        (
            &["bribe:remove:ec-pinar-la-habana:26july-underground"],
            (1, 0),
        ),
    ] {
        let mut game = game.clone();
        play(&mut game, &["syndicate:construct", "bribe"]);
        play(&mut game, picks);
        play(&mut game, &["bribe:commit"]);
        assert_eq!(
            (
                group(&game, CENTER, TROOPS),
                group(&game, CENTER, guerrilla(M26, UNDERGROUND))
            ),
            left
        );
        assert_eq!(game.space_named(CENTER).control(), None);
    }
}

/// A piece that holds Cash is not removed (local policy, #559), and keeps its Cash. A Guerrilla that
/// does may flip with it (R 4.5.2, 4.5.4), so it counts as another of its faction's for Bribe.
#[test]
fn a_piece_that_holds_cash_is_not_removed_and_its_guerrilla_counts_as_another() {
    let underground = guerrilla(M26, UNDERGROUND);
    let mut game = three_passes();
    hold(&mut game, "santiago", underground);
    hold(&mut game, "oriente", underground);
    hold(&mut game, "camaguey-city", TROOPS);
    hold(&mut game, "camaguey-city", POLICE);
    let cash = |game: &Game| -> Vec<Vec<CashHolder>> {
        game.spaces.iter().map(|space| space.cash.clone()).collect()
    };
    let before = cash(&game);
    play(
        &mut game,
        &["syndicate:rally", "paid-rally:havana:place:1", "bribe"],
    );
    // Oriente's only Guerrilla and Camagüey City's only Troop hold Cash.
    for action in [
        "bribe:remove:oriente:26july-underground",
        "bribe:remove:camaguey-city:troops",
    ] {
        let reason = refused(&mut game, action);
        assert!(
            reason.contains("holds Cash") && reason.contains("local policy, #559"),
            "{reason}"
        );
    }
    let reason = |game: &Game, space| game.bribe_reason(game.space_named(space));
    assert_eq!(reason(&game, "oriente"), "Bribe can act here");
    let mut cubes = game.clone();
    let mut spaces = cubes.spaces.iter_mut();
    let oriente = spaces.find(|space| space.id == "oriente").unwrap();
    oriente.pieces.clear();
    oriente.cash.clear();
    deploy(&mut cubes, "oriente", TROOPS, 1);
    hold(&mut cubes, "oriente", TROOPS);
    assert_eq!(reason(&cubes, "oriente"), "Cash on every piece");
    assert_eq!(reason(&game, "camaguey-city"), "Bribe can act here");
    // One of 2 in Santiago, and one Police cube of 2, is free: it goes alone, and the
    // holder stays with its Cash.
    for (space, slug, piece) in [
        ("santiago", "26july-underground", underground),
        ("camaguey-city", "police", POLICE),
    ] {
        let mut game = game.clone();
        let had = group(&game, space, piece);
        let pick = format!("bribe:remove:{space}:{slug}");
        play(&mut game, &[&pick]);
        let again = refused(&mut game, &pick);
        assert!(again.contains("holds Cash"), "{again}");
        play(&mut game, &["bribe:commit"]);
        assert_eq!(group(&game, space, piece), had - 1);
        assert_eq!(cash(&game), before);
        assert_eq!(game.cash_violation(), None);
    }
    // Its holder is another that Bribe could flip in Santiago, so its free one may not go together
    // with one of Directorio's 2 there (R 3.1; #845).
    deploy(&mut game, "santiago", guerrilla(DIRECTORIO, UNDERGROUND), 2);
    play(&mut game, &["bribe:remove:santiago:26july-underground"]);
    let reason = refused(&mut game, "bribe:remove:santiago:directorio-underground");
    assert!(
        reason.contains("26July and Directorio each have another"),
        "{reason}"
    );
}

/// Before Construct pays, Bribe may not end Control of the only space it can pay for (local
/// policy, #559): with nothing but Troops in Las Villas, one of them has to stay.
#[test]
fn an_early_bribe_leaves_construct_its_only_payable_space() {
    const TROOP: &str = "bribe:remove:las-villas:troops";
    for (troops, spare) in [(3, 2), (2, 1), (1, 0)] {
        let mut game = bare();
        deploy(&mut game, "las-villas", TROOPS, troops);
        play(&mut game, &["syndicate:construct"]);
        assert_eq!(payable(&game), ["las-villas"]);
        play(&mut game, &["bribe"]);
        play(&mut game, &vec![TROOP; spare]);
        if spare < 2 {
            let reason = refused(&mut game, TROOP);
            assert!(reason.contains("local policy, #559"), "{reason}");
        }
        if spare > 0 {
            play(&mut game, &["bribe:commit"]);
            assert_eq!(payable(&game), ["las-villas"]);
            continue;
        }
        assert_eq!(
            game.bribe_reason(game.space_named("las-villas")),
            "Bribe cannot commit here"
        );
        // Once Construct has paid, nothing is owed and the last one may go.
        play(
            &mut game,
            &[
                "bribe:leave",
                "construct:las-villas:place",
                "bribe",
                TROOP,
                "bribe:commit",
            ],
        );
        assert_eq!(count(&game, "las-villas", TROOPS), 0);
    }
}

/// Leaves 2 open Casinos and 2 Police alone in Havana, which nobody Controls. Closing a Casino
/// leaves it to Government with one to open (R 1.7, 3.3.5). No Bribe gives Construct a space:
/// without the Police it is Syndicate's, with no room for a Casino and none to open (R 1.4.2).
fn two_police_beside_two_casinos(game: &mut Game) {
    deploy(game, "havana", guerrilla(DIRECTORIO, UNDERGROUND), -2);
    deploy(game, "havana", CASINO, 1);
    deploy(game, "havana", POLICE, 2);
}

/// Bribe may give Construct the space it lacks: without Directorio's 2 Guerrillas, 3 Police
/// Control Havana against one open Casino, and Construct pays there. Where no Bribe gives it
/// one, Construct itself does not open: with 3 Directorio Guerrillas and no Police there,
/// removing 2 leaves 1 against the Casino, and no Control (R 1.7).
#[test]
fn an_early_bribe_may_create_construct_s_only_payable_space() {
    let mut game = bare();
    deploy(&mut game, "havana", POLICE, 3);
    play(&mut game, &["syndicate:construct"]);
    assert_eq!(payable(&game), Vec::<String>::new());
    const DIRECTORIO_ONE: &str = "bribe:remove:havana:directorio-underground";
    play(
        &mut game,
        &["bribe", DIRECTORIO_ONE, DIRECTORIO_ONE, "bribe:commit"],
    );
    assert_eq!(payable(&game), ["havana"]);
    refused(&mut game, "end-construct");
    play(&mut game, &["construct:havana:place", "end-construct"]);

    // With 3 Directorio Guerrillas there and no Police, no Bribe gives Construct a space, and
    // nothing else does either, so it cannot open (R 3.3.5, 4.1; #834).
    let mut closed = bare();
    deploy(&mut closed, "havana", guerrilla(DIRECTORIO, UNDERGROUND), 1);
    let reason = refused(&mut closed, "syndicate:construct");
    assert!(reason.contains("Construct has no space"), "{reason}");

    let mut none = bare();
    two_police_beside_two_casinos(&mut none);
    play(&mut none, &["syndicate:construct"]);
    let reason = refused(&mut none, "bribe");
    assert!(!reason.is_empty());
    let row = none.use_bribe_choice().unwrap();
    assert!(
        row.explanation.contains("local policy, #559") && row.remedies.is_empty(),
        "{row:?}"
    );
}

/// Rally's owed space needs an Available Guerrilla or an open Casino (R 3.3.1). With no
/// Casino on the map and all of Syndicate's Guerrillas in Santiago, removing one of them gives
/// Rally a space to pay for, and nothing else does (local policy, #559).
#[test]
fn an_early_bribe_may_give_rally_a_guerrilla_to_place() {
    let mut game = three_passes();
    let own = guerrilla(SYNDICATE, UNDERGROUND);
    let all = i16::from(total(&game.available, SYNDICATE, Kind::Guerrilla));
    deploy(&mut game, "santiago", own, all);
    for space in ["havana", "la-habana", "pinar-del-rio"] {
        deploy(&mut game, space, CASINO, -1);
    }
    play(&mut game, &["syndicate:rally"]);
    let rally = |game: &Game| {
        game.observe()
            .choices
            .iter()
            .any(|c| c.supported && c.action().starts_with("paid-rally:") && c.space().is_some())
    };
    assert!(!rally(&game));
    play(&mut game, &["bribe"]);
    let reason = refused(&mut game, "bribe:remove:oriente:26july-underground");
    assert!(reason.contains("local policy, #559"), "{reason}");
    // Activating one of its own is offered, since removing another beside it would help.
    play(&mut game, &["bribe:flip:santiago:syndicate-underground"]);
    let reason = refused(&mut game, COMMIT);
    assert!(reason.contains("local policy, #559"), "{reason}");
    let commit = game.bribe_commit_choice(game.bribe_selection().unwrap());
    assert_eq!(commit.remedies, [SECOND_REMEDY]);
    play(
        &mut game,
        &[
            "bribe:remove:santiago:syndicate-underground",
            "bribe:commit",
        ],
    );
    assert!(rally(&game));
}

/// A cost refusal names the transfer only where funding Bribe would allow it: not where
/// Construct would still have no space to pay for.
#[test]
fn a_cost_refusal_names_a_transfer_only_where_it_helps() {
    for (cubes, helps) in [(3, true), (0, false)] {
        let mut game = bare();
        deploy(&mut game, "las-villas", TROOPS, cubes);
        two_police_beside_two_casinos(&mut game);
        game.resources[SYNDICATE.index()] = 7;
        game.resources[GOVERNMENT.index()] = 10;
        play(&mut game, &["syndicate:construct"]);
        let row = game.use_bribe_choice().unwrap();
        assert!(!row.supported);
        assert!(row.explanation.contains("needs 8 Resources"), "{row:?}");
        assert_eq!(!row.remedies.is_empty(), helps, "{row:?}");
    }
}

/// After an early Bribe, own-piece management may not remove the last space the Operation
/// can pay for (local policy, #559): Construct's rests on Syndicate's lone Casino in La
/// Habana, Rally's on Havana's open Casino with no Guerrilla Available.
#[test]
fn after_an_early_bribe_the_casino_the_owed_space_needs_stays_open() {
    let mut construct = bare();
    deploy(&mut construct, "la-habana", CASINO, 1);
    let mut rally = three_passes();
    let all = i16::from(total(&rally.available, SYNDICATE, Kind::Guerrilla));
    deploy(&mut rally, "havana", guerrilla(SYNDICATE, UNDERGROUND), all);
    for (mut game, open, others, last, pay) in [
        (
            construct,
            "syndicate:construct",
            &[][..],
            "close-casino:la-habana:open-casino:1",
            "construct:la-habana:place",
        ),
        (
            rally,
            "syndicate:rally",
            &[
                "close-casino:la-habana:open-casino:1",
                "close-casino:pinar-del-rio:open-casino:1",
            ][..],
            "close-casino:havana:open-casino:1",
            "paid-rally:havana:flip:0",
        ),
    ] {
        play(
            &mut game,
            &[
                open,
                "bribe",
                "bribe:remove:oriente:26july-underground",
                "bribe:commit",
                "remove",
            ],
        );
        play(&mut game, others);
        let reason = refused(&mut game, last);
        assert!(
            reason.contains("Bribe is committed") && reason.contains("must still pay for a space"),
            "{reason}"
        );
        play(&mut game, &["done-removal", pay, "remove", last]);
    }
}
