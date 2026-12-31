//! Rule fixtures for Muscle (#558, R 4.5.3) at prepared positions, for which no played
//! card-17 route was found: each starts from the prepared opening after three Passes, then changes pieces or Cash
//! directly, keeping inventories. Bribe's fixtures (`bribe/tests.rs`) use these helpers.

use super::*;

const SYNDICATE: Faction = Faction::Syndicate;
pub(in crate::game) const POLICE: (Faction, Kind, State) =
    (GOVERNMENT, Kind::Police, State::Ordinary);
pub(in crate::game) const TROOPS: (Faction, Kind, State) =
    (GOVERNMENT, Kind::Troops, State::Ordinary);
pub(in crate::game) const CASINO: (Faction, Kind, State) = (SYNDICATE, Kind::Casino, State::Open);

pub(in crate::game) fn three_passes() -> Game {
    let mut game = Game::opening_with_seed(5);
    for action in ["pass", "directorio:pass", "government:pass"] {
        game.apply(action).unwrap();
    }
    game
}

/// Moves `count` pieces between Available Forces and a space; a negative one returns them.
pub(in crate::game) fn deploy(
    game: &mut Game,
    space: &str,
    piece: (Faction, Kind, State),
    count: i16,
) {
    let (faction, kind, state) = piece;
    let available = game
        .available
        .iter_mut()
        .find(|p| p.faction == faction && p.kind == kind)
        .unwrap();
    available.count = u8::try_from(i16::from(available.count) - count).unwrap();
    let pieces = &mut game
        .spaces
        .iter_mut()
        .find(|s| s.id == space)
        .unwrap()
        .pieces;
    rally::adjust(pieces, faction, kind, state, count).unwrap();
    pieces.retain(|group| group.count > 0);
}

/// The opening with every Government cube, and La Habana's and Pinar del Río's Casinos,
/// back in Available Forces: Havana keeps its open Casino and 2 Directorio Guerrillas, and
/// Syndicate Controls no space.
pub(in crate::game) fn bare() -> Game {
    let mut game = three_passes();
    let cubes: Vec<_> = game
        .spaces
        .iter()
        .flat_map(|space| {
            [POLICE, TROOPS].map(|cube| {
                let count = i16::from(total(&space.pieces, GOVERNMENT, cube.1));
                (space.id.clone(), cube, count)
            })
        })
        .filter(|&(_, _, count)| count > 0)
        .collect();
    for (space, cube, count) in cubes {
        deploy(&mut game, &space, cube, -count);
    }
    for space in ["la-habana", "pinar-del-rio"] {
        deploy(&mut game, space, CASINO, -1);
    }
    game
}

pub(in crate::game) fn submit(game: &mut Game, action: &str) -> Result<(), String> {
    let revision = game.observe().revision;
    game.submit(SYNDICATE, revision, &format!("{revision}:{action}"))
        .map_err(|error| error.to_string())
}

pub(in crate::game) fn play(game: &mut Game, actions: &[&str]) {
    for action in actions {
        submit(game, action).unwrap_or_else(|e| panic!("{action}: {e}"));
    }
}

pub(in crate::game) fn refused(game: &mut Game, action: &str) -> String {
    let before = game.clone();
    let error = submit(game, action).unwrap_err();
    assert_eq!(*game, before, "{action} changed the position");
    error
}

pub(in crate::game) fn count(game: &Game, space: &str, piece: (Faction, Kind, State)) -> u8 {
    total(&game.space_named(space).pieces, piece.0, piece.1)
}

/// The spaces Construct can pay for now.
pub(in crate::game) fn payable(game: &Game) -> Vec<String> {
    game.observe()
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("construct:"))
        .filter_map(|c| c.space().map(str::to_owned))
        .collect()
}

/// Cash on a cube of the moving kind moves with that cube while Government keeps ownership of
/// the Cash (R 4.5.2, 4.5.3); Cash on the other kind stays untouched.
#[test]
fn muscle_moves_cash_holding_cubes_while_government_keeps_ownership() {
    let mut game = three_passes();
    crate::game::cash::fixture::hold(&mut game, "camaguey-city", POLICE, 1);
    crate::game::cash::fixture::hold(&mut game, "santiago", TROOPS, 1);
    play(
        &mut game,
        &[
            "syndicate:construct",
            "muscle",
            "muscle:to:havana",
            "muscle:take:camaguey-city:1:cash:1",
            "muscle:take:santiago:1",
            "muscle:commit",
        ],
    );
    assert!(game.space_named("camaguey-city").cash.is_empty());
    assert_eq!(
        game.space_named("havana").cash,
        vec![CashHolder {
            faction: GOVERNMENT,
            kind: Kind::Police,
            state: State::Ordinary,
            cash: 1,
        }]
    );
    assert_eq!(
        game.space_named("santiago").cash,
        vec![CashHolder {
            faction: GOVERNMENT,
            kind: Kind::Troops,
            state: State::Ordinary,
            cash: 1,
        }]
    );
    assert_eq!(count(&game, "camaguey-city", POLICE), 1);
    assert_eq!(count(&game, "havana", POLICE), 6);
}

/// The cubes may come from any other space, an economic center included (R 4.5.3): Troops
/// to a Province or another economic center, Police to a City.
#[test]
fn cubes_may_come_from_an_economic_center() {
    const CENTER: &str = "ec-pinar-la-habana";
    for (destination, cube, name) in [
        ("la-habana", TROOPS, "Troop"),
        ("ec-oriente-sierra", TROOPS, "Troop"),
        ("havana", POLICE, "Police"),
    ] {
        let mut game = three_passes();
        deploy(&mut game, CENTER, TROOPS, 1);
        deploy(&mut game, CENTER, POLICE, 1);
        let there = count(&game, destination, cube);
        play(&mut game, &["syndicate:rally", "muscle"]);
        play(
            &mut game,
            &[
                &format!("muscle:to:{destination}"),
                &format!("muscle:take:{CENTER}:1"),
                "muscle:commit",
            ],
        );
        assert_eq!(count(&game, CENTER, cube), 0, "{name} to {destination}");
        assert_eq!(count(&game, destination, cube), there + 1);
        let other = if cube == TROOPS { POLICE } else { TROOPS };
        assert_eq!(count(&game, CENTER, other), 1);
    }
}

/// Before Construct pays, Muscle may not end Control of the only space it can pay for
/// (local policy, #558): of Las Villas's 2 Troops one may leave and not both.
#[test]
fn an_early_muscle_leaves_construct_its_only_payable_space() {
    let mut game = bare();
    deploy(&mut game, "las-villas", TROOPS, 2);
    play(&mut game, &["syndicate:construct"]);
    assert_eq!(payable(&game), ["las-villas"]);
    let center = game
        .spaces
        .iter()
        .find(|s| s.terrain == Terrain::EconomicCenter)
        .unwrap()
        .id
        .clone();
    play(
        &mut game,
        &[
            "muscle",
            &format!("muscle:to:{center}"),
            "muscle:take:las-villas:2",
        ],
    );
    let reason = refused(&mut game, "muscle:commit");
    assert!(reason.contains("local policy, #558"), "{reason}");
    play(&mut game, &["muscle:take:las-villas:1", "muscle:commit"]);
    assert_eq!(payable(&game), ["las-villas"]);
    // Once Construct has paid, nothing is owed and any relocation may commit.
    let mut paid = bare();
    deploy(&mut paid, "las-villas", TROOPS, 2);
    play(
        &mut paid,
        &[
            "syndicate:construct",
            "construct:las-villas:place",
            "muscle",
            &format!("muscle:to:{center}"),
            "muscle:take:las-villas:2",
            "muscle:commit",
        ],
    );
    assert_eq!(count(&paid, &center, TROOPS), 2);
}

/// Muscle may give Construct the space it lacks: with no space to pay for, 1 Police to
/// Havana gives Government Control there (4 against 3) and Construct pays in it.
#[test]
fn an_early_muscle_may_create_construct_s_only_payable_space() {
    let mut game = bare();
    deploy(&mut game, "havana", POLICE, 3);
    deploy(&mut game, "santiago", POLICE, 1);
    play(&mut game, &["syndicate:construct"]);
    assert_eq!(payable(&game), Vec::<String>::new());
    play(
        &mut game,
        &[
            "muscle",
            "muscle:to:havana",
            "muscle:take:santiago:1",
            "muscle:commit",
        ],
    );
    assert_eq!(payable(&game), ["havana"]);
    refused(&mut game, "end-construct");
    play(&mut game, &["construct:havana:place", "end-construct"]);
}

/// After an early Muscle, own-piece management may not remove the last space the
/// Operation can pay for (local policy, #558): Construct's rests on Syndicate's lone
/// Casino in La Habana, Rally's on Havana's open Casino with no Guerrilla Available.
#[test]
fn after_an_early_muscle_the_casino_the_owed_space_needs_stays_open() {
    let mut construct = bare();
    deploy(&mut construct, "la-habana", CASINO, 1);
    deploy(&mut construct, "santiago", POLICE, 1);
    let mut rally = three_passes();
    let guerrilla = (SYNDICATE, Kind::Guerrilla, State::Underground);
    let all = i16::from(total(&rally.available, SYNDICATE, Kind::Guerrilla));
    deploy(&mut rally, "havana", guerrilla, all);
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
                "muscle",
                "muscle:to:havana",
                "muscle:take:santiago:1",
                "muscle:commit",
                "remove",
            ],
        );
        play(&mut game, others);
        let reason = refused(&mut game, last);
        assert!(
            reason.contains("Muscle is committed") && reason.contains("must still pay for a space"),
            "{reason}"
        );
        play(&mut game, &["done-removal", pay, "remove", last]);
    }
}
