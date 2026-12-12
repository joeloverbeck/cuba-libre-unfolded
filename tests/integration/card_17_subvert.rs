//! #548: Directorio Subvert with Rally or March on Alberto Bayo (R 1.7, 2.3.4–5, 4.1,
//! 4.4.1). Expected values come from the prepared opening: Directorio holds 5 Resources
//! and Controls only Camagüey Province (1 Guerrilla, Population 1, Passive Opposition).
//! Total Support is 16 (Havana 6×2, Pinar del Río 1×2, La Habana 1, Camagüey City 1) and
//! Total Opposition 6 (Matanzas 1, Camagüey Province 1, Oriente 2×1, Sierra Maestra 1×2).
use super::persistence::act;
use cuba_libre_unfolded::{
    CardActionKind, Faction, Observation, Operation, SpecialActivity, save::Session,
};

const DR: usize = Faction::Directorio as usize;

fn offered(view: &Observation, action: &str) -> bool {
    view.choices
        .iter()
        .any(|choice| choice.action() == action && choice.supported)
}

fn listed(view: &Observation, action: &str) -> bool {
    view.choices.iter().any(|choice| choice.action() == action)
}

fn support(view: &Observation, id: &str) -> i8 {
    view.spaces.iter().find(|s| s.id == id).unwrap().support
}

fn totals(view: &Observation) -> (i16, i16) {
    (
        cuba_libre_unfolded::total_support(&view.spaces),
        cuba_libre_unfolded::total_opposition(&view.spaces),
    )
}

fn score(view: &Observation, faction: Faction) -> i16 {
    view.standings
        .iter()
        .find(|s| s.faction == faction)
        .unwrap()
        .score
}

fn targets(view: &Observation) -> Vec<&str> {
    view.choices
        .iter()
        .filter(|c| {
            c.supported && c.action().starts_with("subvert:") && c.action() != "subvert:cancel"
        })
        .map(|c| c.action())
        .collect()
}

fn session(dir: &tempfile::TempDir, name: &str, actions: &[&str]) -> Session {
    let mut play = Session::create_seeded(&dir.path().join(name), 5).unwrap();
    for action in actions {
        act(&mut play, action);
    }
    play
}

#[test]
fn subvert_before_rally_reopens_with_the_rally_owed_and_hands_government_the_event() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("subvert-before-rally.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    act(&mut play, "pass");
    let menu = play.observe();
    let preview = menu
        .choices
        .iter()
        .find(|c| c.action() == "directorio:subvert")
        .unwrap();
    assert!(!preview.supported);
    assert_eq!(preview.remedies, ["Choose Rally or March"]);
    act(&mut play, "directorio:rally");
    let opening = play.observe();
    assert_eq!(opening.resources[DR], 5);
    assert_eq!(totals(&opening), (16, 6));
    act(&mut play, "subvert");
    assert!(play.observe().subvert_open);
    assert_eq!(targets(&play.observe()), ["subvert:camaguey-province"]);
    act(&mut play, "subvert:camaguey-province");

    let pending = play.observe();
    assert!(!pending.subvert_open);
    assert_eq!(pending.resources[DR], 6);
    assert_eq!(support(&pending, "camaguey-province"), 0);
    assert_eq!(totals(&pending), (16, 5));
    assert_eq!(
        score(&pending, Faction::M26),
        score(&opening, Faction::M26) - 1
    );
    assert_eq!(
        score(&pending, Faction::Government),
        score(&opening, Faction::Government)
    );
    assert_eq!(pending.special_activity.as_deref(), Some("Subvert"));
    assert_eq!(pending.owner, Faction::Directorio);
    // One Special Activity per action, and Rally still owes its first paid space.
    for action in ["subvert", "paid-rally:finish", "back-to-choice"] {
        assert!(!offered(&pending, action), "{action} must be refused");
        assert!(
            play.submit(
                pending.owner,
                pending.revision,
                &format!("{}:{action}", pending.revision)
            )
            .is_err()
        );
    }
    assert_eq!(play.observe(), pending);

    let mut reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), pending);
    act(&mut reopened, "paid-rally:matanzas:place:1");
    act(&mut reopened, "paid-rally:finish");
    let result = reopened.observe();
    assert_eq!(result.resources[DR], 5);
    let directorio = result
        .eligibility
        .card_actions
        .iter()
        .find(|a| a.faction == Faction::Directorio)
        .unwrap();
    assert_eq!(
        directorio.kind,
        CardActionKind::OperationWithSpecialActivity {
            operation: Operation::Rally,
            special_activity: Some(SpecialActivity::Subvert),
        }
    );
    assert_eq!(result.owner, Faction::Government);
    assert!(offered(&result, "event:shaded"));
    assert!(offered(&result, "event:unshaded"));
    assert_eq!(Session::open(&path, None).unwrap().observe(), result);
}

#[test]
fn rally_in_matanzas_makes_it_a_subvert_target_only_afterwards() {
    let dir = tempfile::tempdir().unwrap();
    let mut play = session(
        &dir,
        "matanzas.json",
        &["pass", "directorio:rally", "subvert"],
    );
    assert_eq!(targets(&play.observe()), ["subvert:camaguey-province"]);
    act(&mut play, "subvert:cancel");
    act(&mut play, "paid-rally:matanzas:place:1");
    assert_eq!(play.observe().resources[DR], 4);
    act(&mut play, "subvert");
    assert_eq!(
        targets(&play.observe()),
        ["subvert:matanzas", "subvert:camaguey-province"]
    );
    act(&mut play, "subvert:matanzas");
    let result = play.observe();
    assert_eq!(result.resources[DR], 5);
    assert_eq!(support(&result, "matanzas"), 0);
    assert_eq!(support(&result, "camaguey-province"), -1);
    assert_eq!(totals(&result), (16, 5));
}

#[test]
fn subvert_before_march_keeps_camaguey_as_the_target_the_march_would_remove() {
    let dir = tempfile::tempdir().unwrap();
    let mut play = session(
        &dir,
        "march-before.json",
        &[
            "pass",
            "directorio:march",
            "subvert",
            "subvert:camaguey-province",
        ],
    );
    for action in [
        "march:origin:camaguey-province",
        "march:destination:las-villas",
        "march:group:1:0",
        "march:finish",
    ] {
        act(&mut play, action);
    }
    let result = play.observe();
    assert_eq!(result.resources[DR], 5);
    assert_eq!(support(&result, "camaguey-province"), 0);
    let camaguey = result
        .spaces
        .iter()
        .find(|s| s.id == "camaguey-province")
        .unwrap();
    assert_eq!(camaguey.control(), None);
    assert_eq!(
        result
            .eligibility
            .card_actions
            .iter()
            .find(|a| a.faction == Faction::Directorio)
            .unwrap()
            .kind,
        CardActionKind::OperationWithSpecialActivity {
            operation: Operation::March,
            special_activity: Some(SpecialActivity::Subvert),
        }
    );
    assert_eq!(result.owner, Faction::Government);

    // Moving first leaves no Directorio-Controlled Province: Oriente is 1 against 1.
    let mut late = session(
        &dir,
        "march-after.json",
        &[
            "pass",
            "directorio:march",
            "march:origin:camaguey-province",
            "march:destination:oriente",
            "march:group:1:0",
            "march:resolve-plan",
        ],
    );
    let moved = late.observe();
    assert!(!listed(&moved, "subvert"));
    assert!(
        late.submit(
            moved.owner,
            moved.revision,
            &format!("{}:subvert", moved.revision)
        )
        .is_err()
    );
    act(&mut late, "march:finish");
    assert_eq!(late.observe().resources[DR], 4);
}

#[test]
fn both_havana_guerrillas_marching_into_la_habana_create_a_subvert_target() {
    let dir = tempfile::tempdir().unwrap();
    // The quantity starts at both of Havana's Guerrillas.
    let march = |select: &[&'static str]| {
        let mut actions = vec![
            "pass",
            "directorio:march",
            "march:origin:havana",
            "march:destination:la-habana",
        ];
        actions.extend(select);
        actions.extend(["march:resolve-plan", "subvert"]);
        actions
    };
    let one = session(
        &dir,
        "one.json",
        &march(&["march:quantity:0:1", "march:group:1:0"]),
    );
    // One Guerrilla against the open Casino controls nothing (R 1.7).
    assert_eq!(targets(&one.observe()), ["subvert:camaguey-province"]);

    let mut two = session(&dir, "two.json", &march(&["march:group:2:0"]));
    assert_eq!(
        targets(&two.observe()),
        ["subvert:la-habana", "subvert:camaguey-province"]
    );
    act(&mut two, "subvert:la-habana");
    let result = two.observe();
    assert_eq!(result.resources[DR], 5);
    assert_eq!(support(&result, "la-habana"), 0);
    assert_eq!(totals(&result), (15, 6));
}

#[test]
fn subvert_funds_a_sixth_rally_space_only_once_it_has_happened() {
    // R 3.3.1: Directorio Rallies in Neutral or Passive Cities and Provinces. Of the
    // opening's spaces, Havana and Pinar del Río are at Active Support, Sierra Maestra
    // at Active Opposition, and economic centers never qualify: seven spaces remain.
    let spaces = [
        "camaguey-city",
        "santiago",
        "la-habana",
        "matanzas",
        "las-villas",
        "camaguey-province",
        "oriente",
    ];
    let dir = tempfile::tempdir().unwrap();
    let mut play = session(&dir, "sixth.json", &["pass", "directorio:rally"]);
    for space in &spaces[..5] {
        act(&mut play, &format!("paid-rally:{space}:place:1"));
    }
    let broke = play.observe();
    assert_eq!(broke.resources[DR], 0);
    assert!(!offered(&broke, "paid-rally:oriente:place:1"));
    act(&mut play, "subvert");
    act(&mut play, "subvert:camaguey-province");
    assert_eq!(play.observe().resources[DR], 1);
    act(&mut play, "paid-rally:oriente:place:1");
    let result = play.observe();
    assert_eq!(result.resources[DR], 0);
    assert!(!offered(&result, "paid-rally:camaguey-province:place:1"));
}

#[test]
fn limited_rally_and_march_refuse_subvert_with_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let opening = [
        "rally",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "paid-rally:oriente:place:1",
        "paid-rally:finish",
    ];
    for (name, operation) in [
        ("limited-rally.json", "directorio:limited-operation"),
        ("limited-march.json", "directorio:march"),
    ] {
        let mut actions = opening.to_vec();
        actions.push(operation);
        let mut play = session(&dir, name, &actions);
        let view = play.observe();
        let subvert = view
            .choices
            .iter()
            .find(|c| c.action() == "subvert")
            .unwrap_or_else(|| panic!("{operation} lists Subvert"));
        assert!(!subvert.supported);
        assert!(
            subvert
                .explanation
                .contains("Limited Operation takes no Special Activity")
        );
        let err = play
            .submit(view.owner, view.revision, &subvert.id)
            .unwrap_err()
            .to_string();
        assert!(err.contains("Limited Operation"), "{err}");
        assert_eq!(play.observe(), view);
    }
}

#[test]
fn directorio_subverts_as_2nd_eligible_after_the_unshaded_event() {
    let dir = tempfile::tempdir().unwrap();
    let mut play = session(
        &dir,
        "after-event.json",
        &[
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
            "directorio:rally",
            "paid-rally:matanzas:place:1",
            "subvert",
        ],
    );
    assert_eq!(
        targets(&play.observe()),
        ["subvert:matanzas", "subvert:camaguey-province"]
    );
    act(&mut play, "subvert:camaguey-province");
    act(&mut play, "paid-rally:finish");
    let result = play.observe();
    assert_eq!(result.resources[DR], 5);
    assert_eq!(
        result
            .eligibility
            .card_actions
            .iter()
            .find(|a| a.faction == Faction::Directorio)
            .unwrap()
            .kind,
        CardActionKind::OperationWithSpecialActivity {
            operation: Operation::Rally,
            special_activity: Some(SpecialActivity::Subvert),
        }
    );
    assert_eq!(result.eligibility.card_actions.len(), 2);
}
