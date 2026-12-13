use super::{
    fangio_pass::{SessionTable, advance_to_fangio},
    fangio_rally::{open_card_21_with_government_cash, two_casino_no_cash_shaded_handoff},
    persistence::act,
    routes::HAVANA_TIE_DECISIONS,
};
use cuba_libre_unfolded::{
    CardAction, CardActionKind, EventStatus, Faction, Game, HeldCash, Kind, LastingEffect,
    Observation, Operation, ResourceChange, Role, SequenceBox, State, Transfer,
    editions::Editions,
    faction_seats::{Host, Player, SeatState, View},
    reports::Reports,
    save::Session,
};
use std::{fs, path::Path, time::Instant};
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

/// Finishes 26July's open card-22 Rally after one paid Sierra Maestra space that places
/// nothing: Finish needs a paid space (R 2.3.4, 3.1, 4.1; #563). With no Resource,
/// Government gives 1 first; with Cash on the map, 26July declines the R 2.3.6 Launder.
fn finish_rally_placing_nothing(session: &mut Session) {
    if session.observe().resources[Faction::M26.index()] == 0 {
        for action in ["transfer", "ask:0:1", "authorize:1"] {
            act(session, action);
        }
    }
    act(session, "paid-rally:sierra-maestra:place:0");
    act(session, "paid-rally:finish");
    if session
        .observe()
        .choices
        .iter()
        .any(|c| c.action() == "paid-rally:decline-launder")
    {
        act(session, "paid-rally:decline-launder");
    }
}

fn open_cash_rally(path: &Path) -> Session {
    // The retained #437 shaded Fangio run's seed leaves 26July three Resources.
    let mut session = Session::create_seeded(path, 6_976_242_631_109_477_033).unwrap();
    for action in HAVANA_TIE_DECISIONS {
        act(&mut session, action);
    }
    let mut session = open_card_21_with_government_cash(session);
    for action in [
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "fangio:shaded:commit",
        "directorio:rally",
        "paid-rally:camaguey-province:place:2",
        "paid-rally:finish",
        "paid-rally:decline-launder",
        "advance-card",
        "rally",
    ] {
        act(&mut session, action);
    }
    session
}

#[test]
fn raul_cash_rally_recruits_four_and_reopens_before_declining_launder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("raul-cash-rally.json");
    let mut session = open_cash_rally(&path);
    let open = session.observe();
    let sierra = open
        .spaces
        .iter()
        .position(|space| space.id == "sierra-maestra")
        .unwrap();
    let sierra_before = &open.spaces[sierra];
    assert_eq!((sierra_before.support, sierra_before.population), (-2, 1));
    assert_eq!(open.resources[Faction::M26.index()], 3);
    let cash = HeldCash::on(&open.spaces);
    assert_eq!(
        cash.iter()
            .map(|holder| (holder.space.as_str(), holder.owner, holder.cash))
            .collect::<Vec<_>>(),
        [
            ("havana", Faction::Government, 1),
            ("havana", Faction::Directorio, 1),
        ]
    );
    let available = |view: &Observation| {
        view.available
            .iter()
            .find(|piece| piece.faction == Faction::M26 && piece.kind == Kind::Guerrilla)
            .unwrap()
            .count
    };
    assert_eq!(available(&open), 12);
    assert!(
        !sierra_before
            .pieces
            .iter()
            .any(|piece| piece.faction == Faction::M26 && piece.kind == Kind::Guerrilla)
    );

    // The standalone Cash transfer is inspectable both in Rally and in removal mode.
    for action in ["remove", "done-removal"] {
        let view = session.observe();
        assert!(
            view.choices
                .iter()
                .any(|c| c.action() == "cash-transfer" && !c.supported)
        );
        refuse(
            &mut session,
            &path,
            Faction::M26,
            view.revision,
            "cash-transfer",
        );
        act(&mut session, action);
    }

    act(&mut session, "paid-rally:sierra-maestra:place:4");
    let paid = session.observe();
    assert_eq!(paid.resources[Faction::M26.index()], 2);
    assert_eq!(available(&paid), 8);
    let sierra_after = &paid.spaces[sierra];
    assert!(
        sierra_after
            .pieces
            .iter()
            .any(|piece| piece.faction == Faction::M26
                && piece.kind == Kind::Guerrilla
                && piece.state == State::Underground
                && piece.count == 4)
    );
    assert!(
        sierra_after
            .pieces
            .iter()
            .any(|piece| piece.faction == Faction::M26
                && piece.kind == Kind::Base
                && piece.count == 1)
    );
    assert_eq!(sierra_after.support, sierra_before.support);
    assert_eq!(sierra_after.control(), sierra_before.control());
    assert_eq!(HeldCash::on(&paid.spaces), cash);

    act(&mut session, "paid-rally:finish");
    let pending = session.observe();
    assert_eq!(pending.owner, Faction::M26);
    assert_eq!(
        pending.operation,
        "26July decides whether to Launder Cash after Rally"
    );
    assert!(pending.eligibility.next_card.is_none());
    assert!(
        !pending
            .choices
            .iter()
            .any(|choice| choice.action() == "paid-rally:launder:own")
    );
    let other = pending
        .choices
        .iter()
        .find(|choice| choice.action() == "paid-rally:launder:other")
        .unwrap();
    assert!(!other.supported);
    for words in [
        "Government holds 1 Cash in Havana",
        "Directorio holds 1 Cash in Havana",
        "enable 26July",
    ] {
        assert!(other.explanation.contains(words), "{}", other.explanation);
    }
    let decline = pending
        .choices
        .iter()
        .find(|choice| choice.action() == "paid-rally:decline-launder")
        .unwrap();
    assert!(decline.explanation.contains("Raúl remains open"));
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), pending);
    for action in ["paid-rally:launder:other", "cash-transfer"] {
        assert!(
            pending
                .choices
                .iter()
                .any(|choice| choice.action() == action && !choice.supported)
        );
        refuse(&mut session, &path, Faction::M26, pending.revision, action);
    }
    act(&mut session, "paid-rally:decline-launder");
    let handoff = session.observe();
    assert_eq!(handoff.current_card, 22);
    assert_eq!(handoff.owner, Faction::Syndicate);
    assert_eq!(
        handoff.eligibility.m26_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(handoff.eligibility.next_card, None);
    let next = handoff.next.as_ref().unwrap();
    assert_eq!(next.role, "2nd Eligible");
    assert_eq!(next.options, ["Pass", "Limited Operation"]);
    assert_eq!(HeldCash::on(&handoff.spaces), cash);
    assert_eq!(
        session.reports().last().unwrap().recorded,
        Some("Operation Only")
    );
    assert_eq!(Session::open(&path, None).unwrap().observe(), handoff);
}

#[test]
fn raul_launder_requires_a_payment_but_the_payment_can_move_nothing() {
    let dir = tempfile::tempdir().unwrap();
    for paid in [false, true] {
        let path = dir.path().join(if paid {
            "no-effect.json"
        } else {
            "no-payment.json"
        });
        let mut session = open_cash_rally(&path);
        let before = session.observe();
        if !paid {
            // Without a paid space there is no Launder, and no Finish either (#563).
            let finish = before
                .choices
                .iter()
                .find(|c| c.action() == "paid-rally:finish")
                .unwrap();
            assert!(!finish.supported, "{}", finish.explanation);
            assert!(
                session
                    .submit(Faction::M26, before.revision, &finish.id)
                    .is_err()
            );
            assert_eq!(session.observe(), before);
            continue;
        }
        act(&mut session, "paid-rally:sierra-maestra:place:0");
        act(&mut session, "paid-rally:finish");
        let after = session.observe();
        assert_eq!(after.spaces, before.spaces);
        assert_eq!(
            after.resources[Faction::M26.index()],
            if paid { 2 } else { 3 }
        );
        assert_eq!(
            after
                .choices
                .iter()
                .any(|c| c.action() == "paid-rally:decline-launder" && c.supported),
            paid
        );
        if paid {
            assert_eq!(after.owner, Faction::M26);
            assert_eq!(after.paid_rally.as_ref().unwrap().resolutions.len(), 1);
            act(&mut session, "paid-rally:decline-launder");
        }
        let handoff = session.observe();
        assert_eq!(handoff.owner, Faction::Syndicate);
        assert_eq!(handoff.current_card, 22);
        assert_eq!(
            handoff.eligibility.m26_box,
            Some(SequenceBox::OperationOnly)
        );
        assert_eq!(handoff.spaces, before.spaces);
    }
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
    // A transfer commits no Rally (R 1.5.1; owner's decision of 2026-12-10, #531):
    // from a reopened copy 26July goes back, keeps Government's 3 and Passes for
    // 3 + 1 = 4 (R 2.3.3); Government stays 3 lower.
    assert!(
        open.choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.supported)
    );
    let copy = dir.path().join("raul-rally-back.json");
    std::fs::copy(&path, &copy).unwrap();
    let mut back = Session::open(&copy, None).unwrap();
    assert_eq!(back.observe(), open);
    act(&mut back, "back-to-choice");
    act(&mut back, "pass");
    let passed = back.observe();
    assert_eq!(passed.resources[Faction::M26.index()], 4);
    assert_eq!(
        passed.resources[Faction::Government.index()],
        open.resources[Faction::Government.index()]
    );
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
fn raul_rally_explains_spaces_and_refuses_an_unpaid_finish_or_records_zero_recruits() {
    let dir = tempfile::tempdir().unwrap();
    let finish_path = dir.path().join("finish.json");
    let mut zero = open_no_cash_rally(&finish_path);
    let unfunded = zero.observe();
    // Finish needs a paid space (R 2.3.4, 3.1, 4.1; #563, replacing #451): refused
    // with the save unchanged, and Back returns to 26July's choice.
    let finish = unfunded
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:finish")
        .unwrap();
    assert!(!finish.supported, "{}", finish.explanation);
    refuse(
        &mut zero,
        &finish_path,
        Faction::M26,
        unfunded.revision,
        "paid-rally:finish",
    );
    act(&mut zero, "back-to-choice");
    let back = zero.observe();
    assert_eq!(back.resources, unfunded.resources);
    assert_eq!(back.spaces, unfunded.spaces);
    assert!(back.paid_rally.is_none());
    assert_eq!(back.owner, Faction::M26);
    assert_eq!(Session::open(&finish_path, None).unwrap().observe(), back);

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
    // A removal would commit a Rally that cannot pay for a space, so it waits for the
    // Resource (local policy, #563).
    let unfunded = rally.observe().revision;
    let why = refuse(&mut rally, &path, Faction::M26, unfunded, "remove");
    assert!(
        why.contains("Rally needs 1 26July Resource for a space"),
        "{why}"
    );
    for action in ["transfer", "ask:0:1", "authorize:1"] {
        act(&mut rally, action);
    }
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
    act(&mut rally, "paid-rally:sierra-maestra:place:1");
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
    // #507: the Pass is recorded once, with the engine's committed balances, in both the
    // action record and the recorded Resources (R 1.8, 2.3.3).
    assert!(opened.eligibility.card_actions.is_empty());
    assert_eq!(
        passed.eligibility.card_actions,
        [CardAction {
            faction: Faction::M26,
            kind: CardActionKind::Pass { from: 3, to: 4 },
        }]
    );
    assert_eq!(
        passed.recorded_resources,
        [ResourceChange {
            faction: Faction::M26,
            from: 3,
            to: 4,
        }]
    );
    assert_eq!(passed.passed, [false, true, false, false]);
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

/// On the retained unshaded Fangio / Directorio Pass route, Havana sits at Passive Support
/// with Government Cash and Directorio remains Eligible. 26July Rally must exclude Havana
/// (contrast Directorio rallying Havana on card 21), allow Sierra Maestra `place:4`, and
/// offer other-faction-only `Launder · Government Cash` before handing Syndicate 2nd Eligible.
#[test]
fn raul_unshaded_route_blocks_havana_passive_support_and_offers_other_only_launder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("raul-unshaded-rally.json");
    let mut session = Session::create_seeded(&path, 6_976_242_631_109_477_033).unwrap();
    for action in HAVANA_TIE_DECISIONS {
        act(&mut session, action);
    }
    let mut session = advance_to_fangio(session);
    for action in [
        "event:unshaded",
        "fangio:shift:havana",
        "directorio:pass",
        "advance-card",
    ] {
        act(&mut session, action);
    }

    let opened = session.observe();
    let havana = opened.spaces.iter().find(|s| s.id == "havana").unwrap();
    assert_eq!(havana.support, 1, "Havana must be at Passive Support");
    assert_eq!(opened.eligibility.eligible, [false, true, true, true]);
    assert_eq!(opened.resources[Faction::M26.index()], 3);
    let cash = HeldCash::on(&opened.spaces);
    assert_eq!(
        cash.iter()
            .map(|h| (h.space.as_str(), h.owner, h.cash))
            .collect::<Vec<_>>(),
        [("havana", Faction::Government, 1)]
    );

    act(&mut session, "rally");
    let rally = session.observe();
    assert!(
        rally
            .space_reasons
            .iter()
            .any(|r| r.space == "havana" && r.reason == "Passive Support blocks Rally."),
        "Havana Passive Support must block 26July Rally: {:?}",
        rally.space_reasons
    );
    assert!(
        !rally
            .choices
            .iter()
            .any(|c| c.supported && c.action().starts_with("paid-rally:havana:")),
        "no supported paid-rally choice may target Havana at Passive Support"
    );
    assert!(
        rally
            .choices
            .iter()
            .any(|c| c.supported && c.action() == "paid-rally:sierra-maestra:place:4")
    );

    act(&mut session, "paid-rally:sierra-maestra:place:4");
    let paid = session.observe();
    assert_eq!(paid.resources[Faction::M26.index()], 2);
    let avail = paid
        .available
        .iter()
        .find(|p| p.faction == Faction::M26 && p.kind == Kind::Guerrilla)
        .unwrap()
        .count;
    assert_eq!(avail, 8);
    let sierra = paid
        .spaces
        .iter()
        .find(|s| s.id == "sierra-maestra")
        .unwrap();
    assert!(sierra.pieces.iter().any(|p| {
        p.faction == Faction::M26
            && p.kind == Kind::Guerrilla
            && p.state == State::Underground
            && p.count == 4
    }));
    assert_eq!(HeldCash::on(&paid.spaces), cash);

    act(&mut session, "paid-rally:finish");
    let pending = session.observe();
    assert_eq!(pending.owner, Faction::M26);
    assert!(
        pending
            .paid_rally
            .as_ref()
            .is_some_and(|r| r.launder_pending)
    );
    assert!(
        !pending
            .choices
            .iter()
            .any(|c| c.action() == "paid-rally:launder:own")
    );
    let other = pending
        .choices
        .iter()
        .find(|c| c.action() == "paid-rally:launder:other")
        .unwrap();
    assert!(!other.supported);
    assert_eq!(other.label, "Launder · Government Cash");
    assert!(
        other
            .explanation
            .contains("Government holds 1 Cash in Havana")
            && !other.explanation.contains("Directorio holds")
            && other.explanation.contains("enable 26July"),
        "{}",
        other.explanation
    );

    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), pending);
    refuse(
        &mut session,
        &path,
        Faction::M26,
        pending.revision,
        "paid-rally:launder:other",
    );

    act(&mut session, "paid-rally:decline-launder");
    let handoff = session.observe();
    assert_eq!(handoff.current_card, 22);
    assert_eq!(handoff.owner, Faction::Syndicate);
    assert_eq!(
        handoff.eligibility.m26_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(handoff.eligibility.next_card, None);
    let next = handoff.next.as_ref().unwrap();
    assert_eq!(next.role, "2nd Eligible");
    assert_eq!(next.options, ["Pass", "Limited Operation"]);
    assert_eq!(HeldCash::on(&handoff.spaces), cash);
    assert_eq!(Session::open(&path, None).unwrap().observe(), handoff);
}

/// Public proclamations and newspaper Editions on card 22 (Raúl):
/// - Publishing and reading a card 22 proclamation, refusing a second post without mutating
///   the save, preserving it across reopen and handoff, and separating speech from committed
///   results and the current decision.
/// - Agent-held 26July committing Pass or Cash-bearing paid Rally (after declining Launder)
///   produces a factual Edition for the human distinguishing committed results from Syndicate's
///   open decision, while human-committed actions leave no Edition due or open.
#[test]
fn raul_proclamations_and_editions_separate_speech_results_and_open_decisions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("raul-proclamation.json");
    let mut session = Session::create_seeded(&path, 6_976_242_631_109_477_033).unwrap();
    for action in HAVANA_TIE_DECISIONS {
        act(&mut session, action);
    }
    let mut session = advance_to_fangio(session);
    for action in [
        "event:unshaded",
        "fangio:shift:havana",
        "directorio:pass",
        "advance-card",
    ] {
        act(&mut session, action);
    }

    let opened = session.observe();
    let reports_before = session.reports();
    let m26_speech = "26July weighs Pass versus Rally on Raúl.";
    session
        .publish_as_human(Faction::M26, opened.revision, 22, m26_speech)
        .unwrap();
    assert_eq!(session.observe(), opened);
    assert_eq!(session.reports(), reports_before);
    assert_eq!(session.proclamations().len(), 1);
    assert_eq!(session.proclamations()[0].card, 22);
    assert_eq!(session.proclamations()[0].author, Faction::M26);
    assert_eq!(session.proclamations()[0].text, m26_speech);

    // Speech stays separate from committed results and current decision in faction views.
    let players = [Player::Human; 4];
    let m26_view = View::of(
        &session.observe(),
        session.reports(),
        session.proclamations(),
        Faction::M26,
        players,
    );
    assert!(!m26_view.proclamations.can_publish);
    assert_eq!(m26_view.proclamations.published.len(), 1);
    assert_eq!(m26_view.decision.faction, Some(Faction::M26));
    assert!(m26_view.decision.yours);
    assert!(
        m26_view
            .results
            .iter()
            .all(|r| !format!("{r:?}").contains(m26_speech))
    );

    // Second post by 26July on card 22 is refused without mutating save or state.
    let bytes = fs::read(&path).unwrap();
    let previous = fs::read(previous_path(&path)).unwrap();
    let err = session
        .publish_as_human(Faction::M26, opened.revision, 22, "Second post refused.")
        .unwrap_err();
    assert!(err.to_string().contains("already published"), "{err}");
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::read(previous_path(&path)).unwrap(), previous);
    assert_eq!(session.proclamations().len(), 1);

    // Preserved across reopen and Pass handoff; Syndicate can publish once at handoff.
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.proclamations().len(), 1);
    assert_eq!(session.proclamations()[0].text, m26_speech);
    act(&mut session, "pass");
    let passed = session.observe();
    let syn_speech = "Syndicate inspects its 1st Eligible Raúl handoff.";
    session
        .publish_as_human(Faction::Syndicate, passed.revision, 22, syn_speech)
        .unwrap();
    assert!(
        session
            .publish_as_human(Faction::Syndicate, passed.revision, 22, "Duplicate.")
            .is_err()
    );
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), passed);
    assert_eq!(reopened.proclamations().len(), 2);
    assert_eq!(reopened.proclamations()[0].text, m26_speech);
    assert_eq!(reopened.proclamations()[1].text, syn_speech);
    let syn_view = View::of(
        &reopened.observe(),
        reopened.reports(),
        reopened.proclamations(),
        Faction::Syndicate,
        players,
    );
    assert!(!syn_view.proclamations.can_publish);
    assert_eq!(syn_view.decision.faction, Some(Faction::Syndicate));
    assert_eq!(
        syn_view.results.last().unwrap().summary.as_deref(),
        Some("26July receives 1 Resource, 3 → 4.")
    );
    assert!(
        syn_view
            .results
            .iter()
            .all(|r| !format!("{r:?}").contains(syn_speech))
    );

    // Newspaper Editions on card 22: helper running checked Game + Reports + Editions.
    let run_editions = |setup: &[&str], actions: &[&str], m26_is_human: bool| {
        let mut game = Game::opening_with_seed(6_976_242_631_109_477_033);
        let submit = |game: &mut Game, action: &str| {
            let before = game.observe();
            let choice = before
                .choices
                .iter()
                .find(|c| c.action() == action)
                .unwrap_or_else(|| panic!("missing offered choice {action}"));
            let owner = choice.owner;
            game.submit(owner, before.revision, &choice.id).unwrap();
            (owner, ())
        };
        for action in HAVANA_TIE_DECISIONS {
            submit(&mut game, action);
        }
        for action in [
            "event:shaded",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            "syndicate:construct-profit",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:government:troops",
            "profit:commit",
            "end-construct",
            "advance-card",
        ] {
            submit(&mut game, action);
        }
        for action in setup {
            submit(&mut game, action);
        }
        let open_seen = game.observe();
        let mut reports = Reports::new(&open_seen);
        let mut editions = Editions::from(&open_seen);
        let plays = [true, m26_is_human, true, true];
        let mut due_editions = Vec::new();
        for action in actions {
            let (owner, ()) = submit(&mut game, action);
            let seen = game.observe();
            reports.record(&seen);
            editions.decided(&seen, owner, |told| reports.since(told), plays);
            while editions.due() {
                editions.open_next();
                let (_, edition) = editions.open().unwrap();
                due_editions.push(edition.report.clone());
                editions.put_away();
            }
        }
        assert!(editions.open().is_none());
        (game.observe(), due_editions)
    };

    // Route 1: Pass on card 22 (agent-held produces 1 factual Edition; human produces none).
    let pass_setup = [
        "event:unshaded",
        "fangio:shift:havana",
        "directorio:pass",
        "advance-card",
    ];
    let (obs_agent_pass, agent_pass_editions) = run_editions(&pass_setup, &["pass"], false);
    assert_eq!(agent_pass_editions.len(), 1);
    assert_eq!(agent_pass_editions[0].faction, Faction::M26);
    assert!(agent_pass_editions[0].complete);
    assert_eq!(agent_pass_editions[0].recorded, Some("Pass"));
    assert_eq!(
        agent_pass_editions[0].summary.as_deref(),
        Some("26July receives 1 Resource, 3 → 4.")
    );
    assert_eq!(obs_agent_pass.owner, Faction::Syndicate);
    assert_eq!(obs_agent_pass.next.as_ref().unwrap().role, "1st Eligible");
    let (_, human_pass_editions) = run_editions(&pass_setup, &["pass"], true);
    assert!(human_pass_editions.is_empty());

    // Route 2: Cash-bearing paid Rally + decline Launder on card 22.
    let rally_setup = [
        "event:shaded",
        "fangio:shaded:open:las-villas",
        "fangio:shaded:cash:havana:directorio:underground",
        "fangio:shaded:commit",
        "directorio:rally",
        "paid-rally:camaguey-province:place:2",
        "paid-rally:finish",
        "paid-rally:decline-launder",
        "advance-card",
    ];
    let rally_actions = [
        "rally",
        "paid-rally:sierra-maestra:place:4",
        "paid-rally:finish",
        "paid-rally:decline-launder",
    ];
    let (obs_agent_rally, agent_rally_editions) = run_editions(&rally_setup, &rally_actions, false);
    assert_eq!(agent_rally_editions.len(), 1);
    assert_eq!(agent_rally_editions[0].faction, Faction::M26);
    assert!(agent_rally_editions[0].complete);
    assert_eq!(agent_rally_editions[0].recorded, Some("Operation Only"));
    assert_eq!(agent_rally_editions[0].spaces, ["Sierra Maestra"]);
    assert_eq!(obs_agent_rally.owner, Faction::Syndicate);
    assert_eq!(obs_agent_rally.next.as_ref().unwrap().role, "2nd Eligible");
    let (_, human_rally_editions) = run_editions(&rally_setup, &rally_actions, true);
    assert!(human_rally_editions.is_empty());
}

#[test]
fn paid_rally_seat_interruption_notes_and_absent_rally_refusals() {
    let dir = tempfile::tempdir().unwrap();
    let players = [Player::Human; 4];

    // 1. Fangio transfer interruption: Government authorizes while Directorio remains
    // the Rallying faction and seat views name Directorio's open Rally.
    let fangio_path = dir.path().join("fangio-interruption.json");
    let mut fangio = two_casino_no_cash_shaded_handoff(&fangio_path);
    for action in ["directorio:rally", "transfer", "ask:0:1"] {
        act(&mut fangio, action);
    }
    let fangio_obs = fangio.observe();
    assert_eq!(fangio_obs.owner, Faction::Government);
    assert_eq!(fangio_obs.executing, Some(Faction::Directorio));
    assert_eq!(
        fangio_obs.paid_rally.as_ref().unwrap().faction,
        Faction::Directorio
    );
    assert_eq!(
        Session::open(&fangio_path, None).unwrap().observe(),
        fangio_obs
    );
    for seat in [Faction::Government, Faction::Directorio] {
        let view = View::of(
            &fangio_obs,
            fangio.reports(),
            fangio.proclamations(),
            seat,
            players,
        );
        assert!(
            view.decision
                .note
                .contains("Directorio’s Rally remains open during this decision."),
            "{seat:?}: {}",
            view.decision.note
        );
    }

    // 2. Raúl transfer interruption: Government authorizes while 26July remains
    // the Rallying faction, owns withdrawal before and after a paid space, and seat
    // views name 26July's open Rally.
    let raul_path = dir.path().join("raul-interruption.json");
    let mut raul = open_cash_rally(&raul_path);
    for action in ["transfer", "ask:0:1"] {
        act(&mut raul, action);
    }
    let raul_before = raul.observe();
    assert_eq!(raul_before.owner, Faction::Government);
    assert_eq!(raul_before.executing, Some(Faction::M26));
    assert_eq!(
        raul_before.paid_rally.as_ref().unwrap().faction,
        Faction::M26
    );
    assert_eq!(
        Session::open(&raul_path, None).unwrap().observe(),
        raul_before
    );
    assert!(
        raul_before
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.owner == Faction::M26 && c.supported)
    );
    for seat in [Faction::Government, Faction::M26] {
        let view = View::of(
            &raul_before,
            raul.reports(),
            raul.proclamations(),
            seat,
            players,
        );
        assert!(
            view.decision
                .note
                .contains("26July’s Rally remains open during this decision."),
            "{seat:?}: {}",
            view.decision.note
        );
    }
    act(&mut raul, "back-to-choice");
    assert!(raul.observe().paid_rally.is_none());

    // Reopen on Raúl, pay one space, open a transfer request, and verify 26July's
    // withdrawal choice (`paid-rally:withdraw`) and seat note after committed effect.
    for action in [
        "rally",
        "paid-rally:sierra-maestra:place:4",
        "transfer",
        "ask:0:1",
    ] {
        act(&mut raul, action);
    }
    let raul_after = raul.observe();
    assert_eq!(raul_after.owner, Faction::Government);
    assert_eq!(raul_after.executing, Some(Faction::M26));
    assert!(
        raul_after
            .choices
            .iter()
            .any(|c| c.action() == "paid-rally:withdraw" && c.owner == Faction::M26 && c.supported)
    );
    let gov_view = View::of(
        &raul_after,
        raul.reports(),
        raul.proclamations(),
        Faction::Government,
        players,
    );
    assert!(
        gov_view
            .decision
            .note
            .contains("26July’s Rally remains open during this decision."),
        "{}",
        gov_view.decision.note
    );

    // 3. Absent Rally (card 22 before opening) and retained finished Rally (card 20):
    // paid-rally and exchange submissions are refused cleanly without mutation.
    let before_open_path = dir.path().join("raul-before-open.json");
    let mut before_open = two_casino_no_cash_shaded_handoff(&before_open_path);
    for action in ["directorio:pass", "advance-card"] {
        act(&mut before_open, action);
    }
    let rev = before_open.observe().revision;
    for action in [
        "paid-rally:sierra-maestra:place:1",
        "paid-rally:exchange:commit",
        "paid-rally:exchange:cash:1:available",
        "paid-rally:finish",
    ] {
        refuse(
            &mut before_open,
            &before_open_path,
            Faction::M26,
            rev,
            action,
        );
    }

    let card20_path = dir.path().join("card-20-absent-rally-refusals.json");
    let mut card20 = Session::create_seeded(&card20_path, Session::KIDNAP_ROLLS_1).unwrap();
    for action in HAVANA_TIE_DECISIONS {
        act(&mut card20, action);
    }
    let card20_rev = card20.observe().revision;
    for action in [
        "paid-rally:camaguey-province:place:1",
        "paid-rally:exchange:commit",
        "paid-rally:exchange:cash:1:available",
        "paid-rally:finish",
    ] {
        refuse(&mut card20, &card20_path, Faction::M26, card20_rev, action);
        refuse(
            &mut card20,
            &card20_path,
            Faction::Directorio,
            card20_rev,
            action,
        );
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

#[test]
fn raul_operation_only_handoff_preview_settlement_and_pass_routes() {
    let dir = tempfile::tempdir().unwrap();

    // 1. No-Cash Rally: pending Transfer request gives decision to giver without handoff;
    // Finish preview and committed handoff agree on Operation Only, Syndicate 2nd Eligible,
    // and inspection-only choices; reopen reproduces it.
    let no_cash_path = dir.path().join("raul-no-cash-handoff.json");
    let mut no_cash = open_no_cash_rally(&no_cash_path);
    for action in ["transfer", "ask:0:3"] {
        act(&mut no_cash, action);
    }
    let asking = no_cash.observe();
    assert_eq!(asking.owner, Faction::Government);
    assert_eq!(asking.eligibility.m26_box, None);
    assert!(asking.next.is_none());
    act(&mut no_cash, "authorize:3");
    act(&mut no_cash, "paid-rally:sierra-maestra:place:4");
    let open = no_cash.observe();
    assert_eq!(open.owner, Faction::M26);
    assert_eq!(open.eligibility.m26_box, None);
    assert!(open.next.is_none());
    let finish_preview = open
        .choices
        .iter()
        .find(|choice| choice.action() == "paid-rally:finish")
        .unwrap()
        .preview
        .as_ref()
        .unwrap();
    assert_eq!(finish_preview.records, Some(SequenceBox::OperationOnly));
    let expected_next = finish_preview.next.as_ref().unwrap();
    assert_eq!(
        (expected_next.faction, expected_next.role.as_str()),
        (Faction::Syndicate, "2nd Eligible")
    );
    assert_eq!(expected_next.options, ["Pass", "Limited Operation"]);
    act(&mut no_cash, "paid-rally:finish");
    let handoff = no_cash.observe();
    assert_eq!(handoff.current_card, 22);
    assert_eq!(handoff.owner, Faction::Syndicate);
    assert_eq!(handoff.eligibility.first, Faction::M26);
    assert_eq!(handoff.eligibility.second, Some(Faction::Syndicate));
    assert_eq!(
        handoff.eligibility.m26_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(handoff.eligibility.next_card, None);
    assert_eq!(handoff.next.as_ref(), Some(expected_next));
    assert!(!handoff.choices.is_empty());
    assert!(handoff.choices.iter().all(|choice| {
        choice.owner == Faction::Syndicate
            && (choice.supported
                == matches!(
                    choice.action(),
                    "syndicate:pass" | "syndicate:limited-operation"
                ))
    }));
    assert_eq!(
        Session::open(&no_cash_path, None).unwrap().observe(),
        handoff
    );

    // 2. Cash-bearing Rally: Finish opens Launder with 26July keeping decision and no handoff;
    // Finish without laundering preview and commit agree on the same Syndicate 2nd Eligible handoff.
    let cash_path = dir.path().join("raul-cash-handoff.json");
    let mut cash = open_cash_rally(&cash_path);
    act(&mut cash, "paid-rally:sierra-maestra:place:4");
    let before_finish = cash.observe();
    let launder_preview = before_finish
        .choices
        .iter()
        .find(|choice| choice.action() == "paid-rally:finish")
        .unwrap()
        .preview
        .as_ref()
        .unwrap();
    assert_eq!(launder_preview.records, None);
    assert!(launder_preview.next.is_none());
    act(&mut cash, "paid-rally:finish");
    let pending = cash.observe();
    assert_eq!(pending.owner, Faction::M26);
    assert_eq!(pending.eligibility.m26_box, None);
    assert!(pending.next.is_none());
    let decline_preview = pending
        .choices
        .iter()
        .find(|choice| choice.action() == "paid-rally:decline-launder")
        .unwrap()
        .preview
        .as_ref()
        .unwrap();
    assert_eq!(decline_preview.records, Some(SequenceBox::OperationOnly));
    assert_eq!(decline_preview.next.as_ref(), Some(expected_next));
    act(&mut cash, "paid-rally:decline-launder");
    let cash_handoff = cash.observe();
    assert_eq!(cash_handoff.current_card, 22);
    assert_eq!(cash_handoff.owner, Faction::Syndicate);
    assert_eq!(
        cash_handoff.eligibility.m26_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(cash_handoff.eligibility.next_card, None);
    assert_eq!(cash_handoff.next.as_ref(), Some(expected_next));
    assert!(cash_handoff.choices.iter().all(|choice| {
        choice.owner == Faction::Syndicate
            && (choice.supported
                == matches!(
                    choice.action(),
                    "syndicate:pass" | "syndicate:limited-operation"
                ))
    }));
    assert!(
        cash_handoff
            .choices
            .iter()
            .any(|choice| choice.action() == "cash-transfer" && !choice.supported)
    );
    assert_eq!(
        Session::open(&cash_path, None).unwrap().observe(),
        cash_handoff
    );

    // 3. 26July Passes on Raúl -> Syndicate becomes 1st Eligible with its first-eligible inspection menu.
    let pass_path = dir.path().join("raul-pass-handoff.json");
    let mut pass_session = two_casino_no_cash_shaded_handoff(&pass_path);
    for action in ["directorio:pass", "advance-card"] {
        act(&mut pass_session, action);
    }
    let opening = pass_session.observe();
    let pass_preview = opening
        .choices
        .iter()
        .find(|choice| choice.action() == "pass")
        .unwrap()
        .preview
        .as_ref()
        .unwrap();
    assert_eq!(pass_preview.records, Some(SequenceBox::Pass));
    let pass_next = pass_preview.next.as_ref().unwrap();
    assert_eq!(
        (pass_next.faction, pass_next.role.as_str()),
        (Faction::Syndicate, "1st Eligible")
    );
    act(&mut pass_session, "pass");
    let passed = pass_session.observe();
    assert_eq!(passed.owner, Faction::Syndicate);
    assert_eq!(passed.eligibility.first, Faction::Syndicate);
    assert_eq!(passed.next.as_ref(), Some(pass_next));
    assert!(
        passed
            .choices
            .iter()
            .all(|choice| !choice.supported && choice.owner == Faction::Syndicate)
    );
    assert!(
        passed
            .choices
            .iter()
            .any(|choice| choice.action() == "event:unshaded")
    );
    assert!(
        passed
            .choices
            .iter()
            .any(|choice| choice.action() == "event:shaded")
    );
    assert!(passed.choices.iter().any(|choice| {
        choice.action() == "syndicate:rally" && choice.label == "Rally · Operation"
    }));
}

#[test]
fn syndicate_pass_on_raul_after_directorio_fangio_pass_hands_off_to_directorio() {
    use cuba_libre_unfolded::faction_seats::Stands;
    let dir = tempfile::tempdir().unwrap();

    // Test a funded Rally that places nothing, paid Rally (no Cash), and Cash-bearing paid Rally
    // after declining Launder, all from played Fangio histories where Directorio Passed.
    for route in ["paid-nothing", "paid-no-cash", "paid-cash-decline-launder"] {
        let path = dir.path().join(format!("raul-dir-handoff-{route}.json"));
        let mut session = match route {
            "paid-nothing" => {
                let mut s = open_no_cash_rally(&path);
                finish_rally_placing_nothing(&mut s);
                s
            }
            "paid-no-cash" => {
                let mut s = open_no_cash_rally(&path);
                for action in [
                    "transfer",
                    "ask:0:3",
                    "authorize:3",
                    "paid-rally:sierra-maestra:place:4",
                    "paid-rally:finish",
                ] {
                    act(&mut s, action);
                }
                s
            }
            "paid-cash-decline-launder" => {
                let mut s = Session::create_seeded(&path, 6_976_242_631_109_477_033).unwrap();
                for action in HAVANA_TIE_DECISIONS {
                    act(&mut s, action);
                }
                let mut s = advance_to_fangio(s);
                for action in [
                    "event:unshaded",
                    "fangio:shift:havana",
                    "directorio:pass",
                    "advance-card",
                    "rally",
                    "paid-rally:sierra-maestra:place:4",
                    "paid-rally:finish",
                    "paid-rally:decline-launder",
                ] {
                    act(&mut s, action);
                }
                s
            }
            _ => unreachable!(),
        };

        let before = session.observe();
        let has_cash = route == "paid-cash-decline-launder";
        let syn_before = before.resources[Faction::Syndicate.index()];
        assert_eq!(before.current_card, 22);
        assert_eq!(before.preview_card, 23);
        assert_eq!(before.owner, Faction::Syndicate);
        assert_eq!(before.eligibility.eligible, [false, true, true, true]);
        assert_eq!(before.eligibility.m26_box, Some(SequenceBox::OperationOnly));
        assert_eq!(before.eligibility.syndicate_box, None);
        assert_eq!(before.eligibility.next_card, None);

        let pass = before
            .choices
            .iter()
            .find(|c| c.action() == "syndicate:pass")
            .expect("syndicate:pass offered");
        assert!(pass.supported);
        assert_eq!(pass.owner, Faction::Syndicate);
        let preview = pass.preview.as_ref().expect("syndicate:pass preview");
        assert_eq!(preview.records, Some(SequenceBox::Pass));
        assert!(preview.next_card.is_none());
        assert_eq!(preview.resources.len(), 1);
        assert_eq!(preview.resources[0].faction, Faction::Syndicate);
        assert_eq!(
            (preview.resources[0].from, preview.resources[0].to),
            (syn_before, syn_before + 1)
        );
        let next_preview = preview
            .next
            .as_ref()
            .expect("Directorio handoff in preview");
        assert_eq!(next_preview.faction, Faction::Directorio);
        assert_eq!(next_preview.role, "2nd Eligible");
        assert_eq!(next_preview.options, ["Pass", "Limited Operation"]);
        assert!(
            preview
                .on_commit
                .iter()
                .any(|i| i.text == "Syndicate stays Eligible for card 23"),
            "{:?}",
            preview.on_commit
        );

        let players = [Player::Human; 4];
        let syn_view = View::of(
            &before,
            session.reports(),
            session.proclamations(),
            Faction::Syndicate,
            players,
        );
        assert_eq!(syn_view.decision.stands, Stands::Open);
        assert_eq!(syn_view.decision.faction, Some(Faction::Syndicate));
        assert!(syn_view.decision.yours);
        assert!(syn_view.proclamations.can_publish);
        assert_eq!(
            syn_view
                .choices
                .iter()
                .any(|c| c.id.ends_with(":cash-transfer")),
            has_cash
        );

        // Wrong-seat, stale and unsupported submissions preserve position and save.
        for (faction, rev, action) in [
            (Faction::M26, before.revision, "syndicate:pass"),
            (Faction::Government, before.revision, "syndicate:pass"),
            (Faction::Directorio, before.revision, "syndicate:pass"),
            (Faction::Syndicate, before.revision - 1, "syndicate:pass"),
            (Faction::Syndicate, before.revision, "syndicate:construct"),
            (Faction::Syndicate, before.revision, "syndicate:rally"),
        ] {
            refuse(&mut session, &path, faction, rev, action);
        }
        if has_cash {
            refuse(
                &mut session,
                &path,
                Faction::Syndicate,
                before.revision,
                "cash-transfer",
            );
        }

        // Commit Pass as Syndicate; verify factual Edition for agent-held Syndicate and
        // zero Editions when human plays Syndicate.
        let mut agent_reports = Reports::new(&before);
        let mut agent_editions = Editions::from(&before);
        let mut human_editions = Editions::from(&before);
        act(&mut session, "syndicate:pass");
        let after = session.observe();
        agent_reports.record(&after);
        agent_editions.decided(
            &after,
            Faction::Syndicate,
            |told| agent_reports.since(told),
            [true, true, true, false],
        );
        assert!(agent_editions.due());
        agent_editions.open_next();
        let (_, edition) = agent_editions
            .open()
            .expect("Edition published for agent-held Syndicate Pass -> Directorio");
        assert_eq!(edition.report.faction, Faction::Syndicate);
        assert_eq!(edition.report.recorded, Some("Pass"));
        assert!(edition.report.complete);
        assert!(
            edition
                .report
                .notes
                .iter()
                .flat_map(|n| &n.lines)
                .any(|l| l == "Next: Directorio, 2nd Eligible."),
            "{:?}",
            edition.report.notes
        );
        human_editions.decided(
            &after,
            Faction::Syndicate,
            |told| agent_reports.since(told),
            [true, true, true, true],
        );
        assert!(!human_editions.due());
        assert_eq!(after.current_card, 22);
        assert_eq!(after.preview_card, 23);
        assert_eq!(after.resources[Faction::Syndicate.index()], syn_before + 1);
        assert!(after.passed[Faction::Syndicate.index()]);
        assert_eq!(after.recorded_resources.len(), 1);
        assert_eq!(after.recorded_resources[0].faction, Faction::Syndicate);
        assert_eq!(
            (
                after.recorded_resources[0].from,
                after.recorded_resources[0].to
            ),
            (syn_before, syn_before + 1)
        );
        assert_eq!(after.owner, Faction::Directorio);
        assert_eq!(after.eligibility.first, Faction::M26);
        assert_eq!(after.eligibility.second, Some(Faction::Directorio));
        assert_eq!(after.eligibility.m26_box, Some(SequenceBox::OperationOnly));
        assert_eq!(after.eligibility.syndicate_box, Some(SequenceBox::Pass));
        assert_eq!(after.eligibility.next_card, None);
        assert_eq!(after.eligibility.eligible, [false, true, true, true]);
        assert_eq!(after.next.as_ref(), Some(next_preview));

        assert!(
            after
                .choices
                .iter()
                .all(|c| !c.supported && c.owner == Faction::Directorio)
        );
        assert!(
            after
                .choices
                .iter()
                .any(|c| c.action() == "directorio:pass")
        );
        assert!(
            after
                .choices
                .iter()
                .any(|c| c.action() == "directorio:limited-operation")
        );
        assert_eq!(
            after.choices.iter().any(|c| c.action() == "cash-transfer"),
            has_cash
        );

        let report = session.reports().last().unwrap().clone();
        assert_eq!(report.faction, Faction::Syndicate);
        assert_eq!(report.card, 22);
        assert_eq!(report.role, "2nd Eligible");
        assert_eq!(report.recorded, Some("Pass"));
        assert!(report.complete);
        assert!(
            report
                .notes
                .iter()
                .flat_map(|n| &n.lines)
                .any(|l| l == "Next: Directorio, 2nd Eligible."),
            "{:?}",
            report.notes
        );

        let dir_view = View::of(
            &after,
            session.reports(),
            session.proclamations(),
            Faction::Directorio,
            players,
        );
        assert_eq!(dir_view.decision.stands, Stands::BuildEnds);
        assert_eq!(dir_view.decision.faction, Some(Faction::Directorio));
        assert!(!dir_view.decision.yours);
        assert!(dir_view.proclamations.can_publish);
        assert!(
            dir_view.decision.note.contains("2nd Eligible"),
            "{}",
            dir_view.decision.note
        );
        if has_cash {
            let gov_view = View::of(
                &after,
                session.reports(),
                session.proclamations(),
                Faction::Government,
                players,
            );
            assert!(
                gov_view
                    .choices
                    .iter()
                    .any(|c| c.id.ends_with(":cash-transfer") && !c.supported)
            );
        }

        // Refuse inspection-only Directorio choices, stale Directorio/Syndicate and wrong-seat submissions.
        for (faction, rev, action) in [
            (Faction::Directorio, after.revision, "directorio:pass"),
            (
                Faction::Directorio,
                after.revision,
                "directorio:limited-operation",
            ),
            (Faction::Directorio, before.revision, "directorio:pass"),
            (
                Faction::Directorio,
                before.revision,
                "directorio:limited-operation",
            ),
            (Faction::Syndicate, before.revision, "syndicate:pass"),
            (Faction::Syndicate, after.revision, "syndicate:pass"),
            (Faction::Government, after.revision, "directorio:pass"),
            (Faction::M26, after.revision, "advance-card"),
        ] {
            refuse(&mut session, &path, faction, rev, action);
        }

        // Same-build reopen restores exact state and reports.
        let reopened = Session::open(&path, None).unwrap();
        assert_eq!(reopened.observe(), after);
        assert_eq!(reopened.reports(), session.reports());
    }
}

#[test]
fn syndicate_pass_on_raul_after_directorio_fangio_rally_settles_card_once() {
    use cuba_libre_unfolded::faction_seats::Stands;
    let dir = tempfile::tempdir().unwrap();

    // Both a Rally placing nothing and paid Cash-bearing Rally (after declining Launder) when
    // Directorio rallied on Fangio (so Syndicate is the last Eligible faction on Raúl).
    for paid in [false, true] {
        let path = dir.path().join(if paid {
            "raul-settle-paid.json"
        } else {
            "raul-settle-zero.json"
        });
        let mut session = open_cash_rally(&path);
        if paid {
            act(&mut session, "paid-rally:sierra-maestra:place:4");
            act(&mut session, "paid-rally:finish");
            act(&mut session, "paid-rally:decline-launder");
        } else {
            finish_rally_placing_nothing(&mut session);
        }

        let before = session.observe();
        let syn_before = before.resources[Faction::Syndicate.index()];
        assert_eq!(before.current_card, 22);
        assert_eq!(before.preview_card, 23);
        assert_eq!(before.owner, Faction::Syndicate);
        assert_eq!(before.eligibility.eligible, [false, true, false, true]);

        let pass = before
            .choices
            .iter()
            .find(|c| c.action() == "syndicate:pass")
            .expect("syndicate:pass offered");
        assert!(pass.supported);
        let preview = pass.preview.as_ref().expect("syndicate:pass preview");
        assert_eq!(preview.records, Some(SequenceBox::Pass));
        assert!(preview.next.is_none());
        let next_card = preview
            .next_card
            .expect("Pass preview settles card 22 when Directorio rallied on Fangio");
        assert_eq!(next_card.map(|r| r.eligible), [true, false, true, true]);
        assert!(
            preview
                .on_commit
                .iter()
                .any(|i| i.text == "26July · Ineligible for card 23 · executed Rally"),
            "{:?}",
            preview.on_commit
        );
        assert!(
            preview
                .on_commit
                .iter()
                .any(|i| i.text == "Syndicate · Eligible for card 23 · Passed"),
            "{:?}",
            preview.on_commit
        );

        // Agent-held Syndicate Pass generates a factual Edition for the human;
        // human-played Syndicate Pass generates none.
        let mut agent_reports = Reports::new(&before);
        let mut agent_editions = Editions::from(&before);
        let mut human_editions = Editions::from(&before);
        act(&mut session, "syndicate:pass");
        let after = session.observe();
        let reports = session.reports();
        agent_reports.record(&after);
        agent_editions.decided(
            &after,
            Faction::Syndicate,
            |told| agent_reports.since(told),
            [true, true, true, false],
        );
        assert!(agent_editions.due());
        agent_editions.open_next();
        let (_, edition) = agent_editions
            .open()
            .expect("Edition published for agent-held Syndicate Pass");
        assert_eq!(edition.report.faction, Faction::Syndicate);
        assert_eq!(edition.report.recorded, Some("Pass"));
        assert!(edition.report.complete);
        human_editions.decided(
            &after,
            Faction::Syndicate,
            |told| agent_reports.since(told),
            [true, true, true, true],
        );
        assert!(!human_editions.due());

        assert_eq!(after.current_card, 22);
        assert_eq!(after.preview_card, 23);
        assert_eq!(after.resources[Faction::Syndicate.index()], syn_before + 1);
        assert!(after.passed[Faction::Syndicate.index()]);
        assert_eq!(after.eligibility.m26_box, Some(SequenceBox::OperationOnly));
        assert_eq!(after.eligibility.syndicate_box, Some(SequenceBox::Pass));
        assert_eq!(after.eligibility.next_card, Some(next_card));
        assert_eq!(after.eligibility.eligible, [true, false, true, true]);
        assert!(after.next.is_none());
        assert!(after.choices.is_empty());

        let report = reports.last().unwrap();
        assert_eq!(report.faction, Faction::Syndicate);
        assert_eq!(report.card, 22);
        assert_eq!(report.role, "2nd Eligible");
        assert_eq!(report.recorded, Some("Pass"));
        assert!(report.complete);
        assert!(
            report.notes.iter().flat_map(|n| &n.lines).any(|l| l
                == "Card 23: Government, Directorio and Syndicate Eligible, 26July Ineligible."),
            "{:?}",
            report.notes
        );

        let players = [Player::Human; 4];
        for faction in Faction::ALL {
            let view = View::of(
                &after,
                reports.clone(),
                session.proclamations(),
                faction,
                players,
            );
            assert_eq!(view.decision.stands, Stands::BuildEnds);
            assert_eq!(view.decision.faction, None);
            assert!(!view.decision.yours);
            assert!(!view.proclamations.can_publish);
        }

        // Refuse repeat Pass, advance-card, and any other submission without mutation.
        for (faction, rev, action) in [
            (Faction::Syndicate, before.revision, "syndicate:pass"),
            (Faction::Syndicate, after.revision, "syndicate:pass"),
            (Faction::Directorio, after.revision, "directorio:pass"),
            (Faction::M26, after.revision, "advance-card"),
        ] {
            refuse(&mut session, &path, faction, rev, action);
        }

        // Same-build reopen restores exact settled state and reports.
        let reopened = Session::open(&path, None).unwrap();
        assert_eq!(reopened.observe(), after);
        assert_eq!(reopened.reports(), reports);
    }
}

#[test]
fn raul_event_status_and_settled_seat_states_track_every_decision() {
    let dir = tempfile::tempdir().unwrap();
    let players = [Player::Human; 4];
    let assert_event_status = |session: &Session, expected: EventStatus, expected_words: &str| {
        let obs = session.observe();
        assert_eq!(obs.cards.current.status, expected);
        assert_eq!(obs.cards.current.words.status, expected_words);
        for seat in Faction::ALL {
            let view = View::of(
                &obs,
                session.reports(),
                session.proclamations(),
                seat,
                players,
            );
            assert_eq!(
                view.state.current_card.facts.status, expected,
                "faction view for {seat:?} must agree on current EventStatus"
            );
            assert_eq!(view.state.current_card.facts.words.status, expected_words);
        }
    };

    // History A: Directorio Passed on Fangio -> Raúl opens with 26July, Syndicate, Directorio Eligible.
    let path_a = dir.path().join("raul-event-status-pass-fangio.json");
    let mut session_a = two_casino_no_cash_shaded_handoff(&path_a);
    act(&mut session_a, "directorio:pass");
    act(&mut session_a, "advance-card");

    // 1. Opening Raúl: Event open to 26July as 1st Eligible.
    assert_event_status(
        &session_a,
        EventStatus::Open {
            faction: Faction::M26,
            role: Role::First,
        },
        "Event open to 26July as 1st Eligible",
    );

    // 2. Branch: 26July Passes -> Event open to Syndicate as 1st Eligible; open build-ends seat state is BuildEnds.
    let path_m26_pass = dir.path().join("raul-m26-pass.json");
    let mut m26_pass = two_casino_no_cash_shaded_handoff(&path_m26_pass);
    for action in ["directorio:pass", "advance-card", "pass"] {
        act(&mut m26_pass, action);
    }
    assert_event_status(
        &m26_pass,
        EventStatus::Open {
            faction: Faction::Syndicate,
            role: Role::First,
        },
        "Event open to Syndicate as 1st Eligible",
    );
    let now = Instant::now();
    let mut pass_host: Host<usize> = Host::new();
    pass_host.hand_over(Faction::Syndicate);
    assert_eq!(
        pass_host.state(Faction::Syndicate, m26_pass.game(), now),
        SeatState::BuildEnds
    );
    let joined = pass_host.receive(
        r#"{"op":"join","faction":"syndicate"}"#,
        1,
        &mut SessionTable(&mut m26_pass),
        now,
    );
    assert_eq!(joined[0].1["status"], "joined", "{joined:?}");
    assert_eq!(
        pass_host.state(Faction::Syndicate, m26_pass.game(), now),
        SeatState::BuildEnds
    );

    // 3. 26July opens paid Rally -> Event closed (Operation Only), Syndicate 2nd Eligible.
    act(&mut session_a, "rally");
    let closed_syn = EventStatus::Closed {
        executed: Faction::M26,
        second: Some(Faction::Syndicate),
    };
    let closed_syn_words = "Event not open this card: after 26July's Operation Only, Syndicate may take only a Limited Operation";
    assert_event_status(&session_a, closed_syn, closed_syn_words);

    // 4. 26July withdraws Rally via Back -> Event reopens to 26July as 1st Eligible.
    act(&mut session_a, "back-to-choice");
    assert_event_status(
        &session_a,
        EventStatus::Open {
            faction: Faction::M26,
            role: Role::First,
        },
        "Event open to 26July as 1st Eligible",
    );

    // 5. 26July opens and finishes Rally -> Event stays Closed for Syndicate 2nd Eligible.
    act(&mut session_a, "rally");
    finish_rally_placing_nothing(&mut session_a);
    assert_event_status(&session_a, closed_syn, closed_syn_words);

    // 6. Syndicate Passes -> Directorio 2nd Eligible: Event Closed naming Directorio;
    // Directorio seat is BuildEnds while Syndicate seat is Awaiting (unclaimed) / AtTable (held).
    act(&mut session_a, "syndicate:pass");
    assert_event_status(
        &session_a,
        EventStatus::Closed {
            executed: Faction::M26,
            second: Some(Faction::Directorio),
        },
        "Event not open this card: after 26July's Operation Only, Directorio may take only a Limited Operation",
    );
    let mut dir_host: Host<usize> = Host::new();
    dir_host.hand_over(Faction::Directorio);
    dir_host.hand_over(Faction::Syndicate);
    assert_eq!(
        dir_host.state(Faction::Directorio, session_a.game(), now),
        SeatState::BuildEnds
    );
    assert_eq!(
        dir_host.state(Faction::Syndicate, session_a.game(), now),
        SeatState::Awaiting
    );
    let dir_join = dir_host.receive(
        r#"{"op":"join","faction":"directorio"}"#,
        1,
        &mut SessionTable(&mut session_a),
        now,
    );
    assert_eq!(dir_join[0].1["status"], "joined", "{dir_join:?}");
    let syn_join = dir_host.receive(
        r#"{"op":"join","faction":"syndicate"}"#,
        2,
        &mut SessionTable(&mut session_a),
        now,
    );
    assert_eq!(syn_join[0].1["status"], "joined", "{syn_join:?}");
    assert_eq!(
        dir_host.state(Faction::Directorio, session_a.game(), now),
        SeatState::BuildEnds
    );
    assert_eq!(
        dir_host.state(Faction::Syndicate, session_a.game(), now),
        SeatState::AtTable
    );

    // History B: Directorio rallied on Fangio -> Syndicate Pass settles Raúl once.
    // EventStatus is Unexecuted, and Syndicate's seat is Awaiting (unclaimed) / AtTable (held) / Human.
    let path_b = dir.path().join("raul-event-status-settled.json");
    let mut session_b = open_cash_rally(&path_b);
    // Open paid Rally with Cash and pending Launder: Event is Closed for Syndicate 2nd Eligible.
    assert_event_status(&session_b, closed_syn, closed_syn_words);
    act(&mut session_b, "paid-rally:sierra-maestra:place:4");
    act(&mut session_b, "paid-rally:finish");
    assert_event_status(&session_b, closed_syn, closed_syn_words);
    act(&mut session_b, "paid-rally:decline-launder");
    assert_event_status(&session_b, closed_syn, closed_syn_words);
    act(&mut session_b, "syndicate:pass");
    assert_event_status(
        &session_b,
        EventStatus::Unexecuted,
        "The card ended without executing its Event",
    );

    let mut settled_host: Host<usize> = Host::new();
    assert_eq!(
        settled_host.state(Faction::Syndicate, session_b.game(), now),
        SeatState::Human
    );
    settled_host.hand_over(Faction::Syndicate);
    assert_eq!(
        settled_host.state(Faction::Syndicate, session_b.game(), now),
        SeatState::Awaiting
    );
    let settled_join = settled_host.receive(
        r#"{"op":"join","faction":"syndicate"}"#,
        1,
        &mut SessionTable(&mut session_b),
        now,
    );
    assert_eq!(settled_join[0].1["status"], "joined", "{settled_join:?}");
    assert_eq!(
        settled_host.state(Faction::Syndicate, session_b.game(), now),
        SeatState::AtTable
    );
}

/// Plays to open Raúl (card 22) with no Cash held on the map (`cash_available == 4`)
/// and a closed Casino in Government-controlled Las Villas, so both
/// `construct:las-villas:open` and `construct:las-villas:place` are legal once Syndicate acts.
fn played_no_cash_raul_open_with_closed_las_villas(
    path: &Path,
    directorio_passed_fangio: bool,
) -> Session {
    let mut session = Session::create_seeded(path, 6_976_242_631_109_477_033).unwrap();
    for action in HAVANA_TIE_DECISIONS {
        act(&mut session, action);
    }
    for action in [
        "event:shaded",
        "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        "syndicate:construct",
        "construct:las-villas:place",
        "end-construct",
        "advance-card",
        "event:unshaded",
        "fangio:shift:havana",
    ] {
        act(&mut session, action);
    }
    if directorio_passed_fangio {
        act(&mut session, "directorio:pass");
    } else {
        act(&mut session, "directorio:rally");
        // Finish needs a paid space (#563): Camagüey Province, placing nothing.
        act(&mut session, "paid-rally:camaguey-province:place:0");
        act(&mut session, "paid-rally:finish");
    }
    act(&mut session, "advance-card");
    session
}

/// Plays to Syndicate's 2nd Eligible decision on Raúl with no Cash held on the map
/// (`cash_available == 4`) and a closed Casino in Government-controlled Las Villas,
/// so both `construct:las-villas:open` and `construct:las-villas:place` are legal.
fn played_no_cash_raul_with_closed_las_villas(
    path: &Path,
    directorio_passed_fangio: bool,
    m26_paid_rally: bool,
) -> Session {
    let mut session =
        played_no_cash_raul_open_with_closed_las_villas(path, directorio_passed_fangio);
    act(&mut session, "rally");
    if m26_paid_rally {
        act(&mut session, "paid-rally:sierra-maestra:place:2");
        act(&mut session, "paid-rally:finish");
    } else {
        finish_rally_placing_nothing(&mut session);
    }
    session
}

#[test]
fn raul_limited_construct_opens_places_reopens_and_settles_both_fangio_histories() {
    use cuba_libre_unfolded::faction_seats::Stands;

    let dir = tempfile::tempdir().unwrap();
    let now = Instant::now();
    let players = [Player::Human; 4];

    for (label, directorio_passed, m26_paid, plan_action) in [
        (
            "dr-passed-m26-paid-open",
            true,
            true,
            "construct:las-villas:open",
        ),
        (
            "dr-rallied-m26-zero-place",
            false,
            false,
            "construct:las-villas:place",
        ),
    ] {
        let path = dir.path().join(format!("{label}.json"));
        let mut session =
            played_no_cash_raul_with_closed_las_villas(&path, directorio_passed, m26_paid);
        let handoff = session.observe();
        assert_eq!(handoff.current_card, 22, "{label}");
        assert_eq!(handoff.preview_card, 23, "{label}");
        assert_eq!(handoff.cash_available, 4, "{label}");
        assert_eq!(handoff.owner, Faction::Syndicate, "{label}");
        assert_eq!(
            handoff.eligibility.eligible,
            [false, true, directorio_passed, true],
            "{label}"
        );
        let syn_before = handoff.resources[Faction::Syndicate.index()];
        let open_casinos_before = handoff
            .standings
            .iter()
            .find(|s| s.faction == Faction::Syndicate)
            .unwrap()
            .score;
        let available_casinos_before = handoff
            .available
            .iter()
            .find(|p| p.kind == Kind::Casino)
            .unwrap()
            .count;
        assert!(syn_before >= 5, "{label}: {syn_before}");

        // Open Limited Construct, verify Back before committed effect returns cleanly.
        act(&mut session, "syndicate:limited-operation");
        let opened = session.observe();
        assert_eq!(opened.owner, Faction::Syndicate, "{label}");
        assert_eq!(opened.executing, Some(Faction::Syndicate), "{label}");
        assert_eq!(opened.operation, "Syndicate executes Limited Construct");
        assert!(opened.next.is_none());
        assert!(opened.construct_paid.is_empty());
        assert_eq!(opened.construct_box, Some(SequenceBox::LimitedOperation));
        assert!(
            opened
                .choices
                .iter()
                .any(|c| c.action() == "construct:las-villas:open" && c.supported),
            "{label}: Las Villas open must be offered"
        );
        assert!(
            opened
                .choices
                .iter()
                .any(|c| c.action() == "construct:las-villas:place" && c.supported),
            "{label}: Las Villas place must be offered"
        );
        // Refusals while unpaid: wrong seat, stale revision, Finish before paying, EC, non-qualifying space.
        for (faction, rev, action) in [
            (Faction::M26, opened.revision, plan_action),
            (Faction::Syndicate, opened.revision - 1, plan_action),
            (Faction::Syndicate, opened.revision, "end-construct"),
            (
                Faction::Syndicate,
                opened.revision,
                "construct:ec-pinar-la-habana:place",
            ),
            (
                Faction::Syndicate,
                opened.revision,
                "construct:sierra-maestra:place",
            ),
        ] {
            refuse(&mut session, &path, faction, rev, action);
        }

        // Back returns to Syndicate's 2nd Eligible decision without mutation.
        act(&mut session, "back-to-choice");
        let returned = session.observe();
        assert_eq!(returned.owner, Faction::Syndicate);
        assert_eq!(returned.executing, None);
        assert_eq!(returned.next, handoff.next);

        // Reopen Limited Construct and inspect the chosen plan's preview.
        act(&mut session, "syndicate:limited-operation");
        let opened = session.observe();
        let chosen = opened
            .choices
            .iter()
            .find(|c| c.action() == plan_action)
            .expect("plan offered");
        let preview = chosen.preview.as_ref().expect("plan preview");
        assert_eq!(preview.resources.len(), 1);
        assert_eq!(preview.resources[0].faction, Faction::Syndicate);
        assert_eq!(
            (preview.resources[0].from, preview.resources[0].to),
            (syn_before, syn_before - 5)
        );
        if plan_action.ends_with(":open") {
            assert_eq!(preview.flips.len(), 1);
            assert!(
                preview
                    .standings
                    .iter()
                    .any(|s| s.faction == Faction::Syndicate
                        && s.score_to == open_casinos_before + 1)
            );
        } else {
            assert!(preview.flips.is_empty());
        }

        // Check faction view while executing: no stale handoff phrasing, Syndicate decides.
        let syn_exec_view = View::of(
            &opened,
            session.reports(),
            session.proclamations(),
            Faction::Syndicate,
            players,
        );
        assert_eq!(syn_exec_view.decision.stands, Stands::Open);
        assert_eq!(syn_exec_view.decision.faction, Some(Faction::Syndicate));
        assert!(syn_exec_view.decision.yours);
        assert!(
            !syn_exec_view.decision.note.contains("2nd Eligible"),
            "{}",
            syn_exec_view.decision.note
        );

        // Commit the 5 Resources and Casino change together.
        act(&mut session, plan_action);
        let paid = session.observe();
        assert_eq!(paid.resources[Faction::Syndicate.index()], syn_before - 5);
        assert_eq!(paid.construct_paid.len(), 1);
        assert_eq!(paid.construct_paid[0].space, "las-villas");
        assert_eq!(paid.construct_paid[0].paid, 5);
        let lv = paid.spaces.iter().find(|s| s.id == "las-villas").unwrap();
        let available_after = paid
            .available
            .iter()
            .find(|p| p.kind == Kind::Casino)
            .unwrap()
            .count;
        let open_casinos_after = paid
            .standings
            .iter()
            .find(|s| s.faction == Faction::Syndicate)
            .unwrap()
            .score;
        if plan_action.ends_with(":open") {
            assert_eq!(available_after, available_casinos_before);
            assert_eq!(open_casinos_after, open_casinos_before + 1);
            assert!(
                lv.pieces
                    .iter()
                    .any(|p| p.kind == Kind::Casino && p.state == State::Open && p.count == 1)
            );
        } else {
            assert_eq!(available_after, available_casinos_before - 1);
            assert_eq!(open_casinos_after, open_casinos_before);
            assert!(
                lv.pieces
                    .iter()
                    .any(|p| p.kind == Kind::Casino && p.state == State::Closed && p.count == 2)
            );
        }

        // Second payment and Back are refused without mutation.
        for action in ["construct:havana:place", "back-to-choice"] {
            refuse(
                &mut session,
                &path,
                Faction::Syndicate,
                paid.revision,
                action,
            );
        }

        // Same-build reopen after payment preserves paid space and allows Finish without another payment.
        let mut session = Session::open(&path, None).unwrap();
        assert_eq!(session.observe(), paid);

        let finish = paid
            .choices
            .iter()
            .find(|c| c.action() == "end-construct")
            .expect("end-construct offered");
        assert!(finish.supported, "{label}: {}", finish.explanation);
        let finish_preview = finish.preview.as_ref().expect("finish preview");
        assert_eq!(finish_preview.records, Some(SequenceBox::LimitedOperation));
        assert!(finish_preview.next.is_none());
        let preview_next = finish_preview.next_card.expect("card 22 settles on Finish");
        assert_eq!(preview_next.map(|r| r.eligible), [true, false, true, false]);

        // Commit Finish through a held Syndicate faction seat and check Edition & Host::state.
        let mut host: Host<usize> = Host::new();
        host.hand_over(Faction::Syndicate);
        let joined = host.receive(
            r#"{"op":"join","faction":"syndicate"}"#,
            1,
            &mut SessionTable(&mut session),
            now,
        );
        assert_eq!(joined[0].1["status"], "joined", "{joined:?}");
        assert_eq!(
            host.state(Faction::Syndicate, session.game(), now),
            SeatState::Thinking
        );
        let mut editions = Editions::from(&paid);
        let mut agent_reports = Reports::new(&paid);
        let player = joined[0].1["player"].as_str().expect("player token");
        let submit_msg = format!(
            r#"{{"op":"choose","player":"{player}","revision":{},"id":"{}:end-construct"}}"#,
            paid.revision, paid.revision
        );
        let submitted = host.receive(&submit_msg, 1, &mut SessionTable(&mut session), now);
        assert_eq!(submitted[0].1["status"], "applied", "{submitted:?}");

        let settled = session.observe();
        agent_reports.record(&settled);
        let after_reports = session.reports();
        editions.decided(
            &settled,
            Faction::Syndicate,
            |told| agent_reports.since(told),
            [true, true, true, false],
        );

        assert_eq!(settled.current_card, 22, "{label}");
        assert_eq!(settled.preview_card, 23, "{label}");
        assert_eq!(
            settled.resources[Faction::Syndicate.index()],
            syn_before - 5,
            "{label}: Finish does not charge again"
        );
        assert!(settled.choices.is_empty(), "{label}");
        assert!(settled.next.is_none(), "{label}");
        assert_eq!(
            settled.eligibility.m26_box,
            Some(SequenceBox::OperationOnly)
        );
        assert_eq!(
            settled.eligibility.syndicate_box,
            Some(SequenceBox::LimitedOperation)
        );
        assert_eq!(
            settled.eligibility.card_actions,
            [
                CardAction {
                    faction: Faction::M26,
                    kind: CardActionKind::OperationOnly(Operation::Rally),
                },
                CardAction {
                    faction: Faction::Syndicate,
                    kind: CardActionKind::LimitedOperation(Operation::Construct),
                },
            ],
            "{label}"
        );
        assert_eq!(settled.eligibility.eligible, [true, false, true, false]);
        assert_eq!(
            settled.eligibility.next_card.unwrap().map(|r| r.eligible),
            [true, false, true, false]
        );
        assert_eq!(settled.cards.current.status, EventStatus::Unexecuted);
        assert_eq!(
            host.state(Faction::Syndicate, session.game(), now),
            SeatState::AtTable
        );
        host.hand_over(Faction::M26);
        assert_eq!(
            host.state(Faction::M26, session.game(), now),
            SeatState::Awaiting
        );

        let settled_view = View::of(
            &settled,
            after_reports.clone(),
            session.proclamations(),
            Faction::Syndicate,
            players,
        );
        assert_eq!(settled_view.decision.stands, Stands::BuildEnds);
        assert_eq!(settled_view.decision.faction, None);
        assert!(!settled_view.proclamations.can_publish);

        let last_report = after_reports.last().expect("Construct report");
        assert_eq!(last_report.faction, Faction::Syndicate);
        assert_eq!(last_report.construct, "Limited Construct");
        assert_eq!(last_report.recorded, Some("Limited Operation"));
        assert_eq!(last_report.spaces, ["Las Villas"]);
        assert!(last_report.complete);
        assert!(
            last_report.notes.iter().any(|n| n.title == "Eligibility"
                && n.lines
                    .iter()
                    .any(|l| l == "Syndicate recorded Limited Operation.")
                && n.lines.iter().all(|l| !l.contains("Limited Operation box"))),
            "{label}: {:?}",
            last_report.notes
        );
        assert!(editions.due(), "{label}: expected Syndicate Edition");
        editions.open_next();
        let (_, edition) = editions
            .open()
            .expect("Edition published for agent-held Syndicate Limited Construct");
        assert_eq!(edition.report.faction, Faction::Syndicate);
        assert_eq!(edition.report.recorded, Some("Limited Operation"));
        assert!(edition.report.complete);
        assert!(
            edition.report.notes.iter().any(|n| n.title == "Eligibility"
                && n.lines
                    .iter()
                    .any(|l| l == "Syndicate recorded Limited Operation.")
                && n.lines.iter().all(|l| !l.contains("Limited Operation box"))),
            "{label}: {:?}",
            edition.report.notes
        );

        // Exact same-build reopen after settlement.
        assert_eq!(Session::open(&path, None).unwrap().observe(), settled);
    }

    // Preserve Raúl's 1st Eligible inspection boundary after 26July Passes.
    let pass_path = dir.path().join("raul-first-eligible-boundary.json");
    let mut pass_session = played_no_cash_raul_open_with_closed_las_villas(&pass_path, true);
    act(&mut pass_session, "pass");
    let first_el = pass_session.observe();
    assert_eq!(first_el.owner, Faction::Syndicate);
    assert!(first_el.choices.iter().all(|c| !c.supported));
    assert!(
        !first_el
            .choices
            .iter()
            .any(|c| c.action() == "syndicate:limited-operation")
    );
    assert!(
        first_el
            .choices
            .iter()
            .any(|c| c.action() == "syndicate:construct" && !c.supported)
    );
}

/// Plays cards 17–22 to Syndicate's 2nd Eligible handoff on Raúl with Syndicate holding
/// 1 Cash on its Underground Guerrilla in Havana (from card 20 Profit), and optionally
/// Directorio also holding 1 Cash in Havana (from shaded Fangio).
fn played_syndicate_cash_raul_handoff(
    path: &Path,
    with_directorio_cash: bool,
    m26_paid_rally: bool,
) -> Session {
    let mut session = Session::create_seeded(path, 6_976_242_631_109_477_033).unwrap();
    for action in HAVANA_TIE_DECISIONS {
        act(&mut session, action);
    }
    for action in [
        "event:shaded",
        "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:syndicate:underground",
        "profit:commit",
        "end-construct",
        "advance-card",
    ] {
        act(&mut session, action);
    }
    if with_directorio_cash {
        for action in [
            "event:shaded",
            "fangio:shaded:open:las-villas",
            "fangio:shaded:cash:havana:directorio:underground",
            "fangio:shaded:commit",
            "directorio:pass",
        ] {
            act(&mut session, action);
        }
    } else {
        for action in ["event:unshaded", "fangio:shift:havana", "directorio:pass"] {
            act(&mut session, action);
        }
    }
    act(&mut session, "advance-card");
    act(&mut session, "rally");
    if m26_paid_rally {
        for action in [
            "paid-rally:sierra-maestra:place:4",
            "paid-rally:finish",
            "paid-rally:decline-launder",
        ] {
            act(&mut session, action);
        }
    } else {
        finish_rally_placing_nothing(&mut session);
    }
    session
}

#[test]
fn raul_limited_construct_cash_launder_after_26july_decline_and_no_effect_rally() {
    let dir = tempfile::tempdir().unwrap();
    let players = [Player::Human; 4];

    // Route 1: Arrival after 26July paid Rally + Finish without laundering (Government +
    // Directorio Cash in Havana, cash_available == 2).
    let path1 = dir.path().join("raul-cash-construct-route1.json");
    let mut session = open_cash_rally(&path1);
    for action in [
        "paid-rally:sierra-maestra:place:4",
        "paid-rally:finish",
        "paid-rally:decline-launder",
    ] {
        act(&mut session, action);
    }
    let handoff = session.observe();
    let syn_before = handoff.resources[Faction::Syndicate.index()];
    let cash_before = HeldCash::on(&handoff.spaces);
    assert_eq!(handoff.cash_available, 2);
    assert_eq!(cash_before.len(), 2);

    let mut reports = Reports::new(&handoff);
    let mut editions = Editions::from(&handoff);
    let plays = [true, true, true, false]; // Syndicate agent-held for Edition check
    let step =
        |session: &mut Session, reports: &mut Reports, editions: &mut Editions, action: &str| {
            let view = session.observe();
            session
                .submit(
                    view.owner,
                    view.revision,
                    &format!("{}:{action}", view.revision),
                )
                .unwrap();
            let after = session.observe();
            reports.record(&after);
            editions.decided(&after, view.owner, |told| reports.since(told), plays);
        };

    step(
        &mut session,
        &mut reports,
        &mut editions,
        "syndicate:limited-operation",
    );
    step(
        &mut session,
        &mut reports,
        &mut editions,
        "construct:havana:place",
    );
    let paid = session.observe();
    assert_eq!(paid.resources[Faction::Syndicate.index()], syn_before - 5);
    assert_eq!(paid.construct_paid.len(), 1);
    assert_eq!(paid.construct_paid[0].space, "havana");
    assert!(!paid.construct_launder_pending);
    let finish = paid
        .choices
        .iter()
        .find(|c| c.action() == "end-construct")
        .expect("end-construct offered");
    assert!(finish.supported);
    let finish_preview = finish.preview.as_ref().expect("end-construct preview");
    assert_eq!(finish_preview.records, None);
    assert_eq!(finish_preview.next_card, None);
    assert!(finish_preview.on_commit.is_empty());
    assert!(
        finish.explanation.contains("R 2.3.6 Launder"),
        "{}",
        finish.explanation
    );

    // Finish opens pending Launder before settlement; payment stays recorded, Eligibility pending.
    step(&mut session, &mut reports, &mut editions, "end-construct");
    let pending = session.observe();
    assert_eq!(pending.current_card, 22);
    assert_eq!(pending.preview_card, 23);
    assert_eq!(pending.owner, Faction::Syndicate);
    assert_eq!(pending.executing, None);
    assert!(pending.construct_launder_pending);
    assert_eq!(pending.construct_paid, paid.construct_paid);
    assert_eq!(pending.resources, paid.resources);
    assert_eq!(pending.eligibility.syndicate_box, None);
    // #507: the pending Launder decision keeps Construct unrecorded.
    assert!(
        pending
            .eligibility
            .card_actions
            .iter()
            .all(|a| a.faction != Faction::Syndicate)
    );
    assert_eq!(pending.eligibility.next_card, None);
    assert!(pending.space_reasons.is_empty());
    assert_eq!(
        pending.cards.current.status,
        EventStatus::Closed {
            executed: Faction::M26,
            second: Some(Faction::Syndicate),
        }
    );
    assert!(
        !editions.due(),
        "No Edition while Construct Launder is pending"
    );
    let mid_report = reports
        .since(0)
        .pop()
        .expect("in-progress Construct report");
    assert_eq!(mid_report.faction, Faction::Syndicate);
    assert_eq!(mid_report.construct, "Limited Construct");
    assert!(!mid_report.complete);
    assert_eq!(mid_report.recorded, None);
    assert_eq!(mid_report.spaces, ["Havana"]);

    let actions: Vec<&str> = pending.choices.iter().map(|c| c.action()).collect();
    assert_eq!(
        actions,
        [
            "construct:decline-launder",
            "construct:launder:other",
            "cash-transfer",
        ]
    );
    let decline = &pending.choices[0];
    assert!(decline.supported);
    let decline_preview = decline.preview.as_ref().expect("decline preview");
    assert_eq!(decline_preview.records, Some(SequenceBox::LimitedOperation));
    assert!(decline_preview.next_card.is_some());
    assert!(
        decline
            .explanation
            .contains("Government Troop in Havana (1 Cash)")
            && decline
                .explanation
                .contains("Underground Directorio Guerrilla in Havana (1 Cash)"),
        "{}",
        decline.explanation
    );
    assert!(
        decline
            .rule_notes
            .iter()
            .any(|n| n.contains("Government Troop in Havana (1 Cash)")
                && n.contains("Underground Directorio Guerrilla in Havana (1 Cash)")
                && n.contains("R 4.5.2")
                && n.contains("R 2.3.7")),
        "{:?}",
        decline.rule_notes
    );
    let other = &pending.choices[1];
    assert!(!other.supported);
    assert_eq!(other.label, "Launder · other factions' Cash");
    assert!(
        other
            .explanation
            .contains("Government holds 1 Cash in Havana")
            && other
                .explanation
                .contains("Directorio holds 1 Cash in Havana")
            && other.explanation.contains("R 2.3.6")
            && other.explanation.contains("R 3.3.5"),
        "{}",
        other.explanation
    );

    // Faction-seat views: deciding Syndicate, Cash owners Government & Directorio, non-holder 26July.
    for seat in Faction::ALL {
        let view = View::of(
            &pending,
            session.reports(),
            session.proclamations(),
            seat,
            players,
        );
        assert!(view.state.construct_launder_pending);
        assert_eq!(view.state.cash, cash_before);
        match seat {
            Faction::Syndicate => {
                assert!(view.decision.yours);
                assert!(
                    view.decision
                        .note
                        .contains("Construct's payment step is closed")
                        && view.decision.note.contains("R 2.3.6"),
                    "{}",
                    view.decision.note
                );
                assert_eq!(view.choices.len(), 3);
            }
            Faction::Government | Faction::Directorio => {
                assert!(!view.decision.yours);
                assert!(
                    view.decision
                        .note
                        .contains("closed Construct's payment step")
                        && view.decision.note.contains("R 2.3.6"),
                    "{}",
                    view.decision.note
                );
                assert_eq!(view.choices.len(), 1);
                assert_eq!(
                    view.choices[0].id,
                    format!("{}:cash-transfer", pending.revision)
                );
                assert!(!view.choices[0].supported);
            }
            Faction::M26 => {
                assert!(!view.decision.yours);
                assert!(view.choices.is_empty());
            }
        }
    }

    // Reopen pending Launder on the same build without duplicating payment or settling.
    let mut session = Session::open(&path1, None).unwrap();
    assert_eq!(session.observe(), pending);

    // Refuse unsupported, second-space, Back, duplicate Finish, wrong-seat, and stale submissions.
    for bad in [
        "construct:launder:other",
        "construct:launder:own",
        "cash-transfer",
        "construct:las-villas:place",
        "back-to-choice",
        "end-construct",
        "transfer",
        "remove",
    ] {
        refuse(
            &mut session,
            &path1,
            Faction::Syndicate,
            pending.revision,
            bad,
        );
    }
    for wrong in [Faction::Government, Faction::M26, Faction::Directorio] {
        refuse(
            &mut session,
            &path1,
            wrong,
            pending.revision,
            "construct:decline-launder",
        );
    }
    refuse(
        &mut session,
        &path1,
        Faction::Syndicate,
        pending.revision - 1,
        "construct:decline-launder",
    );

    // Commit Finish without laundering -> preserves Cash, Casino & payment; settles Eligibility once.
    step(
        &mut session,
        &mut reports,
        &mut editions,
        "construct:decline-launder",
    );
    let settled = session.observe();
    assert_eq!(settled.current_card, 22);
    assert_eq!(settled.preview_card, 23);
    assert!(!settled.construct_launder_pending);
    assert_eq!(settled.executing, None);
    assert!(settled.choices.is_empty());
    assert_eq!(
        settled.resources[Faction::Syndicate.index()],
        syn_before - 5
    );
    assert_eq!(settled.cash_available, 2);
    assert_eq!(HeldCash::on(&settled.spaces), cash_before);
    assert_eq!(
        settled.eligibility.m26_box,
        Some(SequenceBox::OperationOnly)
    );
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::LimitedOperation)
    );
    // #507: declining Launder records Syndicate's Limited Construct, once.
    assert_eq!(
        settled.eligibility.card_actions.last(),
        Some(&CardAction {
            faction: Faction::Syndicate,
            kind: CardActionKind::LimitedOperation(Operation::Construct),
        })
    );
    assert_eq!(
        settled
            .eligibility
            .card_actions
            .iter()
            .filter(|a| a.faction == Faction::Syndicate)
            .count(),
        1
    );
    assert_eq!(settled.eligibility.eligible, [true, false, true, false]);
    assert_eq!(settled.cards.current.status, EventStatus::Unexecuted);
    assert!(
        editions.due(),
        "Expected Edition after held Syndicate declines Launder"
    );
    editions.open_next();
    let (_, edition) = editions.open().unwrap();
    assert_eq!(edition.report.faction, Faction::Syndicate);
    assert_eq!(edition.report.recorded, Some("Limited Operation"));
    assert_eq!(edition.report.spaces, ["Havana"]);
    assert!(edition.report.complete);
    assert!(
        edition.report.notes.iter().any(|n| n.title == "Eligibility"
            && n.lines
                .iter()
                .any(|l| l == "Syndicate recorded Limited Operation.")),
        "{:?}",
        edition.report.notes
    );

    // Reopen settled result and confirm post-settlement refusals mutate nothing.
    let mut reopened_settled = Session::open(&path1, None).unwrap();
    assert_eq!(reopened_settled.observe(), settled);
    refuse(
        &mut reopened_settled,
        &path1,
        Faction::Syndicate,
        settled.revision,
        "construct:decline-launder",
    );
    refuse(
        &mut reopened_settled,
        &path1,
        Faction::Syndicate,
        pending.revision,
        "construct:decline-launder",
    );

    // Route 2: Arrival after 26July's no-effect paid Rally with BOTH Syndicate own-faction Cash
    // (card 20 Profit) and Directorio other-faction Cash (shaded Fangio).
    let path2 = dir.path().join("raul-cash-construct-route2.json");
    let mut session2 = played_syndicate_cash_raul_handoff(&path2, true, false);
    let handoff2 = session2.observe();
    let cash2_before = HeldCash::on(&handoff2.spaces);
    assert_eq!(handoff2.cash_available, 2);
    assert_eq!(
        cash2_before
            .iter()
            .map(|h| (h.space.as_str(), h.owner, h.cash))
            .collect::<Vec<_>>(),
        [
            ("havana", Faction::Syndicate, 1),
            ("havana", Faction::Directorio, 1),
        ]
    );
    let syn2_before = handoff2.resources[Faction::Syndicate.index()];
    for action in [
        "syndicate:limited-operation",
        "construct:havana:place",
        "end-construct",
    ] {
        act(&mut session2, action);
    }
    let pending2 = session2.observe();
    assert!(pending2.construct_launder_pending);
    let actions2: Vec<&str> = pending2.choices.iter().map(|c| c.action()).collect();
    assert_eq!(
        actions2,
        [
            "construct:decline-launder",
            "construct:launder:own",
            "construct:launder:other",
            "cash-transfer",
        ]
    );
    assert_eq!(pending2.choices[1].label, "Launder · Syndicate Cash");
    assert!(!pending2.choices[1].supported);
    assert!(
        pending2.choices[1]
            .explanation
            .contains("Syndicate holds 1 Cash in Havana")
            && pending2.choices[1].explanation.contains("except Construct"),
        "{}",
        pending2.choices[1].explanation
    );
    assert_eq!(pending2.choices[2].label, "Launder · Directorio Cash");
    assert!(!pending2.choices[2].supported);
    assert!(
        pending2.choices[2]
            .explanation
            .contains("Directorio holds 1 Cash in Havana"),
        "{}",
        pending2.choices[2].explanation
    );
    assert!(
        pending2.choices[0]
            .explanation
            .contains("Underground Syndicate Guerrilla in Havana (1 Cash)")
            && pending2.choices[0]
                .explanation
                .contains("Underground Directorio Guerrilla in Havana (1 Cash)"),
        "{}",
        pending2.choices[0].explanation
    );

    // Reopen pending Launder, refuse own & other Launder, then Finish without laundering.
    let mut session2 = Session::open(&path2, None).unwrap();
    assert_eq!(session2.observe(), pending2);
    for bad in [
        "construct:launder:own",
        "construct:launder:other",
        "cash-transfer",
    ] {
        refuse(
            &mut session2,
            &path2,
            Faction::Syndicate,
            pending2.revision,
            bad,
        );
    }
    act(&mut session2, "construct:decline-launder");
    let settled2 = session2.observe();
    assert!(!settled2.construct_launder_pending);
    assert_eq!(
        settled2.resources[Faction::Syndicate.index()],
        syn2_before - 5
    );
    assert_eq!(HeldCash::on(&settled2.spaces), cash2_before);
    assert_eq!(settled2.eligibility.eligible, [true, false, true, false]);
    assert_eq!(
        settled2.eligibility.syndicate_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(Session::open(&path2, None).unwrap().observe(), settled2);
}

#[test]
fn raul_evid9_voluntary_cash_transfer_and_holder_return_recheck() {
    let dir = tempfile::tempdir().unwrap();
    let players = [Player::Human; 4];

    // Played route: Syndicate holds sole Cash in Havana (card 20 Profit) + unshaded Fangio +
    // Directorio Pass + 26July paid Rally + Finish without laundering.
    let base_path = dir.path().join("raul-evid9-base.json");
    let mut base = played_syndicate_cash_raul_handoff(&base_path, false, true);
    let handoff = base.observe();
    assert_eq!(handoff.cash_available, 3);
    assert_eq!(
        HeldCash::on(&handoff.spaces)
            .iter()
            .map(|h| (h.space.as_str(), h.owner, h.cash))
            .collect::<Vec<_>>(),
        [("havana", Faction::Syndicate, 1)]
    );

    let assert_cash_transfer_visibility =
        |session: &mut Session, path: &Path, owners: &[Faction]| {
            let obs = session.observe();
            let offer = obs
                .choices
                .iter()
                .find(|c| c.action() == "cash-transfer")
                .expect("cash-transfer offered while Cash is held");
            assert!(!offer.supported);
            assert!(
                offer.explanation.contains("R 4.5.2") && offer.explanation.contains("R 1.5.1"),
                "{}",
                offer.explanation
            );
            for seat in Faction::ALL {
                let view = View::of(
                    &obs,
                    session.reports(),
                    session.proclamations(),
                    seat,
                    players,
                );
                let visible = view
                    .choices
                    .iter()
                    .any(|c| c.id == offer.id && !c.supported);
                let expected = seat == obs.owner || owners.contains(&seat);
                assert_eq!(
                    visible, expected,
                    "cash-transfer visibility mismatch for {seat:?} at owner {:?}",
                    obs.owner
                );
                refuse(session, path, seat, obs.revision, "cash-transfer");
            }
        };

    // 1. Syndicate 2nd Eligible handoff.
    assert_cash_transfer_visibility(&mut base, &base_path, &[Faction::Syndicate]);

    // 2. Directorio 2nd Eligible handoff after Syndicate Passes (branch).
    let pass_path = dir.path().join("raul-evid9-directorio-handoff.json");
    fs::copy(&base_path, &pass_path).unwrap();
    let mut pass_branch = Session::open(&pass_path, None).unwrap();
    act(&mut pass_branch, "syndicate:pass");
    assert_eq!(pass_branch.observe().owner, Faction::Directorio);
    assert_cash_transfer_visibility(&mut pass_branch, &pass_path, &[Faction::Syndicate]);

    // 3. Open Limited Construct and piece management.
    act(&mut base, "syndicate:limited-operation");
    assert_cash_transfer_visibility(&mut base, &base_path, &[Faction::Syndicate]);
    act(&mut base, "remove");
    assert_cash_transfer_visibility(&mut base, &base_path, &[Faction::Syndicate]);

    // Branch A: Keep Syndicate's sole Cash holder -> pending Launder offers ONLY launder:own.
    let own_path = dir.path().join("raul-evid9-own-only.json");
    fs::copy(&base_path, &own_path).unwrap();
    let mut own = Session::open(&own_path, None).unwrap();
    for action in ["done-removal", "construct:havana:place", "end-construct"] {
        act(&mut own, action);
    }
    let own_pending = own.observe();
    assert!(own_pending.construct_launder_pending);
    let own_actions: Vec<&str> = own_pending.choices.iter().map(|c| c.action()).collect();
    assert_eq!(
        own_actions,
        [
            "construct:decline-launder",
            "construct:launder:own",
            "cash-transfer"
        ]
    );
    assert_cash_transfer_visibility(&mut own, &own_path, &[Faction::Syndicate]);
    act(&mut own, "construct:decline-launder");
    let own_settled = own.observe();
    assert_eq!(own_settled.eligibility.eligible, [true, false, true, false]);
    assert_eq!(HeldCash::on(&own_settled.spaces).len(), 1);
    assert_eq!(
        HeldCash::on(&own_settled.spaces)[0].owner,
        Faction::Syndicate
    );

    // Branch B: R 4.5.2 holder return during card 22 Construct management transfers Cash to
    // Government Troop -> pending Launder offers ONLY launder:other (Government Cash), and
    // Government now sees cash-transfer as Cash owner.
    let transfer_path = dir.path().join("raul-evid9-holder-to-gov.json");
    fs::copy(&base_path, &transfer_path).unwrap();
    let mut transferred = Session::open(&transfer_path, None).unwrap();
    for action in [
        "remove:havana:underground:1:holder:1:cash:government:troops",
        "done-removal",
        "construct:havana:place",
        "end-construct",
    ] {
        act(&mut transferred, action);
    }
    let gov_pending = transferred.observe();
    assert!(gov_pending.construct_launder_pending);
    let gov_actions: Vec<&str> = gov_pending.choices.iter().map(|c| c.action()).collect();
    assert_eq!(
        gov_actions,
        [
            "construct:decline-launder",
            "construct:launder:other",
            "cash-transfer"
        ]
    );
    assert_eq!(gov_pending.choices[1].label, "Launder · Government Cash");
    assert_cash_transfer_visibility(&mut transferred, &transfer_path, &[Faction::Government]);
    act(&mut transferred, "construct:decline-launder");
    let gov_settled = transferred.observe();
    assert_eq!(gov_settled.eligibility.eligible, [true, false, true, false]);
    assert_eq!(
        HeldCash::on(&gov_settled.spaces)
            .iter()
            .map(|h| (h.space.as_str(), h.owner, h.kind, h.cash))
            .collect::<Vec<_>>(),
        [("havana", Faction::Government, Kind::Troops, 1)]
    );

    // Branch C: R 4.5.2 holder return sends Cash to Cash Available (`cash_available == 4`) ->
    // Finish Construct settles directly as Cash-free with no pending Launder.
    let avail_path = dir.path().join("raul-evid9-holder-to-available.json");
    fs::copy(&base_path, &avail_path).unwrap();
    let mut avail = Session::open(&avail_path, None).unwrap();
    for action in [
        "remove:havana:underground:1:holder:1:cash:available",
        "done-removal",
        "construct:havana:place",
        "end-construct",
    ] {
        act(&mut avail, action);
    }
    let avail_settled = avail.observe();
    assert!(!avail_settled.construct_launder_pending);
    assert_eq!(avail_settled.cash_available, 4);
    assert!(HeldCash::on(&avail_settled.spaces).is_empty());
    assert!(avail_settled.choices.is_empty());
    assert_eq!(
        avail_settled.eligibility.syndicate_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(
        avail_settled.eligibility.eligible,
        [true, false, true, false]
    );
}

/// Plays a real checked history through cards 17–22 with no Cash on the map
/// (`cash_available == 4`), where Syndicate spends and transfers on card 20 so it
/// enters Raúl's 2nd Eligible Limited Construct underfunded (3 Resources, shortfall 2)
/// with a closed Casino in Las Villas and open Casinos in Havana, La Habana and Pinar del Río.
fn played_underfunded_no_cash_raul(path: &Path, directorio_passed_fangio: bool) -> Session {
    let mut session = Session::create_seeded(path, 6_976_242_631_109_477_033).unwrap();
    for action in HAVANA_TIE_DECISIONS {
        act(&mut session, action);
    }
    for action in [
        "event:shaded",
        "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        "syndicate:construct",
        "construct:las-villas:place",
        "construct:camaguey-city:place",
        "transfer",
        "give:1:3",
        "end-construct",
        "advance-card",
        "event:unshaded",
        "fangio:shift:havana",
    ] {
        act(&mut session, action);
    }
    if directorio_passed_fangio {
        act(&mut session, "directorio:pass");
    } else {
        act(&mut session, "directorio:rally");
        // Finish needs a paid space (#563): Camagüey Province, placing nothing.
        act(&mut session, "paid-rally:camaguey-province:place:0");
        act(&mut session, "paid-rally:finish");
    }
    for action in [
        "advance-card",
        "rally",
        "paid-rally:sierra-maestra:place:2",
        "paid-rally:finish",
    ] {
        act(&mut session, action);
    }
    session
}

#[test]
fn raul_limited_construct_underfunded_withdrawal_declines_and_proclamation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("raul-underfunded-withdraw.json");
    let mut session = played_underfunded_no_cash_raul(&path, true);
    let handoff = session.observe();
    assert_eq!(handoff.current_card, 22);
    assert_eq!(handoff.cash_available, 4);
    assert_eq!(handoff.owner, Faction::Syndicate);
    assert_eq!(handoff.resources[Faction::Syndicate.index()], 3);

    act(&mut session, "syndicate:limited-operation");
    let opened = session.observe();
    assert_eq!(opened.owner, Faction::Syndicate);
    assert_eq!(opened.executing, Some(Faction::Syndicate));
    assert!(!opened.effected);

    // Payment choices are offered unsupported with the transfer remedy; Finish is refused.
    for action in ["construct:las-villas:open", "construct:las-villas:place"] {
        let choice = opened
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("expected {action}"));
        assert!(!choice.supported);
        assert_eq!(choice.remedies, ["Request a Resource transfer"]);
        refuse(
            &mut session,
            &path,
            Faction::Syndicate,
            opened.revision,
            action,
        );
    }
    refuse(
        &mut session,
        &path,
        Faction::Syndicate,
        opened.revision,
        "end-construct",
    );

    // Local policy citation for Back on Raúl.
    let back = opened
        .choices
        .iter()
        .find(|c| c.action() == "back-to-choice")
        .expect("Back offered before committed effect");
    assert!(back.supported);
    assert!(
        back.explanation.contains("local policy, #215, #477"),
        "{}",
        back.explanation
    );

    // Before its first Operation effect, a transfer commits nothing, so Syndicate may
    // give away what it holds and nothing is held conditionally (R 1.5.1; #530).
    act(&mut session, "transfer");
    let selecting = session.observe();
    let ask_m26 = selecting
        .choices
        .iter()
        .find(|c| c.action() == "ask:1:2")
        .expect("ask:1:2 offered");
    assert!(
        !ask_m26.explanation.contains("still needed"),
        "{}",
        ask_m26.explanation
    );
    let give = selecting
        .transfer_terms
        .iter()
        .find(|t| t.giver == Faction::Syndicate && t.recipient == Faction::M26)
        .expect("Syndicate may give to 26July");
    assert_eq!((give.reserved, give.limit), (0, 3));
    act(&mut session, "back");

    // Casino management before funding is refused because no affordable legal plan exists.
    act(&mut session, "remove");
    let mgmt = session.observe();
    for action in [
        "close-casino:pinar-del-rio:open-casino:1",
        "remove:pinar-del-rio:open-casino:1",
    ] {
        let err = refuse(
            &mut session,
            &path,
            Faction::Syndicate,
            mgmt.revision,
            action,
        );
        assert!(
            err.contains("Fund and pay for Construct first")
                && err.contains("local policy, #215, #477"),
            "{err}"
        );
    }
    act(&mut session, "done-removal");

    // Request 2 from 26July: decline or zero reply alone leaves Back available.
    act(&mut session, "transfer");
    act(&mut session, "ask:1:2");
    let asked = session.observe();
    assert_eq!(asked.owner, Faction::M26);
    assert_eq!(asked.executing, Some(Faction::Syndicate));
    assert_eq!(asked.resources, opened.resources);
    assert_eq!(
        asked.transfer,
        Some(Transfer::Authorizing {
            giver: Faction::M26,
            recipient: Faction::Syndicate,
            amount: 2,
            waited: false,
        })
    );

    for no_move in ["decline", "authorize:0"] {
        let branch_path = dir.path().join(format!("branch-{no_move}.json"));
        fs::copy(&path, &branch_path).unwrap();
        let mut branch = Session::open(&branch_path, None).unwrap();
        act(&mut branch, no_move);
        let after = branch.observe();
        assert_eq!(after.owner, Faction::Syndicate);
        assert_eq!(after.resources, asked.resources);
        assert!(!after.effected);
        assert!(
            after
                .choices
                .iter()
                .any(|c| c.action() == "back-to-choice" && c.supported)
        );
        act(&mut branch, "back-to-choice");
        let back_view = branch.observe();
        assert_eq!(back_view.owner, Faction::Syndicate);
        assert_eq!(back_view.executing, None);
        assert_eq!(back_view.resources, asked.resources);
    }

    // Public proclamation alone changes no balance; giver still controls the amount.
    let now = Instant::now();
    let mut host: Host<usize> = Host::new();
    host.hand_over(Faction::M26);
    let m26_join = host.receive(
        r#"{"op":"join","faction":"26july"}"#,
        1,
        &mut SessionTable(&mut session),
        now,
    );
    assert_eq!(m26_join[0].1["status"], "joined", "{m26_join:?}");
    let m26_player = m26_join[0].1["player"].as_str().unwrap().to_owned();
    let publish_msg = format!(
        r#"{{"op":"publish","player":"{m26_player}","revision":{},"card":22,"text":"26July promises Syndicate two Resources on Raúl."}}"#,
        asked.revision
    );
    let published = host.receive(&publish_msg, 1, &mut SessionTable(&mut session), now);
    assert_eq!(published[0].1["status"], "published", "{published:?}");
    assert_eq!(session.observe().resources, asked.resources);
    assert_eq!(session.observe().owner, Faction::M26);
    assert!(
        session
            .proclamations()
            .iter()
            .any(|p| p.card == 22 && p.author == Faction::M26)
    );

    // Wrong-seat and stale replies refused without mutation.
    refuse(
        &mut session,
        &path,
        Faction::Syndicate,
        asked.revision,
        "authorize:2",
    );
    refuse(
        &mut session,
        &path,
        Faction::M26,
        asked.revision - 1,
        "authorize:2",
    );

    // 26July authorizes only 1, short of the 2 Syndicate needs: it moves at once and
    // stays if Syndicate goes back (R 1.5.1; #530).
    let auth1 = asked
        .choices
        .iter()
        .find(|c| c.action() == "authorize:1")
        .expect("authorize:1 offered");
    assert!(auth1.supported);
    assert!(
        auth1
            .explanation
            .contains("1 Resource moves from 26July to Syndicate")
            && auth1
                .explanation
                .contains("It stays with Syndicate if Syndicate goes back"),
        "{}",
        auth1.explanation
    );
    let choose1 = format!(
        r#"{{"op":"choose","player":"{m26_player}","revision":{},"id":"{}:authorize:1"}}"#,
        asked.revision, asked.revision
    );
    let reply1 = host.receive(&choose1, 1, &mut SessionTable(&mut session), now);
    assert_eq!(reply1[0].1["status"], "applied", "{reply1:?}");

    let held = session.observe();
    assert_eq!(held.owner, Faction::Syndicate);
    let mut moved = asked.resources;
    moved[Faction::M26.index()] -= 1;
    moved[Faction::Syndicate.index()] += 1;
    assert_eq!(held.resources, moved);
    assert_eq!(held.resources[Faction::Syndicate.index()], 4);
    // A transfer is not an Operation effect: Back stays offered.
    assert!(!held.effected);
    assert!(
        held.choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.supported)
    );
    let report = session.reports().pop().expect("transfer report");
    assert_eq!(
        report.articles[0].title,
        "26July gives Syndicate 1 Resource"
    );

    // Ask Directorio for 2, Directorio sets it aside (Wait), and reopen mid-funding.
    act(&mut session, "transfer");
    let m26_limit_with_hold = session
        .observe()
        .transfer_terms
        .iter()
        .find(|t| t.giver == Faction::M26 && t.recipient == Faction::Syndicate)
        .unwrap()
        .limit;
    assert_eq!(
        m26_limit_with_hold,
        held.resources[Faction::M26.index()],
        "nothing of 26July's is held back: its Resource has moved"
    );
    act(&mut session, "ask:2:2");
    act(&mut session, "wait");
    let waited = session.observe();
    assert_eq!(waited.owner, Faction::Directorio);
    assert_eq!(waited.executing, Some(Faction::Syndicate));
    assert_eq!(waited.resources, held.resources);
    assert_eq!(
        waited.transfer,
        Some(Transfer::Authorizing {
            giver: Faction::Directorio,
            recipient: Faction::Syndicate,
            amount: 2,
            waited: true,
        })
    );

    // Same-build reopen during funding preserves authority, balances, proclamation and choices.
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), waited);
    assert_eq!(session.proclamations().len(), 1);

    // Wrong-seat refusals while waiting: Directorio cannot withdraw, Syndicate cannot authorize.
    refuse(
        &mut session,
        &path,
        Faction::Directorio,
        waited.revision,
        "back-to-choice",
    );
    refuse(
        &mut session,
        &path,
        Faction::Syndicate,
        waited.revision,
        "authorize:2",
    );

    // Syndicate withdraws with Back: the pending request is withdrawn, and 26July's
    // Resource stays with Syndicate (R 1.5.1; #530).
    let withdraw_id = format!("{}:back-to-choice", waited.revision);
    session
        .submit(Faction::Syndicate, waited.revision, &withdraw_id)
        .unwrap();
    let withdrawn = session.observe();
    assert_eq!(withdrawn.owner, Faction::Syndicate);
    assert_eq!(withdrawn.executing, None);
    assert_eq!(withdrawn.transfer, None);
    assert_eq!(withdrawn.resources, held.resources);
    assert_ne!(withdrawn.resources, handoff.resources);
    assert_eq!(withdrawn.next, handoff.next);

    // Stale giver reply after withdrawal is refused without mutation.
    let stale_err = refuse(
        &mut session,
        &path,
        Faction::Directorio,
        waited.revision,
        "authorize:2",
    );
    assert!(stale_err.contains("Stale"), "{stale_err}");
    assert_eq!(Session::open(&path, None).unwrap().observe(), withdrawn);

    // Syndicate Passes with 26July's Resource kept: 4 + 1 (R 2.3.3).
    act(&mut session, "syndicate:pass");
    let passed = session.observe();
    assert_eq!(passed.resources[Faction::Syndicate.index()], 4 + 1);
    assert_eq!(
        passed.resources[Faction::M26.index()],
        handoff.resources[Faction::M26.index()] - 1
    );
}

#[test]
fn raul_limited_construct_partial_funding_management_transfers_and_settlement() {
    let dir = tempfile::tempdir().unwrap();
    let now = Instant::now();

    // Route A: Directorio Passed on Fangio; funding from several givers through held seats,
    // pre-payment outgoing transfer & Casino management, payment, reopen, post-payment
    // management & outgoing transfer, and Cash-free settlement.
    let path_a = dir.path().join("raul-funded-a.json");
    let mut session = played_underfunded_no_cash_raul(&path_a, true);
    let start = session.observe();
    let m26_start = start.resources[Faction::M26.index()];
    let dr_start = start.resources[Faction::Directorio.index()];
    let gov_start = start.resources[Faction::Government.index()];
    assert_eq!(start.resources[Faction::Syndicate.index()], 3);
    let casinos_avail_start = start
        .available
        .iter()
        .find(|p| p.kind == Kind::Casino)
        .unwrap()
        .count;

    act(&mut session, "syndicate:limited-operation");
    act(&mut session, "transfer");
    act(&mut session, "ask:1:2");

    let mut host: Host<usize> = Host::new();
    host.hand_over(Faction::M26);
    host.hand_over(Faction::Directorio);
    let m26_join = host.receive(
        r#"{"op":"join","faction":"26july"}"#,
        1,
        &mut SessionTable(&mut session),
        now,
    );
    let dr_join = host.receive(
        r#"{"op":"join","faction":"directorio"}"#,
        2,
        &mut SessionTable(&mut session),
        now,
    );
    let m26_player = m26_join[0].1["player"].as_str().unwrap().to_owned();
    let dr_player = dr_join[0].1["player"].as_str().unwrap().to_owned();

    // 26July's seat authorizes 1, short of the 2 asked: it moves at once (R 1.5.1; #530).
    let ask_m26_rev = session.observe().revision;
    let m26_reply = host.receive(
        &format!(
            r#"{{"op":"choose","player":"{m26_player}","revision":{ask_m26_rev},"id":"{ask_m26_rev}:authorize:1"}}"#
        ),
        1,
        &mut SessionTable(&mut session),
        now,
    );
    assert_eq!(m26_reply[0].1["status"], "applied", "{m26_reply:?}");
    assert_eq!(session.observe().resources[Faction::Syndicate.index()], 4);
    assert_eq!(
        session.observe().resources[Faction::M26.index()],
        m26_start - 1
    );

    // Syndicate asks Directorio for 2; Directorio's seat chooses to authorize 3 (giver controls amount).
    act(&mut session, "transfer");
    act(&mut session, "ask:2:2");
    let ask_dr = session.observe();
    assert_eq!(ask_dr.owner, Faction::Directorio);
    let auth3 = ask_dr
        .choices
        .iter()
        .find(|c| c.action() == "authorize:3")
        .expect("Directorio authorize:3 offered");
    assert!(
        auth3
            .explanation
            .contains("3 Resources move from Directorio to Syndicate on authorization"),
        "{}",
        auth3.explanation
    );
    // Directorio's seat view gives it the decision; no held funding remains to show.
    let dr_obs = host.receive(
        &format!(r#"{{"op":"observe","player":"{dr_player}"}}"#),
        2,
        &mut SessionTable(&mut session),
        now,
    );
    assert_eq!(dr_obs[0].1["view"]["decision"]["yours"], true);

    let dr_reply = host.receive(
        &format!(
            r#"{{"op":"choose","player":"{dr_player}","revision":{},"id":"{}:authorize:3"}}"#,
            ask_dr.revision, ask_dr.revision
        ),
        2,
        &mut SessionTable(&mut session),
        now,
    );
    assert_eq!(dr_reply[0].1["status"], "applied", "{dr_reply:?}");

    // 26July -1, Directorio -3, Syndicate 3 -> 7. The transfers commit nothing (#530).
    let funded = session.observe();
    assert_eq!(funded.owner, Faction::Syndicate);
    assert_eq!(funded.resources[Faction::M26.index()], m26_start - 1);
    assert_eq!(funded.resources[Faction::Directorio.index()], dr_start - 3);
    assert_eq!(funded.resources[Faction::Syndicate.index()], 7);
    assert!(!funded.effected);

    // A stale Directorio reply is refused without mutation; Back is still offered.
    let stale_dr = host.receive(
        &format!(
            r#"{{"op":"choose","player":"{dr_player}","revision":{},"id":"{}:authorize:3"}}"#,
            ask_dr.revision, ask_dr.revision
        ),
        2,
        &mut SessionTable(&mut session),
        now,
    );
    assert_eq!(stale_dr[0].1["status"], "refused");
    assert!(
        funded
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.supported)
    );

    // Casino management BEFORE payment commits the Limited Construct: closing Pinar del Río
    // leaves other affordable legal spaces.
    let open_casinos_before_close = session
        .observe()
        .standings
        .iter()
        .find(|s| s.faction == Faction::Syndicate)
        .unwrap()
        .score;
    act(&mut session, "remove");
    act(&mut session, "close-casino:pinar-del-rio:open-casino:1");
    act(&mut session, "done-removal");
    let after_pre_mgmt = session.observe();
    assert!(after_pre_mgmt.effected);
    assert!(
        after_pre_mgmt
            .choices
            .iter()
            .all(|c| c.action() != "back-to-choice")
    );

    // Outgoing transfer after that effect, BEFORE payment: Syndicate has 7 -> can give at
    // most 2 (must leave 5 for the space it now owes).
    act(&mut session, "transfer");
    let pre_transfer = session.observe();
    let over_err = refuse(
        &mut session,
        &path_a,
        Faction::Syndicate,
        pre_transfer.revision,
        "give:1:3",
    );
    assert!(
        over_err.contains("Pay first") && over_err.contains("(local policy, #215, #477, #530)."),
        "{over_err}"
    );
    act(&mut session, "give:1:1");
    assert_eq!(session.observe().resources[Faction::Syndicate.index()], 6);

    assert_eq!(
        after_pre_mgmt
            .standings
            .iter()
            .find(|s| s.faction == Faction::Syndicate)
            .unwrap()
            .score,
        open_casinos_before_close - 1
    );
    assert_eq!(
        after_pre_mgmt
            .spaces
            .iter()
            .find(|s| s.id == "pinar-del-rio")
            .unwrap()
            .control(),
        None
    );

    // Pay for Las Villas (open closed Casino): Syndicate 6 -> 1, open Casinos +1.
    act(&mut session, "construct:las-villas:open");
    let paid = session.observe();
    assert_eq!(paid.resources[Faction::Syndicate.index()], 1);
    assert_eq!(paid.construct_paid.len(), 1);
    assert_eq!(paid.construct_paid[0].space, "las-villas");
    assert_eq!(paid.construct_paid[0].paid, 5);
    assert_eq!(
        paid.standings
            .iter()
            .find(|s| s.faction == Faction::Syndicate)
            .unwrap()
            .score,
        open_casinos_before_close
    );

    // Same-build reopen AFTER payment preserves authority, balances, paid space and choices.
    let mut session = Session::open(&path_a, None).unwrap();
    assert_eq!(session.observe(), paid);

    // Casino management AFTER payment: return Las Villas's opened Casino to Available Forces;
    // must NOT reopen the paid-space allowance!
    act(&mut session, "remove");
    act(&mut session, "remove:las-villas:open-casino:1");
    act(&mut session, "done-removal");
    let after_post_mgmt = session.observe();
    assert_eq!(
        after_post_mgmt
            .available
            .iter()
            .find(|p| p.kind == Kind::Casino)
            .unwrap()
            .count,
        casinos_avail_start + 1
    );
    assert_eq!(after_post_mgmt.construct_paid.len(), 1);
    assert!(
        after_post_mgmt
            .choices
            .iter()
            .all(|c| !c.action().starts_with("construct:")),
        "management after payment cannot reopen the paid-space allowance"
    );
    for second_pay in ["construct:las-villas:place", "construct:havana:place"] {
        let err = refuse(
            &mut session,
            &path_a,
            Faction::Syndicate,
            after_post_mgmt.revision,
            second_pay,
        );
        assert!(
            err.contains("Limited Construct pays in just one space"),
            "{err}"
        );
    }

    // Outgoing transfer AFTER payment: ordinary transfer limits apply (no 5-Resource reserve).
    act(&mut session, "transfer");
    act(&mut session, "give:0:1");
    assert_eq!(session.observe().resources[Faction::Syndicate.index()], 0);
    assert_eq!(
        session.observe().resources[Faction::Government.index()],
        gov_start + 1
    );

    // Finish Cash-free Construct -> settles Raúl once with Government & Directorio Eligible.
    act(&mut session, "end-construct");
    let settled = session.observe();
    assert_eq!(settled.current_card, 22);
    assert_eq!(settled.preview_card, 23);
    assert!(settled.choices.is_empty());
    assert_eq!(
        settled.eligibility.syndicate_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(settled.eligibility.eligible, [true, false, true, false]);
    let report = session.reports().pop().expect("Construct report");
    assert_eq!(report.faction, Faction::Syndicate);
    assert_eq!(report.recorded, Some("Limited Operation"));
    let titles: Vec<&str> = report.articles.iter().map(|a| a.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "26July gives Syndicate 1 Resource",
            "Directorio gives Syndicate 3 Resources",
            "Casino management in Pinar del Río",
            "Syndicate gives 26July 1 Resource",
            "Construct in Las Villas",
            "Casino management in Las Villas",
            "Syndicate gives Government 1 Resource",
        ]
    );
    assert_eq!(Session::open(&path_a, None).unwrap().observe(), settled);

    // Route B: Directorio rallied on Fangio; verify funded Cash-free Construct settles identically.
    let path_b = dir.path().join("raul-funded-b.json");
    let mut session_b = played_underfunded_no_cash_raul(&path_b, false);
    assert_eq!(
        session_b.observe().eligibility.eligible,
        [false, true, false, true]
    );
    let mut reports_b = Reports::new(&session_b.observe());
    for action in [
        "syndicate:limited-operation",
        "transfer",
        "ask:1:2",
        "authorize:1",
        "transfer",
        "ask:0:1",
        "authorize:1",
    ] {
        let view = session_b.observe();
        session_b
            .submit(
                view.owner,
                view.revision,
                &format!("{}:{action}", view.revision),
            )
            .unwrap();
        // Each authorization moves at once, short of the 5 or not (R 1.5.1; #530).
        if action == "authorize:1" {
            assert_ne!(session_b.observe().resources, view.resources);
        }
        reports_b.record(&session_b.observe());
    }
    assert_eq!(session_b.observe().resources[Faction::Syndicate.index()], 5);
    act(&mut session_b, "construct:las-villas:place");
    act(&mut session_b, "end-construct");
    let settled_b = session_b.observe();
    assert_eq!(settled_b.current_card, 22);
    assert_eq!(settled_b.preview_card, 23);
    assert_eq!(settled_b.resources[Faction::Syndicate.index()], 0);
    assert_eq!(
        settled_b.eligibility.syndicate_box,
        Some(SequenceBox::LimitedOperation)
    );
    assert_eq!(settled_b.eligibility.eligible, [true, false, true, false]);
    let lv_b = settled_b
        .spaces
        .iter()
        .find(|s| s.id == "las-villas")
        .unwrap();
    assert!(
        lv_b.pieces
            .iter()
            .any(|p| p.kind == Kind::Casino && p.state == State::Closed && p.count == 2)
    );
}

#[test]
fn raul_wake_rejoin_takeover_proclamations_briefs_and_unavailable_labels() {
    use cuba_libre_unfolded::faction_seats::Stands;
    use serde_json::{Value, json};
    use std::time::Instant;

    let dir = tempfile::tempdir().unwrap();
    let now = Instant::now();

    let ask = |host: &mut Host<usize>, session: &mut Session, id: usize, msg: Value| -> Value {
        let replies = host.receive(&msg.to_string(), id, &mut SessionTable(session), now);
        assert_eq!(replies.len(), 1, "expected 1 reply for {msg}: {replies:?}");
        replies.into_iter().next().unwrap().1
    };

    // Helper: verify leave + rejoin (preserving role/state/revision) and human take_back
    // (closing old session for observe/choose/publish and refusing fresh join) without save mutation.
    let check_rejoin_and_take_back =
        |session: &mut Session,
         path: &Path,
         faction: Faction,
         expected_state: SeatState,
         expected_stands: &str,
         expected_faction: Option<&str>,
         expected_can_publish: bool| {
            let slug = faction.slug();
            let saved_before = std::fs::read(path).unwrap();
            let rev = session.observe().revision;
            let mut host: Host<usize> = Host::new();
            host.hand_over(faction);
            let joined = ask(
                &mut host,
                session,
                1,
                json!({"op": "join", "faction": slug}),
            );
            assert_eq!(joined["status"], "joined", "{joined}");
            let p1 = joined["player"].as_str().unwrap().to_owned();
            assert_eq!(host.state(faction, session.game(), now), expected_state);

            // Leave and rejoin under a new player id.
            let left = ask(&mut host, session, 2, json!({"op": "leave", "player": p1}));
            assert_eq!(left["status"], "left", "{left}");
            let old_obs = ask(
                &mut host,
                session,
                3,
                json!({"op": "observe", "player": p1}),
            );
            assert_eq!(old_obs["status"], "refused", "{old_obs}");

            let rejoined = ask(
                &mut host,
                session,
                4,
                json!({"op": "join", "faction": slug}),
            );
            assert_eq!(rejoined["status"], "joined", "{rejoined}");
            let p2 = rejoined["player"].as_str().unwrap().to_owned();
            assert_ne!(p2, p1);
            assert_eq!(rejoined["view"]["revision"], rev);
            assert_eq!(rejoined["view"]["decision"]["stands"], expected_stands);
            assert_eq!(
                rejoined["view"]["decision"]["faction"].as_str(),
                expected_faction
            );
            assert_eq!(
                rejoined["view"]["proclamations"]["can_publish"],
                expected_can_publish
            );
            assert_eq!(host.state(faction, session.game(), now), expected_state);

            // Duplicate join is refused.
            let dup = ask(
                &mut host,
                session,
                5,
                json!({"op": "join", "faction": slug}),
            );
            assert_eq!(dup["status"], "refused", "{dup}");

            // Human takeover ends p2 and returns seat to Human without mutating save.
            let _ = host.take_back(faction);
            assert_eq!(host.state(faction, session.game(), now), SeatState::Human);
            for closed_req in [
                json!({"op": "observe", "player": p2}),
                json!({"op": "choose", "player": p2, "revision": rev, "id": format!("{rev}:syndicate:pass")}),
                json!({"op": "publish", "player": p2, "revision": rev, "card": 22, "text": "Closed session speech."}),
            ] {
                let reply = ask(&mut host, session, 6, closed_req);
                assert_eq!(reply["status"], "closed", "{reply}");
            }
            let rejoin_refused = ask(
                &mut host,
                session,
                7,
                json!({"op": "join", "faction": slug}),
            );
            assert_eq!(rejoin_refused["status"], "refused", "{rejoin_refused}");
            assert_eq!(std::fs::read(path).unwrap(), saved_before);
        };

    // 1. Syndicate waits while 26July executes Rally, then wakes when 26July finishes Rally.
    let path_pass = dir.path().join("raul-wake-pass.json");
    let mut session_pass = played_no_cash_raul_open_with_closed_las_villas(&path_pass, true);
    act(&mut session_pass, "rally");
    let mut wake_host: Host<usize> = Host::new();
    wake_host.hand_over(Faction::Syndicate);
    let syn_join = ask(
        &mut wake_host,
        &mut session_pass,
        10,
        json!({"op": "join", "faction": "syndicate"}),
    );
    assert_eq!(syn_join["status"], "joined", "{syn_join}");
    // Seat brief names Construct on card 22 alongside cards 18 and 20.
    let brief_text = syn_join["brief"].to_string();
    assert!(
        brief_text.contains("on card 18, on card 20 (with or without Profit), and on card 22"),
        "{brief_text}"
    );
    let syn_player = syn_join["player"].as_str().unwrap().to_owned();
    let wait_replies = wake_host.receive(
        &json!({"op": "wait", "player": syn_player}).to_string(),
        11,
        &mut SessionTable(&mut session_pass),
        now,
    );
    assert!(
        wait_replies.is_empty(),
        "Syndicate wait must hold while 26July executes Rally: {wait_replies:?}"
    );
    assert!(wake_host.waits(Faction::Syndicate));

    // 26July finishes Rally -> Syndicate wakes with card 22 Pass & Limited Construct choices.
    finish_rally_placing_nothing(&mut session_pass);
    let woke = wake_host.poll(&mut SessionTable(&mut session_pass), |_| false, now);
    assert_eq!(woke.len(), 1, "expected Syndicate wait to wake: {woke:?}");
    assert_eq!(woke[0].0, 11);
    assert_eq!(woke[0].1["status"], "decision", "{}", woke[0].1);
    assert_eq!(woke[0].1["view"]["decision"]["faction"], "Syndicate");
    assert_eq!(woke[0].1["view"]["decision"]["yours"], true);
    assert_eq!(woke[0].1["view"]["decision"]["stands"], "open");
    assert_eq!(woke[0].1["view"]["proclamations"]["can_publish"], true);

    // Limited Operation · Construct choice on card 22 states card 23 (Radio Rebelde) Ineligibility.
    let handoff_obs = session_pass.observe();
    let limited_choice = handoff_obs
        .choices
        .iter()
        .find(|c| c.action() == "syndicate:limited-operation")
        .expect("syndicate:limited-operation offered");
    assert!(
        limited_choice
            .explanation
            .contains("Ineligible for card 23, Radio Rebelde (R 2.3.7)"),
        "{}",
        limited_choice.explanation
    );

    // Rejoin & human takeover at Syndicate 2nd Eligible open decision.
    check_rejoin_and_take_back(
        &mut session_pass,
        &path_pass,
        Faction::Syndicate,
        SeatState::Thinking,
        "open",
        Some("Syndicate"),
        true,
    );

    // Syndicate Passes -> Directorio open 2nd Eligible handoff:
    // proclamations open, Directorio publishes without mutating game state, rejoin & take_back work.
    act(&mut session_pass, "syndicate:pass");
    let dir_obs_before = session_pass.observe();
    {
        let mut dir_host: Host<usize> = Host::new();
        dir_host.hand_over(Faction::Directorio);
        let dir_joined = ask(
            &mut dir_host,
            &mut session_pass,
            20,
            json!({"op": "join", "faction": "directorio"}),
        );
        assert_eq!(dir_joined["status"], "joined");
        assert_eq!(dir_joined["view"]["proclamations"]["can_publish"], true);
        let dir_player = dir_joined["player"].as_str().unwrap().to_owned();
        let pub_reply = ask(
            &mut dir_host,
            &mut session_pass,
            21,
            json!({
                "op": "publish",
                "player": dir_player,
                "revision": dir_obs_before.revision,
                "card": 22,
                "text": "Directorio notes Syndicate's Pass on Raúl."
            }),
        );
        assert_eq!(pub_reply["status"], "published", "{pub_reply}");
        assert_eq!(pub_reply["view"]["proclamations"]["can_publish"], false);
        assert_eq!(session_pass.observe(), dir_obs_before);
    }
    check_rejoin_and_take_back(
        &mut session_pass,
        &path_pass,
        Faction::Directorio,
        SeatState::BuildEnds,
        "build-ends",
        Some("Directorio"),
        false, // Directorio already spent its card 22 proclamation above
    );
    // Syndicate has not yet published on card 22, so its proclamation remains open at Directorio's handoff.
    check_rejoin_and_take_back(
        &mut session_pass,
        &path_pass,
        Faction::Syndicate,
        SeatState::AtTable,
        "build-ends",
        Some("Directorio"),
        true,
    );

    // 2. Settled Raúl after Pass: proclamations closed & publish refused; rejoin & take_back work.
    let path_settled_pass = dir.path().join("raul-settled-pass-seat.json");
    let mut session_settled_pass = open_cash_rally(&path_settled_pass);
    finish_rally_placing_nothing(&mut session_settled_pass);
    act(&mut session_settled_pass, "syndicate:pass");
    {
        let saved = std::fs::read(&path_settled_pass).unwrap();
        let rev = session_settled_pass.observe().revision;
        let mut host: Host<usize> = Host::new();
        host.hand_over(Faction::Syndicate);
        let j = ask(
            &mut host,
            &mut session_settled_pass,
            30,
            json!({"op": "join", "faction": "syndicate"}),
        );
        let syn_id = j["player"].as_str().unwrap().to_owned();
        let refused_pub = ask(
            &mut host,
            &mut session_settled_pass,
            31,
            json!({
                "op": "publish",
                "player": syn_id,
                "revision": rev,
                "card": 22,
                "text": "Settled card must refuse proclamation."
            }),
        );
        assert_eq!(refused_pub["status"], "refused", "{refused_pub}");
        assert_eq!(std::fs::read(&path_settled_pass).unwrap(), saved);
    }
    check_rejoin_and_take_back(
        &mut session_settled_pass,
        &path_settled_pass,
        Faction::Syndicate,
        SeatState::AtTable,
        "build-ends",
        None,
        false,
    );

    // 3. Open Limited Construct (unpaid & paid), disambiguated Preview::unavailable labels,
    //    pending Construct Launder, and settled Cash-bearing Construct.
    let path_cash = dir.path().join("raul-construct-boundaries.json");
    let mut session_cash = played_syndicate_cash_raul_handoff(&path_cash, true, true);
    act(&mut session_cash, "syndicate:limited-operation");

    // Preview::unavailable for Construct choices disambiguates each space name.
    let open_construct = session_cash.observe();
    let havana_place = open_construct
        .choices
        .iter()
        .find(|c| c.action() == "construct:havana:place")
        .expect("construct:havana:place offered");
    let unavailable_construct_labels: Vec<&str> = havana_place
        .preview
        .as_ref()
        .unwrap()
        .unavailable
        .iter()
        .filter(|u| u.choice.starts_with("construct:"))
        .map(|u| u.label.as_str())
        .collect();
    assert!(
        !unavailable_construct_labels.is_empty(),
        "paying Havana must mark other spaces unavailable under Limited Construct"
    );
    assert!(
        unavailable_construct_labels
            .iter()
            .all(|label| label.contains(" in ")),
        "each Construct unavailable label must include its space name: {unavailable_construct_labels:?}"
    );

    // Unpaid open Limited Construct: rejoin & take_back, proclamations open.
    check_rejoin_and_take_back(
        &mut session_cash,
        &path_cash,
        Faction::Syndicate,
        SeatState::Thinking,
        "open",
        Some("Syndicate"),
        true,
    );

    // Paid open Limited Construct: rejoin & take_back, proclamations open.
    act(&mut session_cash, "construct:havana:place");
    check_rejoin_and_take_back(
        &mut session_cash,
        &path_cash,
        Faction::Syndicate,
        SeatState::Thinking,
        "open",
        Some("Syndicate"),
        true,
    );

    // Pending Construct Launder: rejoin & take_back, proclamations open.
    act(&mut session_cash, "end-construct");
    assert!(session_cash.observe().construct_launder_pending);
    check_rejoin_and_take_back(
        &mut session_cash,
        &path_cash,
        Faction::Syndicate,
        SeatState::Thinking,
        "open",
        Some("Syndicate"),
        true,
    );

    // Settled Construct: proclamations closed & publish refused without mutation; rejoin & take_back work.
    act(&mut session_cash, "construct:decline-launder");
    let settled_cash = session_cash.observe();
    assert!(settled_cash.eligibility.next_card.is_some());
    assert!(settled_cash.choices.is_empty());
    assert_eq!(Stands::of(session_cash.game()), Stands::BuildEnds);
    {
        let saved = std::fs::read(&path_cash).unwrap();
        let rev = session_cash.observe().revision;
        let mut host: Host<usize> = Host::new();
        host.hand_over(Faction::Syndicate);
        let j = ask(
            &mut host,
            &mut session_cash,
            40,
            json!({"op": "join", "faction": "syndicate"}),
        );
        let syn_id = j["player"].as_str().unwrap().to_owned();
        let refused_pub = ask(
            &mut host,
            &mut session_cash,
            41,
            json!({
                "op": "publish",
                "player": syn_id,
                "revision": rev,
                "card": 22,
                "text": "Settled Construct must refuse proclamation."
            }),
        );
        assert_eq!(refused_pub["status"], "refused", "{refused_pub}");
        assert_eq!(std::fs::read(&path_cash).unwrap(), saved);
    }
    check_rejoin_and_take_back(
        &mut session_cash,
        &path_cash,
        Faction::Syndicate,
        SeatState::AtTable,
        "build-ends",
        None,
        false,
    );
}

/// #530's review (X5): on *Raúl*, Syndicate's Limited Construct gives 26July 2 of its
/// 3 Resources before any Operation effect. Back stays offered; reopened, Syndicate
/// goes back and Passes for 1 + 1 = 2 (R 2.3.3), and 26July keeps the 2.
#[test]
fn raul_limited_construct_goes_back_after_an_outgoing_transfer_and_passes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("raul-limited-give.json");
    let mut session = played_underfunded_no_cash_raul(&path, true);
    let handoff = session.observe();
    let [g, m, d, s] = handoff.resources;
    assert_eq!(s, 3);
    act(&mut session, "syndicate:limited-operation");
    act(&mut session, "transfer");
    act(&mut session, &format!("give:{}:2", Faction::M26.index()));
    let given = session.observe();
    assert_eq!(given.resources, [g, m + 2, d, 1]);
    assert!(!given.effected);
    assert!(
        given
            .choices
            .iter()
            .any(|c| c.action() == "back-to-choice" && c.supported)
    );
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), given);
    act(&mut session, "back-to-choice");
    act(&mut session, "syndicate:pass");
    assert_eq!(session.observe().resources, [g, m + 2, d, 2]);
}

/// #525 review K7: on card 22, Syndicate's unpaid Limited Construct can pay Las Villas
/// now, so Finish is refused (R 2.3.5) with "Pay for one space"; once the space is
/// paid, Finish is offered with no remedy.
#[test]
fn raul_unpaid_limited_construct_finish_names_its_remedy_until_the_space_is_paid() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("k7.json");
    let mut session = played_no_cash_raul_with_closed_las_villas(&path, true, true);
    act(&mut session, "syndicate:limited-operation");
    let finish = |view: &Observation| {
        view.choices
            .iter()
            .find(|c| c.action() == "end-construct")
            .expect("Finish is listed")
            .clone()
    };
    let unpaid = finish(&session.observe());
    assert!(!unpaid.supported);
    assert!(
        unpaid
            .explanation
            .contains("Pay for one space on the map before finishing Limited Construct (R 2.3.5)."),
        "{}",
        unpaid.explanation
    );
    assert_eq!(unpaid.remedies, ["Pay for one space"]);
    act(&mut session, "construct:las-villas:place");
    let paid = finish(&session.observe());
    assert!(paid.supported, "{}", paid.explanation);
    assert!(paid.remedies.is_empty());
}
