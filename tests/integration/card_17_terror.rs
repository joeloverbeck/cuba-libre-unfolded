//! #549, Living Rules 2.3.4–5 and 3.3.4. The prepared Havana and Camagüey Province
//! positions start at Active Support and Passive Opposition with two and one
//! Underground Directorio Guerrillas, respectively, and plenty of Terror markers.
use super::persistence::act;
use cuba_libre_unfolded::{CardActionKind, Faction, Observation, Operation, State, save::Session};

fn assert_terror(view: &Observation, id: &str, support: i8, underground: u8) {
    let space = view.spaces.iter().find(|space| space.id == id).unwrap();
    assert_eq!(space.support, support);
    assert_eq!(space.terror, 1);
    let guerrillas = |state| {
        space
            .pieces
            .iter()
            .filter(|piece| piece.faction == Faction::Directorio && piece.state == state)
            .map(|piece| piece.count)
            .sum::<u8>()
    };
    assert_eq!(guerrillas(State::Underground), underground);
    assert_eq!(guerrillas(State::Active), 1);
}

#[test]
fn first_eligible_pays_two_terror_spaces_and_reopens_through_governments_offer() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("directorio-terror.json");
    let mut play = Session::create_seeded(&path, 5).unwrap();
    act(&mut play, "pass");
    act(&mut play, "directorio:terror");
    act(&mut play, "directorio:terror:havana");
    let paid_havana = play.observe();
    assert_eq!(paid_havana.owner, Faction::Directorio);
    assert_eq!(paid_havana.resources[Faction::Directorio as usize], 4);
    assert_terror(&paid_havana, "havana", 1, 1);
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), paid_havana);
    act(&mut play, "directorio:terror:camaguey-province");
    let paid_both = play.observe();
    assert_eq!(paid_both.resources[Faction::Directorio as usize], 3);
    assert_terror(&paid_both, "camaguey-province", 0, 0);
    act(&mut play, "directorio:terror:finish");
    let next = play.observe();
    assert_eq!(next.owner, Faction::Government);
    assert_eq!(next.eligibility.second, Some(Faction::Government));
    assert!(next.eligibility.card_actions.iter().any(|action| {
        action.faction == Faction::Directorio
            && action.kind == CardActionKind::OperationOnly(Operation::Terror)
    }));
    assert!(next.choices.iter().any(|choice| {
        choice.supported
            && choice.action() == "government:assault"
            && choice.label == "Limited Operation · Assault"
    }));
    drop(play);
    assert_eq!(Session::open(&path, None).unwrap().observe(), next);
}

#[test]
fn an_event_earns_full_terror_and_an_operation_earns_only_one_space() {
    let dir = tempfile::tempdir().unwrap();
    for (name, prefix, limited) in [
        (
            "after-event",
            &["event:shaded", "resolve-shaded"][..],
            false,
        ),
        (
            "after-operation",
            &[
                "rally",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "paid-rally:sierra-maestra:place:4",
                "paid-rally:finish",
            ][..],
            true,
        ),
        (
            "after-operation-and-activity",
            &[
                "terror",
                "kidnap",
                "kidnap:roll",
                "terror:santiago",
                "end-terror",
            ][..],
            true,
        ),
    ] {
        let path = dir.path().join(name);
        let mut play = Session::create_seeded(&path, 5).unwrap();
        for action in prefix {
            act(&mut play, action);
        }
        assert_eq!(
            play.observe()
                .choices
                .iter()
                .any(|c| c.action() == "event:shaded" && c.supported),
            name == "after-operation-and-activity",
        );
        act(&mut play, "directorio:terror");
        act(&mut play, "directorio:terror:havana");
        let one = play.observe();
        let other = one
            .choices
            .iter()
            .find(|c| c.action() == "directorio:terror:camaguey-province")
            .unwrap();
        assert_eq!(other.supported, !limited);
        if limited {
            assert!(play.submit(one.owner, one.revision, &other.id).is_err());
            assert_eq!(play.observe(), one);
            drop(play);
            play = Session::open(&path, None).unwrap();
            assert_eq!(play.observe(), one);
        } else {
            act(&mut play, "directorio:terror:camaguey-province");
        }
        act(&mut play, "directorio:terror:finish");
        let ended = play.observe();
        let kind = if limited {
            CardActionKind::LimitedOperation(Operation::Terror)
        } else {
            CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Terror,
                special_activity: None,
            }
        };
        assert!(
            ended
                .eligibility
                .card_actions
                .iter()
                .any(|a| a.faction == Faction::Directorio && a.kind == kind)
        );
        assert!(
            ended
                .choices
                .iter()
                .any(|c| c.action() == "advance-card" && c.supported)
        );
    }
}
