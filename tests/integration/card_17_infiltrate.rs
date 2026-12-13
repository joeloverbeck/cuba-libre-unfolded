//! #547: 26July Infiltrate with paid Rally or March (R 4.1 and 4.3.1).
use super::persistence::act;
use cuba_libre_unfolded::{Faction, Kind, Observation, save::Session};

fn offered(view: &Observation, action: &str) -> bool {
    view.choices
        .iter()
        .any(|choice| choice.action() == action && choice.supported)
}

#[test]
fn santiago_infiltrate_reopens_with_a_rally_space_owed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("infiltrate-before-rally.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    act(&mut play, "rally");
    assert!(!offered(&play.observe(), "infiltrate"));
    act(&mut play, "transfer");
    act(&mut play, "ask:3:1");
    act(&mut play, "authorize:1");
    act(&mut play, "infiltrate");
    act(&mut play, "infiltrate:santiago:replace");

    let pending = play.observe();
    let santiago = pending
        .spaces
        .iter()
        .find(|space| space.id == "santiago")
        .unwrap();
    assert_eq!(santiago.control(), Some(Faction::M26));
    assert!(
        santiago
            .pieces
            .iter()
            .all(|group| group.kind != Kind::Police)
    );
    assert_eq!(pending.resources[Faction::M26.index()], 1);
    assert_eq!(pending.owner, Faction::M26);
    assert!(pending.eligibility.card_actions.is_empty());
    for action in ["paid-rally:finish", "infiltrate", "back-to-choice"] {
        assert!(!offered(&pending, action));
        assert!(
            play.submit(
                pending.owner,
                pending.revision,
                &format!("{}:{action}", pending.revision)
            )
            .is_err()
        );
    }
    let mut reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), pending);
    act(&mut reopened, "paid-rally:oriente:place:1");
    act(&mut reopened, "paid-rally:finish");
    let result = reopened.observe();
    assert_eq!(result.owner, Faction::Directorio);
    assert!(offered(&result, "directorio:march"));
    assert!(offered(&result, "event:shaded"));
    assert_eq!(Session::open(&path, None).unwrap().observe(), result);
}

#[test]
fn rally_in_camaguey_opens_las_villas_and_directorio_can_play_the_event() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("infiltrate-after-rally.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    for action in ["rally", "transfer", "ask:3:1", "authorize:1", "infiltrate"] {
        act(&mut play, action);
    }
    let early = play.observe();
    assert!(!offered(&early, "infiltrate:las-villas:remove"));
    assert!(!offered(&early, "infiltrate:camaguey-city:remove"));
    act(&mut play, "infiltrate:cancel");
    act(&mut play, "paid-rally:camaguey-province:place:1");
    act(&mut play, "infiltrate");
    assert!(!offered(&play.observe(), "infiltrate:camaguey-city:remove"));
    act(&mut play, "infiltrate:las-villas:remove");
    let result = play.observe();
    let las_villas = result
        .spaces
        .iter()
        .find(|space| space.id == "las-villas")
        .unwrap();
    assert_eq!(las_villas.pieces[0].count, 2);
    assert_eq!(las_villas.control(), Some(Faction::Government));
    // #591: the Finish names the box as the glossary does.
    let finish = result
        .choices
        .iter()
        .find(|choice| choice.action() == "paid-rally:finish")
        .expect("Finish is offered");
    assert_eq!(
        finish.explanation,
        "Record Operation + Special Activity. Directorio can Pass, choose a Limited Operation, or play the Event as 2nd Eligible (R 2.3.4–5)."
    );
    act(&mut play, "paid-rally:finish");
    act(&mut play, "event:shaded");
    assert!(offered(&play.observe(), "resolve-shaded"));
    act(&mut play, "resolve-shaded");
    assert!(offered(&play.observe(), "advance-card"));
}

#[test]
fn march_can_infiltrate_after_moving_and_carry_the_new_guerrilla_onward() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("infiltrate-during-march.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "march",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "remove",
        "remove:santiago:underground:2",
        "done-removal",
    ] {
        act(&mut play, action);
    }
    assert!(!offered(&play.observe(), "infiltrate"));
    for action in [
        "march:origin:oriente",
        "march:destination:camaguey-province",
        "march:group:1:0",
        "march:resolve-plan",
    ] {
        act(&mut play, action);
    }
    let pending = play.observe();
    assert!(!offered(&pending, "march:origin:camaguey-province"));
    assert_eq!(pending.resources[Faction::M26.index()], 0);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), pending);
    for action in [
        "infiltrate",
        "infiltrate:las-villas:replace",
        "march:origin:las-villas",
        "march:destination:ec-las-villas-camaguey",
        "march:group:1:0",
        "march:finish",
    ] {
        act(&mut play, action);
    }
    let result = play.observe();
    assert_eq!(result.resources[Faction::M26.index()], 0);
    let ec = result
        .spaces
        .iter()
        .find(|space| space.id == "ec-las-villas-camaguey")
        .unwrap();
    assert!(
        ec.pieces
            .iter()
            .any(|piece| piece.faction == Faction::M26 && piece.kind == Kind::Guerrilla)
    );
    assert!(offered(&result, "directorio:march"));
    assert!(offered(&result, "event:unshaded"));
    assert_eq!(Session::open(&path, None).unwrap().observe(), result);
}

#[test]
fn an_early_infiltrate_can_owe_a_zero_cost_march_space() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("infiltrate-before-march.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    for action in ["march", "infiltrate", "infiltrate:santiago:remove"] {
        act(&mut play, action);
    }
    let open = play.observe();
    assert_eq!(open.resources[Faction::M26.index()], 0);
    assert_eq!(
        open.spaces
            .iter()
            .find(|space| space.id == "santiago")
            .unwrap()
            .control(),
        None
    );
    assert!(!offered(&open, "march:finish"));
    assert!(!offered(&open, "back-to-choice"));
    assert!(!offered(&open, "infiltrate"));
    for action in [
        "march:origin:oriente",
        "march:destination:ec-oriente-sierra",
        "march:group:1:0",
        "march:finish",
    ] {
        act(&mut play, action);
    }
    let result = play.observe();
    assert_eq!(result.resources[Faction::M26.index()], 0);
    assert!(offered(&result, "directorio:march"));
    assert!(offered(&result, "event:shaded"));
}

#[test]
fn a_later_march_group_does_not_pay_again_for_a_resolved_destination() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("infiltrate-shared-destination.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    for action in [
        "march",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "march:origin:oriente",
        "march:destination:sierra-maestra",
        "march:group:1:0",
        "march:resolve-plan",
        "infiltrate",
        "infiltrate:santiago:remove",
        "march:origin:santiago",
        "march:destination:sierra-maestra",
        "march:quantity:0:1",
        "march:group:1:0",
        "march:finish",
    ] {
        act(&mut play, action);
    }
    let result = play.observe();
    assert_eq!(result.resources[Faction::M26.index()], 0);
    let sierra = result
        .spaces
        .iter()
        .find(|space| space.id == "sierra-maestra")
        .unwrap();
    assert_eq!(
        sierra
            .pieces
            .iter()
            .filter(|group| group.kind == Kind::Guerrilla)
            .map(|group| group.count)
            .sum::<u8>(),
        2
    );
    assert!(offered(&result, "directorio:march"));
}
