use super::{CommittedStep::*, Faction, Game, Kind, Start, group};

/// Government is the only Eligible faction on card 17.
fn start() -> Start {
    Start {
        eligible: [true, false, false, false],
        ..Start::prepared(5)
    }
}

fn play(game: &mut Game, actions: &[&str]) {
    for action in actions {
        game.apply(action)
            .unwrap_or_else(|error| panic!("{action}: {error}"));
    }
}

/// Play the whole route once for each supplied pause, taking Transport after that
/// group of decisions. The number says how many steps should precede Transport.
fn check_transport(start: &Start, route: &[(&[&str], usize)]) {
    let total = route.last().unwrap().1 + 1; // All the Operation's steps and Transport.
    for (pause, &(actions, expected)) in route.iter().enumerate() {
        let mut game = start.game().unwrap();
        for (index, &(group, _)) in route.iter().enumerate() {
            play(&mut game, group);
            if index == pause {
                play(
                    &mut game,
                    &[
                        "transport",
                        "transport:origin:havana",
                        "transport:move:oriente:1",
                    ],
                );
            }
        }
        let steps = game.observe().committed_steps;
        assert_eq!(steps.len(), total, "after {actions:?}: {steps:?}");
        let positions = steps
            .iter()
            .enumerate()
            .filter_map(|(i, step)| matches!(step, Transport(_)).then_some(i));
        assert_eq!(
            positions.collect::<Vec<_>>(),
            [expected],
            "after {actions:?}: {steps:?}"
        );
    }
}

#[test]
fn air_strike_and_reprisal_only_enter_the_list_on_commit() {
    let mut game = Game::opening();
    play(
        &mut game,
        &[
            "event:shaded",
            "resolve-shaded",
            "directorio:pass",
            "government:garrison",
        ],
    );
    for (open, commit) in [
        ("air-strike", "air-strike:strike:oriente:26july:guerrilla"),
        ("reprisal", "reprisal:here:las-villas"),
    ] {
        let mut game = game.clone();
        game.apply(open).unwrap();
        assert!(game.observe().committed_steps.is_empty());
        play(
            &mut game,
            &[commit, "garrison:commit-moves", "garrison:finish"],
        );
        let steps = game.observe().committed_steps;
        assert!(
            matches!(
                (open, steps.as_slice()),
                (
                    "air-strike",
                    [AirStrike(_), GarrisonPaid { moves: Some(0), .. }]
                ) | (
                    "reprisal",
                    [Reprisal(_), GarrisonPaid { moves: Some(0), .. }]
                )
            ),
            "{steps:?}"
        );
    }
}

#[test]
fn assault_counts_each_paid_space_even_when_nothing_was_removed() {
    check_transport(
        &start(),
        &[
            (&["government:assault"], 0),
            (&["assault:havana:syndicate"], 1),
            (&["assault:santiago:none"], 2),
        ],
    );
}

#[test]
fn a_payment_with_no_moves_still_counts_as_one_step() {
    check_transport(
        &start(),
        &[
            (&["government:garrison"], 0),
            (&["garrison:commit-moves"], 1),
        ],
    );
    check_transport(
        &start(),
        &[
            (&["government:sweep", "sweep:dest:add:camaguey-city"], 0),
            (&["sweep:commit"], 1),
        ],
    );
}

#[test]
fn train_places_a_base_after_its_space() {
    check_transport(
        &start(),
        &[
            (&["government:train", "train:select:las-villas"], 1),
            (
                &[
                    "train:followup:base",
                    "train:base:space:las-villas",
                    "train:base:mix:2t",
                ],
                2,
            ),
        ],
    );
}

#[test]
fn train_counts_paid_spaces_and_places_civic_action_from_its_first_step() {
    let mut start = start();
    start.resources[Faction::Government.index()] = 12;
    let havana = start
        .spaces
        .iter_mut()
        .find(|space| space.id == "havana")
        .unwrap();
    havana.terror = 1;
    havana.support = 1;
    check_transport(
        &start,
        &[
            (&["government:train"], 0),
            (&["train:select:havana", "train:place:confirm"], 1),
            (&["train:select:camaguey-city", "train:place:confirm"], 2),
            (
                &["train:followup:civic-action", "train:civic:space:havana"],
                3,
            ),
            (&["train:civic:step"], 3),
        ],
    );
}

#[test]
fn sweep_pays_for_all_moves_at_once_and_resolves_activations_separately() {
    let plan = [
        "sweep:dest:add:havana",
        "sweep:dest:add:camaguey-province",
        "sweep:move:camaguey-province",
        "sweep:origin:camaguey-city",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
        "sweep:move:camaguey-province",
        "sweep:origin:las-villas",
        "sweep:quantity:troops:add",
        "sweep:plan-move",
    ];
    let mut game = start().game().unwrap();
    play(&mut game, &["government:sweep"]);
    play(&mut game, &plan);
    assert!(game.observe().committed_steps.is_empty());
    check_transport(
        &start(),
        &[
            (&["government:sweep"], 0),
            (&[plan.as_slice(), &["sweep:commit"]].concat(), 3),
            (&["sweep:activate:havana:directorio=2"], 4),
            (&["sweep:activate:camaguey-province:directorio=1"], 5),
        ],
    );
}

#[test]
fn garrison_pays_once_for_both_moves_then_activates_each_center() {
    let mut start = start();
    for space in &mut start.spaces {
        if matches!(
            space.id.as_str(),
            "ec-pinar-la-habana" | "ec-oriente-sierra"
        ) {
            space.pieces.push(group(Faction::M26, Kind::Guerrilla, 1));
        }
    }
    let plan = [
        "garrison:origin:havana",
        "garrison:destination:ec-pinar-la-habana",
        "garrison:quantity:troops:add",
        "garrison:plan-move",
        "garrison:origin:santiago",
        "garrison:destination:ec-oriente-sierra",
        "garrison:quantity:troops:add",
        "garrison:plan-move",
    ];
    let mut game = start.game().unwrap();
    game.apply("government:garrison").unwrap();
    play(&mut game, &plan);
    assert!(game.observe().committed_steps.is_empty());
    let first = "garrison:activate:ec-pinar-la-habana:m26=1";
    let second = "garrison:activate:ec-oriente-sierra:m26=1";
    let assault = "garrison:assault:ec-oriente-sierra:m26=1";
    check_transport(
        &start,
        &[
            (&["government:garrison"], 0),
            (&[plan.as_slice(), &["garrison:commit-moves"]].concat(), 3),
            (&[first], 4),
            (&[second], 5),
            (&[assault], 6),
        ],
    );
    play(
        &mut game,
        &[
            "garrison:commit-moves",
            first,
            "transport",
            "transport:origin:havana",
            "transport:move:oriente:1",
            second,
            assault,
        ],
    );
    let steps = game.observe().committed_steps;
    let [
        GarrisonPaid {
            moves: Some(1..), ..
        },
        GarrisonMove(from_havana),
        GarrisonMove(from_santiago),
        GarrisonActivation(first),
        Transport(_),
        GarrisonActivation(second),
        GarrisonAssault(assault),
    ] = steps.as_slice()
    else {
        panic!("unexpected Garrison steps: {steps:?}");
    };
    assert_eq!(from_havana.origin, "havana");
    assert_eq!(from_santiago.origin, "santiago");
    assert_eq!(first.space, "ec-pinar-la-habana");
    assert_eq!(second.space, "ec-oriente-sierra");
    assert_eq!(assault.space, "ec-oriente-sierra");
}
