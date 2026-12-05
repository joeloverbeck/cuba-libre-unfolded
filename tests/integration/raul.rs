use super::{
    fangio_pass::advance_to_fangio,
    persistence::{HAVANA_TIE_DECISIONS, act},
};
use cuba_libre_unfolded::{Faction, LastingEffect, Observation, SequenceBox, save::Session};
use std::{fs, path::Path};
use unfolded_record_replacement::previous_path;

pub(super) fn assert_only_advance(view: &Observation) {
    assert_eq!(view.choices.len(), 1);
    assert!(view.choices[0].supported);
    assert_eq!(view.choices[0].action(), "advance-card");
}

#[test]
fn settled_fangio_advances_and_26july_pass_hands_raul_to_syndicate() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("raul.json");
    // The seed and decisions of #437's retained unshaded playtest position.
    let mut session = Session::create_seeded(&path, 6_976_242_631_109_477_033).unwrap();
    for action in HAVANA_TIE_DECISIONS {
        act(&mut session, action);
    }
    let mut session = advance_to_fangio(session);
    for action in ["event:unshaded", "fangio:shift:havana", "directorio:pass"] {
        act(&mut session, action);
    }

    let settled = session.observe();
    assert_eq!((settled.current_card, settled.preview_card), (21, 22));
    assert_only_advance(&settled);
    let previous_reports = session.reports();

    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), settled);
    act(&mut session, "advance-card");
    let opened = session.observe();
    assert_eq!((opened.current_card, opened.preview_card), (22, 23));
    assert_eq!((opened.piles.played, opened.piles.deck), (23, 29));
    // Official playbook p. 33: Raúl prints MSGD and Radio Rebelde prints MSDG.
    assert_eq!(
        opened.cards.current.order,
        [
            Faction::M26,
            Faction::Syndicate,
            Faction::Government,
            Faction::Directorio
        ]
    );
    assert_eq!(
        opened.cards.preview.order,
        [
            Faction::M26,
            Faction::Syndicate,
            Faction::Directorio,
            Faction::Government
        ]
    );
    assert_eq!(opened.eligibility.first, Faction::M26);
    assert_eq!(opened.eligibility.second, Some(Faction::Syndicate));
    assert!(!opened.finished);
    assert_eq!(opened.eligibility.eligible, [false, true, true, true]);
    assert_eq!(opened.spaces, settled.spaces);
    assert_eq!(opened.resources, settled.resources);
    assert_eq!(opened.available, settled.available);
    assert_eq!(opened.cash_available, settled.cash_available);
    assert_eq!(opened.standings, settled.standings);
    assert_eq!(session.reports(), previous_reports);

    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), opened);
    let pass = opened
        .choices
        .iter()
        .find(|c| c.action() == "pass")
        .unwrap();
    assert!(
        pass.on_commit()
            .iter()
            .any(|item| item.text.contains("26July stays Eligible for card 23"))
    );
    act(&mut session, "pass");
    let passed = session.observe();
    assert_eq!(opened.resources[Faction::M26.index()], 3);
    assert_eq!(passed.resources[Faction::M26.index()], 4);
    assert_eq!(passed.current_card, 22);
    assert_eq!(passed.owner, Faction::Syndicate);
    assert!(passed.finished);
    assert_eq!(passed.eligibility.first, Faction::Syndicate);
    assert_eq!(passed.eligibility.m26_box, Some(SequenceBox::Pass));
    assert_eq!(passed.eligibility.m26_next_card, Some(true));
    assert_eq!(passed.eligibility.next_card, None);
    assert_eq!(passed.spaces, opened.spaces);
    let report = session.reports().pop().unwrap();
    assert_eq!(report.recorded, Some("Pass"));
    assert_eq!(
        report.summary.as_deref(),
        Some("26July receives 1 Resource, 3 → 4.")
    );
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), passed);
    assert_eq!(reopened.reports().last(), Some(&report));
}

#[test]
fn all_four_fangio_finishes_carry_state_into_raul_and_guards_preserve_the_save() {
    let dir = tempfile::tempdir().unwrap();
    for (shaded, rally) in [(false, false), (false, true), (true, false), (true, true)] {
        let path = dir.path().join(format!("{shaded}-{rally}.json"));
        let mut session = advance_to_fangio(super::persistence::havana_tie(&path));
        let at = session.observe().revision;
        session
            .publish_as_human(
                Faction::Government,
                at,
                21,
                "A public proclamation on Fangio.",
            )
            .unwrap();
        if shaded {
            for action in [
                "event:shaded",
                "fangio:shaded:open:las-villas",
                "fangio:shaded:cash:havana:directorio:underground",
                "fangio:shaded:commit",
            ] {
                act(&mut session, action);
            }
        } else {
            act(&mut session, "event:unshaded");
            act(&mut session, "fangio:shift:havana");
        }
        let at = session.observe().revision;
        refuse(&mut session, &path, Faction::Directorio, at, "advance-card");
        if rally {
            for action in [
                "directorio:rally",
                "paid-rally:camaguey-province:place:2",
                "paid-rally:finish",
                "paid-rally:decline-launder",
            ] {
                act(&mut session, action);
            }
        } else {
            act(&mut session, "directorio:pass");
        }

        let settled = session.observe();
        let before_reports = session.reports();
        let before_proclamations = session.proclamations().to_vec();
        assert_only_advance(&settled);
        assert_eq!((settled.piles.played, settled.piles.deck), (22, 30));
        refuse(
            &mut session,
            &path,
            Faction::M26,
            settled.revision,
            "advance-card",
        );
        let mut session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), settled);
        act(&mut session, "advance-card");
        let opened = session.observe();
        assert_eq!(opened.eligibility.eligible, [false, true, !rally, true]);
        assert_eq!(opened.spaces, settled.spaces);
        assert_eq!(opened.available, settled.available);
        assert_eq!(opened.resources, settled.resources);
        assert_eq!(opened.standings, settled.standings);
        assert_eq!(session.reports(), before_reports);
        assert_eq!(session.proclamations(), before_proclamations);
        assert_eq!(
            opened.cards.current.lasting,
            Some(LastingEffect::CapabilityOrMomentum {
                capability_in_effect: false,
                momentum_in_effect: false,
            })
        );
        assert_eq!(opened.cards.preview.title, "Radio Rebelde");
        assert!(
            serde_json::to_value(&opened)
                .unwrap()
                .get("draw_deck")
                .is_none()
        );
        assert!(
            opened.fangio.is_none()
                && opened.fangio_shaded.is_none()
                && opened.paid_rally.is_none()
        );

        let mut session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), opened);
        for (faction, revision, action) in [
            (Faction::Directorio, settled.revision, "advance-card"),
            (Faction::M26, opened.revision, "advance-card"),
            (Faction::Syndicate, opened.revision, "pass"),
            (Faction::M26, opened.revision, "event:unshaded"),
            (Faction::M26, opened.revision, "event:shaded"),
        ] {
            refuse(&mut session, &path, faction, revision, action);
        }
        act(&mut session, "pass");
        let passed = session.observe();
        let next = passed.next.unwrap();
        assert_eq!(next.faction, Faction::Syndicate);
        assert_eq!(next.role, "1st Eligible");
        assert!(next.options.iter().any(|o| o == "Event"));
        assert!(
            next.options
                .iter()
                .any(|o| o == "Operation (with or without a Special Activity)")
        );
        assert!(
            passed
                .choices
                .iter()
                .all(|c| !c.supported && c.owner == Faction::Syndicate)
        );
        for action in [
            "event:unshaded",
            "event:shaded",
            "syndicate:pass",
            "syndicate:construct",
        ] {
            assert!(passed.choices.iter().any(|c| c.action() == action));
            refuse(
                &mut session,
                &path,
                Faction::Syndicate,
                passed.revision,
                action,
            );
        }
        refuse(&mut session, &path, Faction::M26, opened.revision, "pass");
        refuse(&mut session, &path, Faction::M26, passed.revision, "pass");
    }
}

fn refuse(session: &mut Session, path: &Path, faction: Faction, revision: u64, action: &str) {
    let before = session.observe();
    let bytes = fs::read(path).unwrap();
    let previous = fs::read(previous_path(path)).unwrap();
    assert!(
        session
            .submit(faction, revision, &format!("{revision}:{action}"))
            .is_err()
    );
    assert_eq!(session.observe(), before);
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert_eq!(fs::read(previous_path(path)).unwrap(), previous);
}
