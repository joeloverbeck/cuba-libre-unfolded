//! #802: Carry Cash with March (R 3.3.2, 4.5.2, 2.3.5).
//! Expected results are worked by hand from the Living Rules, never taken from the game's own output.
use super::{
    any_role::{box_of, count, offered},
    cash_holders::cash_faults,
    m26_march::{SWEEP, board, playing},
    persistence::reseal,
    random_play::Match,
    session::act,
};
use cuba_libre_unfolded::{
    CashHolder, Faction, Kind, Observation, Space, Start, State, Token, reports::Reports,
    save::Session,
};

use Faction::*;
use Kind::*;
use State::*;

type Piece = (Faction, Kind, State);

fn holding(mut start: Start, space: &str, held: &[(Piece, u8)]) -> Start {
    let space = start.spaces.iter_mut().find(|s| s.id == space).unwrap();
    space.cash.extend(
        held.iter()
            .map(|&((faction, kind, state), cash)| CashHolder {
                faction,
                kind,
                state,
                cash,
            }),
    );
    start
}

fn space<'a>(played: &'a Match, id: &str) -> &'a Space {
    played
        .now()
        .spaces
        .iter()
        .find(|s| s.id == id)
        .expect("known space")
}

fn held_in(played: &Match, id: &str) -> Vec<(Faction, Kind, State, u8)> {
    let mut found: Vec<_> = space(played, id)
        .cash
        .iter()
        .map(|h| (h.faction, h.kind, h.state, h.cash))
        .collect();
    found.sort_by_key(|&(f, k, s, c)| (f.index(), k as u8, s as u8, c));
    found
}

fn assert_cash_clean(view: &Observation) {
    assert_eq!(cash_faults(view), Vec::<String>::new());
}

/// R 3.3.2 & R 4.5.2: 26July, Directorio and Syndicate can each March holders of Cash into
/// Cities, Provinces and Economic Centers (0 Resources for an EC), leaving no marker behind.
#[test]
fn each_insurgent_faction_marches_cash_holders_into_cities_provinces_and_ecs() {
    for (card, open_march, faction) in [
        (14, "march", M26),
        (26, "directorio:march", Directorio),
        (38, "syndicate:march", Syndicate),
    ] {
        let ug = (faction, Guerrilla, Underground);
        let ac = (faction, Guerrilla, Active);
        let start = board(
            &[card, 5],
            &[
                // La Habana borders Havana (City, Active Support, 0 cubes here),
                // Matanzas (Province, Neutral) and Pinar-La Habana EC (0 cost).
                ("la-habana", 0, &[(faction, Guerrilla, Underground, 3)]),
                ("havana", 2, &[]),
                ("matanzas", 0, &[]),
                ("ec-pinar-la-habana", 0, &[]),
            ],
        );
        let start = holding(start, "la-habana", &[(ug, 2), (ug, 1), (ug, 1)]);
        let mut played = playing(start);
        let before_res = played.now().resources[faction.index()];
        played.play(&[open_march]);

        // Group 1: 1 UG holding 2 Cash -> Pinar-La Habana EC (free, 0 cubes -> stays UG).
        played.play(&[
            "march:origin:la-habana",
            "march:destination:ec-pinar-la-habana",
            "march:quantity:0:cash:1:1",
            "march:quantity:0:cash:1:0",
            "march:group:1:0:cash:2:0",
        ]);
        // Group 2: 1 UG holding 1 Cash -> Havana (City, 1 Resource, 0 cubes -> stays UG).
        played.play(&[
            "march:origin:la-habana",
            "march:destination:havana",
            "march:quantity:0:cash:1:1",
            "march:group:1:0:cash:1:0",
        ]);
        // Group 3: remaining 1 UG holding 1 Cash -> Matanzas (Province, 1 Resource).
        played.play(&[
            "march:origin:la-habana",
            "march:destination:matanzas",
            "march:group:1:0:cash:1:0",
        ]);
        played.play(&["march:finish"]);

        assert_cash_clean(played.now());
        assert_eq!(
            played.now().resources[faction.index()],
            before_res - 2,
            "{faction:?}: 2 paid destinations + 1 free EC"
        );
        assert_eq!(held_in(&played, "la-habana"), vec![], "{faction:?}");
        assert_eq!(count(&played, "la-habana", ug), 0, "{faction:?}");
        assert_eq!(
            held_in(&played, "ec-pinar-la-habana"),
            vec![(faction, Guerrilla, Underground, 2)],
            "{faction:?}"
        );
        assert_eq!(
            held_in(&played, "havana"),
            vec![(faction, Guerrilla, Underground, 1)],
            "{faction:?}"
        );
        assert_eq!(
            held_in(&played, "matanzas"),
            vec![(faction, Guerrilla, Underground, 1)],
            "{faction:?}"
        );
        assert_eq!(count(&played, "havana", ac), 0, "{faction:?}");
    }
}

/// With Cash holders (including distinct stacks) and non-holders in the same space and face,
/// the player sees each and chooses how many of each move and who stays.
#[test]
fn with_holders_and_others_in_same_space_and_face_player_chooses_who_moves() {
    let ug = (M26, Guerrilla, Underground);
    let ac = (M26, Guerrilla, Active);
    // La Habana: 5 Underground (1 holding 2 Cash, 2 holding 1 Cash, 2 holding no Cash).
    let start = board(
        &[14, 5],
        &[
            ("la-habana", 0, &[(M26, Guerrilla, Underground, 5)]),
            ("matanzas", 0, &[]),
            ("havana", 2, &[(Government, Police, Ordinary, 3)]),
        ],
    );
    let start = holding(start, "la-habana", &[(ug, 2), (ug, 1), (ug, 1)]);
    let mut played = playing(start);
    played.play(&[
        "march",
        "march:origin:la-habana",
        "march:destination:matanzas",
    ]);

    // Initially all 5 UG (with 2, 1, 1 Cash) are selected; player sees distinct controls for
    // no Cash, holding 2 Cash and holding 1 Cash.
    let choices = &played.now().choices;
    assert!(
        choices.iter().any(|c| c.supported
            && c.action() == "march:quantity:0:1"
            && c.pick.as_deref() == Some("no Cash")),
        "{choices:#?}"
    );
    assert!(
        choices.iter().any(|c| c.supported
            && c.action() == "march:quantity:0:cash:2:0"
            && c.pick.as_deref() == Some("holding 2 Cash")),
        "{choices:#?}"
    );
    assert!(
        choices.iter().any(|c| c.supported
            && c.action() == "march:quantity:0:cash:1:1"
            && c.pick.as_deref() == Some("holding 1 Cash")),
        "{choices:#?}"
    );

    // Move ONLY 1 bare UG + the 2-Cash holder to Matanzas (leaving 1 bare + two 1-Cash holders).
    played.play(&[
        "march:quantity:0:1",
        "march:quantity:0:cash:1:1",
        "march:quantity:0:cash:1:0",
        "march:group:2:0:cash:2:0",
    ]);

    // Move ONLY one 1-Cash holder to Havana (3 Police + 1 = 4 > 3 in Support -> Activates!).
    played.play(&[
        "march:origin:la-habana",
        "march:destination:havana",
        "march:quantity:0:0",
        "march:quantity:0:cash:1:1",
        "march:group:1:0:cash:1:0",
    ]);
    played.play(&["march:finish"]);

    assert_cash_clean(played.now());
    // La Habana keeps 1 bare UG + 1 UG holding 1 Cash.
    assert_eq!(count(&played, "la-habana", ug), 2);
    assert_eq!(
        held_in(&played, "la-habana"),
        vec![(M26, Guerrilla, Underground, 1)]
    );
    // Matanzas receives 2 UG (1 bare + 1 holding 2 Cash).
    assert_eq!(count(&played, "matanzas", ug), 2);
    assert_eq!(
        held_in(&played, "matanzas"),
        vec![(M26, Guerrilla, Underground, 2)]
    );
    // Havana receives 1 Active Guerrilla holding 1 Cash.
    assert_eq!(count(&played, "havana", ug), 0);
    assert_eq!(count(&played, "havana", ac), 1);
    assert_eq!(
        held_in(&played, "havana"),
        vec![(M26, Guerrilla, Active, 1)]
    );
}

/// Worked position (R 2.3.5, 3.3.2, 4.5.2):
/// 1. Limited March of Cash holders from two origins into Oriente (Passive Support, 2 cubes):
///    - Sierra Maestra -> Oriente: 1 UG holding 2 Cash (1 + 2 = 3 <= 3 -> stays UG with 2 Cash).
///    - Camagüey Province -> Oriente: 2 UG (1 holding 1 Cash, 1 bare) (2 + 2 = 4 > 3 -> Activates!
///      Cash stays on its now-Active Guerrilla).
///    - Single Limited destination costs 1 Resource and records Limited Operation.
/// 2. March of two holders past the limit into an EC (2 Police + 2 UG = 4 > 3 -> Activates at
///    0 Resources, keeping each holder's stack separate: 2 Cash and 1 Cash on two Active Guerrillas).
#[test]
fn limited_march_of_holders_and_activation_past_the_limit_keep_cash_with_its_piece() {
    let ug = (M26, Guerrilla, Underground);
    let ac = (M26, Guerrilla, Active);

    // Part 1: Limited March (2nd Eligible after Government Sweep on card 1).
    let start = board(
        &[1, 2],
        &[
            ("sierra-maestra", -2, &[(M26, Guerrilla, Underground, 1)]),
            ("camaguey-province", -1, &[(M26, Guerrilla, Underground, 2)]),
            (
                "oriente",
                1,
                &[
                    (Government, Police, Ordinary, 1),
                    (Government, Troops, Ordinary, 1),
                ],
            ),
        ],
    );
    let start = holding(start, "sierra-maestra", &[(ug, 2)]);
    let start = holding(start, "camaguey-province", &[(ug, 1)]);
    let mut limited = playing(start);
    limited.play(&SWEEP);
    let before = limited.now().resources[M26.index()];
    limited.play(&[
        "march",
        "march:origin:sierra-maestra",
        "march:destination:oriente",
        "march:group:1:0:cash:2:0",
        "march:origin:camaguey-province",
        "march:destination:oriente",
        "march:group:2:0:cash:1:0",
        "march:finish",
    ]);
    assert_cash_clean(limited.now());
    assert_eq!(limited.now().resources[M26.index()], before - 1);
    assert_eq!(box_of(&limited, M26), Some("Limited Operation"));
    assert_eq!(count(&limited, "oriente", ug), 1);
    assert_eq!(count(&limited, "oriente", ac), 2);
    assert_eq!(
        held_in(&limited, "oriente"),
        vec![
            (M26, Guerrilla, Underground, 2),
            (M26, Guerrilla, Active, 1),
        ]
    );

    // Part 2: March into an EC past the limit of 3 Activates both holders and keeps stacks separate.
    let ec = "ec-oriente-sierra";
    let start_ec = board(
        &[14, 5],
        &[
            ("sierra-maestra", -2, &[(M26, Guerrilla, Underground, 2)]),
            (ec, 0, &[(Government, Police, Ordinary, 2)]),
        ],
    );
    let start_ec = holding(start_ec, "sierra-maestra", &[(ug, 2), (ug, 1)]);
    let mut activated = playing(start_ec);
    let before_ec = activated.now().resources[M26.index()];
    activated.play(&[
        "march",
        "march:origin:sierra-maestra",
        &format!("march:destination:{ec}"),
        "march:group:2:0:cash:2,1:0",
        "march:finish",
    ]);
    assert_cash_clean(activated.now());
    assert_eq!(activated.now().resources[M26.index()], before_ec);
    assert_eq!(count(&activated, ec, ug), 0);
    assert_eq!(count(&activated, ec, ac), 2);
    assert_eq!(
        held_in(&activated, ec),
        vec![(M26, Guerrilla, Active, 1), (M26, Guerrilla, Active, 2)]
    );
}

/// Several groups with Cash reach one destination (which already holds a marker), and every
/// marker and holder stack is counted right.
#[test]
fn several_groups_with_cash_reach_one_destination_and_markers_are_counted_right() {
    let ug = (Directorio, Guerrilla, Underground);
    let ac = (Directorio, Guerrilla, Active);
    let start = board(
        &[26, 5],
        &[
            ("matanzas", 0, &[(Directorio, Guerrilla, Underground, 1)]),
            ("la-habana", 0, &[(Directorio, Guerrilla, Underground, 1)]),
            ("las-villas", 0, &[(Directorio, Guerrilla, Active, 1)]),
        ],
    );
    let start = holding(start, "matanzas", &[(ug, 1)]);
    let start = holding(start, "la-habana", &[(ug, 2)]);
    let start = holding(start, "las-villas", &[(ac, 1)]);
    let mut played = playing(start);
    let before = played.now().resources[Directorio.index()];

    played.play(&[
        "directorio:march",
        "march:origin:la-habana",
        "march:destination:matanzas",
        "march:group:1:0:cash:2:0",
        "march:origin:las-villas",
        "march:destination:matanzas",
        "march:group:0:1:cash:0:1",
        "march:finish",
    ]);
    assert_cash_clean(played.now());
    assert_eq!(played.now().cash_available, 0);
    assert_eq!(played.now().resources[Directorio.index()], before - 1);
    assert_eq!(count(&played, "matanzas", ug), 2);
    assert_eq!(count(&played, "matanzas", ac), 1);
    assert_eq!(
        held_in(&played, "matanzas"),
        vec![
            (Directorio, Guerrilla, Underground, 1),
            (Directorio, Guerrilla, Underground, 2),
            (Directorio, Guerrilla, Active, 1),
        ]
    );
}

/// The preview (`ON COMMIT`), its `PieceLine` data, the committed March result and the
/// Action report all name the Cash that moves (including when a group Activates).
/// (`tabletop::discovery::a_free_rally_and_an_assassinated_cash_holder_are_drawn_as_they_changed`
/// checks the rendered `DONE` list against the board.)
#[test]
fn preview_result_and_action_report_name_the_cash_that_moves() {
    let ug = (M26, Guerrilla, Underground);
    let ac = (M26, Guerrilla, Active);
    let start = board(
        &[14, 5],
        &[
            (
                "sierra-maestra",
                -2,
                &[
                    (M26, Guerrilla, Underground, 2),
                    (M26, Guerrilla, Active, 1),
                ],
            ),
            (
                "oriente",
                1,
                &[
                    (Government, Police, Ordinary, 1),
                    (Government, Troops, Ordinary, 1),
                ],
            ),
            ("santiago", 0, &[]),
        ],
    );
    let start = holding(start, "sierra-maestra", &[(ug, 2), (ac, 1)]);
    let mut game = start.game().unwrap();
    let mut reports = Reports::new(&game.observe());
    let apply = |game: &mut cuba_libre_unfolded::Game, reports: &mut Reports, action: &str| {
        let seen = game.observe();
        let choice = seen
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} is not offered"));
        game.submit(choice.owner, seen.revision, &choice.id)
            .unwrap_or_else(|why| panic!("{action}: {why}"));
        reports.record_decision(&game.observe(), action);
    };

    apply(&mut game, &mut reports, "march");
    // Group 1: 1 UG holding 2 Cash + 1 bare UG -> Oriente (2 + 2 = 4 > 3 in Support -> 2 Active + 2 Cash).
    apply(&mut game, &mut reports, "march:origin:sierra-maestra");
    apply(&mut game, &mut reports, "march:destination:oriente");
    apply(&mut game, &mut reports, "march:quantity:1:cash:1:0");
    apply(&mut game, &mut reports, "march:group:2:0:cash:2:0");
    // Group 2: 1 AC holding 1 Cash -> Santiago (stays 1 Active + 1 Cash).
    apply(&mut game, &mut reports, "march:origin:sierra-maestra");
    apply(&mut game, &mut reports, "march:destination:santiago");
    apply(&mut game, &mut reports, "march:group:0:1:cash:0:1");

    let seen = game.observe();
    let finish = seen
        .choices
        .iter()
        .find(|c| c.action() == "march:finish")
        .unwrap();
    let preview = finish.preview.as_ref().unwrap();
    let items: Vec<&str> = preview.on_commit.iter().map(|i| i.text.as_str()).collect();
    assert!(
        items.contains(&"Sierra Maestra → Oriente · 2 Active + 2 Cash"),
        "{items:?}"
    );
    assert!(
        items.contains(&"Sierra Maestra → Santiago de Cuba · 1 Active + 1 Cash"),
        "{items:?}"
    );
    // Drawn PieceLine carries Token::Cash with its count beside the Guerrilla.
    let oriente_item = preview
        .on_commit
        .iter()
        .find(|i| i.text == "Sierra Maestra → Oriente · 2 Active + 2 Cash")
        .unwrap();
    let lines = oriente_item.piece_lines().expect("drawn March line");
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0]
            .pieces
            .iter()
            .any(|shown| shown.token == Token::Cash && shown.count == Some(2)),
        "{:?}",
        lines[0]
    );

    apply(&mut game, &mut reports, "march:finish");

    // Action report names both Cash-carrying moves.
    let report = reports.all().pop().expect("March report");
    let march_article = report
        .articles
        .iter()
        .find(|a| a.title == "March")
        .expect("March article");
    assert!(
        march_article
            .lines
            .iter()
            .any(|line| line == "Sierra Maestra → Oriente · 2 Active + 2 Cash"),
        "{:?}",
        march_article.lines
    );
    assert!(
        march_article
            .lines
            .iter()
            .any(|line| line == "Sierra Maestra → Santiago de Cuba · 1 Active + 1 Cash"),
        "{:?}",
        march_article.lines
    );
}

/// Both Underground and Active Guerrillas carrying Cash in one unactivated group: preview,
/// PieceLine and Action report carry each face's Cash beside its face.
#[test]
fn mixed_faces_both_carrying_cash_name_and_draw_each_face_s_cash() {
    let ug = (M26, Guerrilla, Underground);
    let ac = (M26, Guerrilla, Active);
    let start = board(
        &[14, 5],
        &[
            (
                "sierra-maestra",
                -2,
                &[
                    (M26, Guerrilla, Underground, 1),
                    (M26, Guerrilla, Active, 1),
                ],
            ),
            ("santiago", 0, &[]),
        ],
    );
    let start = holding(start, "sierra-maestra", &[(ug, 2), (ac, 1)]);
    let mut game = start.game().unwrap();
    let mut reports = Reports::new(&game.observe());
    let apply = |game: &mut cuba_libre_unfolded::Game, reports: &mut Reports, action: &str| {
        let seen = game.observe();
        let choice = seen
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} is not offered"));
        game.submit(choice.owner, seen.revision, &choice.id)
            .unwrap_or_else(|why| panic!("{action}: {why}"));
        reports.record_decision(&game.observe(), action);
    };

    for action in [
        "march",
        "march:origin:sierra-maestra",
        "march:destination:santiago",
        "march:group:1:1:cash:2:1",
    ] {
        apply(&mut game, &mut reports, action);
    }

    let seen = game.observe();
    let finish = seen
        .choices
        .iter()
        .find(|c| c.action() == "march:finish")
        .unwrap();
    let expected = "Sierra Maestra → Santiago de Cuba · 1 Underground + 2 Cash, 1 Active + 1 Cash";
    let item = finish
        .preview
        .as_ref()
        .unwrap()
        .on_commit
        .iter()
        .find(|i| i.text == expected)
        .unwrap_or_else(|| panic!("missing {expected:?}"));
    let lines = item.piece_lines().expect("drawn March line");
    assert_eq!(lines.len(), 1);
    let tokens: Vec<_> = lines[0].pieces.iter().map(|s| (s.token, s.count)).collect();
    assert_eq!(
        tokens,
        vec![
            (Token::Piece(M26, Guerrilla, Underground), Some(1)),
            (Token::Cash, Some(2)),
            (Token::Piece(M26, Guerrilla, Active), Some(1)),
            (Token::Cash, Some(1)),
        ]
    );

    apply(&mut game, &mut reports, "march:finish");
    let report = reports.all().pop().expect("March report");
    let march_article = report
        .articles
        .iter()
        .find(|a| a.title == "March")
        .expect("March article");
    assert!(
        march_article.lines.iter().any(|line| line == expected),
        "{:?}",
        march_article.lines
    );
    assert_eq!(
        game.observe()
            .spaces
            .iter()
            .find(|s| s.id == "santiago")
            .unwrap()
            .cash
            .len(),
        2
    );
}

/// Wave 1 (`march:resolve-plan`) carries Cash into a space holding 1 unmoved Guerrilla.
/// Wave 2 cannot move more than the 1 unmoved Guerrilla, shows the Cash holder with a
/// remedy to deselect first, and lets the unmoved Guerrilla leave carrying the Cash once
/// the bare selection is lowered.
#[test]
fn wave_two_caps_moved_guerrillas_and_lets_unmoved_guerrilla_carry_cash() {
    let ug = (M26, Guerrilla, Underground);
    let start = board(
        &[14, 5],
        &[
            ("santiago", 0, &[(M26, Guerrilla, Underground, 1)]),
            ("sierra-maestra", -2, &[(M26, Guerrilla, Underground, 1)]),
            ("oriente", 0, &[]),
        ],
    );
    let start = holding(start, "santiago", &[(ug, 2)]);
    let mut played = playing(start);

    // Wave 1: Santiago -> Sierra Maestra (1 UG holding 2 Cash).
    played.play(&[
        "march",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:1:0:cash:2:0",
        "march:resolve-plan",
    ]);
    assert_eq!(count(&played, "sierra-maestra", ug), 2);
    assert_eq!(
        held_in(&played, "sierra-maestra"),
        vec![(M26, Guerrilla, Underground, 2)]
    );

    // Wave 2: Sierra Maestra -> Oriente; only 1 of the 2 UG may move.
    played.play(&["march:origin:sierra-maestra", "march:destination:oriente"]);
    let add_cash = offered(&played, "march:quantity:0:cash:2:1");
    assert!(!add_cash.supported);
    assert_eq!(
        add_cash.remedies,
        ["Select one fewer Underground Guerrilla"]
    );

    // Deselect the bare UG, then select the 2-Cash holder and finish.
    played.play(&[
        "march:quantity:0:0",
        "march:quantity:0:cash:2:1",
        "march:group:1:0:cash:2:0",
        "march:finish",
    ]);
    assert_cash_clean(played.now());
    assert_eq!(count(&played, "sierra-maestra", ug), 1);
    assert_eq!(held_in(&played, "sierra-maestra"), vec![]);
    assert_eq!(count(&played, "oriente", ug), 1);
    assert_eq!(
        held_in(&played, "oriente"),
        vec![(M26, Guerrilla, Underground, 2)]
    );

    // Wave 2 edge cases:
    // (a) Unmovable face (remaining == 0 on Underground, remaining == 1 on Active):
    //     Wave 1 moves 1 Underground (holding 2 Cash) into Sierra Maestra which has 1 unmoved
    //     Active Guerrilla. Wave 2's origin explanation omits the unmovable Underground Cash,
    //     and Quantity emits zero `march:quantity:0:...` choices.
    let mut unmovable = playing(holding(
        board(
            &[14, 5],
            &[
                ("santiago", 0, &[(M26, Guerrilla, Underground, 1)]),
                ("sierra-maestra", -2, &[(M26, Guerrilla, Active, 1)]),
                ("oriente", 0, &[]),
            ],
        ),
        "santiago",
        &[(ug, 2)],
    ));
    unmovable.play(&[
        "march",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:1:0:cash:2:0",
        "march:resolve-plan",
    ]);
    let origin_row = offered(&unmovable, "march:origin:sierra-maestra");
    assert!(
        !origin_row.explanation.contains("Cash"),
        "unmovable face should not be advertised in origin_cash_note: {}",
        origin_row.explanation
    );
    unmovable.play(&["march:origin:sierra-maestra", "march:destination:oriente"]);
    let ug_rows: Vec<_> = unmovable
        .now()
        .choices
        .iter()
        .filter(|c| c.action().starts_with("march:quantity:0:"))
        .collect();
    assert!(
        ug_rows.is_empty(),
        "remaining == 0 on Underground must emit no Underground quantity rows: {ug_rows:?}"
    );
    assert!(offered(&unmovable, "march:group:0:1").supported);

    // (b) Bucket larger than remaining (remaining == 1, bare == 2 with zero Cash on the map;
    //     and remaining == 1, equal Cash holders == [1, 1]): never emits an impossible +1 row
    //     (amount == 2 > remaining == 1) with a dishonest remedy.
    let mut bare_cap = playing(board(
        &[14, 5],
        &[
            ("santiago", 0, &[(M26, Guerrilla, Underground, 1)]),
            ("sierra-maestra", -2, &[(M26, Guerrilla, Underground, 1)]),
            ("oriente", 0, &[]),
        ],
    ));
    bare_cap.play(&[
        "march",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:1:0",
        "march:resolve-plan",
        "march:origin:sierra-maestra",
        "march:destination:oriente",
    ]);
    assert!(
        !bare_cap
            .now()
            .choices
            .iter()
            .any(|c| c.action() == "march:quantity:0:2"),
        "must not offer impossible march:quantity:0:2 when remaining == 1"
    );

    let mut equal_cash_cap = playing(holding(
        holding(
            board(
                &[14, 5],
                &[
                    ("santiago", 0, &[(M26, Guerrilla, Underground, 1)]),
                    ("sierra-maestra", -2, &[(M26, Guerrilla, Underground, 1)]),
                    ("oriente", 0, &[]),
                ],
            ),
            "santiago",
            &[(ug, 1)],
        ),
        "sierra-maestra",
        &[(ug, 1)],
    ));
    equal_cash_cap.play(&[
        "march",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:1:0:cash:1:0",
        "march:resolve-plan",
        "march:origin:sierra-maestra",
        "march:destination:oriente",
    ]);
    assert!(
        !equal_cash_cap
            .now()
            .choices
            .iter()
            .any(|c| c.action() == "march:quantity:0:cash:1:2"),
        "must not offer impossible march:quantity:0:cash:1:2 when remaining == 1"
    );
}

/// Voluntary Cash transfers and Syndicate Profit Place/Close that touch a planned origin's
/// friendly Guerrillas clear only that origin's uncommitted plan (or open Quantity selection),
/// keeping other origins' plans intact, while transfers between other pieces leave plans untouched.
#[test]
fn cash_transfer_and_profit_clear_only_affected_origin_plan() {
    let ug = (M26, Guerrilla, Underground);
    let police = (Government, Police, Ordinary);
    let start = board(
        &[14, 5],
        &[
            (
                "havana",
                0,
                &[
                    (M26, Guerrilla, Underground, 2),
                    (Government, Police, Ordinary, 1),
                    (Government, Troops, Ordinary, 1),
                ],
            ),
            ("la-habana", 0, &[]),
            ("oriente", 0, &[(M26, Guerrilla, Underground, 1)]),
            ("ec-oriente-sierra", 0, &[]),
        ],
    );
    let start = holding(start, "havana", &[(police, 1)]);
    let mut played = playing(start);

    // Plan Oriente -> EC and open Quantity selection for Havana -> La Habana.
    played.play(&[
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:origin:havana",
        "march:destination:la-habana",
    ]);
    assert!(offered(&played, "march:group:2:0").supported);

    // Transfer between Government Police and Troops does NOT touch 26July's open Quantity selection.
    played.play(&["cash-transfer:havana:government:police:1:to:government:troops"]);
    assert!(offered(&played, "march:group:2:0").supported);

    // Transfer onto 26July Underground cancels Havana's open Quantity selection while keeping
    // Oriente -> EC intact as undo:0.
    played.play(&["cash-transfer:havana:government:troops:1:to:26july:underground"]);
    assert!(
        !played
            .now()
            .choices
            .iter()
            .any(|c| c.action().starts_with("march:group:")),
        "transfer onto origin Guerrilla must cancel open Quantity selection"
    );
    assert!(offered(&played, "march:undo:0").supported);
    assert!(offered(&played, "march:undo:0").label.contains("Oriente"));

    // Plan Havana -> La Habana with Cash, then transfer Cash back off 26July Underground:
    // drops ONLY Havana's planned group (undo:1) while preserving Oriente -> EC (undo:0).
    played.play(&[
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:2:0:cash:1:0",
    ]);
    assert!(offered(&played, "march:undo:1").supported);
    played.play(&["cash-transfer:havana:26july:underground:1:to:government:troops"]);
    assert!(offered(&played, "march:undo:0").supported);
    assert!(
        !played
            .now()
            .choices
            .iter()
            .any(|c| c.action() == "march:undo:1")
    );
    // Transfer back onto 26July, re-plan Havana -> La Habana with Cash, and finish.
    played.play(&[
        "cash-transfer:havana:government:troops:1:to:26july:underground",
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:2:0:cash:1:0",
        "march:finish",
    ]);
    assert_cash_clean(played.now());
    assert_eq!(count(&played, "ec-oriente-sierra", ug), 1);
    assert_eq!(count(&played, "la-habana", ug), 2);
    assert_eq!(
        held_in(&played, "la-habana"),
        vec![(M26, Guerrilla, Underground, 1)]
    );

    // Syndicate Profit Place on a planned Syndicate Guerrilla drops ONLY that origin's plan,
    // preserving a planned group from another origin (Oriente -> EC).
    let syn_ug = (Syndicate, Guerrilla, Underground);
    let syn_place_start = board(
        &[38, 5],
        &[
            (
                "havana",
                0,
                &[
                    (Syndicate, Guerrilla, Underground, 1),
                    (Syndicate, Casino, Open, 1),
                ],
            ),
            ("la-habana", 0, &[]),
            ("oriente", 0, &[(Syndicate, Guerrilla, Underground, 1)]),
            ("ec-oriente-sierra", 0, &[]),
        ],
    );
    let mut syn_place = playing(syn_place_start);
    syn_place.play(&[
        "syndicate:march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:1:0",
        "profit",
        "profit:place:havana:syndicate:underground",
        "profit:commit",
    ]);
    assert!(
        offered(&syn_place, "march:undo:0")
            .label
            .contains("Oriente")
    );
    assert!(
        !syn_place
            .now()
            .choices
            .iter()
            .any(|c| c.action() == "march:undo:1"),
        "Profit Place on Havana Syndicate Guerrilla must drop only Havana's plan"
    );
    syn_place.play(&[
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:1:0:cash:1:0",
        "march:finish",
    ]);
    assert_cash_clean(syn_place.now());
    assert_eq!(count(&syn_place, "ec-oriente-sierra", syn_ug), 1);
    assert_eq!(
        held_in(&syn_place, "la-habana"),
        vec![(Syndicate, Guerrilla, Underground, 1)]
    );

    // Syndicate Profit Close removing Cash from a planned Syndicate Guerrilla drops ONLY that
    // origin's plan, preserving Oriente -> EC, so Syndicate re-plans Havana as bare 1:0.
    let syn_close_start = holding(
        board(
            &[38, 5],
            &[
                (
                    "havana",
                    0,
                    &[
                        (Syndicate, Guerrilla, Underground, 1),
                        (Syndicate, Casino, Open, 1),
                    ],
                ),
                ("la-habana", 0, &[]),
                ("oriente", 0, &[(Syndicate, Guerrilla, Underground, 1)]),
                ("ec-oriente-sierra", 0, &[]),
            ],
        ),
        "havana",
        &[(syn_ug, 1)],
    );
    let mut syn = playing(syn_close_start);
    syn.play(&[
        "syndicate:march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:1:0:cash:1:0",
        "profit",
        "profit:side:close",
        "profit:close:havana:cash:underground:1:1",
        "profit:commit",
    ]);
    assert!(offered(&syn, "march:undo:0").label.contains("Oriente"));
    assert!(
        !syn.now()
            .choices
            .iter()
            .any(|c| c.action() == "march:undo:1"),
        "Profit Close on Havana Cash must drop only Havana's plan"
    );
    syn.play(&[
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:1:0",
        "march:finish",
    ]);
    assert_cash_clean(syn.now());
    assert_eq!(syn.now().cash_available, 4);
    assert_eq!(count(&syn, "ec-oriente-sierra", syn_ug), 1);
    assert_eq!(count(&syn, "la-habana", syn_ug), 1);
    assert_eq!(held_in(&syn, "la-habana"), vec![]);
}

/// Format 64 saves persist planned and moved March Cash identically across reopen, and
/// format 63 saves are cleanly refused leaving both files untouched (ADR 0003).
#[test]
fn march_cash_reopens_identically_and_format_63_save_is_refused() {
    let ug = (M26, Guerrilla, Underground);
    let start = board(
        &[14, 5],
        &[
            ("santiago", 0, &[(M26, Guerrilla, Underground, 2)]),
            ("sierra-maestra", -2, &[]),
        ],
    );
    let start = holding(start, "santiago", &[(ug, 2)]);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("march-cash.json");
    let mut play = Session::create_from(&path, start).unwrap();
    for action in [
        "march",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:quantity:0:0",
        "march:group:1:0:cash:2:0",
    ] {
        act(&mut play, action);
    }
    let planned = play.observe();
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), planned);

    act(&mut play, "march:finish");
    let ended = play.observe();
    drop(play);
    assert_eq!(Session::open(&path, None).unwrap().observe(), ended);

    let previous = unfolded_record_replacement::previous_path(&path);
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    record["identity"]["format"] = serde_json::json!("63");
    std::fs::write(&path, reseal(&record)).unwrap();
    let files = || [&path, &previous].map(|file| std::fs::read(file).unwrap());
    let before = files();
    let error = Session::open(&path, None).err().unwrap().to_string();
    assert!(
        error.contains("in format 63; this build reads format 64"),
        "{error}"
    );
    assert_eq!(files(), before);
}
