//! 26July's Terror (R 3.3.4), in any space (#796) with Kidnap (#797).
use super::{
    any_role::{box_of, count, offered},
    m26_march::{board, playing},
    persistence::reseal,
    random_play::Match,
    session::act,
};
use cuba_libre_unfolded::{Faction, Game, Kind, MarkerSupply, Start, State, save::Session};

use Faction::*;
use Kind::*;
use State::*;

/// Leaves `count` Terror markers in `id` before the first card.
fn marked(start: &mut Start, id: &str, count: u8) {
    let space = start.spaces.iter_mut().find(|space| space.id == id);
    space.unwrap().terror = count;
}

/// The actions that take Terror in `id` now.
fn ways(played: &Match, id: &str) -> Vec<String> {
    let choices = played.now().choices.iter();
    let there = choices
        .filter(|c| c.supported && c.space() == Some(id) && c.action().starts_with("terror:"));
    there.map(|c| c.action().to_owned()).collect()
}

/// The level of `id`, its Terror markers and whether it is Sabotaged.
fn seen(played: &Match, id: &str) -> (i8, u8, bool) {
    let mut spaces = played.now().spaces.iter();
    let space = spaces.find(|space| space.id == id).unwrap();
    (space.support, space.terror, space.sabotage)
}

/// The ticket's worked position (#796), on a card that nobody prepared. 26July takes four spaces,
/// each after seeing the last result, and chooses the way that each Neutral or Opposition space
/// shifts. A space with Support shifts the same way whichever it chooses.
#[test]
fn terror_in_four_spaces_shifts_each_the_way_that_26july_chose() {
    const EC: &str = "ec-oriente-sierra";
    let hidden = |count| (M26, Guerrilla, Underground, count);
    // Card 14, Operation Fisherman, prints 26July first and Government second.
    let mut start = board(
        &[14, 5],
        &[
            ("havana", 2, &[(Government, Police, Ordinary, 1), hidden(2)]),
            ("santiago", -1, &[hidden(1)]),
            ("oriente", -1, &[(M26, Guerrilla, Active, 1), hidden(1)]),
            ("las-villas", 0, &[(M26, Guerrilla, Active, 1)]),
            (EC, 0, &[hidden(1)]),
        ],
    );
    // A Terror of an earlier card left its marker in Oriente.
    marked(&mut start, "oriente", 1);
    let mut played = playing(start);
    assert_eq!(played.now().resources, [15, 10, 5, 15]);
    let opposition = played.now().standings[M26.index()].score;
    played.play(&["terror"]);
    let las_villas = offered(&played, "terror:las-villas");
    assert!(!las_villas.supported && las_villas.explanation.contains("Underground"));

    // Havana has Support, so toward Neutral and toward Active Opposition are one shift.
    assert_eq!(ways(&played, "havana"), ["terror:havana"]);
    played.play(&["terror:havana"]);
    assert_eq!(seen(&played, "havana"), (1, 1, false));
    assert_eq!(count(&played, "havana", (M26, Guerrilla, Active)), 1);
    assert_eq!(count(&played, "havana", (M26, Guerrilla, Underground)), 1);
    assert_eq!(played.now().resources[M26.index()], 9);
    // Each space once in an Operation (R 3.1), though a Guerrilla there is still Underground.
    assert_eq!(ways(&played, "havana"), [""; 0]);

    let both = |id: &str| ["opposition", "neutral"].map(|way| format!("terror:{id}:{way}"));
    assert_eq!(ways(&played, "santiago"), both("santiago"));
    played.play(&["terror:santiago:neutral"]);
    assert_eq!(seen(&played, "santiago"), (0, 1, false));
    // The marker that is there does not keep Terror out, and the new one stacks with it.
    assert_eq!(ways(&played, "oriente"), both("oriente"));
    played.play(&["terror:oriente:opposition"]);
    assert_eq!(seen(&played, "oriente"), (-2, 2, false));
    assert_eq!(played.now().resources[M26.index()], 7);
    // The economic center costs nothing and has no level to shift.
    assert_eq!(ways(&played, EC), [format!("terror:{EC}")]);
    played.play(&[&format!("terror:{EC}")]);
    assert_eq!(seen(&played, EC), (0, 0, true));
    assert_eq!(count(&played, EC, (M26, Guerrilla, Active)), 1);
    assert_eq!(played.now().resources[M26.index()], 7);
    // 20 markers, less 4 Terror and 1 Sabotage.
    assert_eq!(played.now().marker_supply.available, 15);

    // Santiago, Population 1, lost its Passive Opposition, and Oriente, Population 2, went from
    // Passive to Active (R 1.6.2, 7.2).
    assert_eq!(played.now().standings[M26.index()].score, opposition + 1);
    played.play(&["terror:finish"]);
    assert_eq!(box_of(&played, M26), Some("Operation Only"));
    let next = played.now().next.clone().unwrap();
    assert_eq!(next.faction, Government);
    assert_eq!(next.options, ["Pass", "Limited Operation"]);
}

/// Two Terrors on one card. 26July, 2nd Eligible after Directorio's Operation, takes a Limited
/// Operation, which is one space (R 2.3.4-5), and may take the space where Directorio's Terror has
/// just left its marker.
#[test]
fn a_limited_terror_takes_one_space_even_one_that_has_a_terror_marker() {
    let hidden = |faction| (faction, Guerrilla, Underground, 1);
    // Card 29 prints Directorio first and 26July second.
    let start = board(
        &[29, 5],
        &[
            ("matanzas", 2, &[hidden(Directorio), hidden(M26)]),
            ("oriente", 0, &[hidden(M26)]),
        ],
    );
    let mut played = playing(start);
    // Directorio shifts toward Neutral and has no other way to choose.
    played.play(&["directorio:terror"]);
    assert_eq!(ways(&played, "matanzas"), ["terror:matanzas"]);
    played.play(&["terror:matanzas", "terror:finish"]);
    assert_eq!(seen(&played, "matanzas"), (1, 1, false));

    played.play(&["terror"]);
    let finish = offered(&played, "terror:finish");
    assert!(!played.now().choices.iter().any(|c| c.opens_kidnap()));
    assert!(!finish.supported);
    assert_eq!(finish.remedies, ["Resolve Terror in one space"]);
    played.play(&["terror:matanzas"]);
    assert_eq!(seen(&played, "matanzas"), (0, 2, false));
    assert_eq!(count(&played, "matanzas", (M26, Guerrilla, Active)), 1);
    let oriente = offered(&played, "terror:oriente");
    assert!(!oriente.supported && oriente.explanation.contains("1 space (R 2.3.5)"));
    played.play(&["terror:finish"]);
    assert_eq!(box_of(&played, Directorio), Some("Operation Only"));
    assert_eq!(box_of(&played, M26), Some("Limited Operation"));
}

/// "If the space is an EC without a Sabotage marker, place a Sabotage marker" (R 3.3.4): one that
/// has a marker is selected and Activates, and gets no other.
#[test]
fn terror_in_a_sabotaged_economic_center_places_nothing() {
    const EC: &str = "ec-oriente-sierra";
    let mut start = board(&[14, 5], &[(EC, 0, &[(M26, Guerrilla, Underground, 1)])]);
    let center = start.spaces.iter_mut().find(|space| space.id == EC);
    center.unwrap().sabotage = true;
    let mut played = playing(start);
    let supply = played.now().marker_supply;
    played.play(&["terror", &format!("terror:{EC}")]);
    assert_eq!(seen(&played, EC), (0, 0, true));
    assert_eq!(count(&played, EC, (M26, Guerrilla, Active)), 1);
    assert_eq!(played.now().marker_supply, supply);
    assert_eq!(played.now().resources[M26.index()], 10);
}

/// "Do not place a Terror/Sabotage marker if all are already on the map. (There are 20.)"
/// (R 3.3.4), and the shift still happens. Before the commit, each space says what it leaves out.
#[test]
fn without_a_marker_terror_still_shifts_and_each_space_says_what_stays() {
    const SABOTAGED: &str = "ec-oriente-sierra";
    const EC: &str = "ec-las-villas-camaguey";
    let hidden: &[_] = &[(M26, Guerrilla, Underground, 1)];
    let spaces = [
        ("santiago", 0, hidden),
        ("oriente", -2, hidden),
        (EC, 0, hidden),
        (SABOTAGED, 0, hidden),
    ];
    let mut start = board(&[14, 5], &spaces);
    let center = start.spaces.iter_mut().find(|space| space.id == SABOTAGED);
    center.unwrap().sabotage = true;
    marked(&mut start, "las-villas", 19);
    let mut played = playing(start);
    assert_eq!(played.now().marker_supply.available, 0);
    played.play(&["terror"]);
    const NONE: &str = "All 20 Terror and Sabotage markers are on the map, so none is placed.";
    let stays = |played: &Match, action: &str| -> Vec<String> {
        let preview = offered(played, action).preview.clone().unwrap();
        preview.notes.iter().map(|note| note.text.clone()).collect()
    };
    for (action, expected) in [
        ("terror:santiago:opposition", &[NONE][..]),
        (
            "terror:santiago:neutral",
            &[NONE, "The level stays at Neutral."],
        ),
        (
            "terror:oriente:opposition",
            &[NONE, "The level stays at Active Opposition."],
        ),
        ("terror:oriente:neutral", &[NONE]),
        ("terror:ec-las-villas-camaguey", &[NONE]),
        (
            "terror:ec-oriente-sierra",
            &["It already has a Sabotage marker."],
        ),
    ] {
        assert_eq!(stays(&played, action), expected, "{action}");
    }
    played.play(&["terror:santiago:opposition"]);
    assert_eq!(seen(&played, "santiago"), (-1, 0, false));
    assert_eq!(count(&played, "santiago", (M26, Guerrilla, Active)), 1);
    assert_eq!(played.now().resources[M26.index()], 9);
    played.play(&[&format!("terror:{EC}")]);
    assert_eq!(seen(&played, EC), (0, 0, false));
}

/// An open Terror reopens after each of its spaces. The old formats with separate Terrors
/// (58) and a fixed Kidnap (59) are refused without writing either file.
#[test]
fn an_open_terror_reopens_as_it_was_and_earlier_formats_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("terror.json");
    let hidden = |faction| (faction, Guerrilla, Underground, 1);
    // Card 29 prints Directorio first and 26July second.
    let start = board(
        &[29, 5],
        &[
            ("matanzas", 2, &[hidden(Directorio), hidden(M26)]),
            ("ec-oriente-sierra", 0, &[hidden(Directorio)]),
        ],
    );
    let mut play = Session::create_from(&path, start).unwrap();
    for action in [
        "directorio:terror",
        "terror:matanzas",
        "terror:ec-oriente-sierra",
        "terror:finish",
        "terror",
        "terror:matanzas",
        "terror:finish",
    ] {
        act(&mut play, action);
        let seen = play.observe();
        drop(play);
        play = Session::open(&path, None).unwrap();
        assert_eq!(play.observe(), seen, "{action}");
    }
    drop(play);

    let previous = unfolded_record_replacement::previous_path(&path);
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    for format in ["58", "59", "61"] {
        record["identity"]["format"] = serde_json::json!(format);
        std::fs::write(&path, reseal(&record)).unwrap();
        let files = || [&path, &previous].map(|file| std::fs::read(file).unwrap());
        let before = files();
        let error = Session::open(&path, None).err().unwrap().to_string();
        let why = format!("in format {format}; this build reads format 65");
        assert!(error.contains(&why), "{error}");
        assert_eq!(files(), before);
    }
}

/// Assassinate before the Terror in its space owes that Terror (R 4.1; local policy, #563), and
/// Directorio is told so in its own name.
#[test]
fn a_transfer_refused_for_an_owed_terror_names_the_faction_that_owes_it() {
    let province = [
        (Directorio, Guerrilla, Underground, 2),
        (Government, Police, Ordinary, 1),
    ];
    // Card 29 prints Directorio first.
    let start = board(&[29, 5], &[("camaguey-province", 0, &province)]);
    let mut played = playing(start);
    assert_eq!(played.now().resources[Directorio.index()], 5);
    let space = "directorio:assassinate:space:camaguey-province";
    played.play(&["directorio:terror", "directorio:assassinate", space]);
    let police = played.now().choices.iter().find(|c| c.supported).unwrap();
    let police = police.action().to_owned();
    played.play(&[&police, "transfer"]);
    let terms = &played.now().transfer_terms;
    let give = terms.iter().find(|terms| terms.giver == Directorio);
    assert_eq!(
        give.unwrap().refusal(5).unwrap(),
        "5 is more than 4: the Terror that Directorio owes needs 1 of its 5 Resources."
    );
}

/// An economic center costs nothing, so with no Resources left it is the space that a removal
/// must leave to Terror (local policy, #563), and a City then needs a Resource transfer.
#[test]
fn without_resources_a_removal_keeps_the_free_economic_center() {
    const EC: &str = "ec-oriente-sierra";
    let hidden = (M26, Guerrilla, Underground, 1);
    let mut start = board(&[14, 5], &[("santiago", 0, &[hidden]), (EC, 0, &[hidden])]);
    start.resources[M26.index()] = 0;
    let mut played = playing(start);
    played.play(&["terror", "remove"]);
    let kept = offered(&played, &format!("remove:{EC}:underground:1"));
    assert!(!kept.supported && kept.explanation.contains("Terror needs a space"));
    played.play(&["remove:santiago:underground:1", "done-removal"]);
    assert_eq!(ways(&played, EC), [format!("terror:{EC}")]);
    played.play(&[&format!("terror:{EC}"), "terror:finish"]);
    assert_eq!(box_of(&played, M26), Some("Operation Only"));
}

fn choose(game: &mut Game, action: &str) {
    let view = game.observe();
    game.submit(
        view.owner,
        view.revision,
        &format!("{}:{action}", view.revision),
    )
    .unwrap();
}

fn transfer_resources(game: &mut Game, giver: usize, amount: u8) {
    choose(game, "transfer");
    choose(game, &format!("ask:{giver}:{amount}"));
    choose(game, &format!("authorize:{amount}"));
}

/// #171: the rules authority records each resolved Terror in the order resolved,
/// with what it paid (R 3.3.4: 1 Resource a space), so the panel can list
/// them in that order. Both orders are legal once 26July has 2 Resources from a real
/// Resource transfer; the map's markers are the same either way, and the record
/// differs only in its order.
#[test]
fn each_resolved_terror_is_recorded_in_the_order_resolved() {
    let in_order = |game: &Game| game.observe().terror.unwrap().resolved;
    let resolved = |first: &str, second: &str| {
        let mut game = crate::terror_chosen(Game::opening());
        transfer_resources(&mut game, 2, 2);
        assert!(in_order(&game).is_empty());
        choose(&mut game, &format!("terror:{first}:opposition"));
        let after_first = in_order(&game);
        assert_eq!(after_first.len(), 1);
        assert_eq!(after_first[0].space, first);
        choose(&mut game, &format!("terror:{second}:opposition"));
        let view = game.observe();
        assert_eq!(view.resources[Faction::M26.index()], 0);
        let terror: Vec<u8> = view.spaces.iter().map(|s| s.terror).collect();
        (
            in_order(&game)
                .iter()
                .map(|r| (r.space.clone(), r.paid))
                .collect::<Vec<_>>(),
            terror,
        )
    };
    let (oriente_first, markers_a) = resolved("oriente", "santiago");
    let (santiago_first, markers_b) = resolved("santiago", "oriente");
    assert_eq!(
        oriente_first,
        [("oriente".to_owned(), 1), ("santiago".to_owned(), 1)]
    );
    assert_eq!(
        santiago_first,
        [("santiago".to_owned(), 1), ("oriente".to_owned(), 1)]
    );
    assert_eq!(markers_a, markers_b);
}

/// #172: the marker supply follows each committed Terror (R 3.3.4). The prepared
/// scenario has no Terror or Sabotage marker on the map (the accepted tactical
/// handoff), so all 20 are available; each Terror places one Terror marker from the
/// supply. Reading a Terror's preview changes nothing.
#[test]
fn the_marker_supply_follows_each_terror_and_not_its_preview() {
    let supply = |available, terror_on_map| MarkerSupply {
        available,
        terror_on_map,
        sabotage_on_map: 0,
    };
    assert_eq!(Game::opening().observe().marker_supply, supply(20, 0));
    let mut game = crate::terror_chosen(Game::opening());
    transfer_resources(&mut game, 2, 2);
    let view = game.observe();
    assert_eq!(view.marker_supply, supply(20, 0));
    let santiago = view
        .choices
        .iter()
        .find(|c| c.id.ends_with("terror:santiago:opposition"))
        .unwrap();
    assert!(santiago.preview.is_some());
    assert_eq!(game.observe().marker_supply, supply(20, 0));
    choose(&mut game, "terror:santiago:opposition");
    assert_eq!(game.observe().marker_supply, supply(19, 1));
    choose(&mut game, "terror:oriente:opposition");
    assert_eq!(game.observe().marker_supply, supply(18, 2));
}

// Accepted deacd635 handoff witness: DR gives 1 by Resource transfer, Oriente Terror,
// no Kidnap.
// R 3.3.4: cost 1, activate 1 Underground, Terror, toward Active Opposition.
#[test]
fn oriente_terror_after_a_resource_transfer_updates_pieces_resources_standing_and_next_permission()
{
    let mut game = crate::terror_chosen(Game::opening());
    transfer_resources(&mut game, 2, 1);
    choose(&mut game, "terror:oriente:opposition");
    let view = game.observe();
    assert_eq!(view.resources, [6, 0, 4, 15]);
    let oriente = view.spaces.iter().find(|s| s.id == "oriente").unwrap();
    assert_eq!((oriente.support, oriente.terror), (-2, 1));
    assert!(oriente.pieces.iter().any(|p| p.faction == Faction::M26
        && p.kind == Kind::Guerrilla
        && p.state == State::Active
        && p.count == 1));
    assert_eq!(view.standings[1].score, 9);
    // R 3.3.4: the Terror marker comes from the shared supply of 20.
    assert_eq!(
        view.marker_supply,
        MarkerSupply {
            available: 19,
            terror_on_map: 1,
            sabotage_on_map: 0
        }
    );
    assert_eq!((view.map_piece_count, view.available_piece_count), (29, 57));
    choose(&mut game, "terror:finish");
    assert_eq!(
        game.observe().next.unwrap().options,
        ["Pass", "Limited Operation"]
    );
    assert_eq!(game.observe().eligible, [true; 4]);
}

// Six independent source-table rows; seeds only select actual shared RNG faces.
#[test]
fn all_six_rolls_fund_the_owed_terror_and_change_affordable_continuations() {
    for (seed, die, government, remaining, both) in [
        (19, 1, 5, 0, None),
        (0, 2, 4, 1, Some(0)),
        (5, 3, 3, 2, Some(1)),
        (3, 4, 2, 3, Some(2)),
        (2, 5, 1, 4, Some(3)),
        (1, 6, 0, 5, Some(4)),
    ] {
        // Diagnostic seed input, not a selected outcome or alternate roll API.
        let mut fixture = serde_json::to_value(crate::terror_chosen(Game::opening())).unwrap();
        fixture["random"] = seed.into();
        let mut game: Game = serde_json::from_value(fixture).unwrap();
        choose(&mut game, "kidnap");
        choose(&mut game, "kidnap:roll");
        let view = game.observe();
        assert_eq!(view.resources, [government, die, 5, 15]);
        assert_eq!(view.owed_terror.as_deref(), Some("santiago"));
        assert_eq!(view.special_activity.as_deref(), Some("Kidnap"));
        assert_ne!(game.random_state(), seed);
        let rolled = game.clone();
        assert!(
            game.submit(
                Faction::M26,
                view.revision,
                &format!("{}:terror:finish", view.revision)
            )
            .is_err()
        );
        assert_eq!(game, rolled);
        choose(&mut game, "terror:santiago:opposition");
        let view = game.observe();
        assert_eq!(view.resources, [government, remaining, 5, 15]);
        assert_eq!(view.standings[1].score, 8);
        assert_eq!(view.owed_terror, None);
        assert_eq!(
            view.choices
                .iter()
                .any(|c| c.id.ends_with("terror:oriente:opposition") && c.supported),
            both.is_some()
        );
        if let Some(remaining) = both {
            choose(&mut game, "terror:oriente:opposition");
            assert_eq!(game.observe().resources, [government, remaining, 5, 15]);
            assert_eq!(game.observe().standings[1].score, 10);
        }
        choose(&mut game, "terror:finish");
        assert_eq!(
            game.observe().next.unwrap().options,
            ["Pass", "Limited Operation", "Event"]
        );
    }
}

#[test]
fn owed_santiago_limits_spending_only_until_its_terror_is_resolved() {
    let mut game = crate::terror_chosen(Game::opening_with_seed(0)); // actual shared roll 2
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:roll");
    choose(&mut game, "transfer");
    let before = game.clone();
    let v = game.observe();
    assert!(
        game.submit(v.owner, v.revision, &format!("{}:give:2:2", v.revision))
            .is_err()
    );
    assert_eq!(game, before);
    choose(&mut game, "give:2:1");
    assert_eq!(game.observe().resources, [4, 1, 6, 15]);
    let v = game.observe();
    assert!(
        !v.choices
            .iter()
            .any(|c| c.id.ends_with("terror:oriente:opposition") && c.supported)
    );
    choose(&mut game, "terror:santiago:opposition");
    transfer_resources(&mut game, 3, 1);
    choose(&mut game, "transfer");
    choose(&mut game, "give:2:1");
    choose(&mut game, "terror:finish");
    assert_eq!(game.observe().resources, [4, 0, 7, 14]);
}

#[test]
fn actual_resource_transfers_allow_both_target_orders_and_early_during_late_or_no_kidnap() {
    for order in [["santiago", "oriente"], ["oriente", "santiago"]] {
        for timing in [Some(0), Some(1), Some(2), None] {
            let mut game = crate::terror_chosen(Game::opening_with_seed(5)); // shared roll 3
            transfer_resources(&mut game, 2, 2);
            for (index, target) in order.into_iter().enumerate() {
                if timing == Some(index) {
                    choose(&mut game, "kidnap");
                    choose(&mut game, "kidnap:roll");
                }
                choose(&mut game, &format!("terror:{target}:opposition"));
            }
            if timing == Some(2) {
                choose(&mut game, "kidnap");
                choose(&mut game, "kidnap:roll");
            }
            assert_eq!(
                game.observe().resources,
                if timing.is_some() {
                    [3, 3, 3, 15]
                } else {
                    [6, 0, 3, 15]
                }
            );
            assert_eq!(game.observe().standings[1].score, 10);
            assert_eq!(
                game.observe().marker_supply,
                MarkerSupply {
                    available: 18,
                    terror_on_map: 2,
                    sabotage_on_map: 0
                }
            );
            assert_eq!(
                game.observe()
                    .spaces
                    .iter()
                    .filter(|s| s.terror > 0)
                    .count(),
                2
            );
            choose(&mut game, "terror:finish");
            assert_eq!(
                game.observe()
                    .next
                    .unwrap()
                    .options
                    .contains(&"Event".into()),
                timing.is_some()
            );
            assert_eq!(
                (
                    game.observe().current_card,
                    game.observe().preview_card,
                    game.observe().draw_count
                ),
                (17, Some(18), 34)
            );
        }
    }
    // The result-1 source witness: a real later Resource transfer restores Oriente.
    let mut game = crate::terror_chosen(Game::opening_with_seed(19));
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:roll");
    choose(&mut game, "terror:santiago:opposition");
    transfer_resources(&mut game, 3, 1);
    choose(&mut game, "terror:oriente:opposition");
    assert_eq!(game.observe().resources, [5, 0, 5, 14]);
    assert_eq!(game.observe().standings[1].score, 10);
}

#[test]
fn depleted_government_needs_real_funding_before_early_zero_proceeds_kidnap() {
    let mut game = crate::terror_chosen(Game::opening_with_seed(5));
    transfer_resources(&mut game, 0, 6);
    choose(&mut game, "transfer");
    choose(&mut game, "give:2:6");
    let before = game.clone();
    let v = game.observe();
    assert!(
        game.submit(v.owner, v.revision, &format!("{}:kidnap", v.revision))
            .is_err()
    );
    assert_eq!(game, before);
    transfer_resources(&mut game, 2, 1);
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:roll");
    assert_eq!(game.observe().kidnap.as_ref().unwrap().proceeds, 0);
    assert_eq!(game.observe().kidnap.as_ref().unwrap().die, 3);
    assert_eq!(game.observe().resources, [0, 1, 10, 15]);
    choose(&mut game, "terror:santiago:opposition");
    choose(&mut game, "terror:finish");
    assert!(
        game.observe()
            .next
            .unwrap()
            .options
            .contains(&"Event".into())
    );
}

#[test]
fn refused_targets_activities_funds_duplicates_and_stale_input_preserve_all_state() {
    let mut game = crate::terror_chosen(Game::opening());
    for action in [
        "terror:santiago:opposition",
        "terror:oriente:opposition",
        "terror:havana",
        "kidnap:oriente",
        "kidnap:syndicate",
        "infiltrate",
        "ambush",
        "ransom",
        "launder",
        "cancel",
    ] {
        let before = game.clone();
        assert!(
            game.submit(Faction::M26, 1, &format!("1:{action}"))
                .is_err()
        );
        assert_eq!(game, before);
    }
    choose(&mut game, "kidnap");
    choose(&mut game, "kidnap:roll");
    let before = game.clone();
    for (owner, revision, action) in [
        (Faction::Government, 2, "2:terror:santiago:opposition"),
        (Faction::M26, 1, "1:kidnap"),
        (Faction::M26, 2, "2:kidnap"),
        (Faction::M26, 2, "2:terror:finish"),
    ] {
        assert!(game.submit(owner, revision, action).is_err());
        assert_eq!(game, before);
    }
    choose(&mut game, "terror:santiago:opposition");
    let before = game.clone();
    assert!(
        game.submit(Faction::M26, 3, "3:terror:santiago:opposition")
            .is_err()
    );
    assert_eq!(game, before);
    choose(&mut game, "terror:oriente:opposition");
    let before = game.clone();
    assert!(
        game.submit(Faction::M26, 4, "4:terror:oriente:opposition")
            .is_err()
    );
    assert_eq!(game, before);
}

#[test]
fn active_only_missing_guerrillas_and_failed_outnumbering_refuse_without_rng_consumption() {
    // Deliberately malformed counterfactual states test refusal. Actual supported
    // removals are covered in removal.rs.
    for variant in 0..3 {
        let mut source = serde_json::to_value(crate::terror_chosen(Game::opening())).unwrap();
        source["resources"] = serde_json::json!([5, 1, 5, 15]);
        let guerrilla = &mut source["spaces"][2]["pieces"][2];
        if variant == 0 {
            guerrilla["state"] = "Active".into();
        } else {
            guerrilla["count"] = (variant - 1).into();
        }
        let mut game: Game = serde_json::from_value(source).unwrap();
        let before = game.clone();
        assert!(game.submit(Faction::M26, 1, "1:kidnap").is_err());
        assert_eq!(game, before);
        if variant != 2 {
            assert!(
                game.submit(Faction::M26, 1, "1:terror:santiago:opposition")
                    .is_err()
            );
            assert_eq!(game, before);
        }
    }
}
