//! #399: advancing from card 20's completed Construct (with or without Profit, including
//! Cash carried forward) to card 21 (*Fangio*), revealing card 22 (*Raúl*).
//!
//! Expectations worked from the March 2019 Living Rules and the third-printing playbook
//! p. 33:
//! - R 2.3.7–2.3.8: after 26July executes *The Twelve* and Syndicate finishes Construct,
//!   both are Ineligible and Government and Directorio are Eligible. Advancing places
//!   *Fangio* on the played pile (22 played) and reveals *Raúl* on the draw deck (30
//!   left), keeping the deck beneath the preview hidden.
//! - *Fangio* (card 21) printed order: 26July, Syndicate, Government, Directorio. With
//!   26July and Syndicate Ineligible, Government is 1st Eligible and Directorio 2nd
//!   Eligible (R 2.3.2). Dual-use Event (R 5.2), no lasting effect.
//! - *Raúl* (card 22) printed order: 26July, Syndicate, Government, Directorio. Dual-use
//!   Event (R 5.2) with two inactive lasting-effect alternatives in preview: unshaded
//!   Insurgent Capability (R 5.3) and shaded Government Momentum (R 5.4).
//! - Syndicate's Pass on card 20 (R 2.3.3) does not end the card: Government remains
//!   2nd Eligible on *The Twelve* and no `advance-card` is offered.
use super::persistence::{SPLIT, act, assert_first_eligible_government_inspections, havana_tie};
use cuba_libre_unfolded::faction_seats::{Player, Stands, View};
use cuba_libre_unfolded::{
    EventKind, EventStatement, EventStatus, EventText, Faction, LastingEffect, Observation, Role,
    SequenceBox,
    save::{Session, Submit},
};
use serde_json::json;
use std::path::Path;

use Faction::{Directorio, Government, M26, Syndicate};

fn syndicate_decision(path: &Path) -> Session {
    let mut session = havana_tie(path);
    act(&mut session, "event:shaded");
    act(&mut session, SPLIT);
    session
}

fn reopen_completed_card(session: Session, path: &Path, before: &Observation) -> Session {
    drop(session);
    let reopened = Session::open(path, None).unwrap();
    assert_eq!(&reopened.observe(), before);
    reopened
}

fn assert_card_21_invariants(before: &Observation, after: &Observation) {
    assert_eq!(after.revision, before.revision + 1);
    assert_eq!((after.current_card, after.preview_card), (21, 22));
    assert_eq!((after.piles.played, after.piles.deck), (22, 30));
    assert_eq!(after.draw_count, 30);
    assert_eq!(after.played_cards.len(), 21);
    assert_eq!(after.played_cards.last().copied(), Some(20));

    // Board, standings, Resources, Available Forces and Cash survive unchanged.
    assert_eq!(after.spaces, before.spaces);
    assert_eq!(after.available, before.available);
    assert_eq!(after.resources, before.resources);
    assert_eq!(after.standings, before.standings);
    assert_eq!(after.cash_available, before.cash_available);

    // Card 20 transient state does not leak onto card 21.
    assert!(after.construct_paid.is_empty());
    assert_eq!(after.construct_box, None);
    assert_eq!(after.construct_funding, None);
    assert_eq!(after.special_activity, None);
    assert_eq!(after.profit, None);
    assert_eq!(after.the_twelve, None);
    assert_eq!(after.event_executor, None);
    assert_eq!(after.executing, None);
    assert_eq!(after.next, None);
    assert_eq!(after.passed, [false; 4]);
    assert!(!after.effected);
    assert!(after.recorded_resources.is_empty());
    assert!(after.recorded_standings.is_empty());

    let adjustment = before.eligibility.next_card.expect("card 20 finished");
    assert_eq!(
        before.eligibility.syndicate_box,
        Some(SequenceBox::OperationWithSpecialActivity)
    );
    for (faction, result) in Faction::ALL.into_iter().zip(adjustment) {
        assert_eq!(result.faction, faction);
        assert_eq!(
            after.eligible[faction.index()],
            result.eligible,
            "{faction:?}"
        );
    }

    // Eligibility on Fangio: printed order [M26, Syndicate, Government, Directorio],
    // M26 and Syndicate Ineligible, so Government is 1st Eligible and Directorio 2nd.
    let order = [M26, Syndicate, Government, Directorio];
    assert_eq!(after.eligible, [true, false, true, false]);
    assert_eq!(after.eligibility.order, order);
    assert_eq!(after.eligibility.first, Government);
    assert_eq!(after.eligibility.second, Some(Directorio));
    assert_eq!(after.eligibility.next_card, None);
    assert_eq!(after.eligibility.government_box, None);
    assert_eq!(after.eligibility.syndicate_box, None);
    assert_eq!(after.eligibility.m26_box, None);
    assert_eq!(after.owner, Government);

    // Current card: 21 Fangio.
    let current = &after.cards.current;
    assert_eq!((current.number, current.title), (21, "Fangio"));
    assert_eq!(current.order, order);
    assert_eq!(current.kind, EventKind::DualUse);
    assert_eq!(current.lasting, None);
    assert_eq!(
        current.status,
        EventStatus::Open {
            faction: Government,
            role: Role::First,
        }
    );
    assert_eq!(current.rules, ["R 2.3.4", "R 5.2"]);
    assert_eq!(
        current.words.status,
        "Event open to Government as 1st Eligible"
    );
    assert_eq!(current.words.lasting, "None");

    // Preview card: 22 Raúl, with both lasting-effect alternatives inactive.
    let preview = &after.cards.preview;
    assert_eq!((preview.number, preview.title), (22, "Raúl"));
    assert_eq!(preview.order, order);
    assert_eq!(preview.kind, EventKind::DualUse);
    assert_eq!(
        preview.lasting,
        Some(LastingEffect::CapabilityOrMomentum {
            capability_in_effect: false,
            momentum_in_effect: false,
        })
    );
    assert_eq!(preview.status, EventStatus::Preview { after: 21 });
    assert_eq!(preview.rules, ["R 2.3.8", "R 5.2", "R 5.3", "R 5.4"]);
    assert_eq!(
        preview.words.status,
        "Event not yet open: this card is played after card 21"
    );
    assert!(
        preview.words.lasting.contains("Insurgent Capability")
            && preview.words.lasting.contains("Government Momentum")
            && preview.words.lasting.contains("Neither"),
        "{}",
        preview.words.lasting
    );
    assert_eq!(preview.words.rules, "R 2.3.8 · R 5.2 · R 5.3 · R 5.4");

    // Raúl's Event statements cover both texts.
    let raul_texts = EventStatement::of(22);
    assert_eq!(raul_texts.len(), 2);
    assert_eq!(raul_texts[0].text, Some(EventText::Unshaded));
    assert!(raul_texts[0].statement.contains("Insurgent Capability"));
    assert!(raul_texts[0].rules.contains("5.3"));
    assert_eq!(raul_texts[1].text, Some(EventText::Shaded));
    assert!(raul_texts[1].statement.contains("Government Momentum"));
    assert!(raul_texts[1].rules.contains("5.4"));

    // Government can inspect both Event texts and its other options on Fangio
    // (plus inspection-only `cash-transfer` whenever Cash was carried forward).
    let actions: Vec<&str> = after.choices.iter().map(|c| c.action()).collect();
    let mut expected = vec![
        "government:pass",
        "event:unshaded",
        "event:shaded",
        "government:train",
        "government:garrison",
        "government:sweep",
        "government:assault",
        "government:transport",
        "government:air-strike",
        "government:reprisal",
    ];
    if after.cash_available < cuba_libre_unfolded::CASH_MARKERS {
        expected.push("cash-transfer");
    }
    assert_eq!(actions, expected);
    assert_first_eligible_government_inspections(after);
    // The setup rolls a 1 for Kidnap and later passes as Government: 6 - 1 + 3.
    assert_eq!(after.resources[Government.index()], 8);
    for choice in &after.choices {
        assert_eq!(choice.owner, Government);
        assert_eq!(
            choice.supported,
            matches!(choice.action(), "event:unshaded" | "event:shaded"),
            "{}",
            choice.action(),
        );
        assert!(
            !choice.explanation.contains("cannot pay"),
            "{}",
            choice.action()
        );
    }
    let pass = &after.choices[0];
    assert_eq!(pass.label, "Pass");
    assert!(pass.explanation.contains("8 → 11"));
    assert!(pass.explanation.contains("Directorio becomes 1st Eligible"));
    let assault = &after.choices[6];
    assert_eq!(assault.label, "Assault · Operation");
    assert_eq!(
        assault.explanation,
        "R 3.2.4. Firm US Alliance: 2 Resources per space (R 6.3.1). This build offers inspection only."
    );
    let unshaded = after
        .choices
        .iter()
        .find(|c| c.action() == "event:unshaded")
        .unwrap();
    assert!(unshaded.explanation.contains("City"));
    assert!(unshaded.explanation.contains("Active Opposition"));
    let shaded = after
        .choices
        .iter()
        .find(|c| c.action() == "event:shaded")
        .unwrap();
    assert!(shaded.explanation.contains("Casinos"));
    assert!(shaded.explanation.contains("Cash"));

    // Hidden deck order below the preview is never serialized.
    let serialized = serde_json::to_value(after).unwrap();
    assert!(serialized.get("draw_deck").is_none());
}

#[test]
fn construct_without_profit_advances_to_fangio_and_reopens_without_repeat() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("plain-construct.json");
    let mut session = syndicate_decision(&path);
    let rev = session.observe().revision;
    session
        .publish_as_human(M26, rev, 20, "Public record from card 20.")
        .unwrap();
    act(&mut session, "syndicate:construct");
    act(&mut session, "construct:las-villas:place");
    act(&mut session, "end-construct");

    let before = session.observe();
    assert_eq!(before.choices.len(), 1);
    assert_eq!(before.choices[0].action(), "advance-card");
    assert_eq!(before.choices[0].label, "Advance to Fangio");
    assert!(before.choices[0].supported);
    assert_eq!(Stands::of(session.game()), Stands::Card);

    let reports_before = session.reports();
    let mut session = reopen_completed_card(session, &path, &before);
    act(&mut session, "advance-card");
    let after = session.observe();
    assert_card_21_invariants(&before, &after);
    assert_eq!(session.reports(), reports_before);

    // Public proclamations survive the card turn.
    assert_eq!(session.proclamations().len(), 1);
    assert_eq!(
        session.proclamations()[0].text,
        "Public record from card 20."
    );

    // Faction seat views expose Fangio and Raúl facts and why Government is 1st Eligible.
    let players = [Player::Agent, Player::Human, Player::Agent, Player::Human];
    let govt_view = View::of(
        &after,
        session.reports(),
        session.proclamations(),
        Government,
        players,
    );
    let govt_json = serde_json::to_value(&govt_view).unwrap();
    assert_eq!(govt_json["state"]["current_card"]["title"], "Fangio");
    assert_eq!(govt_json["state"]["preview_card"]["title"], "Raúl");
    assert_eq!(govt_json["state"]["piles"]["played"], 22);
    assert_eq!(govt_json["state"]["piles"]["deck"], 30);
    assert!(govt_json["state"].get("draw_deck").is_none());
    assert_eq!(govt_json["proclamations"]["can_publish"], true);
    assert_eq!(
        govt_json["proclamations"]["published"],
        json!([{"card": 20, "author": "M26", "text": "Public record from card 20."}])
    );
    assert!(
        govt_view.decision.note.contains("26July") && govt_view.decision.note.contains("Syndicate"),
        "{}",
        govt_view.decision.note
    );
    assert_eq!(govt_view.choices.len(), 10);
    let dr_view = View::of(
        &after,
        session.reports(),
        session.proclamations(),
        Directorio,
        players,
    );
    assert!(dr_view.choices.is_empty());
    assert_eq!(dr_view.state.preview_card.facts.title, "Raúl");
    assert_eq!(dr_view.state.preview_card.texts.len(), 2);

    // The opening permits only the Event texts. Neither inspection-only choices
    // nor a repeated or stale advance-card can mutate state or save.
    let saved = std::fs::read(&path).unwrap();
    for choice in after.choices.iter().filter(|choice| !choice.supported) {
        let refusal = session
            .submit(Government, after.revision, &choice.id)
            .unwrap_err();
        assert!(matches!(refusal, Submit::Refused(words) if words == choice.explanation));
    }
    for rev in [before.revision, after.revision] {
        let err = session
            .submit(Government, rev, &format!("{rev}:advance-card"))
            .unwrap_err();
        assert!(!err.to_string().is_empty());
    }
    assert_eq!(session.observe(), after);
    assert_eq!(std::fs::read(&path).unwrap(), saved);

    // Same-build reopen restores the exact card 21 state without repeating the advance.
    drop(session);
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), after);
    assert_eq!(reopened.reports(), reports_before);
    assert_eq!(reopened.proclamations().len(), 1);
}

#[test]
fn construct_with_profit_carries_cash_forward_onto_fangio() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profit-construct.json");
    let mut session = syndicate_decision(&path);
    act(&mut session, "syndicate:construct-profit");
    act(&mut session, "construct:las-villas:place");
    act(&mut session, "profit");
    act(&mut session, "profit:place:havana:syndicate:underground");
    act(&mut session, "profit:commit");
    act(&mut session, "end-construct");

    let before = session.observe();
    assert_eq!(before.cash_available, 3);
    assert_eq!(before.special_activity.as_deref(), Some("Profit"));
    assert_eq!(before.choices.len(), 1);
    assert_eq!(before.choices[0].action(), "advance-card");

    let mut session = reopen_completed_card(session, &path, &before);
    act(&mut session, "advance-card");
    let after = session.observe();
    assert_card_21_invariants(&before, &after);

    // Cash placed in Havana during card 20 Profit carries onto card 21, while card 20's
    // transient Profit/Construct markers are cleared. Both Government (deciding) and
    // Syndicate (Cash owner) see inspection-only `cash-transfer` at card 21 opening.
    assert_eq!(after.cash_available, 3);
    let havana = after.spaces.iter().find(|s| s.id == "havana").unwrap();
    assert_eq!(havana.cash.len(), 1);
    assert_eq!(havana.cash[0].faction, Syndicate);
    assert_eq!(havana.cash[0].cash, 1);
    let players = [Player::Agent, Player::Human, Player::Agent, Player::Human];
    let syn_view = View::of(
        &after,
        session.reports(),
        session.proclamations(),
        Syndicate,
        players,
    );
    assert!(
        syn_view
            .choices
            .iter()
            .any(|c| c.id.ends_with(":cash-transfer") && !c.supported)
    );

    drop(session);
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), after);
}

#[test]
fn construct_with_profit_close_advances_to_fangio_and_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("profit-close-construct.json");
    let mut session = syndicate_decision(&path);
    act(&mut session, "syndicate:construct-profit");
    act(&mut session, "construct:las-villas:place");
    act(&mut session, "profit");
    act(&mut session, "profit:side:close");
    act(&mut session, "profit:close:la-habana:casino:1");
    act(&mut session, "profit:commit");
    act(&mut session, "end-construct");

    let before = session.observe();
    assert_eq!(before.special_activity.as_deref(), Some("Profit"));
    assert_eq!(before.choices.len(), 1);
    assert_eq!(before.choices[0].action(), "advance-card");

    let mut session = reopen_completed_card(session, &path, &before);
    act(&mut session, "advance-card");
    let after = session.observe();
    assert_card_21_invariants(&before, &after);
    // La Habana's Casino remains closed and Syndicate's +3 Resources carry forward.
    assert_eq!(after.resources, before.resources);
    let la_habana = after.spaces.iter().find(|s| s.id == "la-habana").unwrap();
    assert!(
        la_habana
            .pieces
            .iter()
            .any(|p| p.kind == cuba_libre_unfolded::Kind::Casino
                && p.state == cuba_libre_unfolded::State::Closed
                && p.count == 1)
    );

    drop(session);
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), after);
}

#[test]
fn zero_space_construct_advances_to_fangio_and_reopens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("zero-space-construct.json");
    let mut session = syndicate_decision(&path);
    let resources_before = session.observe().resources;
    let spaces_before = session.observe().spaces;
    act(&mut session, "syndicate:construct");
    act(&mut session, "end-construct");

    let before = session.observe();
    assert!(before.construct_paid.is_empty());
    assert_eq!(before.choices.len(), 1);
    assert_eq!(before.choices[0].action(), "advance-card");

    let mut session = reopen_completed_card(session, &path, &before);
    act(&mut session, "advance-card");
    let after = session.observe();
    assert_card_21_invariants(&before, &after);
    assert_eq!(after.resources, resources_before);
    assert_eq!(after.spaces, spaces_before);

    drop(session);
    let reopened = Session::open(&path, None).unwrap();
    assert_eq!(reopened.observe(), after);
}

#[test]
fn syndicate_pass_on_card_20_still_stops_at_government_without_advancing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("syndicate-pass.json");
    let mut session = syndicate_decision(&path);
    act(&mut session, "syndicate:pass");
    let stopped = session.observe();
    assert_eq!((stopped.current_card, stopped.preview_card), (20, 21));
    assert_eq!(stopped.owner, Government);
    assert_eq!(stopped.eligibility.second, Some(Government));
    assert_eq!(stopped.eligibility.next_card, None);
    assert_eq!(Stands::of(session.game()), Stands::BuildEnds);
    assert!(stopped.choices.iter().all(|c| c.action() != "advance-card"));
    let saved = std::fs::read(&path).unwrap();
    let rev = stopped.revision;
    assert!(
        session
            .submit(Government, rev, &format!("{rev}:advance-card"))
            .is_err()
    );
    assert_eq!(session.observe(), stopped);
    assert_eq!(std::fs::read(&path).unwrap(), saved);
}
