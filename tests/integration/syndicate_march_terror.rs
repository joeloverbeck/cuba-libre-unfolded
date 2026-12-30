//! Worked positions for Syndicate's March (R 3.3.2) and Terror (R 3.3.4) in every role,
//! with their Special Activities (Profit R 4.5.1, Muscle R 4.5.3, Bribe R 4.5.4; R 4.1)
//! and refusals when no Guerrilla qualifies (#798).
use cuba_libre_unfolded::{Faction, Game, Group, Kind, Refusal, SequenceBox, Start, State};

use crate::explore::choose;

/// A board on `card` (defaulting to card 40, *Ambassador Smith*, where Syndicate prints 1st)
/// with custom `guerrillas` added for Syndicate on top of standard set-up.
fn syndicate_start(card: u8, guerrillas: &[(&str, State, u8)]) -> Start {
    let mut start = Start::standard(1);
    if start.current_card != card {
        if let Some(pos) = start.draw_deck.iter().position(|c| *c == card) {
            start.draw_deck[pos] = start.current_card;
        }
        start.current_card = card;
    }
    for &(space_id, state, count) in guerrillas {
        let space = start
            .spaces
            .iter_mut()
            .find(|s| s.id == space_id)
            .expect("known space");
        space.pieces.push(Group {
            faction: Faction::Syndicate,
            kind: Kind::Guerrilla,
            state,
            count,
        });
    }
    start
}

fn guerrillas(game: &Game, space_id: &str, faction: Faction, state: State) -> u8 {
    game.observe()
        .spaces
        .iter()
        .find(|s| s.id == space_id)
        .unwrap()
        .pieces
        .iter()
        .filter(|g| g.piece() == (faction, Kind::Guerrilla, state))
        .map(|g| g.count)
        .sum()
}

fn cubes(game: &Game, space_id: &str, kind: Kind) -> u8 {
    game.observe()
        .spaces
        .iter()
        .find(|s| s.id == space_id)
        .unwrap()
        .pieces
        .iter()
        .filter(|g| g.faction == Faction::Government && g.kind == kind)
        .map(|g| g.count)
        .sum()
}

#[test]
fn syndicate_march_as_first_eligible_follows_r_3_3_2_and_refuses_without_guerrillas() {
    // Standard deployment has 0 Syndicate Guerrillas on the map: March is refused citing R 3.3.2.
    let no_guerrillas = syndicate_start(40, &[]).game().unwrap();
    let menu = no_guerrillas.observe();
    let march = menu
        .choices
        .iter()
        .find(|c| c.action() == "syndicate:march")
        .expect("syndicate:march row");
    assert!(!march.supported);
    assert_eq!(march.refusal, Some(Refusal::NoGuerrilla));
    assert!(
        march.explanation.contains("R 3.3.2"),
        "expected R 3.3.2 citation: {}",
        march.explanation
    );
    assert!(
        !march.explanation.contains("Not built yet"),
        "must not claim unbuilt: {}",
        march.explanation
    );

    // Worked position:
    // - 2 Underground Syndicate Guerrillas in La Habana (Neutral, adjacent to Havana with
    //   10 cubes at Active Support, Matanzas at Neutral, and Pinar-La Habana EC).
    // - Moving 1 Underground into Pinar-La Habana EC: 0 Resources, 0 cubes + 1 = 1 <= 3 -> stays Underground.
    // - Moving 1 Underground into Havana: 1 Resource, 10 cubes + 1 = 11 > 3 in Active Support -> Activates!
    // - 1 Underground Syndicate Guerrilla in Matanzas moves into Las Villas: 1 Resource, stays Underground.
    // Total cost: 2 Resources (15 -> 13). Moved Guerrillas cannot move a second time.
    let mut game = syndicate_start(
        40,
        &[
            ("la-habana", State::Underground, 2),
            ("matanzas", State::Underground, 1),
        ],
    )
    .game()
    .unwrap();
    choose(&mut game, "syndicate:march");
    choose(&mut game, "march:origin:la-habana");
    choose(&mut game, "march:destination:ec-pinar-la-habana");
    choose(&mut game, "march:quantity:0:1");
    choose(&mut game, "march:group:1:0");

    choose(&mut game, "march:origin:la-habana");
    choose(&mut game, "march:destination:havana");
    choose(&mut game, "march:group:1:0");

    choose(&mut game, "march:origin:matanzas");
    choose(&mut game, "march:destination:las-villas");
    choose(&mut game, "march:group:1:0");

    // Resolve first wave before checking that moved Guerrillas cannot move again.
    choose(&mut game, "march:resolve-plan");
    let mid = game.observe();
    assert_eq!(mid.resources[Faction::Syndicate.index()], 13);
    assert_eq!(
        guerrillas(
            &game,
            "ec-pinar-la-habana",
            Faction::Syndicate,
            State::Underground
        ),
        1
    );
    assert_eq!(
        guerrillas(&game, "havana", Faction::Syndicate, State::Active),
        1
    );
    assert_eq!(
        guerrillas(&game, "las-villas", Faction::Syndicate, State::Underground),
        1
    );
    // No Syndicate Guerrilla has a move left.
    assert!(
        !mid.choices
            .iter()
            .any(|c| c.supported && c.action().starts_with("march:origin:"))
    );

    choose(&mut game, "march:finish");
    let after = game.observe();
    assert_eq!(
        after.eligibility.syndicate_box,
        Some(SequenceBox::OperationOnly)
    );
}

#[test]
fn syndicate_march_with_profit_muscle_and_bribe_and_all_roles() {
    // 1. Profit (Close) before March funds a 0-Resource March into a City/Province,
    //    and Profit (Place Cash) works after moving into an open-Casino space.
    let mut profit_close = syndicate_start(40, &[("havana", State::Underground, 1)]);
    profit_close.resources[Faction::Syndicate.index()] = 0;
    let mut game = profit_close.game().unwrap();
    choose(&mut game, "syndicate:march");
    // Cannot finish without funding, but Profit Close (+3) is open!
    choose(&mut game, "profit");
    choose(&mut game, "profit:close:havana:casino:1");
    choose(&mut game, "profit:commit");
    assert_eq!(game.observe().resources[Faction::Syndicate.index()], 3);
    choose(&mut game, "march:origin:havana");
    choose(&mut game, "march:destination:la-habana");
    choose(&mut game, "march:group:1:0");
    choose(&mut game, "march:finish");
    let after = game.observe();
    assert_eq!(after.resources[Faction::Syndicate.index()], 2);
    assert_eq!(
        after.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );

    // 2. Muscle moves 2 Troops into Pinar-La Habana EC before March, making 2 Troops + 2 Guerrillas = 4 > 3
    //    so the moving Syndicate Guerrillas Activate on arrival in the EC (R 3.3.2, 4.5.3)!
    let mut muscle_game = syndicate_start(40, &[("la-habana", State::Underground, 2)])
        .game()
        .unwrap();
    choose(&mut muscle_game, "syndicate:march");
    choose(&mut muscle_game, "muscle");
    choose(&mut muscle_game, "muscle:to:ec-pinar-la-habana");
    choose(&mut muscle_game, "muscle:take:havana:2");
    choose(&mut muscle_game, "muscle:commit");
    assert_eq!(cubes(&muscle_game, "ec-pinar-la-habana", Kind::Troops), 2);
    choose(&mut muscle_game, "march:origin:la-habana");
    choose(&mut muscle_game, "march:destination:ec-pinar-la-habana");
    choose(&mut muscle_game, "march:group:2:0");
    choose(&mut muscle_game, "march:finish");
    assert_eq!(
        guerrillas(
            &muscle_game,
            "ec-pinar-la-habana",
            Faction::Syndicate,
            State::Active
        ),
        2
    );
    assert_eq!(
        muscle_game.observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );

    // 3. Bribe after first wave of March removes/flips a moved Syndicate Guerrilla without
    //    panicking or granting a second move, and costs 3 Resources (R 4.5.4).
    let mut bribe_game = syndicate_start(
        40,
        &[
            ("la-habana", State::Underground, 2),
            ("matanzas", State::Underground, 1),
        ],
    )
    .game()
    .unwrap();
    choose(&mut bribe_game, "syndicate:march");
    choose(&mut bribe_game, "march:origin:la-habana");
    choose(&mut bribe_game, "march:destination:matanzas");
    choose(&mut bribe_game, "march:group:2:0");
    choose(&mut bribe_game, "march:resolve-plan");
    // Matanzas now has 3 Underground Syndicate Guerrillas (2 moved, 1 unmoved).
    // Bribe removes 1 Underground and flips 1 Underground -> Active in Matanzas.
    choose(&mut bribe_game, "bribe");
    choose(
        &mut bribe_game,
        "bribe:remove:matanzas:syndicate-underground",
    );
    choose(&mut bribe_game, "bribe:flip:matanzas:syndicate-underground");
    choose(&mut bribe_game, "bribe:commit");
    // Remaining in Matanzas: 1 Underground (unmoved!) and 1 Active (moved!).
    // The 1 unmoved Underground can still March, the moved Active cannot.
    choose(&mut bribe_game, "march:origin:matanzas");
    choose(&mut bribe_game, "march:destination:las-villas");
    let qty_view = bribe_game.observe();
    assert!(
        qty_view
            .choices
            .iter()
            .any(|c| c.supported && c.action() == "march:group:1:0"),
        "the 1 unmoved Underground Guerrilla should be movable"
    );
    choose(&mut bribe_game, "march:group:1:0");
    choose(&mut bribe_game, "march:finish");
    assert_eq!(
        bribe_game.observe().resources[Faction::Syndicate.index()],
        10
    ); // 15 - 1 - 3 - 1
    assert_eq!(
        bribe_game.observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );

    // 4. 2nd Eligible after Event (card 17: 26July shaded Event, DR & Govt pass):
    //    ordinary March + Profit Place Cash records OperationAfterEvent.
    let mut after_event = syndicate_start(17, &[("la-habana", State::Underground, 1)])
        .game()
        .unwrap();
    for action in [
        "event:shaded",
        "resolve-shaded",
        "directorio:pass",
        "government:pass",
        "syndicate:march",
        "march:origin:la-habana",
        "march:destination:havana",
        "march:group:1:0",
        "march:resolve-plan",
        "profit",
        "profit:place:havana:syndicate:active",
        "profit:commit",
        "march:finish",
    ] {
        choose(&mut after_event, action);
    }
    assert_eq!(
        after_event.observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationAfterEvent)
    );

    // 5. Limited March after Operation Only AND after Operation + Special Activity:
    //    one final destination only, no Special Activity allowed (R 2.3.5).
    for (setup, expected_box) in [
        (
            &[
                "rally",
                "paid-rally:sierra-maestra:place:1",
                "paid-rally:finish",
                "directorio:pass",
                "government:pass",
            ][..],
            SequenceBox::LimitedOperation,
        ),
        (
            &[
                "rally",
                "infiltrate",
                "infiltrate:santiago:remove",
                "paid-rally:sierra-maestra:place:1",
                "paid-rally:finish",
                "directorio:pass",
                "government:pass",
            ][..],
            SequenceBox::LimitedOperationOrEvent,
        ),
    ] {
        let mut limited = syndicate_start(
            17,
            &[
                ("la-habana", State::Underground, 1),
                ("las-villas", State::Underground, 1),
                ("matanzas", State::Underground, 1),
            ],
        )
        .game()
        .unwrap();
        for action in setup {
            choose(&mut limited, action);
        }
        choose(&mut limited, "syndicate:march");
        let open = limited.observe();
        for sa in ["profit", "muscle", "bribe"] {
            let row = open
                .choices
                .iter()
                .find(|c| c.action() == sa)
                .unwrap_or_else(|| panic!("Limited March should list refused {sa}"));
            assert!(!row.supported, "Limited March must refuse {sa}");
        }
        // Plan 1 group from La Habana -> Matanzas; Matanzas itself can no longer originate
        // a move (no other destination allowed), while Las Villas can ONLY march to Matanzas!
        choose(&mut limited, "march:origin:la-habana");
        choose(&mut limited, "march:destination:matanzas");
        choose(&mut limited, "march:group:1:0");
        let after_first = limited.observe();
        assert!(
            !after_first
                .choices
                .iter()
                .any(|c| c.supported && c.action() == "march:origin:matanzas"),
            "Limited March must not offer origins that cannot reach the single destination"
        );
        choose(&mut limited, "march:origin:las-villas");
        let dests: Vec<String> = limited
            .observe()
            .choices
            .iter()
            .filter(|c| c.supported && c.action().starts_with("march:destination:"))
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(
            dests,
            vec!["march:destination:matanzas"],
            "Limited March allows only one final destination"
        );
        choose(&mut limited, "march:cancel-selection");
        choose(&mut limited, "march:finish");
        assert_eq!(
            limited.observe().eligibility.syndicate_box,
            Some(expected_box)
        );
    }
}

#[test]
fn syndicate_terror_follows_r_3_3_4_and_refuses_without_qualifying_guerrillas() {
    // 1. Standard deployment has 0 Syndicate Guerrillas: Terror is refused with NoGuerrilla citing R 3.3.4.
    let no_guerrillas = syndicate_start(40, &[]).game().unwrap();
    let menu = no_guerrillas.observe();
    let terror = menu
        .choices
        .iter()
        .find(|c| c.action() == "syndicate:terror")
        .expect("syndicate:terror row");
    assert!(!terror.supported);
    assert_eq!(terror.refusal, Some(Refusal::NoGuerrilla));
    assert!(
        terror.explanation.contains("R 3.3.4"),
        "expected R 3.3.4 citation: {}",
        terror.explanation
    );
    assert!(!terror.explanation.contains("Not built yet"));

    // 2. Active Syndicate Guerrilla only:
    //    - Limited Terror is refused with NoSpace (R 2.3.4–5, 3.3.4; no Special Activity).
    let mut limited_active = syndicate_start(17, &[("ec-pinar-la-habana", State::Active, 1)])
        .game()
        .unwrap();
    for action in [
        "rally",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
        "directorio:pass",
        "government:pass",
    ] {
        choose(&mut limited_active, action);
    }
    let lim_view = limited_active.observe();
    let lim_terror = lim_view
        .choices
        .iter()
        .find(|c| c.action() == "syndicate:terror")
        .unwrap();
    assert!(!lim_terror.supported);
    assert_eq!(lim_terror.refusal, Some(Refusal::NoSpace));
    assert!(lim_terror.rule.contains("3.3.4"));

    //    - Ordinary Terror IS supported because Bribe can flip the Active Guerrilla Underground
    //      immediately before Terror (R 4.1, 4.5.4)! In an EC at balance 3, Bribe costs 3 + 0 = 3.
    let mut early_bribe_start = syndicate_start(40, &[("ec-pinar-la-habana", State::Active, 1)]);
    early_bribe_start.resources[Faction::Syndicate.index()] = 3;
    let mut early_bribe = early_bribe_start.game().unwrap();
    choose(&mut early_bribe, "syndicate:terror");
    let opened = early_bribe.observe();
    let remove = opened
        .choices
        .iter()
        .find(|c| c.action() == "remove")
        .unwrap();
    assert!(!remove.supported);
    assert_eq!(remove.remedies, ["Bribe a Guerrilla Underground first"]);
    choose(&mut early_bribe, "bribe");
    choose(
        &mut early_bribe,
        "bribe:flip:ec-pinar-la-habana:syndicate-active",
    );
    choose(&mut early_bribe, "bribe:commit");
    assert_eq!(
        early_bribe.observe().resources[Faction::Syndicate.index()],
        0
    );
    // Now EC Terror is free (0 Resources) and Sabotages the EC!
    choose(&mut early_bribe, "terror:ec-pinar-la-habana");
    choose(&mut early_bribe, "terror:finish");
    let ec = early_bribe
        .observe()
        .spaces
        .into_iter()
        .find(|s| s.id == "ec-pinar-la-habana")
        .unwrap();
    assert!(ec.sabotage);
    assert_eq!(
        guerrillas(
            &early_bribe,
            "ec-pinar-la-habana",
            Faction::Syndicate,
            State::Active
        ),
        1
    );
    assert_eq!(
        early_bribe.observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );

    // 3. Worked position across Support City, Opposition Province, and Economic Center:
    //    - Havana (Active Support +2): costs 1, +1 Terror marker, shifts toward Neutral (+2 -> +1).
    //    - Oriente (Passive Opposition -1): costs 1, +1 Terror marker, shifts toward Neutral (-1 -> 0).
    //    - Pinar-La Habana EC: costs 0, Sabotage placed.
    let mut game = syndicate_start(
        40,
        &[
            ("havana", State::Underground, 1),
            ("oriente", State::Underground, 1),
            ("ec-pinar-la-habana", State::Underground, 1),
        ],
    )
    .game()
    .unwrap();
    choose(&mut game, "syndicate:terror");
    let open = game.observe();
    // Syndicate has only one shift direction (toward Neutral), never :opposition / :neutral.
    assert!(
        !open
            .choices
            .iter()
            .any(|c| c.action().ends_with(":opposition") || c.action().ends_with(":neutral"))
    );
    choose(&mut game, "terror:havana");
    choose(&mut game, "terror:oriente");
    choose(&mut game, "terror:ec-pinar-la-habana");
    choose(&mut game, "terror:finish");
    let after = game.observe();
    assert_eq!(after.resources[Faction::Syndicate.index()], 13); // 15 - 1 - 1 - 0
    let space = |id: &str| after.spaces.iter().find(|s| s.id == id).unwrap();
    assert_eq!((space("havana").support, space("havana").terror), (1, 1));
    assert_eq!((space("oriente").support, space("oriente").terror), (0, 1));
    assert!(space("ec-pinar-la-habana").sabotage);
    assert_eq!(space("ec-pinar-la-habana").terror, 0);
    assert_eq!(
        guerrillas(&game, "havana", Faction::Syndicate, State::Active),
        1
    );
    assert_eq!(
        guerrillas(&game, "oriente", Faction::Syndicate, State::Active),
        1
    );
    assert_eq!(
        guerrillas(
            &game,
            "ec-pinar-la-habana",
            Faction::Syndicate,
            State::Active
        ),
        1
    );
    assert_eq!(
        after.eligibility.syndicate_box,
        Some(SequenceBox::OperationOnly)
    );
}

#[test]
fn syndicate_terror_allows_bribe_only_not_profit_or_muscle_in_all_roles() {
    // Action menu previews state exact accompanying Operations (R 4.5.1, 4.5.3, 4.5.4).
    let menu = syndicate_start(40, &[("havana", State::Underground, 1)])
        .game()
        .unwrap()
        .observe();
    let remedy = |act: &str| {
        menu.choices
            .iter()
            .find(|c| c.action() == act)
            .unwrap()
            .remedies
            .clone()
    };
    assert_eq!(
        remedy("syndicate:profit"),
        ["Choose Rally, March or Construct"]
    );
    assert_eq!(
        remedy("syndicate:muscle"),
        ["Choose Rally, March or Construct"]
    );
    assert_eq!(
        remedy("syndicate:bribe"),
        ["Choose Rally, March, Terror or Construct"]
    );

    // 1. 1st Eligible Terror: Bribe offered; Profit & Muscle absent and rejected.
    let mut game = syndicate_start(40, &[("havana", State::Underground, 1)])
        .game()
        .unwrap();
    choose(&mut game, "syndicate:terror");
    let open = game.observe();
    assert!(open.profit.is_none(), "Profit must not appear in Terror");
    assert!(open.muscle.is_none(), "Muscle must not appear in Terror");
    assert!(open.bribe.is_some(), "Bribe must appear in Terror");
    assert!(
        open.choices
            .iter()
            .any(|c| c.supported && c.action() == "bribe")
    );
    assert!(!open.choices.iter().any(|c| c.action() == "profit"));
    assert!(!open.choices.iter().any(|c| c.action() == "muscle"));
    // Voluntary piece management keeps the sole Underground Guerrilla until Terror resolves.
    choose(&mut game, "remove");
    let rm_view = game.observe();
    let ret = rm_view
        .choices
        .iter()
        .find(|c| c.action() == "remove:havana:underground:1")
        .unwrap();
    assert!(
        !ret.supported,
        "must keep last Underground Guerrilla for Terror"
    );
    choose(&mut game, "done-removal");
    choose(&mut game, "terror:havana");
    choose(&mut game, "bribe");
    choose(&mut game, "bribe:remove:havana:police");
    choose(&mut game, "bribe:commit");
    choose(&mut game, "terror:finish");
    assert_eq!(game.observe().resources[Faction::Syndicate.index()], 11); // 15 - 1 - 3
    assert_eq!(
        game.observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );

    // 2. 2nd Eligible after Event: Terror + Bribe records OperationAfterEvent.
    let mut after_event = syndicate_start(17, &[("havana", State::Underground, 1)])
        .game()
        .unwrap();
    for action in [
        "event:shaded",
        "resolve-shaded",
        "directorio:pass",
        "government:pass",
        "syndicate:terror",
        "bribe",
        "bribe:remove:havana:police",
        "bribe:commit",
        "terror:havana",
        "terror:finish",
    ] {
        choose(&mut after_event, action);
    }
    assert_eq!(
        after_event.observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationAfterEvent)
    );

    // 3. Limited Terror after Op Only and after Op+SA: 1 space only, Bribe refused, no Profit/Muscle.
    for (setup, expected_box) in [
        (
            &[
                "rally",
                "paid-rally:sierra-maestra:place:1",
                "paid-rally:finish",
                "directorio:pass",
                "government:pass",
            ][..],
            SequenceBox::LimitedOperation,
        ),
        (
            &[
                "rally",
                "infiltrate",
                "infiltrate:santiago:remove",
                "paid-rally:sierra-maestra:place:1",
                "paid-rally:finish",
                "directorio:pass",
                "government:pass",
            ][..],
            SequenceBox::LimitedOperationOrEvent,
        ),
    ] {
        let mut limited = syndicate_start(
            17,
            &[
                ("havana", State::Underground, 1),
                ("oriente", State::Underground, 1),
            ],
        )
        .game()
        .unwrap();
        for action in setup {
            choose(&mut limited, action);
        }
        choose(&mut limited, "syndicate:terror");
        let open = limited.observe();
        assert!(!open.choices.iter().any(|c| c.action() == "profit"));
        assert!(!open.choices.iter().any(|c| c.action() == "muscle"));
        let bribe = open
            .choices
            .iter()
            .find(|c| c.action() == "bribe")
            .expect("Limited Terror lists refused Bribe");
        assert!(!bribe.supported);
        choose(&mut limited, "terror:havana");
        let second = limited
            .observe()
            .choices
            .into_iter()
            .find(|c| c.action() == "terror:oriente")
            .unwrap();
        assert!(!second.supported, "Limited Terror takes 1 space only");
        choose(&mut limited, "terror:finish");
        assert_eq!(
            limited.observe().eligibility.syndicate_box,
            Some(expected_box)
        );
    }
}

#[test]
fn reports_seat_briefs_and_faction_seat_cover_syndicate_march_and_terror() {
    use cuba_libre_unfolded::{
        faction_seats::{Brief, Host, Table},
        reports::Report,
        save::{Proclamation, Session},
    };
    use serde_json::json;
    use std::time::Instant;

    struct LiveTable {
        session: Session,
    }
    impl Table for LiveTable {
        fn game(&self) -> &Game {
            self.session.game()
        }
        fn reports(&self) -> Vec<Report> {
            self.session.reports()
        }
        fn proclamations(&self) -> &[Proclamation] {
            self.session.proclamations()
        }
        fn settled(&self) -> bool {
            true
        }
        fn commit(&mut self, owner: Faction, revision: u64, id: &str) -> Result<(), String> {
            self.session
                .submit(owner, revision, id)
                .map_err(|e| e.to_string())
        }
        fn publish(&mut self, _: Faction, _: u64, _: u8, _: &str) -> Result<(), String> {
            unreachable!()
        }
    }

    // 1. Seat brief describes both March and Terror as played in every role.
    let brief = Brief::of(
        &syndicate_start(40, &[("havana", State::Underground, 1)])
            .game()
            .unwrap()
            .observe(),
        Faction::Syndicate,
    );
    for (name, rule) in [("March", "R 3.3.2"), ("Terror", "R 3.3.4")] {
        let op = brief
            .operations
            .iter()
            .find(|o| o.name == name)
            .unwrap_or_else(|| panic!("Syndicate brief missing {name}"));
        assert_eq!(op.rule, rule);
        assert!(
            op.played
                .contains("on any card as 1st Eligible, as 2nd Eligible after the Event or as a Limited Operation after an Operation"),
            "{name}: {}",
            op.played
        );
    }

    // 2. A faction seat plays Syndicate's March + Profit and gets an Action report describing both.
    let dir = tempfile::tempdir().unwrap();
    let march_path = dir.path().join("march.json");
    let mut march_table = LiveTable {
        session: Session::create_from(
            &march_path,
            syndicate_start(40, &[("la-habana", State::Underground, 1)]),
        )
        .unwrap(),
    };
    let mut host = Host::new();
    let now = Instant::now();
    let player = crate::seated::seat(&mut host, Faction::Syndicate, 1usize, &mut march_table, now);
    for action in [
        "syndicate:march",
        "march:origin:la-habana",
        "march:destination:havana",
        "march:group:1:0",
        "march:resolve-plan",
        "profit",
        "profit:place:havana:syndicate:active",
        "profit:commit",
        "march:finish",
    ] {
        let rev = march_table.game().observe().revision;
        let req = json!({
            "op": "choose",
            "player": player,
            "revision": rev,
            "id": format!("{rev}:{action}")
        });
        let ans = host.receive(&req.to_string(), 1, &mut march_table, now);
        assert_eq!(ans[0].1["status"], "applied", "{action}: {:?}", ans);
    }
    let march_reports = march_table.session.reports();
    let last_march = march_reports.last().expect("March report");
    assert!(
        last_march.headline.contains("Syndicate executes March"),
        "headline: {}",
        last_march.headline
    );
    let march_body = last_march
        .articles
        .iter()
        .flat_map(|a| a.lines.iter())
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(march_body.contains("La Habana"), "body: {march_body}");
    assert!(march_body.contains("Havana"), "body: {march_body}");
    assert!(
        last_march.articles.iter().any(|a| a.title == "Profit"),
        "articles: {:?}",
        last_march.articles
    );

    // 3. A faction seat plays Syndicate's Terror + Bribe, gets an Action report, and exact save replay works.
    let terror_path = dir.path().join("terror.json");
    let mut terror_table = LiveTable {
        session: Session::create_from(
            &terror_path,
            syndicate_start(40, &[("ec-pinar-la-habana", State::Active, 1)]),
        )
        .unwrap(),
    };
    let mut host = Host::new();
    let player = crate::seated::seat(
        &mut host,
        Faction::Syndicate,
        2usize,
        &mut terror_table,
        now,
    );
    for action in [
        "syndicate:terror",
        "bribe",
        "bribe:flip:ec-pinar-la-habana:syndicate-active",
        "bribe:commit",
        "terror:ec-pinar-la-habana",
        "terror:finish",
    ] {
        let rev = terror_table.game().observe().revision;
        let req = json!({
            "op": "choose",
            "player": player,
            "revision": rev,
            "id": format!("{rev}:{action}")
        });
        let ans = host.receive(&req.to_string(), 2, &mut terror_table, now);
        assert_eq!(ans[0].1["status"], "applied", "{action}: {:?}", ans);
    }
    let terror_reports = terror_table.session.reports();
    let last_terror = terror_reports.last().expect("Terror report");
    assert!(
        last_terror.headline.contains("Syndicate executes Terror"),
        "headline: {}",
        last_terror.headline
    );
    let terror_body = last_terror
        .articles
        .iter()
        .flat_map(|a| a.lines.iter())
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        last_terror
            .articles
            .iter()
            .any(|a| a.title.starts_with("Bribe in ")),
        "articles: {:?}",
        last_terror.articles
    );
    assert!(terror_body.contains("Sabotage"), "body: {terror_body}");
    // Reopen save by exact replay and verify identical observation.
    let expected = terror_table.game().observe();
    drop(terror_table);
    let reopened = Session::open(&terror_path, None).unwrap();
    assert_eq!(reopened.observe(), expected);
}

#[test]
fn format_60_save_is_refused_and_files_stay_byte_for_byte_intact() {
    use crate::persistence::{record, reseal};
    use cuba_libre_unfolded::save::Session;
    use std::fs;
    use unfolded_record_replacement::previous_path;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("format60.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    let view = session.observe();
    session
        .submit(
            view.owner,
            view.revision,
            &format!("{}:pass", view.revision),
        )
        .unwrap();
    drop(session);

    // Rewrite envelope format from "61" to "60" with a valid checksum.
    let mut main_rec = record(&path);
    main_rec["identity"]["format"] = serde_json::json!("60");
    let main_bytes = reseal(&main_rec);
    fs::write(&path, &main_bytes).unwrap();
    let prev = previous_path(&path);
    let prev_bytes = fs::read(&prev).unwrap();

    let err = Session::open(&path, None)
        .err()
        .expect("format 60 save must be refused")
        .to_string();
    assert!(
        err.contains("in format 60; this build reads format 61"),
        "unexpected error: {err}"
    );
    assert_eq!(fs::read(&path).unwrap(), main_bytes);
    assert_eq!(fs::read(&prev).unwrap(), prev_bytes);
}

#[test]
fn simultaneous_opposite_bribe_flips_preserve_moved_guerrilla_identity() {
    // Matanzas starts with 1 unmoved Underground Syndicate Guerrilla.
    // La Habana starts with 1 Active Syndicate Guerrilla, which marches into Matanzas in wave 1.
    // After wave 1, Matanzas holds 1 unmoved Underground + 1 moved Active.
    let mut game = syndicate_start(
        40,
        &[
            ("la-habana", State::Active, 1),
            ("matanzas", State::Underground, 1),
        ],
    )
    .game()
    .unwrap();
    choose(&mut game, "syndicate:march");
    choose(&mut game, "march:origin:la-habana");
    choose(&mut game, "march:destination:matanzas");
    choose(&mut game, "march:group:0:1");
    choose(&mut game, "march:resolve-plan");

    // Bribe flips BOTH Syndicate Guerrillas in Matanzas at the same moment:
    //   - unmoved Underground -> unmoved Active
    //   - moved Active -> moved Underground
    choose(&mut game, "bribe");
    choose(&mut game, "bribe:flip:matanzas:syndicate-underground");
    choose(&mut game, "bribe:flip:matanzas:syndicate-active");
    choose(&mut game, "bribe:commit");

    // Matanzas still has 1 Underground and 1 Active, but ONLY the newly-Active Guerrilla
    // is unmoved (R 3.3.2). The moved Underground Guerrilla must NOT be allowed to move again.
    choose(&mut game, "march:origin:matanzas");
    choose(&mut game, "march:destination:las-villas");
    let view = game.observe();
    let supported_groups: Vec<&str> = view
        .choices
        .iter()
        .filter(|c| c.supported && c.action().starts_with("march:group:"))
        .map(|c| c.action())
        .collect();
    assert_eq!(
        supported_groups,
        vec!["march:group:0:1"],
        "only the 1 unmoved Active Guerrilla may move, not the moved Underground one"
    );
    choose(&mut game, "march:group:0:1");
    choose(&mut game, "march:finish");
    assert_eq!(
        guerrillas(&game, "matanzas", Faction::Syndicate, State::Underground),
        1
    );
    assert_eq!(
        guerrillas(&game, "las-villas", Faction::Syndicate, State::Active),
        1
    );
}

#[test]
fn syndicate_march_and_terror_finish_ask_other_cash_owners_before_recording() {
    use cuba_libre_unfolded::CashHolder;

    // 1. March + Profit placing Cash under Government's Police cube in Havana:
    //    Finish March must ask Government once (`cash_ask`) before recording March.
    let mut march_game = syndicate_start(40, &[("la-habana", State::Underground, 1)])
        .game()
        .unwrap();
    for action in [
        "syndicate:march",
        "march:origin:la-habana",
        "march:destination:havana",
        "march:group:1:0",
        "march:resolve-plan",
        "profit",
        "profit:place:havana:government:police",
        "profit:commit",
    ] {
        choose(&mut march_game, action);
    }
    let before_finish = march_game.observe();
    let finish_row = before_finish
        .choices
        .iter()
        .find(|c| c.action() == "march:finish")
        .unwrap();
    assert!(
        finish_row.explanation.contains("Cash"),
        "march:finish should note that other Cash owners will be asked: {}",
        finish_row.explanation
    );
    choose(&mut march_game, "march:finish");
    let asked = march_game.observe();
    assert_eq!(asked.cash_ask, Some(Faction::Government));
    assert_eq!(asked.owner, Faction::Government);
    assert_eq!(asked.eligibility.syndicate_box, None);
    choose(&mut march_game, "keep-cash");
    let recorded = march_game.observe();
    assert_eq!(recorded.cash_ask, None);
    assert_eq!(
        recorded.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );

    // 2. Terror with Government already holding Cash in Havana:
    //    Finish Terror must ask Government once (`cash_ask`) before recording Terror.
    let mut terror_start = syndicate_start(40, &[("havana", State::Underground, 1)]);
    terror_start
        .spaces
        .iter_mut()
        .find(|s| s.id == "havana")
        .unwrap()
        .cash
        .push(CashHolder {
            faction: Faction::Government,
            kind: Kind::Police,
            state: State::Ordinary,
            cash: 1,
        });
    let mut terror_game = terror_start.game().unwrap();
    choose(&mut terror_game, "syndicate:terror");
    choose(&mut terror_game, "terror:havana");
    let before_terror_finish = terror_game.observe();
    let terror_finish = before_terror_finish
        .choices
        .iter()
        .find(|c| c.action() == "terror:finish")
        .unwrap();
    assert!(
        terror_finish.explanation.contains("Cash"),
        "terror:finish should note that other Cash owners will be asked: {}",
        terror_finish.explanation
    );
    choose(&mut terror_game, "terror:finish");
    let asked = terror_game.observe();
    assert_eq!(asked.cash_ask, Some(Faction::Government));
    assert_eq!(asked.owner, Faction::Government);
    assert_eq!(asked.eligibility.syndicate_box, None);
    choose(&mut terror_game, "keep-cash");
    let recorded = terror_game.observe();
    assert_eq!(recorded.cash_ask, None);
    assert_eq!(
        recorded.eligibility.syndicate_box,
        Some(SequenceBox::OperationOnly)
    );
}

#[test]
fn early_special_activity_reserves_cash_guards_and_close_casino_in_march_and_terror() {
    use cuba_libre_unfolded::CashHolder;

    // 1. Outgoing transfer reserves serialize as exact Bound names:
    //    ProfitMarch, MuscleMarch, BribeMarch, BribeTerror.
    for (label, steps, expected_bound) in [
        (
            "ProfitMarch",
            &[
                "syndicate:march",
                "profit",
                "profit:side:close",
                "profit:close:havana:casino:1",
                "profit:commit",
            ][..],
            "ProfitMarch",
        ),
        (
            "MuscleMarch",
            &[
                "syndicate:march",
                "muscle",
                "muscle:to:ec-pinar-la-habana",
                "muscle:take:havana:1",
                "muscle:commit",
            ][..],
            "MuscleMarch",
        ),
        (
            "BribeMarch",
            &[
                "syndicate:march",
                "bribe",
                "bribe:remove:havana:police",
                "bribe:commit",
            ][..],
            "BribeMarch",
        ),
        (
            "BribeTerror",
            &[
                "syndicate:terror",
                "bribe",
                "bribe:remove:havana:police",
                "bribe:commit",
            ][..],
            "BribeTerror",
        ),
    ] {
        // Sole Syndicate Guerrilla in Havana (only adjacent to La Habana, a paid Province -> 1 Res reserve).
        let mut game = syndicate_start(40, &[("havana", State::Underground, 1)])
            .game()
            .unwrap();
        for action in steps {
            choose(&mut game, action);
        }
        choose(&mut game, "transfer");
        let view = game.observe();
        let terms = view
            .transfer_terms
            .iter()
            .find(|t| t.giver == Faction::Syndicate && t.recipient == Faction::Government)
            .unwrap_or_else(|| panic!("{label}: missing Syndicate->Government transfer_terms"));
        assert_eq!(terms.reserved, 1, "{label}");
        assert_eq!(
            serde_json::to_value(terms.bound).unwrap(),
            expected_bound,
            "{label}"
        );
    }

    // 2. Profit Place Cash on Syndicate's sole movable Guerrilla in a space with no other
    //    Guerrilla or cube (Pinar del Río, which starts with only an open Casino) before
    //    March's first move: even when La Habana is already selected (1 of 2 spaces), selecting
    //    Pinar del Río's sole Guerrilla must be refused WITHOUT the dishonest
    //    "Remove a space from Profit's selection" remedy, and direct submission must fail.
    let mut profit_guard = syndicate_start(40, &[("pinar-del-rio", State::Underground, 1)])
        .game()
        .unwrap();
    choose(&mut profit_guard, "syndicate:march");
    choose(&mut profit_guard, "profit");
    // Open Casino in La Habana holds a 26July Guerrilla; select La Habana first.
    choose(
        &mut profit_guard,
        "profit:place:la-habana:26july:underground",
    );
    let view = profit_guard.observe();
    let bad_place = view
        .choices
        .iter()
        .find(|c| c.action() == "profit:place:pinar-del-rio:syndicate:underground")
        .expect("profit:place row for Pinar del Río's sole Syndicate Guerrilla");
    assert!(!bad_place.supported, "must refuse stranding March");
    assert!(
        bad_place.remedies.is_empty(),
        "removing La Habana would NOT make placing Cash on Pinar del Río's sole Guerrilla legal: {:?}",
        bad_place.remedies
    );
    assert!(
        profit_guard
            .submit(
                Faction::Syndicate,
                view.revision,
                &format!(
                    "{}:profit:place:pinar-del-rio:syndicate:underground",
                    view.revision
                ),
            )
            .is_err()
    );

    // 3. Closing a Casino during March (`close-casino:`) clears uncommitted `march.groups`.
    let mut close_game = syndicate_start(40, &[("la-habana", State::Underground, 1)])
        .game()
        .unwrap();
    for action in [
        "syndicate:march",
        "march:origin:la-habana",
        "march:destination:havana",
        "march:group:1:0",
    ] {
        choose(&mut close_game, action);
    }
    assert!(
        close_game
            .observe()
            .choices
            .iter()
            .any(|c| c.action() == "march:undo:0")
    );
    choose(&mut close_game, "remove");
    choose(&mut close_game, "close-casino:havana:open-casino:1");
    choose(&mut close_game, "done-removal");
    assert!(
        !close_game
            .observe()
            .choices
            .iter()
            .any(|c| c.action() == "march:undo:0"),
        "close-casino during March must clear uncommitted planned groups"
    );

    // 4a. Spec C6 rescue: Pinar del Río has its open Casino and a lone Cash-holding Syndicate
    //     Guerrilla at 0 Resources. Early Muscle IS supported because moving a Government Troop
    //     into Pinar del Río gives the Cash a receiver so the Guerrilla can March to the adjacent
    //     EC for 0 Resources! Profit and Bribe (which cannot add a piece there) are Refusal::CashBlocked.
    let mut cash_stranded = syndicate_start(40, &[("pinar-del-rio", State::Underground, 1)]);
    cash_stranded.resources[Faction::Syndicate.index()] = 0;
    {
        let pinar = cash_stranded
            .spaces
            .iter_mut()
            .find(|s| s.id == "pinar-del-rio")
            .unwrap();
        pinar.pieces.retain(|g| g.faction == Faction::Syndicate);
        pinar.cash.push(CashHolder {
            faction: Faction::Syndicate,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });
    }
    let mut muscle_rescue = cash_stranded.clone().game().unwrap();
    choose(&mut muscle_rescue, "syndicate:march");
    let view = muscle_rescue.observe();
    let muscle = view
        .choices
        .iter()
        .find(|c| c.action() == "muscle")
        .unwrap();
    assert!(
        muscle.supported,
        "Muscle at 0 Resources must be offered to move a Troop into Pinar del Río and rescue March: {}",
        muscle.explanation
    );
    for action in [
        "muscle",
        "muscle:to:pinar-del-rio",
        "muscle:take:havana:1",
        "muscle:commit",
        "cash-transfer:pinar-del-rio:syndicate:underground:1:to:government:troops",
        "march:origin:pinar-del-rio",
        "march:destination:ec-pinar-la-habana",
        "march:group:1:0",
        "march:finish",
    ] {
        choose(&mut muscle_rescue, action);
    }
    assert_eq!(
        muscle_rescue.observe().eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );

    // 4b. When Pinar del Río's Casino is closed (so Muscle cannot move a Troop there),
    //     early Muscle (at 0 or 4 Resources) and early Bribe (at 4 Resources) are refused with
    //     Refusal::CashBlocked (Gist::CashBlocks). Early Profit opens on Close (removing the
    //     Syndicate Cash for +3 frees the Guerrilla to March), while `profit:side:place` is
    //     refused with Refusal::CashBlocked.
    let mut unrescuable = cash_stranded;
    {
        let pinar = unrescuable
            .spaces
            .iter_mut()
            .find(|s| s.id == "pinar-del-rio")
            .unwrap();
        for g in &mut pinar.pieces {
            if g.kind == Kind::Casino {
                g.state = State::Closed;
            }
        }
    }
    let mut zero_res_unrescuable = unrescuable.clone().game().unwrap();
    choose(&mut zero_res_unrescuable, "syndicate:march");
    let zview = zero_res_unrescuable.observe();
    let zmuscle = zview
        .choices
        .iter()
        .find(|c| c.action() == "muscle")
        .unwrap();
    assert!(!zmuscle.supported);
    assert_eq!(
        zmuscle.refusal,
        Some(Refusal::CashBlocked),
        "Cash-blocked early Muscle at 0 Resources must be Refusal::CashBlocked: {}",
        zmuscle.explanation
    );

    unrescuable.resources[Faction::Syndicate.index()] = 4;
    let mut funded_unrescuable = unrescuable.game().unwrap();
    choose(&mut funded_unrescuable, "syndicate:march");
    let fview = funded_unrescuable.observe();
    for sa in ["muscle", "bribe"] {
        let row = fview.choices.iter().find(|c| c.action() == sa).unwrap();
        assert!(
            !row.supported,
            "{sa} should be refused while Cash strands March"
        );
        assert_eq!(
            row.refusal,
            Some(Refusal::CashBlocked),
            "{sa} should be Refusal::CashBlocked when Cash blocks March: {}",
            row.explanation
        );
    }
    choose(&mut funded_unrescuable, "profit");
    let pview = funded_unrescuable.observe();
    let place_side = pview
        .choices
        .iter()
        .find(|c| c.action() == "profit:side:place")
        .unwrap();
    assert!(!place_side.supported);
    assert_eq!(
        place_side.refusal,
        Some(Refusal::CashBlocked),
        "profit:side:place should be Refusal::CashBlocked when Cash blocks March: {}",
        place_side.explanation
    );
}
