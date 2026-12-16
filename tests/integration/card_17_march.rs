//! #546: March on Alberto Bayo (R 2.3.5 and 3.3.2).
use super::persistence::act;
use cuba_libre_unfolded::{Faction, Kind, Observation, State, save::Session};

fn directorio_underground(view: &Observation, space: &str) -> u8 {
    view.spaces
        .iter()
        .find(|row| row.id == space)
        .unwrap()
        .pieces
        .iter()
        .filter(|group| group.piece() == (Faction::Directorio, Kind::Guerrilla, State::Underground))
        .map(|group| group.count)
        .sum()
}

fn offered(view: &Observation, action: &str) -> bool {
    view.choices
        .iter()
        .any(|choice| choice.action() == action && choice.supported)
}

#[test]
fn limited_march_reopens_its_plan_and_advances_to_government() {
    // The Rally spends a Government Resource and places a Guerrilla in Sierra Maestra.
    // Havana and La Habana, and Directorio's five Resources, are still untouched.
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("limited-march.json");
    let mut play = Session::create_seeded(&path, 19).unwrap();
    for action in [
        "rally",
        "transfer",
        "ask:0:1",
        "authorize:1",
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:finish",
        "directorio:march",
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:2:0",
    ] {
        act(&mut play, action);
    }

    let planned = play.observe();
    assert_eq!(planned.owner, Faction::Directorio);
    assert_eq!(directorio_underground(&planned, "havana"), 2);
    assert_eq!(directorio_underground(&planned, "la-habana"), 0);
    assert!(!offered(&planned, "march:origin:havana"));
    assert!(!offered(&planned, "march:origin:camaguey-province"));
    assert!(offered(&planned, "march:finish"));

    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe().choices, planned.choices);
    act(&mut play, "march:finish");
    let settled = play.observe();
    assert_eq!(directorio_underground(&settled, "havana"), 0);
    // Passive Support does not suffice: two Guerrillas plus zero cubes is two.
    assert_eq!(directorio_underground(&settled, "la-habana"), 2);
    assert_eq!(settled.resources[2], 4);
    assert!(offered(&settled, "advance-card"));

    act(&mut play, "advance-card");
    drop(play);
    let play = Session::open(&path, None).unwrap();
    let pact = play.observe();
    assert_eq!(pact.current_card, 18);
    assert_eq!(pact.owner, Faction::Government);
    assert_eq!(pact.resources[2], 4);
    assert_eq!(directorio_underground(&pact, "la-habana"), 2);
}

#[test]
fn march_charges_once_for_two_origins_and_refuses_a_second_move() {
    let temp = tempfile::tempdir().unwrap();
    let mut play = Session::create_seeded(&temp.path().join("two-origins.json"), 5).unwrap();
    for action in [
        "march",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:group:2:0",
        "march:origin:oriente",
        "march:destination:sierra-maestra",
        "march:group:1:0",
    ] {
        act(&mut play, action);
    }

    let plan = play.observe();
    assert!(!offered(&plan, "march:origin:sierra-maestra"));
    assert!(!offered(&plan, "march:finish"));
    let saved = std::fs::read(temp.path().join("two-origins.json")).unwrap();
    assert!(
        play.submit(
            plan.owner,
            plan.revision,
            &format!("{}:march:finish", plan.revision)
        )
        .is_err()
    );
    assert_eq!(
        std::fs::read(temp.path().join("two-origins.json")).unwrap(),
        saved
    );

    for action in ["transfer", "ask:0:1", "authorize:1"] {
        act(&mut play, action);
    }
    let funded = play.observe();
    assert!(offered(&funded, "back-to-choice"));
    let finish = funded
        .choices
        .iter()
        .find(|choice| choice.action() == "march:finish")
        .unwrap();
    let preview = finish.preview.as_ref().unwrap();
    assert!(
        preview.removed.is_empty(),
        "movement is not a return to Available Forces"
    );
    let [payment] = preview.resources.as_slice() else {
        panic!("expected exactly one payment");
    };
    assert_eq!(
        (payment.faction, payment.from, payment.to),
        (Faction::M26, 1, 0)
    );
    act(&mut play, "march:finish");
    let result = play.observe();
    assert_eq!(result.resources[1], 0);
    assert_eq!(result.owner, Faction::Directorio);
    let sierra = result
        .spaces
        .iter()
        .find(|space| space.id == "sierra-maestra")
        .unwrap();
    assert!(sierra.pieces.iter().any(|group| {
        group.piece() == (Faction::M26, Kind::Guerrilla, State::Underground) && group.count == 3
    }));
}

#[test]
fn opening_march_to_an_economic_center_needs_no_resources() {
    let temp = tempfile::tempdir().unwrap();
    let mut play = Session::create_seeded(&temp.path().join("free-march.json"), 5).unwrap();
    for action in [
        "march",
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:finish",
    ] {
        act(&mut play, action);
    }
    let result = play.observe();
    assert_eq!(result.resources, [6, 0, 5, 15]);
    let ec = result
        .spaces
        .iter()
        .find(|space| space.id == "ec-oriente-sierra")
        .unwrap();
    assert!(ec.pieces.iter().any(|group| {
        group.piece() == (Faction::M26, Kind::Guerrilla, State::Underground) && group.count == 1
    }));
    assert_eq!(result.owner, Faction::Directorio);
    assert!(offered(&result, "directorio:march"));
}

#[test]
fn directorio_ordinary_march_activates_at_passive_support_with_three_cubes() {
    for lead in ["pass", "shaded", "unshaded"] {
        let temp = tempfile::tempdir().unwrap();
        let mut play = Session::create_seeded(&temp.path().join("march.json"), 5).unwrap();
        let steps: &[&str] = match lead {
            "pass" => &["pass"],
            "shaded" => &["event:shaded", "resolve-shaded"],
            _ => &[
                "event:unshaded",
                "rally:beneficiary:26july",
                "rally:sierra-maestra:place:4",
            ],
        };
        for action in steps {
            act(&mut play, action);
        }

        for action in [
            "directorio:march",
            "march:origin:camaguey-province",
            "march:destination:camaguey-city",
        ] {
            act(&mut play, action);
        }
        let quantity = play.observe();
        assert!(!offered(&quantity, "march:finish"));
        let group = quantity
            .choices
            .iter()
            .find(|choice| choice.action() == "march:group:1:0")
            .unwrap();
        assert!(group.label.ends_with("1 Active"));
        for action in [
            "march:group:1:0",
            "march:origin:havana",
            "march:destination:la-habana",
            "march:quantity:0:1",
            "march:group:1:0",
            "march:finish",
        ] {
            act(&mut play, action);
        }

        let result = play.observe();
        assert_eq!(result.resources[2], 3);
        assert_eq!(directorio_underground(&result, "havana"), 1);
        assert_eq!(directorio_underground(&result, "la-habana"), 1);
        let city = result
            .spaces
            .iter()
            .find(|space| space.id == "camaguey-city")
            .unwrap();
        assert!(city.pieces.iter().any(|group| {
            group.piece() == (Faction::Directorio, Kind::Guerrilla, State::Active)
                && group.count == 1
        }));
        if lead == "pass" {
            assert_eq!(result.owner, Faction::Government);
            assert!(offered(&result, "government:assault"));
        } else {
            assert!(offered(&result, "advance-card"));
        }
    }
}

#[test]
fn voluntary_removal_releases_the_plan_and_keeps_march_committed() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("march-removal.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "pass",
        "directorio:march",
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:2:0",
        "remove",
        "remove:havana:underground:1",
        "remove:camaguey-province:underground:1",
    ] {
        act(&mut play, action);
    }
    let removal = play.observe();
    let last = removal
        .choices
        .iter()
        .find(|choice| choice.action() == "remove:havana:underground:1")
        .unwrap();
    assert!(!last.supported);
    assert!(last.explanation.contains("affordable March move"));
    act(&mut play, "done-removal");
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    let ready = play.observe();
    assert!(ready.effected);
    assert!(!offered(&ready, "back-to-choice"));
    assert!(!offered(&ready, "march:finish"));
    assert_eq!(directorio_underground(&ready, "havana"), 1);
    act(&mut play, "transfer");
    assert!(
        play.observe()
            .transfer_terms
            .iter()
            .any(|terms| { terms.giver == Faction::Directorio && terms.reserved == 1 })
    );
    act(&mut play, "back");
    for action in [
        "march:origin:havana",
        "march:destination:la-habana",
        "march:group:1:0",
        "march:finish",
    ] {
        act(&mut play, action);
    }
    let report = play
        .reports()
        .into_iter()
        .find(|report| report.faction == Faction::Directorio && report.complete)
        .unwrap();
    assert!(report.articles.iter().any(|article| {
        article.title == "March"
            && article.lines
                == [
                    "Havana → La Habana · 1 Underground",
                    "Directorio paid 1 Resource.",
                ]
    }));
}
