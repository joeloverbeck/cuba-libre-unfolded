//! Faction seats during card 17's Operations (#522 F1, #524 H8, #523 J8, #525 K8):
//! through the seat host's socket protocol, the executing faction's seat submits its
//! Operation and asks for a Resource transfer; the giver's waiting seat wakes for the
//! reply (R 1.5.1: only the giver decides), and once it authorizes, the executing
//! faction's waiting seat wakes again to continue its Operation.
//!
//! Card 17's order is 26July, Directorio, Government, Syndicate (R 2.3.2); each Pass
//! hands the 1st Eligible role to the next faction (R 2.3.3).
use cuba_libre_unfolded::{
    Faction, Game,
    faction_seats::{Host, Table},
    reports::Report,
    save::{Proclamation, Session},
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap},
    time::Instant,
};

use Faction::{Directorio, Government, M26, Syndicate};

pub(super) struct Room(pub(super) Session);

impl Table for Room {
    fn game(&self) -> &Game {
        self.0.game()
    }
    fn reports(&self) -> Vec<Report> {
        self.0.reports()
    }
    fn proclamations(&self) -> &[Proclamation] {
        self.0.proclamations()
    }
    fn settled(&self) -> bool {
        true
    }
    fn commit(&mut self, faction: Faction, revision: u64, choice: &str) -> Result<(), String> {
        self.0
            .submit(faction, revision, choice)
            .map(|_| ())
            .map_err(|err| err.to_string())
    }
    fn publish(
        &mut self,
        faction: Faction,
        revision: u64,
        card: u8,
        text: &str,
    ) -> Result<(), String> {
        self.0
            .publish(faction, revision, card, text)
            .map_err(|err| err.to_string())
    }
}

pub(super) struct Seats {
    host: Host<u32>,
    pub(super) room: Room,
    now: Instant,
    next_id: u32,
    answers: BTreeMap<u32, Value>,
    players: HashMap<Faction, String>,
}

impl Seats {
    fn new(dir: &std::path::Path) -> Self {
        Self::at(Session::create_seeded(&dir.join("seats.json"), 5).unwrap())
    }

    /// Four joined seats at the table of `session`.
    pub(super) fn at(session: Session) -> Self {
        let mut seats = Self {
            host: Host::new(),
            room: Room(session),
            now: Instant::now(),
            next_id: 0,
            answers: BTreeMap::new(),
            players: HashMap::new(),
        };
        for faction in Faction::ALL {
            seats.host.hand_over(faction);
        }
        for faction in Faction::ALL {
            let req = seats.send(json!({"op":"join","faction":faction.name()}));
            let joined = seats.answers.remove(&req).unwrap();
            assert_eq!(joined["status"], "joined");
            let player = joined["player"].as_str().unwrap().to_owned();
            seats.players.insert(faction, player);
        }
        seats
    }

    fn send(&mut self, req: Value) -> u32 {
        self.next_id += 1;
        for (id, answer) in
            self.host
                .receive(&req.to_string(), self.next_id, &mut self.room, self.now)
        {
            self.answers.insert(id, answer);
        }
        self.next_id
    }

    pub(super) fn wait(&mut self, faction: Faction) -> u32 {
        let player = self.players[&faction].clone();
        self.send(json!({"op":"wait","player":player}))
    }

    /// The seat that owns `action` submits it; the host applies it.
    pub(super) fn choose(&mut self, faction: Faction, action: &str) {
        let revision = self.room.0.game().observe().revision;
        let player = self.players[&faction].clone();
        let id = format!("{revision}:{action}");
        let req = self.send(json!({"op":"choose","player":player,"revision":revision,"id":id}));
        let answer = self.answers.remove(&req).expect("choose answers at once");
        assert_eq!(answer["status"], "applied", "{faction:?} `{id}`: {answer}");
    }

    /// The answer to a `wait` sent earlier, which must have arrived: the seat woke.
    pub(super) fn woke(&mut self, req: u32, faction: Faction) -> Value {
        let answer = self
            .answers
            .remove(&req)
            .unwrap_or_else(|| panic!("{faction:?}'s seat did not wake"));
        assert_eq!(answer["status"], "decision", "{answer}");
        assert_eq!(answer["view"]["decision"]["yours"], true, "{answer}");
        answer
    }
}

fn offers(answer: &Value, action: &str) -> bool {
    answer["view"]["choices"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| {
            c["supported"] == true
                && c["id"]
                    .as_str()
                    .is_some_and(|id| id.split_once(':').is_some_and(|(_, a)| a == action))
        })
}

/// Plays `before` (each action by the seat that owns it), then has `executor`'s seat
/// open `open` and ask `giver` for 1 Resource. The giver's seat, waiting all along,
/// wakes for the reply; after it authorizes 1, the executor's waiting seat wakes with
/// its Operation still open and `then` offered.
fn transfer_wakes_both_seats(
    before: &[(Faction, &str)],
    executor: Faction,
    open: &str,
    giver: Faction,
    then: &str,
) {
    let dir = tempfile::tempdir().unwrap();
    let mut seats = Seats::new(dir.path());
    for (faction, action) in before {
        seats.choose(*faction, action);
    }
    let waiting = seats.wait(executor);
    let woke = seats.woke(waiting, executor);
    assert!(offers(&woke, open), "{executor:?} is offered `{open}`");

    let giver_wait = seats.wait(giver);
    assert!(!seats.answers.contains_key(&giver_wait), "{giver:?} waits");
    seats.choose(executor, open);
    seats.choose(executor, "transfer");
    seats.choose(executor, &format!("ask:{}:1", giver.index()));
    let asked = seats.woke(giver_wait, giver);
    assert!(offers(&asked, "authorize:1"), "{asked}");
    assert!(offers(&asked, "decline"), "{asked}");

    let executor_wait = seats.wait(executor);
    assert!(
        !seats.answers.contains_key(&executor_wait),
        "{executor:?} waits on the reply"
    );
    let before_reply = seats.room.0.game().observe().resources;
    seats.choose(giver, "authorize:1");
    let resumed = seats.woke(executor_wait, executor);
    let mut expected = before_reply;
    expected[giver.index()] -= 1;
    expected[executor.index()] += 1;
    assert_eq!(resumed["view"]["state"]["resources"], json!(expected));
    assert!(offers(&resumed, then), "{executor:?} continues: {resumed}");
}

/// F1: 26July's Rally at the opening asks Syndicate.
#[test]
fn m26_s_rally_wakes_syndicate_for_the_transfer_and_26july_for_the_rally() {
    transfer_wakes_both_seats(
        &[],
        M26,
        "rally",
        Syndicate,
        "paid-rally:sierra-maestra:place:4",
    );
}

/// J8: Directorio's 1st Eligible Rally after 26July Passes asks Syndicate.
#[test]
fn directorio_s_rally_wakes_syndicate_for_the_transfer_reply() {
    transfer_wakes_both_seats(
        &[(M26, "pass")],
        Directorio,
        "directorio:rally",
        Syndicate,
        "paid-rally:camaguey-city:place:1",
    );
}

/// H8: Government's 1st Eligible Assault after 26July and Directorio Pass asks
/// Directorio.
#[test]
fn government_s_assault_wakes_directorio_for_the_transfer_reply() {
    transfer_wakes_both_seats(
        &[(M26, "pass"), (Directorio, "directorio:pass")],
        Government,
        "government:assault",
        Directorio,
        "assault:havana:syndicate",
    );
}

/// K8: Syndicate's 1st Eligible Construct after the other three Pass asks Government.
#[test]
fn syndicate_s_construct_wakes_government_for_the_transfer_reply() {
    transfer_wakes_both_seats(
        &[
            (M26, "pass"),
            (Directorio, "directorio:pass"),
            (Government, "government:pass"),
        ],
        Syndicate,
        "syndicate:construct",
        Government,
        // Finish waits for a paid space (#563); the reply resumes Construct's payment.
        "construct:havana:place",
    );
}

/// #557: Syndicate's waiting seat wakes for its card-17 action with March and Terror
/// refused in the authority's words, and submitting either is refused and changes nothing.
#[test]
fn syndicate_s_seat_is_told_it_has_no_guerrilla_for_march_or_terror() {
    let dir = tempfile::tempdir().unwrap();
    let mut seats = Seats::new(dir.path());
    let waiting = seats.wait(Syndicate);
    seats.choose(M26, "pass");
    seats.choose(Directorio, "directorio:pass");
    seats.choose(Government, "government:pass");
    let woke = seats.woke(waiting, Syndicate);
    let before = seats.room.0.game().observe();
    for (action, reason) in [
        (
            "syndicate:march",
            "Syndicate has no Guerrilla on the map to move.",
        ),
        (
            "syndicate:terror",
            "No space has an Underground Syndicate Guerrilla, so Syndicate cannot select a Terror space.",
        ),
    ] {
        let id = format!("{}:{action}", before.revision);
        let row = woke["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id.as_str())
            .unwrap_or_else(|| panic!("the seat lists `{action}`: {woke}"));
        assert_eq!(row["supported"], false, "{row}");
        let explanation = row["explanation"].as_str().unwrap();
        assert!(explanation.ends_with(reason), "{explanation}");
        assert!(!explanation.contains("inspection only"), "{explanation}");

        let player = seats.players[&Syndicate].clone();
        let req = seats.send(
            json!({"op":"choose","player":player,"revision":before.revision,"id":id.as_str()}),
        );
        let answer = seats.answers.remove(&req).expect("choose answers at once");
        assert_eq!(answer["status"], "refused", "{answer}");
        assert_eq!(seats.room.0.game().observe(), before, "{action}");
    }
}
