//! #531: a Resource transfer is no effect in an Operation that is not Limited either.
//! Back to the action choice stays offered after it, in 26July's Terror on card 17 and
//! in every paid Rally (26July's on cards 17 and 22, Directorio's on cards 17, 19 and
//! 21), until a real effect: a resolved Terror, a Kidnap roll, a paid space or a
//! removal. Going back withdraws a pending request; transfers already made stay.
//!
//! Independent expectations, from the March 2019 Living Rules and the prepared opening
//! (Government, 26July, Directorio, Syndicate: 6, 0, 5, 15):
//! - R 1.5.1: Resources move "at any time that the giving or receiving Faction is
//!   executing an Operation…", and "the rules do not bind players to agreements". A
//!   transfer is never refunded. The owner decided on 2026-12-10 that a transfer does
//!   not commit an Operation that is not Limited either (#531).
//! - R 2.3.3: a faction that Passes receives +1 Resource (+3 for Government) and stays
//!   Eligible; the next leftmost Eligible faction replaces it.
//! - R 2.3.7: a faction that executed no Operation or Event on the card is Eligible for
//!   the next.
use super::persistence::open_manifesto;
use super::session::act;
use cuba_libre_unfolded::{CardActionKind, Faction, Observation, save::Session};
use std::path::Path;

use Faction::{Directorio, Government, M26, Syndicate};

/// What every Back explanation says of transfers made before it (R 1.5.1).
const TRANSFERS_STAND: &str = "Resource transfers already made stay (R 1.5.1; #530, #531).";

fn offered(view: &Observation, action: &str) -> bool {
    view.choices
        .iter()
        .any(|c| c.action() == action && c.supported)
}

fn explanation(view: &Observation, action: &str) -> String {
    view.choices
        .iter()
        .find(|c| c.action() == action)
        .unwrap_or_else(|| panic!("`{action}` not listed"))
        .explanation
        .clone()
}

/// Whether some edition reports the transfer under `title`.
fn reported(session: &Session, title: &str) -> bool {
    session
        .reports()
        .iter()
        .flat_map(|r| &r.articles)
        .any(|a| a.title == title)
}

/// The Pass recorded for `faction` on the current card, as (from, to).
fn pass_record(view: &Observation, faction: Faction) -> (u8, u8) {
    view.eligibility
        .card_actions
        .iter()
        .find_map(|a| match a.kind {
            CardActionKind::Pass { from, to } if a.faction == faction => Some((from, to)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{faction:?} has no Pass recorded"))
}

/// A copy of the save at `path`, reopened: the match continues from it.
fn reopened_copy(path: &Path, name: &str) -> Session {
    let copy = path.with_file_name(name);
    std::fs::copy(path, &copy).unwrap();
    Session::open(&copy, None).unwrap()
}

/// Card 17, 26July's Terror: Directorio authorizes 1 of a 2 request (5 → 4, 26July
/// 0 → 1) and 26July gives Syndicate nothing. Back is still offered and the transfer is
/// no effect. From a reopened save 26July goes back, keeps the Resource and Passes for
/// 1 + 1 = 2 (R 2.3.3); Directorio, 1st Eligible in its place, stays at 4. On another
/// copy 26July goes back and takes the shaded Event instead, still holding 1. A
/// resolved Terror still ends Back.
#[test]
fn terror_keeps_back_after_a_transfer_and_26july_passes_or_takes_the_event() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("terror-transfer.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "terror");
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:2", Directorio.index()));
    let asked = session.observe();
    assert!(
        explanation(&asked, "authorize:1")
            .contains("1 Resource moves from Directorio to 26July on authorization (R 1.5.1). It stays with 26July if 26July goes back to its action choice."),
        "{}",
        explanation(&asked, "authorize:1")
    );
    act(&mut session, "authorize:1");
    let funded = session.observe();
    assert_eq!(funded.resources, [6, 1, 4, 15]);
    assert!(!funded.effected, "a transfer is not an effect (#531)");
    assert!(offered(&funded, "back-to-choice"));
    let back = explanation(&funded, "back-to-choice");
    assert!(back.contains("completed transfers stand"), "{back}");
    assert!(
        !back.contains("an authorized transfer"),
        "a transfer no longer ends Back: {back}"
    );

    // An outgoing transfer of 0 and a pending request leave it offered too; Back
    // withdraws the request.
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:3", Syndicate.index()));
    assert!(offered(&session.observe(), "back-to-choice"));
    act(&mut session, "decline");
    let declined = session.observe();
    assert_eq!(declined.resources, [6, 1, 4, 15]);

    // Reopened in the middle: the save holds the transfer, and Back is still offered.
    let mut pass = reopened_copy(&path, "terror-back-pass.json");
    assert_eq!(pass.observe(), declined);
    act(&mut pass, "back-to-choice");
    let choice = pass.observe();
    assert_eq!(choice.resources, [6, 1, 4, 15], "the transfer stays");
    assert_eq!(choice.owner, M26);
    assert!(offered(&choice, "pass") && offered(&choice, "terror"));
    act(&mut pass, "pass");
    let passed = pass.observe();
    assert_eq!(passed.resources, [6, 2, 4, 15]);
    assert_eq!(pass_record(&passed, M26), (1, 2));
    assert_eq!(passed.owner, Directorio, "Directorio is now 1st Eligible");
    assert!(
        reported(&pass, "Directorio gives 26July 1 Resource"),
        "a Resource transfer made before Back is never erased"
    );
    assert_eq!(
        Session::open(&path.with_file_name("terror-back-pass.json"), None)
            .unwrap()
            .observe(),
        passed
    );

    // Or 26July goes back and takes the shaded Event, keeping the Resource.
    let mut event = reopened_copy(&path, "terror-back-event.json");
    act(&mut event, "back-to-choice");
    act(&mut event, "event:shaded");
    let shaded = event.observe();
    assert_eq!(shaded.resources[M26.index()], 1);
    assert_eq!(shaded.resources[Directorio.index()], 4);

    // A resolved Terror is a real effect: Back ends.
    act(&mut session, "terror:santiago:opposition");
    let resolved = session.observe();
    assert_eq!(resolved.resources, [6, 0, 4, 15]);
    assert!(resolved.effected);
    assert!(!offered(&resolved, "back-to-choice"));
}

/// Card 17, Directorio's Rally as 1st Eligible after 26July Passes (6, 1, 5, 15):
/// Directorio gives Government 2 (5 → 3, Government 6 → 8) and Syndicate authorizes
/// 1 (Directorio 3 → 4, Syndicate 15 → 14). Back stays offered. Reopened, Directorio
/// goes back and Passes for 4 + 1 = 5 (R 2.3.3); both transfers stay. A paid space
/// still ends Back.
#[test]
fn directorio_s_rally_on_card_17_keeps_back_after_transfers_in_both_directions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-directorio-rally.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "pass");
    act(&mut session, "directorio:rally");
    act(&mut session, "transfer");
    act(&mut session, &format!("give:{}:2", Government.index()));
    let given = session.observe();
    assert_eq!(given.resources, [8, 1, 3, 15]);
    assert!(!given.effected);
    assert!(offered(&given, "back-to-choice"));
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:1", Syndicate.index()));
    act(&mut session, "authorize:1");
    let funded = session.observe();
    assert_eq!(funded.resources, [8, 1, 4, 14]);
    assert!(!funded.effected);
    assert!(offered(&funded, "back-to-choice"));
    let back = explanation(&funded, "back-to-choice");
    assert!(back.contains(TRANSFERS_STAND), "{back}");

    let mut pass = reopened_copy(&path, "card-17-directorio-back.json");
    assert_eq!(pass.observe(), funded);
    act(&mut pass, "back-to-choice");
    let menu = pass.observe();
    assert_eq!(menu.resources, [8, 1, 4, 14]);
    assert_eq!(menu.owner, Directorio);
    assert!(menu.paid_rally.is_none());
    act(&mut pass, "directorio:pass");
    let passed = pass.observe();
    assert_eq!(passed.resources, [8, 1, 5, 14]);
    assert_eq!(pass_record(&passed, Directorio), (4, 5));
    assert_eq!(passed.owner, Government);
    assert!(reported(&pass, "Directorio gives Government 2 Resources"));
    assert!(reported(&pass, "Syndicate gives Directorio 1 Resource"));

    // Or Directorio goes back and takes the Event, keeping both transfers.
    let mut event = reopened_copy(&path, "card-17-directorio-event.json");
    act(&mut event, "back-to-choice");
    assert!(offered(&event.observe(), "event:shaded"));
    act(&mut event, "event:shaded");
    assert_eq!(event.observe().resources, [8, 1, 4, 14]);

    act(&mut session, "paid-rally:camaguey-province:place:1");
    let paid = session.observe();
    assert_eq!(paid.resources, [8, 1, 3, 14]);
    assert!(paid.effected);
    assert!(!offered(&paid, "back-to-choice"));
    // One paid space is an Operation: Finish records Operation Only and hands
    // Government Pass or a Limited Operation as 2nd Eligible (R 2.3.4-5; #563).
    act(&mut session, "paid-rally:finish");
    let handed = session.observe();
    assert_eq!(handed.owner, Government);
    let next = handed.next.unwrap();
    assert_eq!(next.role, "2nd Eligible");
    assert_eq!(next.options, ["Pass", "Limited Operation"]);
}

/// Card 19, Directorio's Rally as 2nd Eligible after 26July's Manifesto: it gives
/// Syndicate 1 and goes back, keeping the transfer. This build does not execute
/// Directorio's Pass on card 19 (it is listed for inspection), so Directorio opens
/// Rally again and, as Finish needs a paid space (#563), pays for Camagüey Province
/// without placing a piece: Syndicate keeps the 1.
#[test]
fn directorio_s_rally_on_card_19_keeps_back_after_a_transfer() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-19-directorio-rally.json");
    let mut session = open_manifesto(&path);
    for action in [
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
    ] {
        act(&mut session, action);
    }
    let menu = session.observe();
    assert_eq!(menu.current_card, 19);
    let [g, m, d, s] = menu.resources;
    assert!(d > 0);
    act(&mut session, "directorio:rally");
    act(&mut session, "transfer");
    act(&mut session, &format!("give:{}:1", Syndicate.index()));
    let given = session.observe();
    assert_eq!(given.resources, [g, m, d - 1, s + 1]);
    assert!(!given.effected);
    assert!(offered(&given, "back-to-choice"));
    let mut back = reopened_copy(&path, "card-19-directorio-back.json");
    assert_eq!(back.observe(), given);
    act(&mut back, "back-to-choice");
    let menu = back.observe();
    assert_eq!(menu.resources, [g, m, d - 1, s + 1]);
    assert!(menu.paid_rally.is_none());
    assert!(offered(&menu, "directorio:rally"));
    act(&mut back, "directorio:rally");
    act(&mut back, "paid-rally:camaguey-province:place:0");
    act(&mut back, "paid-rally:finish");
    let finished = back.observe();
    assert_eq!(finished.resources, [g, m, d - 2, s + 1]);
    let next = finished
        .eligibility
        .next_card
        .as_ref()
        .expect("card 19 settles");
    assert!(
        !next[Directorio.index()].eligible,
        "Directorio executed Rally"
    );
    assert!(reported(&back, "Directorio gives Syndicate 1 Resource"));
}

/// Card 17, 26July's Rally: 26July at 0 asks Syndicate for 1 (Syndicate 15 → 14). Back
/// stays offered; 26July goes back and Passes for 1 + 1 = 2 (R 2.3.3).
#[test]
fn twenty_six_july_s_rally_on_card_17_keeps_back_after_a_transfer() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17-m26-rally.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    act(&mut session, "rally");
    act(&mut session, "transfer");
    act(&mut session, &format!("ask:{}:1", Syndicate.index()));
    act(&mut session, "authorize:1");
    let funded = session.observe();
    assert_eq!(funded.resources, [6, 1, 5, 14]);
    assert!(!funded.effected);
    assert!(offered(&funded, "back-to-choice"));
    assert!(explanation(&funded, "back-to-choice").contains(TRANSFERS_STAND));
    let mut back = reopened_copy(&path, "card-17-m26-rally-back.json");
    act(&mut back, "back-to-choice");
    act(&mut back, "pass");
    let passed = back.observe();
    assert_eq!(passed.resources, [6, 2, 5, 14]);
    assert_eq!(pass_record(&passed, M26), (1, 2));
    assert!(reported(&back, "Syndicate gives 26July 1 Resource"));
}

/// Card 21, Directorio's Rally as 2nd Eligible after Government's shaded *Fangio*
/// (Directorio holds 4): it gives Government all 4 and every space becomes unpayable,
/// but Back stays offered. Reopened, Directorio goes back and Passes for 0 + 1 = 1
/// (R 2.3.3); Government keeps the 4.
#[test]
fn directorio_s_rally_on_card_21_keeps_back_after_giving_everything() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-21-directorio-rally.json");
    let mut session = super::fangio_rally::two_casino_no_cash_shaded_handoff(&path);
    let menu = session.observe();
    let [g, m, d, s] = menu.resources;
    assert_eq!(d, 4);
    act(&mut session, "directorio:rally");
    act(&mut session, "transfer");
    act(&mut session, &format!("give:{}:4", Government.index()));
    let broke = session.observe();
    assert_eq!(broke.resources, [g + 4, m, 0, s]);
    assert!(!broke.effected);
    assert!(offered(&broke, "back-to-choice"));
    let mut back = reopened_copy(&path, "card-21-directorio-back.json");
    assert_eq!(back.observe(), broke);
    act(&mut back, "back-to-choice");
    act(&mut back, "directorio:pass");
    let passed = back.observe();
    assert_eq!(passed.resources, [g + 4, m, 1, s]);
    assert_eq!(pass_record(&passed, Directorio), (0, 1));
    assert!(reported(&back, "Directorio gives Government 4 Resources"));
}

/// Plays `actions`, telling `editions` of each decision; the human plays Government.
fn decide_all(
    session: &mut Session,
    editions: &mut cuba_libre_unfolded::editions::Editions,
    actions: &[&str],
) {
    const GOVERNMENT_HUMAN: [bool; 4] = [true, false, false, false];
    for action in actions {
        let submitted = act(session, action);
        editions.decided(
            &session.observe(),
            submitted.owner,
            |revision| session.reports_since(revision),
            GOVERNMENT_HUMAN,
        );
    }
}

/// Government's seat view, serialized, as the seat reads it.
fn government_seat(session: &Session) -> String {
    use cuba_libre_unfolded::faction_seats::{Player, View};
    serde_json::to_string(&View::of(
        &session.observe(),
        session.reports_since(0),
        &[],
        Government,
        [Player::Human; 4],
    ))
    .unwrap()
}

/// The titles of the latest Edition of `faction`'s action, after the human reads every
/// due Edition.
fn edition_titles(
    editions: &mut cuba_libre_unfolded::editions::Editions,
    faction: Faction,
) -> Vec<String> {
    while editions.due() {
        editions.open_next();
        editions.put_away();
    }
    editions
        .latest_first()
        .find(|e| e.report.faction == faction)
        .unwrap_or_else(|| panic!("an Edition of {faction:?}'s action"))
        .report
        .articles
        .iter()
        .map(|a| a.title.clone())
        .collect()
}

/// #531 review M2 and M3: after 26July's Terror Back with 1 Resource received from
/// Directorio (5 → 4, 26July 0 → 1), Government's seat view and the Edition of
/// 26July's Pass report the transfer. From copies of the save at the Back, 26July
/// reopens Terror and resolves it in Santiago for its 1 Resource (R 3.3.4), or Rallies
/// in Sierra Maestra for it (R 3.3.1) and finishes.
#[test]
fn after_a_terror_back_26july_plays_terror_or_rally_with_the_received_resource() {
    use cuba_libre_unfolded::editions::Editions;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("terror-back-reopen.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    let mut editions = Editions::from(&session.observe());
    let ask = format!("ask:{}:2", Directorio.index());
    decide_all(
        &mut session,
        &mut editions,
        &["terror", "transfer", &ask, "authorize:1", "back-to-choice"],
    );
    let back = session.observe();
    assert_eq!(back.resources, [6, 1, 4, 15]);
    assert_eq!(back.owner, M26);
    assert!(
        government_seat(&session).contains("Directorio gives 26July 1 Resource"),
        "Government's seat view after Back"
    );
    let mut terror = reopened_copy(&path, "terror-again.json");
    let mut rally = reopened_copy(&path, "rally-after-back.json");

    decide_all(&mut session, &mut editions, &["pass"]);
    let titles = edition_titles(&mut editions, M26);
    assert!(
        titles
            .iter()
            .any(|t| t == "Directorio gives 26July 1 Resource"),
        "{titles:?}"
    );

    act(&mut terror, "terror");
    act(&mut terror, "terror:santiago:opposition");
    let resolved = terror.observe();
    assert_eq!(resolved.resources, [6, 0, 4, 15]);
    assert!(resolved.effected);

    act(&mut rally, "rally");
    act(&mut rally, "paid-rally:sierra-maestra:place:4");
    act(&mut rally, "paid-rally:finish");
    let finished = rally.observe();
    assert_eq!(finished.resources, [6, 0, 4, 15]);
    assert_eq!(finished.owner, Directorio);
    assert_eq!(
        finished.eligibility.card_actions[0].kind,
        CardActionKind::OperationOnly(cuba_libre_unfolded::Operation::Rally)
    );
}

/// #531 review M3: after Directorio's Rally (not Limited) on card 17 gives Government
/// 2 and goes back (Directorio 5 → 3, Government 6 → 8), Government's seat view reports
/// the transfer, and after Directorio's Pass (3 → 4) the Edition of Directorio's action
/// does too.
#[test]
fn a_rally_back_after_a_transfer_reaches_the_seat_view_and_the_edition() {
    use cuba_libre_unfolded::editions::Editions;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rally-back-edition.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    let mut editions = Editions::from(&session.observe());
    let give = format!("give:{}:2", Government.index());
    decide_all(
        &mut session,
        &mut editions,
        &[
            "pass",
            "directorio:rally",
            "transfer",
            &give,
            "back-to-choice",
        ],
    );
    assert_eq!(session.observe().resources, [8, 1, 3, 15]);
    assert!(
        government_seat(&session).contains("Directorio gives Government 2 Resources"),
        "Government's seat view after Back"
    );
    decide_all(&mut session, &mut editions, &["directorio:pass"]);
    assert_eq!(session.observe().resources, [8, 1, 4, 15]);
    let titles = edition_titles(&mut editions, Directorio);
    assert!(
        titles
            .iter()
            .any(|t| t == "Directorio gives Government 2 Resources"),
        "{titles:?}"
    );
}

/// Ordinary Assault (cards 17 and 18) and ordinary Construct (cards 17 and 18): after
/// receiving 1 Resource the faction goes back and Passes, keeping the transfer
/// (R 1.5.1, 2.3.3; #530, #531): Government's Pass earns 3, Syndicate's 1 (#563).
#[test]
fn ordinary_assault_and_construct_go_back_after_a_received_transfer_and_pass() {
    use cuba_libre_unfolded::Game;
    let apply = |game: &mut Game, action: &str| {
        let view = game.observe();
        let choice = view
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} is offered"));
        game.submit(choice.owner, view.revision, &choice.id)
            .unwrap_or_else(|e| panic!("{action}: {e}"));
    };
    let card_18 = [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
    ];
    /// A position's name, seed and route; the Operation it opens; who acts and who
    /// gives; and the acting faction's Pass income.
    type Case<'a> = (&'a str, u64, &'a [&'a str], &'a str, Faction, Faction, u8);
    let cases: [Case; 4] = [
        (
            "card 17 Assault",
            5,
            &["pass", "directorio:pass"],
            "government:assault",
            Government,
            Syndicate,
            3,
        ),
        (
            "card 18 Assault",
            2,
            &card_18,
            "government:assault",
            Government,
            Syndicate,
            3,
        ),
        (
            "card 17 Construct",
            5,
            &["pass", "directorio:pass", "government:pass"],
            "syndicate:construct",
            Syndicate,
            Government,
            1,
        ),
        (
            "card 18 Construct",
            2,
            &card_18,
            "syndicate:construct",
            Syndicate,
            Government,
            1,
        ),
    ];
    for (case, seed, route, open, faction, giver, income) in cases {
        let mut game = Game::opening_with_seed(seed);
        for action in route {
            apply(&mut game, action);
        }
        if faction == Syndicate && game.observe().owner == Government {
            apply(&mut game, "government:pass");
        }
        let start = game.observe().resources;
        apply(&mut game, open);
        apply(&mut game, "transfer");
        apply(&mut game, &format!("ask:{}:1", giver.index()));
        apply(&mut game, "authorize:1");
        let given = game.observe();
        assert_eq!(
            given.resources[faction.index()],
            start[faction.index()] + 1,
            "{case}"
        );
        assert_eq!(
            given.resources[giver.index()],
            start[giver.index()] - 1,
            "{case}"
        );
        apply(&mut game, "back-to-choice");
        apply(
            &mut game,
            &format!(
                "{}:pass",
                if faction == Government {
                    "government"
                } else {
                    "syndicate"
                }
            ),
        );
        let passed = game.observe();
        assert_eq!(
            passed.resources[faction.index()],
            start[faction.index()] + 1 + income,
            "{case}"
        );
        assert_eq!(
            passed.resources[giver.index()],
            start[giver.index()] - 1,
            "{case}"
        );
    }
}
