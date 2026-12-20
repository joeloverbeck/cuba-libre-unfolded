//! #402: Government's mid-Event side decisions during either text of *Fangio* (card 21):
//! voluntary removal (R 1.4.1), Resource transfers with giver authority (R 1.5.1),
//! immediate Cash disposition when returning a Government Cash holder including stacked
//! Cash (R 4.5.2), refusal of an obsolete shaded selection without partial Event effect,
//! same-build restart and faction-seat views, and the EVID-9 voluntary Cash-transfer
//! inspection boundary across carried Cash, newly placed Cash, and Directorio's handoff.
//!
//! Played routes vs rule fixtures are separated explicitly: every test starts from the
//! ordinary opening through checked decisions unless explicitly labelled as a rule fixture.
use super::persistence::{SPLIT, havana_tie};
use super::session::act;
use cuba_libre_unfolded::faction_seats::{Player, Stands, View};
use cuba_libre_unfolded::save::Session;
use cuba_libre_unfolded::{Faction, HeldCash, Kind, Observation, State, Transfer};
use std::path::Path;

use Faction::{Directorio, Government, M26, Syndicate};

/// Played route: card 20 Havana tie -> Construct with Profit placing Cash under
/// `holder_slug` in Havana -> finish Construct -> advance to card 21 (*Fangio*).
fn card_21_with_carried_cash(path: &Path, holder_slug: &str) -> Session {
    let mut session = havana_tie(path);
    for action in [
        "event:shaded",
        SPLIT,
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        &format!("profit:place:havana:{holder_slug}"),
        "profit:commit",
        "end-construct",
        "advance-card",
    ] {
        act(&mut session, action);
    }
    assert_eq!(session.observe().current_card, 21);
    session
}

/// Played route without Profit (no Cash on board at card 21 opening).
fn card_21_plain(path: &Path) -> Session {
    let mut session = havana_tie(path);
    for action in [
        "event:shaded",
        SPLIT,
        "syndicate:construct",
        "construct:las-villas:place",
        "end-construct",
        "advance-card",
    ] {
        act(&mut session, action);
    }
    assert_eq!(session.observe().current_card, 21);
    session
}

fn held(view: &Observation) -> Vec<(String, Faction, Kind, u8, u8)> {
    HeldCash::on(&view.spaces)
        .into_iter()
        .map(|h| (h.space, h.owner, h.kind, h.holder, h.cash))
        .collect()
}

fn refused(
    session: &mut Session,
    path: &Path,
    owner: Faction,
    revision: u64,
    action: &str,
) -> String {
    let (seen, bytes) = (session.observe(), std::fs::read(path).unwrap());
    let reason = session
        .submit(owner, revision, &format!("{revision}:{action}"))
        .expect_err(action)
        .to_string();
    assert_eq!(session.observe(), seen, "{action} mutated state");
    assert_eq!(std::fs::read(path).unwrap(), bytes, "{action} mutated save");
    reason
}

fn pieces_of(view: &Observation, space_id: &str, faction: Faction, kind: Kind) -> u8 {
    view.spaces
        .iter()
        .find(|s| s.id == space_id)
        .unwrap()
        .pieces
        .iter()
        .filter(|p| p.faction == faction && p.kind == kind)
        .map(|p| p.count)
        .sum()
}

/// Played route (AC 1 & AC 4): during unshaded Fangio, Government opens a Resource
/// request (giver keeps authority; Wait/Reopen and restart preserve the pending request;
/// authorize and decline both restore unshaded Fangio cleanly), gives Resources, removes
/// own pieces, restarts mid-Event, and commits with every earlier side effect preserved.
#[test]
fn unshaded_fangio_side_decisions_preserve_giver_authority_restart_and_effects() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("unshaded-side.json");
    let mut session = card_21_plain(&path);
    act(&mut session, "event:unshaded");
    let open = session.observe();
    let govt0 = open.resources[Government.index()];
    let dr0 = open.resources[Directorio.index()];
    let syn0 = open.resources[Syndicate.index()];
    let troops0 = pieces_of(&open, "havana", Government, Kind::Troops);
    assert!(dr0 >= 2 && syn0 >= 2 && troops0 >= 2);

    // 1. Ask Directorio for 2 Resources; Directorio owns the decision, Wait + restart
    //    preserve it, and Government cannot authorize its own request.
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:2", Directorio.index()));
    let asking = session.observe();
    assert_eq!(asking.owner, Directorio);
    assert_eq!(asking.executing, Some(Government));
    assert_eq!(
        asking.transfer,
        Some(Transfer::Authorizing {
            giver: Directorio,
            recipient: Government,
            amount: 2,
            waited: false,
        })
    );
    // Government cannot authorize or commit Fangio while Directorio decides.
    let at = asking.revision;
    refused(&mut session, &path, Government, at, "authorize:2");
    refused(&mut session, &path, Government, at, "fangio:shift:havana");
    // Faction seat views reflect giver authority and that Fangio stays open.
    let players = [Player::Agent, Player::Human, Player::Agent, Player::Human];
    let dr_view = View::of(
        &asking,
        session.reports(),
        session.proclamations(),
        Directorio,
        players,
    );
    assert!(dr_view.decision.yours);
    assert!(
        dr_view.decision.note.contains("Fangio Event remains open"),
        "{}",
        dr_view.decision.note
    );

    // Wait + same-build restart + Reopen + authorize 1 (less than asked, R 1.5.1).
    act(&mut session, "wait");
    let waited = session.observe();
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), waited);
    act(&mut session, "reopen");
    act(&mut session, "authorize:1");

    let after_auth = session.observe();
    assert_eq!(after_auth.owner, Government);
    assert_eq!(after_auth.transfer, None);
    assert_eq!(after_auth.resources[Government.index()], govt0 + 1);
    assert_eq!(after_auth.resources[Directorio.index()], dr0 - 1);
    assert!(
        after_auth
            .choices
            .iter()
            .any(|c| c.action() == "fangio:shift:camaguey-city" && c.supported)
    );

    // 2. Ask Syndicate and have Syndicate decline -> balances unchanged, Fangio restored.
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:2", Syndicate.index()));
    assert_eq!(session.observe().owner, Syndicate);
    act(&mut session, "decline");
    let after_decline = session.observe();
    assert_eq!(after_decline.owner, Government);
    assert_eq!(after_decline.resources[Syndicate.index()], syn0);

    // 3. Voluntary removal of 1 Government Troop in Havana + restart mid-removal.
    act(&mut session, "remove");
    act(&mut session, "remove:havana:troops:1");
    let mid_removal = session.observe();
    assert!(mid_removal.removal.is_some());
    assert_eq!(
        pieces_of(&mid_removal, "havana", Government, Kind::Troops),
        troops0 - 1
    );
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), mid_removal);
    act(&mut session, "done-removal");

    // 4. Resolve unshaded Fangio in Camagüey City -> all earlier side effects preserved.
    act(&mut session, "fangio:shift:camaguey-city");
    let handoff = session.observe();
    assert_eq!(handoff.owner, Directorio);
    assert_eq!(handoff.resources[Government.index()], govt0 + 1);
    assert_eq!(handoff.resources[Directorio.index()], dr0 - 1);
    assert_eq!(
        pieces_of(&handoff, "havana", Government, Kind::Troops),
        troops0 - 1
    );
    assert_eq!(
        handoff
            .spaces
            .iter()
            .find(|s| s.id == "camaguey-city")
            .unwrap()
            .support,
        0
    );
    // Report records Government's transfer, decline, removal, and unshaded Fangio shift.
    let report = session.reports().into_iter().last().unwrap();
    let titles: Vec<&str> = report.articles.iter().map(|a| a.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Directorio gives Government 1 Resource",
            "Syndicate gives Government nothing",
            "Government removes its own pieces",
            "Fangio in Camagüey City",
        ]
    );
}

/// Played route (AC 1, AC 2 & AC 4): card 20 Profit places 1 Cash under Government's
/// Troops in Havana, carried into card 21. Government opens shaded Fangio, selects Las
/// Villas Open Casino and Havana's Government Troop Cash holder, interrupts with
/// voluntary removal, returns that Troop across all three R 4.5.2 destination classes
/// (Government Police, another faction's piece in Havana on a sibling branch, and Cash
/// Available on a second sibling branch), verifies the obsolete Havana selection is
/// refused without partial Event effect (also across restart), replaces it, commits, and
/// hands off to Directorio.
#[test]
fn shaded_fangio_removes_selected_government_cash_holder_and_refuses_obsolete_commit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shaded-holder.json");
    let mut session = card_21_with_carried_cash(&path, "government:troops");
    assert_eq!(
        held(&session.observe()),
        [("havana".into(), Government, Kind::Troops, 1, 1)]
    );
    act(&mut session, "event:shaded");
    act(&mut session, "fangio:shaded:open:las-villas");
    act(
        &mut session,
        "fangio:shaded:cash:havana:government:troops:1",
    );
    let ready = session.observe();
    let ready_rev = ready.revision;
    assert!(
        ready
            .choices
            .iter()
            .any(|c| c.action() == "fangio:shaded:commit" && c.supported)
    );

    // Snapshot the exact pre-removal played position for sibling R 4.5.2 branches
    // (Cash to Available, and Cash to another faction's piece in Havana).
    let avail_path = dir.path().join("shaded-holder-available.json");
    let other_path = dir.path().join("shaded-holder-other-faction.json");
    std::fs::copy(&path, &avail_path).unwrap();
    std::fs::copy(&path, &other_path).unwrap();

    // Interrupt with voluntary removal; return Government's Troop holding Cash and move
    // its Cash to Government Police under R 4.5.2.
    act(&mut session, "remove");
    let in_removal = session.observe();
    let at = in_removal.revision;
    // Removing the holder without a destination is refused without mutation.
    let no_dest = refused(
        &mut session,
        &path,
        Government,
        at,
        "remove:havana:troops:1:holder:1",
    );
    assert!(no_dest.contains("R 4.5.2"), "{no_dest}");
    act(
        &mut session,
        "remove:havana:troops:1:holder:1:cash:government:police",
    );
    act(&mut session, "done-removal");

    let obsolete = session.observe();
    assert_eq!(
        held(&obsolete),
        [("havana".into(), Government, Kind::Police, 1, 1)]
    );
    assert_eq!(obsolete.cash_available, 3);
    let fs = obsolete.fangio_shaded.as_ref().unwrap();
    assert_eq!(fs.obsolete, ["havana"]);
    let commit = obsolete
        .choices
        .iter()
        .find(|c| c.action() == "fangio:shaded:commit")
        .unwrap();
    assert!(!commit.supported);
    assert!(
        commit.explanation.contains("Havana"),
        "{}",
        commit.explanation
    );

    // Both stale pre-removal commit revision and current-revision commit are refused
    // without mutating state, save, or Las Villas's closed Casino (no partial effect!).
    refused(
        &mut session,
        &path,
        Government,
        ready_rev,
        "fangio:shaded:commit",
    );
    refused(
        &mut session,
        &path,
        Government,
        obsolete.revision,
        "fangio:shaded:commit",
    );
    let las_villas_closed = obsolete
        .spaces
        .iter()
        .find(|s| s.id == "las-villas")
        .unwrap()
        .pieces
        .iter()
        .any(|p| p.kind == Kind::Casino && p.state == State::Closed && p.count == 1);
    assert!(las_villas_closed);

    // Same-build restart preserves the obsolete state and refusal cleanly.
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), obsolete);

    // Replace Havana's obsolete selection with the new Police Cash holder (stacking 2 Cash)
    // and commit cleanly.
    act(
        &mut session,
        "fangio:shaded:cash:havana:government:police:1",
    );
    assert!(
        session
            .observe()
            .fangio_shaded
            .as_ref()
            .unwrap()
            .obsolete
            .is_empty()
    );
    act(&mut session, "fangio:shaded:commit");
    let committed = session.observe();
    assert_eq!(committed.owner, Directorio);
    assert_eq!(committed.cash_available, 2);
    assert_eq!(
        held(&committed),
        [("havana".into(), Government, Kind::Police, 1, 2)]
    );

    // Report names Government's Troop (not "Guerrilla"!) for the returned Cash holder.
    let report = session.reports().into_iter().last().unwrap();
    let removal = report
        .articles
        .iter()
        .find(|a| a.title == "Government removes its own pieces")
        .unwrap();
    assert!(
        removal.lines.iter().any(|l| l.contains(
            "Havana: the 1 Cash returned with Government's Troop goes under Government's Police, Government owns it."
        )),
        "{:?}",
        removal.lines
    );

    // Sibling branch 1: return the selected Government Troop and remove its Cash to
    // Available (R 4.5.2); Havana becomes obsolete and refuses commit without opening
    // Las Villas's Casino.
    let mut to_avail = Session::open(&avail_path, None).unwrap();
    act(&mut to_avail, "remove");
    act(
        &mut to_avail,
        "remove:havana:troops:1:holder:1:cash:available",
    );
    act(&mut to_avail, "done-removal");
    let avail_obs = to_avail.observe();
    assert!(held(&avail_obs).is_empty());
    assert_eq!(avail_obs.cash_available, 4);
    assert_eq!(
        avail_obs.fangio_shaded.as_ref().unwrap().obsolete,
        ["havana"]
    );
    refused(
        &mut to_avail,
        &avail_path,
        Government,
        avail_obs.revision,
        "fangio:shaded:commit",
    );
    assert!(
        avail_obs
            .spaces
            .iter()
            .find(|s| s.id == "las-villas")
            .unwrap()
            .pieces
            .iter()
            .any(|p| p.kind == Kind::Casino && p.state == State::Closed && p.count == 1)
    );
    let avail_report = to_avail.reports().into_iter().last().unwrap();
    let avail_removal = avail_report
        .articles
        .iter()
        .find(|a| a.title == "Government removes its own pieces")
        .unwrap();
    assert!(
        avail_removal.lines.iter().any(|l| l.contains(
            "Havana: the 1 Cash returned with Government's Troop goes back to Available."
        )),
        "{:?}",
        avail_removal.lines
    );

    // Sibling branch 2: return the selected Government Troop and transfer its Cash to
    // another faction's piece in Havana (Directorio Underground Guerrilla, R 4.5.2);
    // Directorio becomes the Cash owner, Havana becomes obsolete, and commit is refused
    // without partial Event effect.
    let mut to_other = Session::open(&other_path, None).unwrap();
    act(&mut to_other, "remove");
    act(
        &mut to_other,
        "remove:havana:troops:1:holder:1:cash:directorio:underground",
    );
    act(&mut to_other, "done-removal");
    let other_obs = to_other.observe();
    assert_eq!(
        held(&other_obs),
        [("havana".into(), Directorio, Kind::Guerrilla, 1, 1)]
    );
    assert_eq!(other_obs.cash_available, 3);
    assert_eq!(
        other_obs.fangio_shaded.as_ref().unwrap().obsolete,
        ["havana"]
    );
    refused(
        &mut to_other,
        &other_path,
        Government,
        other_obs.revision,
        "fangio:shaded:commit",
    );
    assert!(
        other_obs
            .spaces
            .iter()
            .find(|s| s.id == "las-villas")
            .unwrap()
            .pieces
            .iter()
            .any(|p| p.kind == Kind::Casino && p.state == State::Closed && p.count == 1)
    );
    let other_report = to_other.reports().into_iter().last().unwrap();
    let other_removal = other_report
        .articles
        .iter()
        .find(|a| a.title == "Government removes its own pieces")
        .unwrap();
    assert!(
        other_removal.lines.iter().any(|l| l.contains(
            "Havana: the 1 Cash returned with Government's Troop goes under Directorio's Guerrilla, Directorio owns it."
        )),
        "{:?}",
        other_removal.lines
    );
}

/// Played route (AC 3, EVID-9 recheck across all three new occurrences):
/// 1. Cash carried from card 20 Profit (under Syndicate's Guerrilla in Havana) into card 21;
/// 2. Newly placed Cash by shaded Fangio held by another faction (Directorio or Government);
/// 3. Directorio's card 21 handoff.
///
/// Standalone voluntary Cash transfer (`cash-transfer`, `supported: false`) cites R 4.5.2,
/// R 1.5.1 and local policy, and is visible to both the deciding seat and every Cash-owning
/// seat, without blocking Fangio or Directorio's handoff.
#[test]
fn evid9_voluntary_cash_transfer_inspection_visible_to_affected_seats_on_card_21() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("evid9.json");
    let mut session = card_21_with_carried_cash(&path, "syndicate:underground");
    let players = [Player::Agent, Player::Human, Player::Agent, Player::Human];

    // Occurrence 1: Cash carried from card 20 Profit into card 21 (owned by Syndicate).
    // Already at card 21 opening (before opening an Event text), both Government
    // (deciding) and Syndicate (Cash owner) see inspection-only `cash-transfer` citing
    // R 4.5.2, R 1.5.1 and this policy; Directorio and 26July see empty choices.
    let opening = session.observe();
    assert!(
        opening
            .choices
            .iter()
            .any(|c| c.action() == "cash-transfer" && !c.supported)
    );
    for seat in [Government, Syndicate] {
        let view = View::of(
            &opening,
            session.reports(),
            session.proclamations(),
            seat,
            players,
        );
        let offer = view
            .choices
            .iter()
            .find(|c| c.id.ends_with(":cash-transfer"))
            .unwrap_or_else(|| panic!("{seat:?} should see cash-transfer at card 21 opening"));
        assert!(!offer.supported);
        assert!(offer.explanation.contains("R 4.5.2"));
        assert!(offer.explanation.contains("R 1.5.1"));
        assert!(offer.explanation.contains("“Voluntary Cash transfers”"));
    }
    for seat in [Directorio, M26] {
        let view = View::of(
            &opening,
            session.reports(),
            session.proclamations(),
            seat,
            players,
        );
        assert!(view.choices.is_empty(), "{seat:?}: {:?}", view.choices);
    }
    refused(
        &mut session,
        &path,
        Government,
        opening.revision,
        "cash-transfer",
    );
    refused(
        &mut session,
        &path,
        Syndicate,
        opening.revision,
        "cash-transfer",
    );

    // During Fangio execution (and removal mode), both Government (deciding) and
    // Syndicate (Cash owner!) continue to see `cash-transfer` as inspection-only.
    act(&mut session, "event:shaded");
    let open = session.observe();
    let [.., transfer, remove, cash] = open.choices.as_slice() else {
        panic!("expected Resource transfer, removal and Cash inspection");
    };
    for (choice, action, label, supported) in [
        (transfer, "transfer", "Resource transfer", true),
        (remove, "remove", "Remove own pieces", true),
        (cash, "cash-transfer", "Transfer Cash", false),
    ] {
        assert_eq!(choice.id, format!("{}:{action}", open.revision));
        assert_eq!(choice.label, label);
        assert_eq!(choice.supported, supported);
        assert_eq!(choice.owner, Government);
    }
    for seat in [Government, Syndicate] {
        let view = View::of(
            &open,
            session.reports(),
            session.proclamations(),
            seat,
            players,
        );
        let offer = view
            .choices
            .iter()
            .find(|c| c.id.ends_with(":cash-transfer"))
            .unwrap_or_else(|| panic!("{seat:?} should see inspection-only cash-transfer"));
        assert!(!offer.supported);
        assert!(offer.explanation.contains("R 4.5.2"));
        assert!(offer.explanation.contains("R 1.5.1"));
        assert!(offer.explanation.contains("“Voluntary Cash transfers”"));
    }
    // Directorio and 26July hold no Cash yet and are not deciding, so they see no choices.
    for seat in [Directorio, M26] {
        let view = View::of(
            &open,
            session.reports(),
            session.proclamations(),
            seat,
            players,
        );
        assert!(view.choices.is_empty(), "{seat:?}: {:?}", view.choices);
    }
    // Submitting cash-transfer is refused without mutation for both Government and Syndicate.
    refused(
        &mut session,
        &path,
        Government,
        open.revision,
        "cash-transfer",
    );
    refused(
        &mut session,
        &path,
        Syndicate,
        open.revision,
        "cash-transfer",
    );

    // Also visible in Government's removal mode while Cash is held.
    act(&mut session, "remove");
    let in_removal = session.observe();
    assert!(
        in_removal
            .choices
            .iter()
            .any(|c| c.action() == "cash-transfer" && !c.supported)
    );
    let syn_in_removal = View::of(
        &in_removal,
        session.reports(),
        session.proclamations(),
        Syndicate,
        players,
    );
    assert!(
        syn_in_removal
            .choices
            .iter()
            .any(|c| c.id.ends_with(":cash-transfer") && !c.supported)
    );
    act(&mut session, "done-removal");

    // Snapshot before shaded Fangio placement so we test newly placed Cash held by
    // Government on the main branch AND newly placed Cash held by Directorio on a
    // sibling branch.
    let dr_branch_path = dir.path().join("evid9-directorio-holder.json");
    std::fs::copy(&path, &dr_branch_path).unwrap();

    // Occurrence 2 & 3 (Government holder): Shaded Fangio places newly placed Cash with
    // Government's Troops and opens Las Villas, handing off to Directorio as 2nd Eligible.
    act(&mut session, "fangio:shaded:open:las-villas");
    act(&mut session, "fangio:shaded:cash:havana:government:troops");
    act(&mut session, "fangio:shaded:commit");
    let handoff = session.observe();
    assert_eq!(handoff.owner, Directorio);
    assert_eq!(handoff.cash_available, 2);
    assert_eq!(
        held(&handoff),
        [
            ("havana".into(), Syndicate, Kind::Guerrilla, 1, 1),
            ("havana".into(), Government, Kind::Troops, 1, 1),
        ]
    );
    // At Directorio's handoff, Directorio (deciding) AND Syndicate & Government (Cash
    // owners) all see `cash-transfer` (`supported: false`) citing R 4.5.2, R 1.5.1 and
    // this policy.
    for seat in [Directorio, Government, Syndicate] {
        let view = View::of(
            &handoff,
            session.reports(),
            session.proclamations(),
            seat,
            players,
        );
        assert_eq!(view.decision.stands, Stands::Open);
        let offer = view
            .choices
            .iter()
            .find(|c| c.id.ends_with(":cash-transfer"))
            .unwrap_or_else(|| panic!("{seat:?} should see cash-transfer at handoff"));
        assert!(!offer.supported);
        assert!(offer.explanation.contains("R 4.5.2"));
        assert!(offer.explanation.contains("R 1.5.1"));
        assert!(offer.explanation.contains("“Voluntary Cash transfers”"));
    }
    // 26July holds no Cash and is not deciding.
    let m26_view = View::of(
        &handoff,
        session.reports(),
        session.proclamations(),
        M26,
        players,
    );
    assert!(m26_view.choices.is_empty());

    // Occurrence 2 & 3 (Directorio holder): Shaded Fangio places newly placed Cash with
    // Directorio's Underground Guerrilla in Havana and opens Las Villas. At handoff,
    // Directorio (deciding AND Cash owner) and Syndicate (Cash owner) both inspect
    // `cash-transfer` citing R 4.5.2, R 1.5.1 and this policy; Government and 26July
    // hold no Cash and see empty choices.
    let mut dr_session = Session::open(&dr_branch_path, None).unwrap();
    act(&mut dr_session, "fangio:shaded:open:las-villas");
    act(
        &mut dr_session,
        "fangio:shaded:cash:havana:directorio:underground",
    );
    act(&mut dr_session, "fangio:shaded:commit");
    let dr_handoff = dr_session.observe();
    assert_eq!(dr_handoff.owner, Directorio);
    assert_eq!(dr_handoff.cash_available, 2);
    assert_eq!(
        held(&dr_handoff),
        [
            ("havana".into(), Syndicate, Kind::Guerrilla, 1, 1),
            ("havana".into(), Directorio, Kind::Guerrilla, 1, 1),
        ]
    );
    for seat in [Directorio, Syndicate] {
        let view = View::of(
            &dr_handoff,
            dr_session.reports(),
            dr_session.proclamations(),
            seat,
            players,
        );
        assert_eq!(view.decision.stands, Stands::Open);
        let offer = view
            .choices
            .iter()
            .find(|c| c.id.ends_with(":cash-transfer"))
            .unwrap_or_else(|| {
                panic!("{seat:?} should see cash-transfer at Directorio-holder handoff")
            });
        assert!(!offer.supported);
        assert!(offer.explanation.contains("R 4.5.2"));
        assert!(offer.explanation.contains("R 1.5.1"));
        assert!(offer.explanation.contains("“Voluntary Cash transfers”"));
    }
    for seat in [Government, M26] {
        let view = View::of(
            &dr_handoff,
            dr_session.reports(),
            dr_session.proclamations(),
            seat,
            players,
        );
        assert!(view.choices.is_empty(), "{seat:?}: {:?}", view.choices);
    }
}
