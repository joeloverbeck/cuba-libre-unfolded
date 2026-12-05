use super::{
    fangio_pass::advance_to_fangio,
    fangio_rally::two_casino_no_cash_shaded_handoff,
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

fn open_no_cash_rally(path: &Path) -> Session {
    let mut session = two_casino_no_cash_shaded_handoff(path);
    for action in ["directorio:pass", "advance-card", "rally"] {
        act(&mut session, action);
    }
    session
}

#[test]
fn raul_paid_rally_reopens_and_hands_syndicate_the_limited_decision() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("raul-rally.json");
    let mut session = open_no_cash_rally(&path);

    let open = session.observe();
    assert_eq!(open.owner, Faction::M26);
    assert_eq!(open.cash_available, 4);
    // The established two-Casino route spent 26July's last Resource on card 17.
    // Exercise genuine funding before the Sierra Maestra payment.
    assert_eq!(open.resources[Faction::M26.index()], 0);
    let recruit = |n| format!("paid-rally:sierra-maestra:place:{n}");
    let unaffordable = open
        .choices
        .iter()
        .find(|c| c.action() == recruit(4))
        .unwrap();
    assert!(!unaffordable.supported);
    assert!(unaffordable.explanation.contains("Needs 1 26July Resource"));
    refuse(
        &mut session,
        &path,
        Faction::M26,
        open.revision,
        &recruit(4),
    );
    for action in ["transfer", "ask:0:3"] {
        act(&mut session, action);
    }
    let requested = session.observe();
    assert_eq!(requested.owner, Faction::Government);
    refuse(
        &mut session,
        &path,
        Faction::M26,
        requested.revision,
        "authorize:3",
    );
    act(&mut session, "decline");
    assert_eq!(session.observe().resources, open.resources);
    act(&mut session, "back-to-choice");
    for action in ["rally", "transfer", "ask:0:3", "authorize:3"] {
        act(&mut session, action);
    }
    let open = session.observe();
    assert_eq!(open.resources[Faction::M26.index()], 3);
    assert!(!open.choices.iter().any(|c| c.action() == "back-to-choice"));
    for n in 0..=4 {
        assert!(
            open.choices
                .iter()
                .any(|c| c.action() == recruit(n) && c.supported)
        );
    }
    assert!(!open.choices.iter().any(|c| c.action() == recruit(5)));
    refuse(
        &mut session,
        &path,
        Faction::Directorio,
        open.revision,
        &recruit(4),
    );
    refuse(
        &mut session,
        &path,
        Faction::M26,
        open.revision - 1,
        &recruit(4),
    );
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), open);
    act(&mut session, &recruit(4));
    let paid = session.observe();
    assert_eq!(paid.resources[Faction::M26.index()], 2);
    refuse(
        &mut session,
        &path,
        Faction::M26,
        paid.revision,
        &recruit(4),
    );
    let incorrect_mix = refuse(
        &mut session,
        &path,
        Faction::M26,
        paid.revision,
        "paid-rally:santiago:base:2",
    );
    assert_eq!(incorrect_mix, "Stale or unknown choice identity.");
    let exchange = "paid-rally:santiago:base:0";
    act(&mut session, exchange);
    let exchanged = session.observe();
    assert_eq!(exchanged.resources[Faction::M26.index()], 1);
    let repeated = refuse(
        &mut session,
        &path,
        Faction::M26,
        exchanged.revision,
        exchange,
    );
    assert_eq!(repeated, "Stale or unknown choice identity.");
    act(&mut session, "paid-rally:finish");

    let handoff = session.observe();
    assert_eq!(handoff.owner, Faction::Syndicate);
    assert_eq!(handoff.eligibility.first, Faction::M26);
    assert_eq!(handoff.eligibility.second, Some(Faction::Syndicate));
    assert_eq!(
        handoff.eligibility.m26_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(handoff.eligibility.next_card, None);
    let next = handoff.next.as_ref().unwrap();
    assert_eq!(next.role, "2nd Eligible");
    assert_eq!(next.options, ["Pass", "Limited Operation"]);
    assert_eq!(
        session.reports().last().unwrap().recorded,
        Some("Operation Only")
    );
    assert_eq!(Session::open(&path, None).unwrap().observe(), handoff);
}

#[test]
fn raul_rally_explains_spaces_and_records_zero_payments_or_zero_recruits() {
    let dir = tempfile::tempdir().unwrap();
    let finish_path = dir.path().join("finish.json");
    let mut zero = open_no_cash_rally(&finish_path);
    let unfunded = zero.observe();
    act(&mut zero, "paid-rally:finish");
    let finished = zero.observe();
    assert_eq!(finished.resources, unfunded.resources);
    assert_eq!(finished.spaces, unfunded.spaces);
    assert_eq!(
        finished.eligibility.m26_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(finished.owner, Faction::Syndicate);
    assert_eq!(finished.eligibility.next_card, None);
    assert_eq!(
        Session::open(&finish_path, None).unwrap().observe(),
        finished
    );

    let pay_path = dir.path().join("pay.json");
    let mut rally = open_no_cash_rally(&pay_path);
    for action in ["transfer", "ask:0:3", "authorize:3"] {
        act(&mut rally, action);
    }
    let funded = rally.observe();
    for (space, expected) in [
        ("havana", "Active Support blocks Rally."),
        ("la-habana", "Passive Support blocks Rally."),
        ("ec-pinar-la-habana", "No Rally in economic centers."),
        ("sierra-maestra", "Rally costs 1 Resource (R 3.3.1)."),
    ] {
        assert!(
            funded
                .space_reasons
                .iter()
                .any(|r| r.space == space && r.reason == expected)
        );
    }
    let pay_zero = "paid-rally:sierra-maestra:place:0";
    act(&mut rally, pay_zero);
    let paid = rally.observe();
    assert_eq!(paid.resources[Faction::M26.index()], 2);
    assert_eq!(paid.spaces, funded.spaces);
    assert_eq!(paid.available, funded.available);
    assert!(
        paid.space_reasons
            .iter()
            .any(|r| r.space == "sierra-maestra" && r.reason == "Rally paid here (R 3.1).")
    );
    refuse(&mut rally, &pay_path, Faction::M26, paid.revision, pay_zero);
    act(&mut rally, "paid-rally:matanzas:place:1");
    act(&mut rally, "paid-rally:finish");
    assert_eq!(rally.observe().resources[Faction::M26.index()], 1);
}

#[test]
fn raul_rally_base_removal_recomputes_recruitment() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rally-removal.json");
    let mut rally = open_no_cash_rally(&path);
    for action in ["remove", "remove:sierra-maestra:base:1", "done-removal"] {
        act(&mut rally, action);
    }
    let removed = rally.observe();
    for action in [
        "back-to-choice",
        "paid-rally:sierra-maestra:flip:0",
        "paid-rally:sierra-maestra:place:4",
    ] {
        refuse(&mut rally, &path, Faction::M26, removed.revision, action);
    }
    for action in [
        "transfer",
        "ask:0:1",
        "authorize:1",
        "paid-rally:sierra-maestra:place:1",
    ] {
        act(&mut rally, action);
    }
    assert_eq!(rally.observe().resources[Faction::M26.index()], 0);
    act(&mut rally, "paid-rally:finish");
    assert_eq!(rally.observe().owner, Faction::Syndicate);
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

fn refuse(
    session: &mut Session,
    path: &Path,
    faction: Faction,
    revision: u64,
    action: &str,
) -> String {
    let before = session.observe();
    let bytes = fs::read(path).unwrap();
    let previous = fs::read(previous_path(path)).unwrap();
    let refused = session
        .submit(faction, revision, &format!("{revision}:{action}"))
        .unwrap_err();
    assert_eq!(session.observe(), before);
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert_eq!(fs::read(previous_path(path)).unwrap(), previous);
    refused.to_string()
}
