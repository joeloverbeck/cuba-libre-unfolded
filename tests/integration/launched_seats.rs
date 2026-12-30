//! unfolded-tabletop#304, at the faction seat host: a faction that the table starts an agent
//! for itself. Only the session of that launch may sit, its client lives as long as the
//! table wants it, and it is told its brief where its model reads it. Expectations are the
//! ticket's; the positions are `faction_seats`'s.
use crate::faction_seats::Sitting;
use cuba_libre_unfolded::{
    Faction::{Directorio, M26, Syndicate},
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

    // A wrong key seats nobody, nor does the right one before its client runs.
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
        "terror:santiago:opposition",
        "terror:finish",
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

// --- Recovery (unfolded-tabletop#306) ---------------------------------------------------

const FRESH: &str = "fedcba9876543210";

impl Sitting {
    /// Have a fresh launch take the place of `faction`'s agent.
    fn start_fresh(&mut self, faction: cuba_libre_unfolded::Faction) {
        let answers = self.host.start_fresh(faction, FRESH);
        self.collect(answers);
    }
}

/// The session that stopped answers for nothing any more, and the one in its place finds the
/// same decision, which takes effect once.
#[test]
fn a_fresh_session_takes_over_the_open_decision_and_the_old_one_is_refused() {
    let mut s = Sitting::at_the_handoff();
    let (runs, old) = s.launched(Directorio);
    let before = s.standing();
    s.start_fresh(Directorio);
    assert_eq!(s.answer(runs).unwrap()["status"], "closed");
    assert_eq!(
        s.standing().0,
        before.0,
        "the decision is as open as it was"
    );
    assert_eq!(s.state(Directorio), SeatState::Starting);
    assert_eq!(
        s.host.player(Directorio),
        Player::Nobody,
        "never the human's"
    );

    // Its client starts late, its tool server starts again, and its model answers late.
    for op in ["runs", "wanted"] {
        let late = s.ask(json!({"op":op,"key":KEY}));
        assert_eq!(late["status"], "closed", "{op}: {late}");
    }
    s.refused(json!({"op":"sit","key":KEY}));
    let late = s.choose(&old, "directorio:pass");
    assert_eq!(late["status"], "closed", "{late}");
    let why = late["reason"].as_str().unwrap();
    assert!(
        why.contains("Another session plays Directorio now"),
        "{why}"
    );
    let left = s.ask(json!({"op":"leave","player":old}));
    assert_eq!(left["status"], "closed", "{left}");

    s.runs(FRESH);
    let sat = s.sit(FRESH);
    let player = sat["player"].as_str().unwrap().to_owned();
    s.refused(json!({"op":"sit","key":KEY}));
    let look = s.ask(json!({"op":"observe","player":player}));
    assert_eq!(look["brief"]["faction"], json!(Directorio));
    assert_eq!(look["view"]["decision"]["yours"], true);
    assert_eq!(s.applied(&player, "directorio:pass")["view"]["revision"], 6);
    assert_eq!(s.choose(&old, "directorio:pass")["status"], "closed");
    assert_eq!(s.room.commits.len(), 1);
}

/// A move of the old session's that the table still held is not made, and its open call
/// costs its model no turn.
#[test]
fn a_fresh_start_cancels_the_held_choice() {
    let mut s = Sitting::at_the_handoff();
    let (runs, old) = s.launched(Directorio);
    s.room.settled = false;
    let held = s.choose_and_wait(&old, "directorio:pass");
    s.start_fresh(Directorio);
    assert_eq!(s.answer(runs).unwrap()["status"], "closed");
    s.room.settled = true;
    s.poll();
    assert!(s.answer(held).is_none());
    assert_eq!((s.revision(), s.room.commits.len()), (5, 0));
    let late = s.ask(json!({"op":"observe","player":old}));
    let why = late["reason"].as_str().unwrap();
    assert!(why.contains("was not applied"), "{why}");
}

/// There is nothing to start fresh where the human plays.
#[test]
fn a_faction_that_the_human_plays_is_not_started_fresh() {
    let mut s = Sitting::new();
    s.start_fresh(Directorio);
    assert_eq!(s.host.player(Directorio), Player::Human);
    s.refused(json!({"op":"sit","key":FRESH}));
}

/// A client that turned out to be of no use is closed. Nobody else is given its faction, and
/// it does not come back late.
#[test]
fn a_client_of_no_use_is_dismissed_and_its_faction_stays_handed_over() {
    let mut s = Sitting::at_the_handoff();
    s.host.launch(Directorio, KEY);
    let answers = s.host.dismiss(Directorio);
    s.collect(answers);
    assert_eq!(s.state(Directorio), SeatState::Gone);
    let late = s.ask(json!({"op":"runs","key":KEY}));
    assert_eq!(late["status"], "closed", "a window that opens late: {late}");

    s.start_fresh(Directorio);
    let runs = s.runs(FRESH);
    let answers = s.host.dismiss(Directorio);
    s.collect(answers);
    assert_eq!(s.answer(runs).unwrap()["status"], "closed");
    assert_eq!(s.state(Directorio), SeatState::Gone);
    assert_eq!(s.host.player(Directorio), Player::Nobody);
    s.refused(json!({"op":"sit","key":FRESH}));
    assert_eq!(s.revision(), 5);
}

/// An agent of the table's that does not wait has stopped, whoever decides. One that waits
/// on another player has not, however long that takes.
#[test]
fn an_agent_that_stopped_waiting_is_silent_and_one_that_waits_is_not() {
    let mut s = Sitting::new();
    let (_, player) = s.launched(Directorio);
    let wait = s.wait(&player);
    s.pass(3600);
    assert_eq!(s.state(Directorio), SeatState::AtTable);
    // Its call is cut off.
    s.hang_up(wait);
    s.pass(59);
    assert_eq!(s.state(Directorio), SeatState::AtTable);
    s.pass(1);
    assert_eq!(s.state(Directorio), SeatState::Silent { minutes: 1 });
    // Its decision comes, and is there as it looks and as it waits again.
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago:opposition",
        "terror:finish",
    ] {
        s.human(action);
    }
    s.pass(60);
    assert_eq!(s.state(Directorio), SeatState::Silent { minutes: 2 });
    let look = s.ask(json!({"op":"observe","player":player}));
    assert_eq!(look["view"]["decision"]["yours"], true);
    assert_eq!(s.state(Directorio), SeatState::Thinking);
    let wait = s.wait(&player);
    assert_eq!(s.answer(wait).unwrap()["status"], "decision");
}

/// Nothing more is asked of anyone once the match has ended, so an agent that ended its turn
/// has not stopped.
#[test]
fn an_agent_is_not_silent_at_a_match_that_has_ended() {
    let mut s = Sitting::starting(crate::shuffled_deck::deal(&[23, 17]));
    s.launched(Directorio);
    for card in [23, 17] {
        for faction in crate::shuffled_deck::order(card) {
            s.human(crate::shuffled_deck::pass(faction));
        }
        if card == 23 {
            s.human("advance-card");
        }
    }
    assert!(s.room.session.observe().ended);
    s.pass(600);
    assert_eq!(s.state(Directorio), SeatState::AtTable);
}

/// unfolded-tabletop#307: a session sits by the key of its launch alone. Naming a faction
/// opens no seat, whoever plays it, nor after its agent could not play or has gone.
#[test]
fn a_factions_name_seats_nobody() {
    let mut s = Sitting::new();
    let names_seat_nobody = |s: &mut Sitting| {
        for faction in ["Directorio", "directorio", "Government"] {
            let named = s.refused(json!({"op":"join","faction":faction}));
            let why = named["error"].as_str().unwrap();
            assert!(why.starts_with("Not a request"), "{why}");
            assert!(named.get("view").is_none() && named.get("brief").is_none());
        }
    };
    names_seat_nobody(&mut s);
    s.host.launch(Directorio, KEY);
    assert_eq!(s.state(Directorio), SeatState::Starting);
    names_seat_nobody(&mut s);
    let answers = s.host.dismiss(Directorio);
    s.collect(answers);
    assert_eq!(s.state(Directorio), SeatState::Gone);
    names_seat_nobody(&mut s);
    s.take_back(Directorio);
    names_seat_nobody(&mut s);
    assert_eq!(s.host.players(), [Player::Human; 4]);
}
