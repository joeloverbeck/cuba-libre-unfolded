//! #544: Directorio Attack from the prepared opening (R 1.4.1, 2.3.4–5,
//! 3.3.3, 4.1 and 4.4.2).
use super::session::act;
use cuba_libre_unfolded::{Faction, Kind, Observation, SequenceBox, State, save::Session};

use Faction::{Directorio, Government, Syndicate};

fn offered(view: &Observation, action: &str) -> bool {
    view.choices
        .iter()
        .any(|choice| choice.action() == action && choice.supported)
}

fn havana(view: &Observation, faction: Faction, kind: Kind, state: State) -> u8 {
    view.spaces
        .iter()
        .find(|space| space.id == "havana")
        .unwrap()
        .pieces
        .iter()
        .filter(|group| group.piece() == (faction, kind, state))
        .map(|group| group.count)
        .sum()
}

#[test]
fn first_eligible_attack_reopens_its_roll_then_earns_governments_limited_offer() {
    // At Havana: two Underground Directorio Guerrillas, six Troops, four
    // Police and an open Casino. Seed 19 rolls 1 on the first die draw.
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("havana-attack.json");
    let mut play = Session::create_seeded(&path, 19).unwrap();
    act(&mut play, "pass");
    assert_eq!(play.observe().owner, Directorio);
    act(&mut play, "directorio:attack");
    act(&mut play, "attack:havana");
    act(&mut play, "attack:roll");
    let rolled = play.observe();
    assert_eq!(rolled.resources[Directorio.index()], 4);
    assert_eq!(
        havana(&rolled, Directorio, Kind::Guerrilla, State::Active),
        2
    );
    assert_eq!(
        havana(&rolled, Directorio, Kind::Guerrilla, State::Underground),
        0
    );
    assert!(offered(&rolled, "attack:remove:government:troops"));
    assert!(offered(&rolled, "attack:remove:government:police"));
    assert!(!offered(&rolled, "attack:finish"));
    let random_after_roll = play.game().random_state();
    drop(play);
    let mut play = Session::open(&path, None).unwrap();
    assert_eq!(play.observe(), rolled);
    assert_eq!(play.game().random_state(), random_after_roll);
    let premature = format!("{}:attack:finish", rolled.revision);
    assert!(
        play.submit(Directorio, rolled.revision, &premature)
            .is_err()
    );
    assert_eq!(play.observe(), rolled);
    act(&mut play, "attack:remove:government:police");
    act(&mut play, "attack:remove:government:troops");
    act(&mut play, "attack:finish");

    let done = play.observe();
    assert_eq!(done.owner, Government);
    assert_eq!(
        done.eligibility.directorio_box,
        Some(SequenceBox::OperationOnly)
    );
    assert!(offered(&done, "government:pass"));
    assert!(!offered(&done, "event:shaded"));
    assert_eq!(havana(&done, Government, Kind::Troops, State::Ordinary), 5);
    assert_eq!(havana(&done, Government, Kind::Police, State::Ordinary), 3);
    assert_eq!(havana(&done, Syndicate, Kind::Casino, State::Open), 1);
    assert_eq!(
        havana(&done, Directorio, Kind::Guerrilla, State::Underground),
        1
    );
}

#[test]
fn first_eligible_ambush_keeps_the_earned_offer_through_governments_pass() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("havana-ambush.json");
    let mut play = Session::create_seeded(&path, 19).unwrap();
    for action in ["pass", "directorio:attack", "attack:havana"] {
        act(&mut play, action);
    }
    let random_before = play.game().random_state();
    act(&mut play, "attack:ambush");
    assert_eq!(play.game().random_state(), random_before);
    let resolve = play.observe();
    assert_eq!(
        havana(&resolve, Directorio, Kind::Guerrilla, State::Active),
        1
    );
    assert_eq!(
        havana(&resolve, Directorio, Kind::Guerrilla, State::Underground),
        1
    );
    for action in [
        "attack:remove:government:troops",
        "attack:remove:government:police",
        "attack:finish",
    ] {
        act(&mut play, action);
    }
    let offer = play.observe();
    assert_eq!(offer.owner, Government);
    assert_eq!(
        offer.eligibility.directorio_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    assert!(offered(&offer, "event:shaded"));
    act(&mut play, "government:pass");
    let replacement = play.observe();
    assert_eq!(replacement.owner, Syndicate);
    assert!(offered(&replacement, "event:shaded") && offered(&replacement, "event:unshaded"));
    assert_eq!(
        havana(&replacement, Syndicate, Kind::Casino, State::Open),
        1
    );
    assert_eq!(
        havana(
            &replacement,
            Directorio,
            Kind::Guerrilla,
            State::Underground
        ),
        2
    );
}

#[test]
fn directorio_attacks_after_either_event_and_settles() {
    let temp = tempfile::tempdir().unwrap();
    for (event, ambush) in [("unshaded", true), ("shaded", false)] {
        let path = temp.path().join(format!("{event}-attack.json"));
        let mut play = Session::create_seeded(&path, 5).unwrap();
        if event == "unshaded" {
            for action in [
                "event:unshaded",
                "rally:beneficiary:26july",
                "rally:sierra-maestra:place:4",
            ] {
                act(&mut play, action);
            }
        } else {
            act(&mut play, "event:shaded");
            act(&mut play, "resolve-shaded");
        }
        assert_eq!(play.observe().owner, Directorio);
        for action in ["directorio:attack", "attack:havana"] {
            act(&mut play, action);
        }
        assert!(offered(&play.observe(), "attack:ambush"));
        if ambush {
            for action in [
                "attack:ambush",
                "attack:remove:government:police",
                "attack:remove:government:police",
            ] {
                act(&mut play, action);
            }
        } else {
            // The first die draw at seed 5 is 3. Both attackers Activate and
            // the failed Attack still spends one Resource and counts as executed.
            act(&mut play, "attack:roll");
            let failed = play.observe();
            assert!(!offered(&failed, "attack:remove:government:police"));
            assert!(offered(&failed, "attack:finish"));
            assert_eq!(
                havana(&failed, Directorio, Kind::Guerrilla, State::Active),
                2
            );
            assert_eq!(
                havana(&failed, Government, Kind::Police, State::Ordinary),
                4
            );
        }
        act(&mut play, "attack:finish");
        let done = play.observe();
        assert_eq!(done.resources[Directorio.index()], 4);
        assert!(done.eligibility.next_card.is_some());
        assert_eq!(
            done.eligibility.directorio_box,
            Some(SequenceBox::OperationAfterEvent)
        );
        assert_eq!(Session::open(&path, None).unwrap().observe(), done);
        // 26July's Event and Directorio's Attack: Government opens Pact of Caracas.
        let opening =
            super::card_17_advance::advance_to_pact(&mut play, &path, &[Government, Syndicate]);
        assert_eq!(opening.attack, None);
    }
}

#[test]
fn limited_attack_has_one_space_and_refuses_ambush() {
    let temp = tempfile::tempdir().unwrap();
    for first_ambush in [false, true] {
        let path = temp.path().join(format!("limited-{first_ambush}.json"));
        let mut play = Session::create_seeded(&path, 19).unwrap();
        for action in [
            "attack",
            "transfer",
            "ask:0:1",
            "authorize:1",
            "attack:santiago",
            if first_ambush {
                "attack:ambush"
            } else {
                "attack:roll"
            },
            "attack:remove:government:troops",
            "attack:remove:government:police",
            "attack:finish",
            "directorio:attack",
        ] {
            act(&mut play, action);
        }
        let open = play.observe();
        assert_eq!(open.owner, Directorio);
        assert_eq!(
            open.choices
                .iter()
                .filter_map(|c| c.space())
                .collect::<Vec<_>>(),
            ["havana"],
        );
        assert!(offered(&open, "back-to-choice"));
        act(&mut play, "attack:havana");
        let paid = play.observe();
        let ambush = format!("{}:attack:ambush", paid.revision);
        assert!(!offered(&paid, "attack:ambush"));
        assert!(play.submit(Directorio, paid.revision, &ambush).is_err());
        assert_eq!(play.observe(), paid);
        assert_eq!(Session::open(&path, None).unwrap().observe(), paid);

        act(&mut play, "attack:roll");
        for _ in 0..2 {
            if offered(&play.observe(), "attack:remove:government:troops") {
                act(&mut play, "attack:remove:government:troops");
            }
        }
        act(&mut play, "attack:finish");
        let done = play.observe();
        assert_eq!(done.resources[Directorio.index()], 4);
        assert_eq!(
            done.eligibility.directorio_box,
            // The box beside "Operation Only", or beside "Operation + Special Activity".
            Some(if first_ambush {
                SequenceBox::LimitedOperationOrEvent
            } else {
                SequenceBox::LimitedOperation
            })
        );
        assert!(done.eligibility.next_card.is_some());
        assert_eq!(havana(&done, Syndicate, Kind::Casino, State::Open), 1);
        // Both Attacks settled card 17: Government opens Pact of Caracas (#545).
        let opening =
            super::card_17_advance::advance_to_pact(&mut play, &path, &[Government, Syndicate]);
        assert_eq!(havana(&opening, Syndicate, Kind::Casino, State::Open), 1);
    }
}

#[test]
fn attack_after_rally_owns_its_back_choice_and_leaves_the_earlier_action_recorded() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("attack-after-rally.json");
    let mut play = Session::create_seeded(&path, 19).unwrap();
    for action in [
        "rally",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "paid-rally:sierra-maestra:place:4",
        "paid-rally:finish",
        "directorio:attack",
    ] {
        act(&mut play, action);
    }
    let open = play.observe();
    assert_eq!(open.executing, Some(Directorio));
    assert!(!open.effected);
    assert!(!offered(&open, "directorio:pass"));
    assert!(offered(&open, "attack:havana"));
    act(&mut play, "transfer");
    act(&mut play, "ask:0:1");
    let pending = play.observe();
    assert_eq!(pending.owner, Government);
    assert_eq!(pending.executing, Some(Directorio));
    let backs: Vec<_> = pending
        .choices
        .iter()
        .filter(|c| c.action() == "back-to-choice")
        .map(|c| c.owner)
        .collect();
    assert_eq!(backs, [Directorio]);
    act(&mut play, "back-to-choice");
    let menu = play.observe();
    assert_eq!(menu.owner, Directorio);
    assert_eq!(menu.eligibility.m26_box, Some(SequenceBox::OperationOnly));
    assert_eq!(menu.resources, [6, 0, 5, 14]);
    assert!(menu.attack.is_none());
    act(&mut play, "directorio:pass");
    let next = play.observe();
    assert_eq!(next.owner, Government);
    assert!(next.attack.is_none());
    assert_eq!(Session::open(&path, None).unwrap().observe(), next);
}

#[test]
fn limited_attack_can_choose_camaguey_after_a_26july_rally_there() {
    // Camagüey Province is at Passive Opposition and contains a Directorio
    // Guerrilla. 26July's paid Rally can place one Underground enemy there.
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("camaguey-limited-attack.json");
    let mut play = Session::create_seeded(&path, 19).unwrap();
    for action in [
        "rally",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "paid-rally:camaguey-province:place:1",
        "paid-rally:finish",
        "directorio:attack",
    ] {
        act(&mut play, action);
    }
    let selecting = play.observe();
    assert!(offered(&selecting, "attack:havana"));
    assert!(offered(&selecting, "attack:camaguey-province"));
    act(&mut play, "attack:camaguey-province");
    let paid = play.observe();
    assert_eq!(paid.resources[Directorio.index()], 4);
    assert!(!offered(&paid, "attack:havana") && !offered(&paid, "attack:ambush"));
    assert_eq!(Session::open(&path, None).unwrap().observe(), paid);

    act(&mut play, "attack:roll");
    let rolled = play.observe();
    assert!(offered(&rolled, "attack:remove:26july:underground"));
    assert!(!offered(&rolled, "attack:remove:government:troops"));
    assert!(!offered(&rolled, "attack:finish"));
    act(&mut play, "attack:remove:26july:underground");
    act(&mut play, "attack:finish");
    let settled = play.observe();
    let camaguey = settled
        .spaces
        .iter()
        .find(|space| space.id == "camaguey-province")
        .unwrap();
    let count = |faction, state| {
        camaguey
            .pieces
            .iter()
            .filter(|g| g.piece() == (faction, Kind::Guerrilla, state))
            .map(|g| g.count)
            .sum::<u8>()
    };
    assert_eq!(count(Faction::M26, State::Underground), 0);
    assert_eq!(count(Directorio, State::Active), 1);
    assert_eq!(count(Directorio, State::Underground), 1);
    assert_eq!(
        settled.eligibility.directorio_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert!(settled.eligibility.next_card.is_some());
    // 26July's Rally and Directorio's Attack: Government opens Pact of Caracas.
    super::card_17_advance::advance_to_pact(&mut play, &path, &[Government, Syndicate]);
}
