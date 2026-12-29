//! unfolded-tabletop#304, at the faction seat host: a faction that the table starts an agent
//! for itself. Only the session of that launch may sit, its client lives as long as the
//! table wants it, and it is told its brief where its model reads it. Expectations are the
//! ticket's; the positions are `faction_seats`'s.
use crate::faction_seats::Sitting;
use cuba_libre_unfolded::{
    Faction::{Directorio, Government, M26, Syndicate},
    faction_seats::{Player, SeatState},
};
use serde_json::{Value, json};

const KEY: &str = "0123456789abcdef";

impl Sitting {
    fn runs(&mut self, key: &str) -> u32 {
        self.send(json!({"op":"runs","key":key}))
    }
    fn sit(&mut self, key: &str) -> Value {
        self.ask(json!({"op":"sit","key":key}))
    }
    /// Launch an agent for `faction` and let its session sit: the call that its client's
    /// program keeps open, and the session's identity.
    fn launched(&mut self, faction: cuba_libre_unfolded::Faction) -> (u32, String) {
        self.host.launch(faction, KEY);
        let runs = self.runs(KEY);
        let sat = self.sit(KEY);
        assert_eq!(sat["status"], "joined", "{sat}");
        (runs, sat["player"].as_str().unwrap().to_owned())
    }
}

#[test]
fn only_the_session_of_the_launch_sits_and_only_then_is_it_at_the_table() {
    let mut s = Sitting::new();
    s.host.launch(Directorio, KEY);
    assert_eq!(s.host.player(Directorio), Player::Nobody);
    assert_eq!(s.state(Directorio), SeatState::Starting);

    // A pasted line does not seat a session there, nor is the faction named as open.
    s.host.hand_over(Government);
    let pasted = s.refused(json!({"op":"join","faction":"Directorio"}));
    let why = pasted["error"].as_str().unwrap();
    assert!(why.contains("starts Directorio's agent itself"), "{why}");
    assert!(why.contains("Open to a session now: Government."), "{why}");

    // Nor does a wrong key, or the right one before its client runs.
    s.refused(json!({"op":"sit","key":"fedcba9876543210"}));
    s.refused(json!({"op":"sit","key":KEY}));
    let stranger = s.ask(json!({"op":"runs","key":"fedcba9876543210"}));
    assert_eq!(stranger["status"], "closed", "{stranger}");

    // Its program asks this on a connection of its own, which may overtake the first.
    let early = s.ask(json!({"op":"wanted","key":KEY}));
    assert_eq!(early["status"], "wanted", "{early}");
    let runs = s.runs(KEY);
    assert!(s.answer(runs).is_none(), "open while the client may run");
    let wanted = s.ask(json!({"op":"wanted","key":KEY}));
    assert_eq!(wanted["status"], "wanted", "{wanted}");
    assert_eq!(s.state(Directorio), SeatState::Starting);
    let second = s.ask(json!({"op":"runs","key":KEY}));
    assert_eq!(second["status"], "closed", "one client a launch: {second}");

    let sat = s.sit(KEY);
    assert_eq!(sat["status"], "joined");
    assert!(
        sat.get("view").is_none(),
        "nothing its model would miss: {sat}"
    );
    assert_eq!(s.host.player(Directorio), Player::Agent);
    assert_eq!(s.state(Directorio), SeatState::AtTable);
    assert!(!s.host.launched(Government) && s.host.launched(Directorio));
}

#[test]
fn the_first_view_and_each_look_carry_the_brief() {
    let mut s = Sitting::new();
    let (_, player) = s.launched(M26);
    // Its first call is a choice, not a look.
    let first = s.choose(&player, "terror");
    assert_eq!(first["status"], "applied");
    assert_eq!(first["brief"]["faction"], json!(M26));
    let next = s.choose(&player, "kidnap");
    assert!(next.get("brief").is_none());
    let look = s.ask(json!({"op":"observe","player":player}));
    assert_eq!(look["brief"]["faction"], json!(M26));
    assert_eq!(look["view"]["faction"], json!(M26));
    // While its decision is open, a wait answers at once with the same view and no brief.
    let wait = s.wait(&player);
    let again = s.answer(wait).expect("its open decision");
    assert_eq!(again["view"], look["view"]);
    assert!(again.get("brief").is_none());

    // A session that waits first is told it as it wakes.
    let mut s = Sitting::new();
    let (_, player) = s.launched(Directorio);
    let wait = s.wait(&player);
    assert!(s.answer(wait).is_none());
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
    ] {
        s.human(action);
    }
    let woken = s.answer(wait).expect("its own decision");
    assert_eq!(woken["status"], "decision");
    assert_eq!(woken["brief"]["faction"], json!(Directorio));
}

#[test]
fn take_back_cancels_the_held_choice_closes_the_client_and_costs_no_turn() {
    let mut s = Sitting::at_the_handoff();
    let (runs, player) = s.launched(Directorio);
    s.room.settled = false;
    let held = s.choose_and_wait(&player, "directorio:pass");
    assert!(s.answer(held).is_none());
    assert!(s.host.holds_choice(Directorio));
    let before = s.standing();

    s.take_back(Directorio);
    assert_eq!(
        s.answer(runs).expect("its client is closed")["status"],
        "closed"
    );
    assert!(
        s.answer(held).is_none(),
        "an answer would start a turn of its model's"
    );
    assert_eq!(s.host.player(Directorio), Player::Human);
    assert_eq!(s.state(Directorio), SeatState::Human);

    // The table settles, and nothing comes of the move, nor of anything the session or a
    // client that starts late still sends.
    s.room.settled = true;
    s.poll();
    assert_eq!((s.standing().0, s.standing().1), (before.0, before.1));
    let late = s.choose(&player, "directorio:pass");
    assert_eq!(late["status"], "closed", "{late}");
    assert!(late.get("view").is_none());
    assert_eq!(s.ask(json!({"op":"runs","key":KEY}))["status"], "closed");
    s.refused(json!({"op":"sit","key":KEY}));
    let decided = s.room.commits.len();
    assert_eq!(decided, 0);
    s.human("directorio:pass");
    assert_eq!(s.revision(), 6, "the human acts at once");
}

/// A window that opens late starts no client: its program hears whether one is wanted
/// before it runs any, so no model is asked for a faction that the human plays.
#[test]
fn a_client_whose_faction_was_taken_back_is_not_wanted() {
    let mut s = Sitting::new();
    s.host.launch(Directorio, KEY);
    let runs = s.runs(KEY);
    s.take_back(Directorio);
    assert_eq!(s.answer(runs).unwrap()["status"], "closed");
    let late = s.ask(json!({"op":"wanted","key":KEY}));
    assert_eq!(late["status"], "closed", "{late}");
}

/// A client can end before its session ever sat, as when its window is closed meanwhile.
#[test]
fn a_client_that_ends_before_it_sat_is_gone_too() {
    let mut s = Sitting::new();
    s.host.launch(Directorio, KEY);
    let runs = s.runs(KEY);
    assert_eq!(s.state(Directorio), SeatState::Starting);
    s.hang_up(runs);
    assert_eq!(s.state(Directorio), SeatState::Gone);
    let late = s.ask(json!({"op":"wanted","key":KEY}));
    assert_eq!(late["status"], "closed", "{late}");
}

/// A client can stay open when its tool server has ended: its session sat, and left. Its
/// agent is not starting any more.
#[test]
fn a_session_that_left_an_open_client_is_gone() {
    let mut s = Sitting::at_the_handoff();
    let (_runs, player) = s.launched(Directorio);
    let left = s.ask(json!({"op":"leave","player":player}));
    assert_eq!(left["status"], "left", "{left}");
    assert!(s.host.client_runs(Directorio));
    assert_eq!(s.state(Directorio), SeatState::Gone);
}

#[test]
fn a_client_that_ends_leaves_the_decision_and_the_faction_as_they_were() {
    let mut s = Sitting::at_the_handoff();
    let (runs, player) = s.launched(Directorio);
    assert_eq!(s.state(Directorio), SeatState::Thinking);
    let before = s.standing().0;
    s.hang_up(runs);
    assert_eq!(s.state(Directorio), SeatState::Gone);
    assert_eq!(
        s.host.player(Directorio),
        Player::Nobody,
        "still handed over"
    );
    assert_eq!(s.standing().0, before);
    // Nobody sits there without a client of the table's.
    s.refused(json!({"op":"sit","key":KEY}));
    s.refused(json!({"op":"observe","player":player}));
    s.take_back(Directorio);
    s.human("directorio:pass");
}

#[test]
fn a_tool_server_that_starts_again_replaces_the_one_that_was_killed() {
    let mut s = Sitting::new();
    let (_, killed) = s.launched(M26);
    let sat = s.sit(KEY);
    assert_eq!(sat["status"], "joined");
    let player = sat["player"].as_str().unwrap().to_owned();
    assert_ne!(player, killed);
    s.refused(json!({"op":"observe","player":killed}));
    assert_eq!(s.applied(&player, "terror")["brief"]["faction"], json!(M26));
}

#[test]
fn the_tables_end_closes_every_client_it_started() {
    let mut s = Sitting::new();
    let (runs, player) = s.launched(Syndicate);
    let wait = s.wait(&player);
    s.close();
    assert_eq!(s.answer(runs).unwrap()["status"], "closed");
    assert_eq!(s.answer(wait).unwrap()["status"], "closed");
}
