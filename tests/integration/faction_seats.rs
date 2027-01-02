//! Seam 1 of #197: the faction seat host with no window, socket or model. A session is
//! what it sends and what it is answered; the human is a checked submission of their own.
//! Expectations come from #203, #197's corrections and the rules, worked by hand: the
//! match opens at the prepared position (Resources Government 6, 26July 0, Directorio 5,
//! Syndicate 15), and seed 5's Kidnap die is a 3.

use crate::explore::{self, parallel_chunks};
use crate::m26_march::board;
use crate::seated;
use crate::session::act;
use cuba_libre_unfolded::{
    Faction, Game, Kind, Start, State,
    faction_seats::{Answer, Brief, Host, Player, SeatState, Table, View},
    is_propaganda,
    reports::{Report, Reports},
    save::{Proclamation, Session},
    title,
};
use serde::{
    Serialize,
    ser::{
        self, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple,
        SerializeTupleStruct, SerializeTupleVariant,
    },
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use Faction::{Directorio, Government, M26, Syndicate};

/// The table a session plays at: a real save, and whether the table is still.
pub(super) struct Room {
    pub(super) session: Session,
    pub(super) settled: bool,
    /// Each commit of a session's, with the decisions on disk as it was made.
    pub(super) commits: Vec<(Faction, String, Vec<String>)>,
    path: PathBuf,
}

impl Table for Room {
    fn game(&self) -> &Game {
        self.session.game()
    }
    fn reports(&self) -> Vec<Report> {
        self.session.reports()
    }
    fn proclamations(&self) -> &[Proclamation] {
        self.session.proclamations()
    }
    fn settled(&self) -> bool {
        self.settled
    }
    fn commit(&mut self, faction: Faction, revision: u64, choice: &str) -> Result<(), String> {
        self.session
            .submit(faction, revision, choice)
            .map_err(|refused| refused.to_string())?;
        self.commits
            .push((faction, choice.to_owned(), decisions(&self.path)));
        Ok(())
    }
    fn publish(
        &mut self,
        faction: Faction,
        revision: u64,
        card: u8,
        text: &str,
    ) -> Result<(), String> {
        self.session
            .publish(faction, revision, card, text)
            .map_err(|refused| refused.to_string())
    }
}

fn decisions(path: &Path) -> Vec<String> {
    let record: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    serde_json::from_value(record["payload"]["decisions"].clone()).unwrap()
}

pub(super) struct Sitting {
    pub(super) host: Host<u32>,
    pub(super) room: Room,
    now: Instant,
    sent: u32,
    answers: BTreeMap<u32, Value>,
    _dir: tempfile::TempDir,
}

impl Sitting {
    /// A new match of seed 5, whose Kidnap die is a 3.
    pub(super) fn new() -> Self {
        Self::seeded(5)
    }
    fn seeded(seed: u64) -> Self {
        Self::of(|path| Session::create_seeded(path, seed).unwrap())
    }
    /// A new match that begins at `start`.
    pub(super) fn starting(start: Start) -> Self {
        Self::of(|path| Session::create_from(path, start).unwrap())
    }
    fn of(session: impl FnOnce(&Path) -> Session) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.json");
        Self {
            host: Host::new(),
            room: Room {
                session: session(&path),
                settled: true,
                commits: vec![],
                path,
            },
            now: Instant::now(),
            sent: 0,
            answers: BTreeMap::new(),
            _dir: dir,
        }
    }
    /// A new match played by the human to Directorio's handoff, at revision 5.
    pub(super) fn at_the_handoff() -> Self {
        let mut sitting = Self::new();
        for action in HANDOFF {
            sitting.human(action);
        }
        sitting
    }
    pub(super) fn collect(&mut self, answers: Vec<Answer<u32>>) {
        for (reply, answer) in answers {
            assert_hidden(&answer, self.room.session.game());
            let twice = self.answers.insert(reply, answer);
            assert!(twice.is_none(), "answered twice: {twice:?}");
        }
    }
    fn send_line(&mut self, line: &str) -> u32 {
        self.sent += 1;
        let answers = self.host.receive(line, self.sent, &mut self.room, self.now);
        self.collect(answers);
        self.sent
    }
    pub(super) fn send(&mut self, request: Value) -> u32 {
        self.send_line(&request.to_string())
    }
    pub(super) fn answer(&mut self, sent: u32) -> Option<Value> {
        self.answers.remove(&sent)
    }
    /// The answer to a request the host answers at once.
    pub(super) fn ask(&mut self, request: Value) -> Value {
        let sent = self.send(request);
        self.answer(sent).expect("answered at once")
    }
    pub(super) fn poll(&mut self) {
        let answers = self.host.poll(&mut self.room, |_| false, self.now);
        self.collect(answers);
    }
    /// The client that sent this request ends.
    pub(super) fn hang_up(&mut self, sent: u32) {
        let answers = self.host.poll(&mut self.room, |it| *it == sent, self.now);
        self.collect(answers);
    }
    pub(super) fn close(&mut self) {
        let answers = self.host.close("The table closed.");
        self.collect(answers);
    }
    /// Let this much time pass.
    pub(super) fn pass(&mut self, seconds: u64) {
        self.now += Duration::from_secs(seconds);
        self.poll();
    }
    /// Hand `faction` over to an agent, whose session sits: its identity.
    pub(super) fn seat(&mut self, faction: Faction) -> String {
        self.sent += 1;
        let (host, table) = (&mut self.host, &mut self.room);
        seated::seat(host, faction, self.sent, table, self.now)
    }
    pub(super) fn take_back(&mut self, faction: Faction) {
        let answers = self.host.take_back(faction);
        self.collect(answers);
    }
    pub(super) fn observe(&mut self, player: &str) -> Value {
        let seen = self.ask(json!({"op":"observe","player":player}));
        assert_eq!(seen["status"], "observed", "{seen}");
        seen["view"].clone()
    }
    fn choice(&self, player: &str, action: &str) -> Value {
        let revision = self.revision();
        json!({
            "op":"choose","player":player,"revision":revision,"id":format!("{revision}:{action}"),
        })
    }
    pub(super) fn choose(&mut self, player: &str, action: &str) -> Value {
        let request = self.choice(player, action);
        self.ask(request)
    }
    /// Submit, then wait: the request, held or answered.
    pub(super) fn choose_and_wait(&mut self, player: &str, action: &str) -> u32 {
        let mut request = self.choice(player, action);
        request["wait"] = json!(true);
        self.send(request)
    }
    pub(super) fn applied(&mut self, player: &str, action: &str) -> Value {
        let answer = self.choose(player, action);
        assert_eq!(answer["status"], "applied", "{action}: {answer}");
        answer
    }
    pub(super) fn wait(&mut self, player: &str) -> u32 {
        self.send(json!({"op":"wait","player":player}))
    }
    /// The human's own decision, as whichever faction the rules offer it to.
    pub(super) fn human(&mut self, action: &str) {
        act(&mut self.room.session, action);
        self.poll();
    }
    pub(super) fn revision(&self) -> u64 {
        self.room.session.observe().revision
    }
    pub(super) fn state(&self, faction: Faction) -> SeatState {
        self.host.state(faction, self.room.session.game(), self.now)
    }
    /// Everything a refusal must leave as it was.
    pub(super) fn standing(&self) -> (Game, Vec<u8>, u64, [Player; 4]) {
        (
            self.room.session.game().clone(),
            std::fs::read(&self.room.path).unwrap(),
            self.room.session.game().random_state(),
            self.host.players(),
        )
    }
    pub(super) fn refused(&mut self, request: Value) -> Value {
        let before = self.standing();
        let answer = self.ask(request.clone());
        assert_eq!(answer["status"], "refused", "{request}: {answer}");
        assert_eq!(answer["ok"], false);
        assert_eq!(self.standing(), before, "{request} changed something");
        answer
    }
}

const HANDOFF: [&str; 5] = [
    "terror",
    "kidnap",
    "kidnap:roll",
    "terror:santiago:opposition",
    "terror:finish",
];

fn played(seed: u64, actions: &[&str]) -> Game {
    let mut game = Game::opening_with_seed(seed);
    for action in actions {
        explore::choose(&mut game, action);
    }
    game
}

/// The actions a view offers.
fn actions(view: &Value) -> Vec<String> {
    view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1.into())
        .collect()
}

fn error(answer: &Value) -> &str {
    answer["error"].as_str().unwrap()
}

#[test]
fn publication_uses_the_held_author_and_leaves_an_queued_choice_held() {
    let mut sitting = Sitting::new();
    for action in ["terror", "transfer", "ask:3:2"] {
        sitting.human(action);
    }
    let giver = sitting.seat(Syndicate);
    let before = sitting.observe(&giver);
    let revision = sitting.revision();
    sitting.room.settled = false;
    let pending = sitting.choose_and_wait(&giver, "authorize:2");
    assert!(sitting.answer(pending).is_none());
    assert!(sitting.host.holds_choice(Syndicate));
    // It is kept as it was written, with its line break and the spaces at its end.
    let wording = "--  Havana, mañana.\n  We authorize two Resources.  ";
    let publication = json!({
        "op": "publish", "player": giver, "revision": revision, "card": 17, "text": wording
    });
    let mut impersonation = publication.clone();
    impersonation["author"] = json!("Government");
    let refused = sitting.refused(impersonation);
    assert!(error(&refused).contains("unknown field `author`"));
    assert_eq!(refused["view"]["proclamations"]["published"], json!([]));

    let published = sitting.ask(publication);
    assert_eq!(published["status"], "published");
    assert_eq!(
        published["view"]["proclamations"],
        json!({
            "limit": 400,
            "can_publish": false,
            "note": "Public faction speech (R 1.5.1). Agreements are nonbinding.",
            "published": [{"card": 17, "author": "Syndicate", "text": wording}]
        })
    );
    for field in ["revision", "decision", "choices", "state", "results"] {
        assert_eq!(published["view"][field], before[field], "{field}");
    }
    assert!(sitting.host.holds_choice(Syndicate));
    assert!(sitting.answer(pending).is_none());
    sitting.room.settled = true;
    sitting.poll();
    assert_eq!(sitting.revision(), revision + 1);
    assert!(!sitting.host.holds_choice(Syndicate));
    assert_eq!(
        sitting.observe(&giver)["state"]["resources"],
        json!([6, 2, 5, 13])
    );
}

// --- What is hidden -----------------------------------------------------------------

/// Perturbs the hidden fields of a serialized game record (`random`, a Kidnap's `random_before`,
/// and the face-down deck order `draw_deck[1..]`).
fn perturb_hidden(record: &mut Value) {
    let other = |state: &Value| json!(state.as_u64().unwrap() ^ 0x5a5a_5a5a_5a5a);
    record["random"] = other(&record["random"]);
    for kidnap in kidnaps(record) {
        kidnap["random_before"] = other(&kidnap["random_before"]);
    }
    if let [_, face_down @ ..] = &mut record["draw_deck"].as_array_mut().unwrap()[..] {
        face_down.reverse();
    }
}

/// The rolled Kidnaps of a serialized game record, each in its Terror.
fn kidnaps(record: &mut Value) -> impl Iterator<Item = &mut Value> {
    let operations = record["operations"].as_array_mut().unwrap();
    operations
        .iter_mut()
        .filter_map(|operation| operation.pointer_mut("/steps/Terror/activity/Kidnap/roll"))
        .filter(|kidnap| !kidnap.is_null())
}

/// The same match with another generator's state and another order of the cards under
/// the preview: what nobody at the table may know.
pub(super) fn unseen_changed(game: &Game) -> Game {
    let mut record = serde_json::to_value(game).unwrap();
    perturb_hidden(&mut record);
    serde_json::from_value(record).unwrap()
}

/// Every object key that occurs in a view. A new field, nested or not, is not told to an
/// agent until it is named here.
const TOLD: &[&str] = &[
    "Authorizing",
    "AwaitingOperation",
    "Bribe",
    "Closed",
    "Committed",
    "Complete",
    "Event",
    "InProgress",
    "InsurgentCapability",
    "LimitedOperation",
    "Muscle",
    "OneText",
    "Open",
    "OperationAfterEvent",
    "OperationOnly",
    "OperationWithSpecialActivity",
    "Pass",
    "Place",
    "Preview",
    "Profit",
    "Rally",
    "Resolved",
    "Selecting",
    "SelectingCubes",
    "SelectingPieces",
    "Shaded",
    "Unshaded",
    "accompanies",
    "action",
    "activity",
    "affects",
    "after",
    "aid",
    "alliance",
    "also_executing",
    "amount",
    "arithmetic",
    "articles",
    "asked",
    "assault",
    // Construct funding and held Cash, first explored on card 17 (#525).
    "ahead",
    "assault_ahead",
    "construct_ahead",
    "available",
    "balance",
    "before",
    "beneficiary",
    "bound",
    "bribe",
    "capabilities",
    "can_publish",
    "card",
    "card_actions",
    "card_title",
    "cards",
    "carried_cash",
    "cash",
    "cash_available",
    "cash_moves",
    "choice",
    "choices",
    "closes_casino",
    "complete",
    "construct_paid",
    "continues",
    "contributions",
    "control",
    "count",
    "current",
    "current_card",
    "decision",
    "deck",
    "destination",
    "destinations",
    "die",
    "directorio_box",
    "earliest",
    "economy",
    "edition",
    "effect",
    "effected",
    "eligibility",
    "eligible",
    "event",
    "event_executor",
    "event_restriction",
    "executed",
    "executing",
    "explanation",
    "extra",
    "face_down",
    "faction",
    "factions",
    "first",
    "flips",
    "from",
    "from_revision",
    "garrison",
    "giver",
    "government_box",
    "headline",
    "held",
    "holder",
    "id",
    "in_effect",
    "kidnap",
    "kidnap_open",
    "kidnap_stakes",
    "kind",
    "label",
    "lasting",
    "latest",
    "launder",
    "limit",
    "lines",
    "m26_action_recorded",
    "m26_box",
    "m26_next_card",
    "margin",
    "margin_from",
    "margin_to",
    "marker_supply",
    "minimum",
    "momentum",
    "moved",
    "moves",
    "name",
    "next",
    "next_card",
    "next_propaganda",
    "note",
    "note_kinds",
    "notes",
    "number",
    "on_commit",
    "operation",
    "options",
    "order",
    "origin",
    "owed_terror",
    "owes_terror",
    "owner",
    "paid",
    "passed",
    "pieces",
    "piles",
    "plan",
    "planning",
    "played",
    "played_by",
    "population",
    "preview",
    "preview_card",
    "proceeds",
    "proclamations",
    "propaganda",
    "propaganda_cards",
    "propaganda_left",
    "propaganda_played",
    "published",
    "read_at",
    "reason",
    "recipient",
    "recorded",
    "records",
    "remedies",
    "removal",
    "removed",
    "reserved",
    "resolutions",
    "resources",
    "results",
    "revision",
    "role",
    "room",
    "rules",
    "sabotage",
    "sabotage_on_map",
    "score",
    "score_from",
    "score_to",
    "second",
    "site",
    "space",
    "space_reasons",
    "spaces",
    "special_activity",
    "spent",
    "standings",
    "stands",
    "state",
    "statement",
    "status",
    "summary",
    "support",
    "support_level",
    "supported",
    "syndicate_box",
    "target",
    "target_resources",
    "terrain",
    "terror",
    "terror_on_map",
    "text",
    "texts",
    "threshold",
    "through_card",
    "title",
    "to",
    "to_revision",
    "transfer",
    "transfer_terms",
    "unavailable",
    "unpayable",
    "waited",
    "words",
    "yours",
    // 26July's paid Rally on card 17 (#522): the open Rally and its step previews.
    "FlipUnderground",
    "ReplaceWithBase",
    "active",
    "committed_side_effect",
    "finished",
    "paid_rally",
    "pending_exchange",
    "piece",
    "placement_available_forces",
    "underground",
    // Government's Train on card 17 (#550): the open Train view and its cube staging.
    "phase",
    "placing",
    "police",
    "train",
    "troops",
    // Government's Sweep on card 17 (#552): the open Sweep view and Activation fields.
    "activated",
    "activations",
    "pending_spaces",
    "sweep",
    // Carried Cash on moving cubes in Garrison and Sweep (#803).
    "police_cash",
    "troops_cash",
];

const HIDDEN_KEYS: [&str; 5] = ["random", "random_before", "draw_deck", "seed", "decisions"];

/// Indexed lookup tables for one face-down deck order (`draw_deck[1..]`), cached in each
/// `DeckCache` accumulator (one per worker chunk or `assert_hidden` call) because almost
/// all explored positions share the same few deck slices.
struct DeckIndex {
    face_down: Vec<u64>,
    pairs: [u64; 64],
    first_byte_mask: [u64; 4],
    by_first_byte: Box<[Vec<(u8, &'static str)>; 256]>,
    min_title_len: usize,
}

impl DeckIndex {
    fn new(face_down: Vec<u64>) -> Self {
        let mut pairs = [0u64; 64];
        for pair in face_down.windows(2) {
            if pair[0] < 64 && pair[1] < 64 {
                pairs[pair[0] as usize] |= 1u64 << pair[1];
            }
        }
        let mut first_byte_mask = [0u64; 4];
        let mut by_first_byte: Box<[Vec<(u8, &'static str)>; 256]> =
            vec![Vec::new(); 256].into_boxed_slice().try_into().unwrap();
        let mut min_title_len = usize::MAX;
        for &raw in &face_down {
            let card = raw as u8;
            if is_propaganda(card) {
                continue;
            }
            let name = title(card);
            let bytes = name.as_bytes();
            if let Some(&first) = bytes.first() {
                first_byte_mask[(first >> 6) as usize] |= 1u64 << (first & 63);
                by_first_byte[usize::from(first)].push((card, name));
                min_title_len = min_title_len.min(bytes.len());
            }
        }
        Self {
            face_down,
            pairs,
            first_byte_mask,
            by_first_byte,
            min_title_len,
        }
    }

    fn has_pair(&self, a: u64, b: u64) -> bool {
        if a < 64 && b < 64 {
            (self.pairs[a as usize] & (1u64 << b)) != 0
        } else {
            self.face_down.windows(2).any(|cards| cards == [a, b])
        }
    }
}

#[derive(Default)]
struct DeckCache {
    entries: Vec<DeckIndex>,
}

impl DeckCache {
    fn get(&mut self, face_down: &[Value]) -> &DeckIndex {
        if let Some(pos) = self.entries.iter().position(|entry| {
            entry.face_down.len() == face_down.len()
                && entry
                    .face_down
                    .iter()
                    .zip(face_down)
                    .all(|(&a, b)| b.as_u64() == Some(a))
        }) {
            return &self.entries[pos];
        }
        let deck: Vec<u64> = face_down.iter().map(|v| v.as_u64().unwrap()).collect();
        self.entries.push(DeckIndex::new(deck));
        self.entries.last().unwrap()
    }
}

/// The hidden state of one position, extracted once from its serialized game record.
struct Hidden<'a> {
    secrets: Vec<String>,
    min_secret: u64,
    deck: &'a DeckIndex,
}

impl<'a> Hidden<'a> {
    fn from_record(record: &Value, decks: &'a mut DeckCache) -> Self {
        let mut raw_secrets = vec![record["random"].as_u64().unwrap()];
        let mut operations = json!({"operations": record["operations"]});
        raw_secrets.extend(
            kidnaps(&mut operations).map(|kidnap| kidnap["random_before"].as_u64().unwrap()),
        );
        // A seed as small as a test's would be found in any list of numbers; the states
        // after a roll are large.
        let mut secrets = Vec::new();
        let mut min_secret = u64::MAX;
        for secret in raw_secrets.into_iter().filter(|secret| *secret > 1_000_000) {
            min_secret = min_secret.min(secret);
            secrets.push(secret.to_string());
        }
        let deck_arr = record["draw_deck"].as_array().unwrap();
        let deck = decks.get(deck_arr.get(1..).unwrap_or_default());
        Self {
            secrets,
            min_secret,
            deck,
        }
    }

    fn check_text(&self, s: &str) {
        for secret in &self.secrets {
            assert!(!s.contains(secret.as_str()), "a generator state");
        }
        let bytes = s.as_bytes();
        if bytes.len() < self.deck.min_title_len {
            return;
        }
        let mask = &self.deck.first_byte_mask;
        for (i, &b) in bytes.iter().enumerate() {
            if (mask[(b >> 6) as usize] & (1u64 << (b & 63))) != 0 {
                let tail = &bytes[i..];
                for &(card, name) in &self.deck.by_first_byte[usize::from(b)] {
                    if tail.starts_with(name.as_bytes()) {
                        panic!("face-down card {card} is named");
                    }
                }
            }
        }
    }

    fn check_u64(&self, n: u64) {
        if !self.secrets.is_empty() && n >= self.min_secret {
            let text = n.to_string();
            for secret in &self.secrets {
                assert!(!text.contains(secret.as_str()), "a generator state");
            }
        }
    }

    fn check_neg_i64(&self, n: i64) {
        if !self.secrets.is_empty() && n.unsigned_abs() >= self.min_secret {
            let text = n.to_string();
            for secret in &self.secrets {
                assert!(!text.contains(secret.as_str()), "a generator state");
            }
        }
    }
}

/// Extracts `game`'s hidden state and produces `unseen_changed(game)` from one
/// `serde_json::Value` serialization instead of serializing `game` repeatedly.
fn hidden_and_changed<'a>(game: &Game, decks: &'a mut DeckCache) -> (Hidden<'a>, Game) {
    let mut record = serde_json::to_value(game).unwrap();
    let hidden = Hidden::from_record(&record, decks);
    perturb_hidden(&mut record);
    let changed = serde_json::from_value(record).unwrap();
    (hidden, changed)
}

fn record_hidden_key(hidden: &Hidden<'_>, told: Option<&mut BTreeSet<String>>, key: &str) {
    assert!(!HIDDEN_KEYS.contains(&key), "{key} is told");
    hidden.check_text(key);
    if let Some(told) = told
        && !told.contains(key)
    {
        told.insert(key.to_owned());
    }
}

#[derive(Debug)]
struct CheckError(String);

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CheckError {}

impl ser::Error for CheckError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(msg.to_string())
    }
}

/// Streaming `serde::Serializer` that enforces `assert_hidden`'s invariants and collects
/// serialized object keys in one pass without allocating a `serde_json::Value` tree.
struct HiddenChecker<'a, 'b> {
    hidden: &'a Hidden<'a>,
    told: Option<&'b mut BTreeSet<String>>,
}

impl<'a, 'b> HiddenChecker<'a, 'b> {
    fn record_key(&mut self, key: &str) {
        record_hidden_key(self.hidden, self.told.as_deref_mut(), key);
    }

    fn sub(&mut self) -> HiddenChecker<'a, '_> {
        HiddenChecker {
            hidden: self.hidden,
            told: self.told.as_deref_mut(),
        }
    }
}

struct SeqChecker<'a, 'b> {
    hidden: &'a Hidden<'a>,
    told: Option<&'b mut BTreeSet<String>>,
    prev_u64: Option<u64>,
}

impl<'a, 'b> SeqChecker<'a, 'b> {
    fn check_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), CheckError> {
        let cur = value.serialize(HiddenChecker {
            hidden: self.hidden,
            told: self.told.as_deref_mut(),
        })?;
        if let Some(cur) = cur {
            if let Some(prev) = self.prev_u64 {
                assert!(
                    !self.hidden.deck.has_pair(prev, cur),
                    "face-down cards are told in order: [{prev}, {cur}]"
                );
            }
            self.prev_u64 = Some(cur);
        }
        Ok(())
    }
}

impl<'a, 'b> SerializeSeq for SeqChecker<'a, 'b> {
    type Ok = Option<u64>;
    type Error = CheckError;

    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), CheckError> {
        self.check_element(value)
    }

    fn end(self) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
}

impl<'a, 'b> SerializeTuple for SeqChecker<'a, 'b> {
    type Ok = Option<u64>;
    type Error = CheckError;

    fn serialize_element<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), CheckError> {
        self.check_element(value)
    }

    fn end(self) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
}

impl<'a, 'b> SerializeTupleStruct for SeqChecker<'a, 'b> {
    type Ok = Option<u64>;
    type Error = CheckError;

    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), CheckError> {
        self.check_element(value)
    }

    fn end(self) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
}

impl<'a, 'b> SerializeTupleVariant for SeqChecker<'a, 'b> {
    type Ok = Option<u64>;
    type Error = CheckError;

    fn serialize_field<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), CheckError> {
        self.check_element(value)
    }

    fn end(self) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
}

struct MapKeyChecker<'a, 'b> {
    hidden: &'a Hidden<'a>,
    told: Option<&'b mut BTreeSet<String>>,
}

impl<'a, 'b> MapKeyChecker<'a, 'b> {
    fn record_key(self, key: &str) -> Result<(), CheckError> {
        record_hidden_key(self.hidden, self.told, key);
        Ok(())
    }
}

impl<'a, 'b> ser::Serializer for MapKeyChecker<'a, 'b> {
    type Ok = ();
    type Error = CheckError;
    type SerializeSeq = ser::Impossible<(), CheckError>;
    type SerializeTuple = ser::Impossible<(), CheckError>;
    type SerializeTupleStruct = ser::Impossible<(), CheckError>;
    type SerializeTupleVariant = ser::Impossible<(), CheckError>;
    type SerializeMap = ser::Impossible<(), CheckError>;
    type SerializeStruct = ser::Impossible<(), CheckError>;
    type SerializeStructVariant = ser::Impossible<(), CheckError>;

    fn serialize_str(self, v: &str) -> Result<(), CheckError> {
        self.record_key(v)
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
    ) -> Result<(), CheckError> {
        self.record_key(variant)
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<(), CheckError> {
        value.serialize(self)
    }
    fn serialize_bool(self, v: bool) -> Result<(), CheckError> {
        self.record_key(if v { "true" } else { "false" })
    }
    fn serialize_i8(self, v: i8) -> Result<(), CheckError> {
        self.record_key(&v.to_string())
    }
    fn serialize_i16(self, v: i16) -> Result<(), CheckError> {
        self.record_key(&v.to_string())
    }
    fn serialize_i32(self, v: i32) -> Result<(), CheckError> {
        self.record_key(&v.to_string())
    }
    fn serialize_i64(self, v: i64) -> Result<(), CheckError> {
        self.record_key(&v.to_string())
    }
    fn serialize_u8(self, v: u8) -> Result<(), CheckError> {
        self.record_key(&v.to_string())
    }
    fn serialize_u16(self, v: u16) -> Result<(), CheckError> {
        self.record_key(&v.to_string())
    }
    fn serialize_u32(self, v: u32) -> Result<(), CheckError> {
        self.record_key(&v.to_string())
    }
    fn serialize_u64(self, v: u64) -> Result<(), CheckError> {
        self.record_key(&v.to_string())
    }
    fn serialize_f32(self, v: f32) -> Result<(), CheckError> {
        self.record_key(&v.to_string())
    }
    fn serialize_f64(self, v: f64) -> Result<(), CheckError> {
        self.record_key(&v.to_string())
    }
    fn serialize_char(self, v: char) -> Result<(), CheckError> {
        let mut buf = [0u8; 4];
        self.record_key(v.encode_utf8(&mut buf))
    }
    fn serialize_bytes(self, _: &[u8]) -> Result<(), CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_none(self) -> Result<(), CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Result<(), CheckError> {
        value.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<(), CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_tuple_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleStruct, CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleVariant, CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStruct, CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStructVariant, CheckError> {
        Err(ser::Error::custom("unsupported map key"))
    }
}

struct ObjectChecker<'a, 'b> {
    hidden: &'a Hidden<'a>,
    told: Option<&'b mut BTreeSet<String>>,
}

impl<'a, 'b> SerializeMap for ObjectChecker<'a, 'b> {
    type Ok = Option<u64>;
    type Error = CheckError;

    fn serialize_key<T: ?Sized + Serialize>(&mut self, key: &T) -> Result<(), CheckError> {
        key.serialize(MapKeyChecker {
            hidden: self.hidden,
            told: self.told.as_deref_mut(),
        })
    }

    fn serialize_value<T: ?Sized + Serialize>(&mut self, value: &T) -> Result<(), CheckError> {
        value.serialize(HiddenChecker {
            hidden: self.hidden,
            told: self.told.as_deref_mut(),
        })?;
        Ok(())
    }

    fn end(self) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
}

impl<'a, 'b> SerializeStruct for ObjectChecker<'a, 'b> {
    type Ok = Option<u64>;
    type Error = CheckError;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), CheckError> {
        let mut checker = HiddenChecker {
            hidden: self.hidden,
            told: self.told.as_deref_mut(),
        };
        checker.record_key(key);
        value.serialize(checker)?;
        Ok(())
    }

    fn end(self) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
}

impl<'a, 'b> SerializeStructVariant for ObjectChecker<'a, 'b> {
    type Ok = Option<u64>;
    type Error = CheckError;

    fn serialize_field<T: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), CheckError> {
        let mut checker = HiddenChecker {
            hidden: self.hidden,
            told: self.told.as_deref_mut(),
        };
        checker.record_key(key);
        value.serialize(checker)?;
        Ok(())
    }

    fn end(self) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
}

impl<'a, 'b> ser::Serializer for HiddenChecker<'a, 'b> {
    type Ok = Option<u64>;
    type Error = CheckError;
    type SerializeSeq = SeqChecker<'a, 'b>;
    type SerializeTuple = SeqChecker<'a, 'b>;
    type SerializeTupleStruct = SeqChecker<'a, 'b>;
    type SerializeTupleVariant = SeqChecker<'a, 'b>;
    type SerializeMap = ObjectChecker<'a, 'b>;
    type SerializeStruct = ObjectChecker<'a, 'b>;
    type SerializeStructVariant = ObjectChecker<'a, 'b>;

    fn serialize_bool(self, _: bool) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
    fn serialize_i8(self, v: i8) -> Result<Option<u64>, CheckError> {
        self.serialize_i64(i64::from(v))
    }
    fn serialize_i16(self, v: i16) -> Result<Option<u64>, CheckError> {
        self.serialize_i64(i64::from(v))
    }
    fn serialize_i32(self, v: i32) -> Result<Option<u64>, CheckError> {
        self.serialize_i64(i64::from(v))
    }
    fn serialize_i64(self, v: i64) -> Result<Option<u64>, CheckError> {
        if v >= 0 {
            let n = v as u64;
            self.hidden.check_u64(n);
            Ok(Some(n))
        } else {
            self.hidden.check_neg_i64(v);
            Ok(None)
        }
    }
    fn serialize_u8(self, v: u8) -> Result<Option<u64>, CheckError> {
        let n = u64::from(v);
        self.hidden.check_u64(n);
        Ok(Some(n))
    }
    fn serialize_u16(self, v: u16) -> Result<Option<u64>, CheckError> {
        let n = u64::from(v);
        self.hidden.check_u64(n);
        Ok(Some(n))
    }
    fn serialize_u32(self, v: u32) -> Result<Option<u64>, CheckError> {
        let n = u64::from(v);
        self.hidden.check_u64(n);
        Ok(Some(n))
    }
    fn serialize_u64(self, v: u64) -> Result<Option<u64>, CheckError> {
        self.hidden.check_u64(v);
        Ok(Some(v))
    }
    fn serialize_f32(self, v: f32) -> Result<Option<u64>, CheckError> {
        if !self.hidden.secrets.is_empty() {
            self.hidden.check_text(&v.to_string());
        }
        Ok(None)
    }
    fn serialize_f64(self, v: f64) -> Result<Option<u64>, CheckError> {
        if !self.hidden.secrets.is_empty() {
            self.hidden.check_text(&v.to_string());
        }
        Ok(None)
    }
    fn serialize_char(self, v: char) -> Result<Option<u64>, CheckError> {
        let mut buf = [0u8; 4];
        self.hidden.check_text(v.encode_utf8(&mut buf));
        Ok(None)
    }
    fn serialize_str(self, v: &str) -> Result<Option<u64>, CheckError> {
        self.hidden.check_text(v);
        Ok(None)
    }
    fn serialize_bytes(self, v: &[u8]) -> Result<Option<u64>, CheckError> {
        for pair in v.windows(2) {
            assert!(
                !self
                    .hidden
                    .deck
                    .has_pair(u64::from(pair[0]), u64::from(pair[1])),
                "face-down cards are told in order: [{}, {}]",
                pair[0],
                pair[1]
            );
        }
        Ok(None)
    }
    fn serialize_none(self) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
    fn serialize_some<T: ?Sized + Serialize>(self, value: &T) -> Result<Option<u64>, CheckError> {
        value.serialize(self)
    }
    fn serialize_unit(self) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<Option<u64>, CheckError> {
        Ok(None)
    }
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
    ) -> Result<Option<u64>, CheckError> {
        self.hidden.check_text(variant);
        Ok(None)
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<Option<u64>, CheckError> {
        value.serialize(self)
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        mut self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Option<u64>, CheckError> {
        self.record_key(variant);
        value.serialize(self.sub())?;
        Ok(None)
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, CheckError> {
        Ok(SeqChecker {
            hidden: self.hidden,
            told: self.told,
            prev_u64: None,
        })
    }
    fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, CheckError> {
        Ok(SeqChecker {
            hidden: self.hidden,
            told: self.told,
            prev_u64: None,
        })
    }
    fn serialize_tuple_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleStruct, CheckError> {
        Ok(SeqChecker {
            hidden: self.hidden,
            told: self.told,
            prev_u64: None,
        })
    }
    fn serialize_tuple_variant(
        mut self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleVariant, CheckError> {
        self.record_key(variant);
        Ok(SeqChecker {
            hidden: self.hidden,
            told: self.told,
            prev_u64: None,
        })
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, CheckError> {
        Ok(ObjectChecker {
            hidden: self.hidden,
            told: self.told,
        })
    }
    fn serialize_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStruct, CheckError> {
        Ok(ObjectChecker {
            hidden: self.hidden,
            told: self.told,
        })
    }
    fn serialize_struct_variant(
        mut self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStructVariant, CheckError> {
        self.record_key(variant);
        Ok(ObjectChecker {
            hidden: self.hidden,
            told: self.told,
        })
    }
}

fn check_hidden<T: Serialize>(value: &T, hidden: &Hidden<'_>, told: Option<&mut BTreeSet<String>>) {
    value.serialize(HiddenChecker { hidden, told }).unwrap();
}

/// No text or number of `value` is a generator state of `game`, no list of it holds two
/// cards that lie next to each other face down, and no text of it names an Event card that
/// lies face down.
fn assert_hidden<T: Serialize>(value: &T, game: &Game) {
    let record = serde_json::to_value(game).unwrap();
    let mut decks = DeckCache::default();
    let hidden = Hidden::from_record(&record, &mut decks);
    check_hidden(value, &hidden, None);
}

/// A match's positions, from its opening to the one it stands at.
pub type History = Vec<Game>;

fn histories(seed: u64, actions: &[&str]) -> Vec<History> {
    (0..=actions.len())
        .map(|made| {
            (0..=made)
                .map(|made| played(seed, &actions[..made]))
                .collect()
        })
        .collect()
}

/// Matches that stand on card 18, at each end of the build and on the way there, with
/// every position since their opening.
pub fn later_positions() -> Vec<History> {
    let mut found = vec![];
    for text in [
        &["event:shaded", "resolve-shaded"][..],
        &["event:unshaded", "rally:beneficiary:directorio"],
        &[
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:4",
        ],
    ] {
        for actions in [
            &["government:pass"][..],
            &[
                "government:assault",
                "transfer",
                "ask:1:1",
                "wait",
                "reopen",
                "decline",
                "remove",
                "done-removal",
                "assault:santiago:26july",
                "end-assault",
            ],
            &[
                "government:assault",
                "assault:havana:syndicate",
                "end-assault",
                "syndicate:limited-operation",
                "construct:havana:place",
                "end-construct",
            ],
        ] {
            let path = [&HANDOFF[..], text, &["advance-card"], actions].concat();
            found.extend(histories(5, &path));
        }
    }
    found.extend(histories(5, &["pass"]));
    // Finish Terror follows a resolved space (#563): Syndicate funds Oriente's.
    found.extend(histories(
        5,
        &[
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente:opposition",
            "terror:finish",
        ],
    ));
    // Government's Launder (#806), insurgents' Launder (#807) and another faction asked for its
    // Cash (#808), which no position of card 17 offers.
    for positions in super::government_launder::positions()
        .into_iter()
        .chain(super::insurgent_launder::positions())
        .chain(super::launder_requests::positions())
    {
        found.extend((1..=positions.len()).map(|made| positions[..made].to_vec()));
    }
    found
}

/// The reports of a match that stood at each state in `prefix` followed by `last_seen`,
/// reusing the caller's final observation so single-position explored nodes do not observe twice.
fn reports_with_last(prefix: &[Game], last_seen: &cuba_libre_unfolded::Observation) -> Vec<Report> {
    if prefix.is_empty() {
        return Reports::new(last_seen).all();
    }
    let mut reports = Reports::new(&prefix[0].observe());
    for game in &prefix[1..] {
        reports.record(&game.observe());
    }
    reports.record(last_seen);
    reports.all()
}

const PLAYERS: [Player; 4] = [Player::Human, Player::Agent, Player::Nobody, Player::Agent];

#[derive(Default)]
struct ViewCheckAcc {
    rolled: usize,
    told: BTreeSet<String>,
    decks: DeckCache,
}

impl ViewCheckAcc {
    fn check_position(&mut self, nth: usize, prefix: &[Game], game: &Game) {
        let seen = game.observe();
        let (hidden, other_game) = hidden_and_changed(game, &mut self.decks);
        let other = other_game.observe();
        let other_prefix: Vec<Game> = prefix.iter().map(unseen_changed).collect();
        let told_of = reports_with_last(prefix, &seen);
        let others = reports_with_last(&other_prefix, &other);
        let mut offered = BTreeSet::new();
        for faction in Faction::ALL {
            let view = View::of(&seen, told_of.clone(), &[], faction, PLAYERS);
            for choice in &view.choices {
                let whole = seen.choices.iter().find(|c| c.id == choice.id).unwrap();
                // The inspection-only Cash transfer of the later cards is also shown to
                // each faction holding Cash; card 17's belongs to its owner (#560).
                let holds_cash = seen
                    .spaces
                    .iter()
                    .flat_map(|space| &space.cash)
                    .any(|held| held.faction == faction);
                if !(whole.action() == "cash-transfer" && holds_cash) {
                    assert_eq!(whole.owner, faction);
                }
                assert_eq!(choice.supported, whole.supported);
                assert_eq!(choice.explanation, whole.explanation);
                assert!(!whole.explanation.is_empty());
                // An Event option with no preview is told what its text does.
                if choice.preview != whole.preview {
                    assert_eq!(whole.preview, None);
                    assert!(
                        ["event", "event:unshaded", "event:shaded"].contains(&whole.action()),
                        "{}",
                        whole.id
                    );
                }
                offered.insert(whole.id.clone());
            }
            // What is written out, for the decider and each other faction in turn: the
            // four views of a position share their state.
            if faction == seen.owner || faction.index() == nth % 4 {
                let same = View::of(&other, others.clone(), &[], faction, PLAYERS);
                assert_eq!(view, same, "a view shows what is hidden");
                check_hidden(&view, &hidden, Some(&mut self.told));
            }
        }
        let all: BTreeSet<String> = seen
            .choices
            .iter()
            .filter(|c| c.action() != "advance-card")
            .map(|c| c.id.clone())
            .collect();
        assert_eq!(offered, all, "choices no view carries");
        self.rolled += usize::from(seen.kidnap.is_some());
    }
}

/// Every view of every explored position is the same whatever lies face down and
/// whatever the generator's state is, holds neither, and names only listed fields.
/// Together the four views carry every choice the rules offer but turning the card.
#[test]
fn no_view_depends_on_what_is_hidden_and_together_they_carry_every_choice() {
    let mut rolled = 0usize;
    let mut told = BTreeSet::new();
    let mut base_nth = 0usize;
    for explored in explore::all_explored() {
        let chunks = parallel_chunks(&explored.nodes, ViewCheckAcc::default, |acc, i, node| {
            acc.check_position(base_nth + i, &[], &node.game);
        });
        base_nth += explored.nodes.len();
        for chunk in chunks {
            rolled += chunk.rolled;
            told.extend(chunk.told);
        }
    }
    let later = later_positions();
    let mut later_acc = ViewCheckAcc::default();
    for (i, history) in later.iter().enumerate() {
        let (last, prefix) = history.split_last().unwrap();
        later_acc.check_position(base_nth + i, prefix, last);
    }
    rolled += later_acc.rolled;
    told.extend(later_acc.told);
    assert!(rolled > 100, "{rolled} positions after a rolled Kidnap");
    let listed: BTreeSet<String> = TOLD.iter().map(|key| (*key).to_owned()).collect();
    assert_eq!(told, listed, "the fields told are not those listed");
}

/// Every object key that occurs in a seat brief, as `TOLD` lists a view's.
const BRIEFED: &[&str] = &[
    "accompanies",
    "actions",
    "available",
    "cash",
    "condition",
    "contributions",
    "count",
    "counts",
    "dealings",
    "edition",
    "extra",
    "faction",
    "held",
    // A held Cash marker (`HeldCash`), first explored on card 17 (#525).
    "holder",
    "kind",
    "margin",
    "margin_rule",
    "name",
    "operations",
    "owner",
    "pieces",
    "played",
    "purpose",
    "ranking",
    "read_at",
    "revision",
    "rivals",
    "rule",
    "rules",
    "score",
    "space",
    "special_activities",
    "standing",
    "state",
    "threshold",
    "victory",
    "who",
];

#[derive(Default)]
struct BriefCheckAcc {
    told: BTreeSet<String>,
    decks: DeckCache,
}

impl BriefCheckAcc {
    fn check_position(&mut self, game: &Game) {
        let seen = game.observe();
        let (hidden, other_game) = hidden_and_changed(game, &mut self.decks);
        let other = other_game.observe();
        for faction in Faction::ALL {
            let brief = Brief::of(&seen, faction);
            assert_eq!(
                brief,
                Brief::of(&other, faction),
                "a brief shows what is hidden"
            );
            check_hidden(&brief, &hidden, Some(&mut self.told));
        }
    }
}

/// Every faction's seat brief (#204) in every explored position is the same whatever lies
/// face down and whatever the generator's state is, holds neither, and names only listed
/// fields.
#[test]
fn no_brief_depends_on_what_is_hidden() {
    let mut told = BTreeSet::new();
    for explored in explore::all_explored() {
        for chunk in parallel_chunks(&explored.nodes, BriefCheckAcc::default, |acc, _, node| {
            acc.check_position(&node.game);
        }) {
            told.extend(chunk.told);
        }
    }
    let mut later_acc = BriefCheckAcc::default();
    for history in later_positions() {
        later_acc.check_position(history.last().unwrap());
    }
    told.extend(later_acc.told);
    let listed: BTreeSet<String> = BRIEFED.iter().map(|key| (*key).to_owned()).collect();
    assert_eq!(told, listed, "the fields told are not those listed");
}

/// The hidden-field check bites: each planted leak fails it.
#[test]
fn a_planted_leak_is_found() {
    let game = played(5, &["terror", "kidnap", "kidnap:roll"]);
    let state = game.random_state();
    for leak in [
        json!({"choices": [{"explanation": format!("state {state}")}]}),
        json!({"choices": [{"secret": state}]}),
        json!({"results": [{"articles": [{"random_before": 5}]}]}),
        json!({"deck": [19, 20, 21]}),
        json!({"deck": {"next": [36, 51]}}),
        json!({"deck": [36, "spacer", 51]}),
        json!({"state": {"preview_card": {"texts": [{"statement": "Sierra Maestra Manifesto"}]}}}),
    ] {
        let found = std::panic::catch_unwind(|| assert_hidden(&leak, &game));
        assert!(found.is_err(), "{leak}");
    }
    assert_ne!(unseen_changed(&game), game);

    // Streaming key collection matches serde_json::Value traversal on both View and Brief.
    fn value_keys(value: &Value, found: &mut BTreeSet<String>) {
        match value {
            Value::Object(fields) => {
                for (key, field) in fields {
                    found.insert(key.clone());
                    value_keys(field, found);
                }
            }
            Value::Array(items) => items.iter().for_each(|item| value_keys(item, found)),
            _ => {}
        }
    }
    let seen = game.observe();
    let record = serde_json::to_value(&game).unwrap();
    let mut decks = DeckCache::default();
    let hidden = Hidden::from_record(&record, &mut decks);
    let view = View::of(&seen, Reports::new(&seen).all(), &[], M26, PLAYERS);
    let mut streamed_view = BTreeSet::new();
    check_hidden(&view, &hidden, Some(&mut streamed_view));
    let mut dom_view = BTreeSet::new();
    value_keys(&serde_json::to_value(&view).unwrap(), &mut dom_view);
    assert_eq!(streamed_view, dom_view);
    let brief = Brief::of(&seen, M26);
    let mut streamed_brief = BTreeSet::new();
    check_hidden(&brief, &hidden, Some(&mut streamed_brief));
    let mut dom_brief = BTreeSet::new();
    value_keys(&serde_json::to_value(&brief).unwrap(), &mut dom_brief);
    assert_eq!(streamed_brief, dom_brief);
}

// --- Claims -------------------------------------------------------------------------

#[test]
fn every_seat_is_the_humans_until_handed_over_and_one_session_holds_it() {
    let mut s = Sitting::new();
    assert_eq!(s.host.players(), [Player::Human; 4]);
    let sit = |faction| json!({"op":"sit","key":seated::key(faction)});
    s.refused(sit(Directorio));

    // One handed over is nobody's until its own session sits.
    s.host.launch(Government, &seated::key(Government));
    assert_eq!(s.host.player(Government), Player::Nobody);
    let directorio = s.seat(Directorio);
    let players = [Player::Nobody, Player::Human, Player::Agent, Player::Human];
    assert_eq!(s.host.players(), players);

    // One session, one seat: Directorio's opens no other, by its key or its identity.
    let stranger = s.refused(json!({"op":"sit","key":directorio}));
    assert!(stranger.get("view").is_none(), "a stranger is told no view");
    s.refused(sit(Government));
    s.refused(sit(M26));
    assert_eq!(s.host.players(), players);
    assert_eq!(s.observe(&directorio)["faction"], "Directorio");

    // Two sessions hold two seats, each its own.
    let syndicate = s.seat(Syndicate);
    assert_ne!(syndicate, directorio);
    assert_eq!(s.observe(&syndicate)["faction"], "Syndicate");
    assert_eq!(s.observe(&directorio)["faction"], "Directorio");
}

/// Assignments are the running table's: a new host, as after a restart, has none.
#[test]
fn a_restart_returns_every_faction_to_the_human() {
    let mut s = Sitting::new();
    let player = s.seat(M26);
    s.applied(&player, "terror");
    let path = s.room.path.clone();
    s.room.session = Session::open(&path, None).unwrap();
    s.host = Host::new();
    assert_eq!(s.host.players(), [Player::Human; 4]);
    s.refused(json!({"op":"observe","player":player}));
    s.refused(json!({"op":"sit","key":seated::key(M26)}));
}

/// While held 26July executes The Twelve's shaded Event, its request wakes the held
/// giver, revision and owner guards hold, and a request pending across a restart is
/// answered once before 26July resumes the Event (#302).
#[test]
fn a_held_executors_request_during_the_twelve_goes_to_its_giver_and_survives_restart() {
    let mut s = Sitting::seeded(Session::KIDNAP_ROLLS_1);
    for action in crate::routes::HAVANA_TIE_DECISIONS {
        s.human(action);
    }
    let m26 = s.seat(M26);
    let government = s.seat(Government);
    s.applied(&m26, "event:shaded");
    let open = s.observe(&m26);
    assert_eq!(open["decision"]["yours"], true);
    let offered = actions(&open);
    for side in ["transfer", "remove"] {
        assert!(offered.contains(&side.into()), "{offered:?}");
    }
    let watching = s.observe(&government);
    assert_eq!(watching["decision"]["yours"], false);
    assert_eq!(watching["decision"]["faction"], "M26");
    let request = s.choice(&government, "transfer");
    s.refused(request);

    s.applied(&m26, "transfer");
    s.applied(&m26, "ask:0:2");
    let asked = s.revision();
    let giver = s.observe(&government);
    assert_eq!(giver["decision"]["yours"], true);
    assert_eq!(giver["decision"]["faction"], "Government");
    let answers = actions(&giver);
    for answer in ["authorize:0", "authorize:2", "decline", "wait"] {
        assert!(answers.contains(&answer.into()), "{answers:?}");
    }
    assert!(!answers.iter().any(|a| a.starts_with("the-twelve:")));
    let executor = s.observe(&m26);
    assert_eq!(executor["decision"]["yours"], false);
    assert_eq!(executor["decision"]["faction"], "Government");
    // Only the giver answers, and only at the current revision.
    let request = s.choice(&m26, "authorize:2");
    s.refused(request);
    let stale = asked - 1;
    s.refused(
        json!({"op":"choose","player":government,"revision":stale,"id":format!("{stale}:decline")}),
    );
    s.applied(&government, "decline");
    let resumed = s.observe(&m26);
    assert_eq!(resumed["decision"]["yours"], true);
    assert_eq!(actions(&resumed), offered);
    let balances = s.room.session.observe().resources;

    // A request pending across a restart returns to its giver and is answered once.
    s.applied(&m26, "transfer");
    s.applied(&m26, "ask:0:2");
    let pending = s.room.session.observe();
    let path = s.room.path.clone();
    s.room.session = Session::open(&path, None).unwrap();
    s.host = Host::new();
    assert_eq!(s.room.session.observe(), pending);
    let government = s.seat(Government);
    let m26 = s.seat(M26);
    let giver = s.observe(&government);
    assert_eq!(giver["decision"]["yours"], true);
    assert_eq!(s.observe(&m26)["decision"]["yours"], false);
    let authorize = s.choice(&government, "authorize:2");
    let answer = s.ask(authorize.clone());
    assert_eq!(answer["status"], "applied", "{answer}");
    s.refused(authorize);
    let mut expected = balances;
    expected[Government.index()] -= 2;
    expected[M26.index()] += 2;
    assert_eq!(s.room.session.observe().resources, expected);
    let resumed = s.observe(&m26);
    assert_eq!(resumed["decision"]["yours"], true);
    assert_eq!(actions(&resumed), offered);
    s.applied(
        &m26,
        "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
    );
    assert_eq!(s.room.session.observe().resources, expected);
    assert_eq!(s.observe(&m26)["decision"]["faction"], "Syndicate");
}

// --- Authority ----------------------------------------------------------------------

#[test]
fn a_choice_that_is_not_the_sessions_to_make_is_refused_and_changes_nothing() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    let government = s.seat(Government);
    let choose = |player: &str, revision: u64, id: &str| json!({"op":"choose","player":player,"revision":revision,"id":id});
    // Another faction's choice, by a session that holds another seat.
    let answer = s.refused(choose(&government, 5, "5:event:shaded"));
    assert_eq!(answer["view"]["faction"], "Government");
    // A stale revision, in the request and in the id.
    let answer = s.refused(choose(&player, 4, "4:terror:finish"));
    assert!(error(&answer).contains("the match is at revision 5"));
    s.refused(choose(&player, 5, "4:event:shaded"));
    // Unknown action, unavailable Special Activity at this Limited offer, and no session.
    s.refused(choose(&player, 5, "5:terror"));
    let answer = s.refused(choose(&player, 5, "5:directorio:assassinate"));
    assert!(error(&answer).contains("unknown choice"), "{answer}");
    s.refused(choose("nobody", 5, "5:event:shaded"));
    // No request at all.
    let sent = s.send_line("choose please");
    assert_eq!(s.answer(sent).unwrap()["status"], "refused");
    s.refused(json!({"op":"say","player":player,"text":"Long live"}));
    s.refused(json!({"op":"choose","player":player,"revision":5,"id":"5:event:shaded","as":"M26"}));

    // The human's faction's choice: 26July's.
    let mut s = Sitting::new();
    let player = s.seat(Directorio);
    s.refused(choose(&player, 0, "0:pass"));
    assert!(s.room.commits.is_empty());

    // An amount past a transfer's limit keeps the authority's reason: Syndicate has 15.
    s.human("terror");
    s.human("transfer");
    s.human("ask:3:2");
    let syndicate = s.seat(Syndicate);
    let answer = s.refused(choose(&syndicate, 3, "3:authorize:16"));
    assert!(
        error(&answer).contains("Syndicate has 15 Resources"),
        "{answer}"
    );
}

#[test]
fn a_choice_is_saved_as_it_is_applied_and_its_answer_holds_the_next_decision() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    let answer = s.applied(&player, "event:shaded");
    assert_eq!(answer["view"]["revision"], 6);
    assert_eq!(answer["view"]["decision"]["yours"], true);
    assert!(actions(&answer["view"]).contains(&"resolve-shaded".into()));
    let (faction, choice, on_disk) = &s.room.commits[0];
    assert_eq!((*faction, choice.as_str()), (Directorio, "5:event:shaded"));
    assert_eq!(on_disk.last().unwrap(), "event:shaded");
}

/// A save that cannot be written refuses the choice: the position stays.
#[test]
fn a_choice_that_cannot_be_saved_is_refused() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    // Another session advances the same save.
    let path = s.room.path.clone();
    let mut other = Session::open(&path, None).unwrap();
    other.submit(Directorio, 5, "5:event:unshaded").unwrap();
    let request = s.choice(&player, "event:shaded");
    let answer = s.refused(request);
    assert!(
        error(&answer).contains("Save changed in another session"),
        "{answer}"
    );
}

/// A held choice whose save cannot be written as it is applied is released with the
/// save's reason, and the position stays (#197's review).
#[test]
fn a_held_choice_that_cannot_be_saved_is_released_with_the_reason() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    s.room.settled = false;
    let mut request = s.choice(&player, "event:shaded");
    request["wait"] = json!(true);
    let sent = s.send(request);
    assert!(s.answer(sent).is_none());
    let mut other = Session::open(&s.room.path, None).unwrap();
    other.submit(Directorio, 5, "5:event:unshaded").unwrap();
    let written = std::fs::read(&s.room.path).unwrap();
    s.room.settled = true;
    s.poll();
    let told = s.answer(sent).unwrap();
    assert_eq!(told["status"], "released", "{told}");
    let reason = told["reason"].as_str().unwrap();
    assert!(reason.contains("Save changed in another session"), "{told}");
    assert_eq!(told["choice"]["id"], "5:event:shaded");
    assert_eq!(s.revision(), 5);
    assert!(s.room.commits.is_empty());
    assert_eq!(std::fs::read(&s.room.path).unwrap(), written);
}

/// Turning the card is the human's, whichever faction the authority names for it: no
/// agent is offered it, may submit it, or is woken for it.
#[test]
fn the_human_turns_the_card() {
    let mut s = Sitting::at_the_handoff();
    let directorio = s.seat(Directorio);
    let government = s.seat(Government);
    let waiting = s.wait(&government);
    s.applied(&directorio, "event:shaded");
    let done = s.applied(&directorio, "resolve-shaded");
    assert_eq!(s.room.session.observe().owner, Directorio);
    assert_eq!(done["view"]["choices"], json!([]));
    assert_eq!(done["view"]["decision"]["stands"], "card");
    assert_eq!(done["view"]["decision"]["yours"], false);
    assert_eq!(s.state(Directorio), SeatState::AtTable);
    let request = s.choice(&directorio, "advance-card");
    let answer = s.refused(request);
    assert!(error(&answer).contains("The human turns the card"));
    // It waits, and is not woken for it.
    let held = s.wait(&directorio);
    s.poll();
    assert!(s.answer(held).is_none());
    assert!(s.answer(waiting).is_none());
    s.human("advance-card");
    assert_eq!(s.answer(waiting).unwrap()["status"], "decision");
    assert!(s.answer(held).is_none());
}

// --- The view -----------------------------------------------------------------------

/// The prepared position as card 17's setup gives it (R 7.2-7.3): Directorio's view at
/// 26July's decision, worked by hand from the tactical handoff's inventory.
#[test]
fn a_view_is_whole_and_says_where_the_match_stands() {
    let mut s = Sitting::new();
    let player = s.seat(Directorio);
    let view = s.observe(&player);
    assert_eq!(view["faction"], "Directorio");
    assert_eq!(view["revision"], 0);
    assert_eq!(view["decision"]["faction"], "M26");
    assert_eq!(view["decision"]["stands"], "open");
    assert_eq!(view["decision"]["yours"], false);
    assert_eq!(view["choices"], json!([]), "26July's choices are 26July's");
    assert_eq!(view["state"]["resources"], json!([6, 0, 5, 15]));
    assert_eq!(view["state"]["current_card"]["number"], 17);
    assert_eq!(view["state"]["preview_card"]["number"], 18);
    assert_eq!(view["state"]["deck"]["face_down"], 33);
    assert_eq!(view["state"]["played"][0]["number"], 17);
    assert!(
        view["rules"]["edition"]
            .as_str()
            .unwrap()
            .contains("March 2019")
    );
    let played_by: Vec<_> = view["factions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["played_by"].as_str().unwrap())
        .collect();
    assert_eq!(played_by, ["human", "human", "agent", "human"]);
    let space = |view: &Value, id: &str| -> Value {
        let spaces = view["state"]["spaces"].as_array().unwrap();
        spaces.iter().find(|s| s["id"] == id).unwrap().clone()
    };
    // 6 Troops and 4 Police of 12 pieces that are not closed and 1 closed Casino or open:
    // Government controls Havana either way (R 1.7), at Active Support.
    let havana = space(&view, "havana");
    assert_eq!(havana["control"], "Government");
    assert_eq!(havana["support_level"], "Active Support");
    assert_eq!(
        space(&view, "ec-oriente-sierra")["support_level"],
        Value::Null
    );
    // Complete again, unasked: nothing is told as a change.
    assert_eq!(s.observe(&player), view);

    // The results come apart from the state (R 4.3.3: min(3, 6) = 3 move to 26July; R
    // 3.3.4: Terror pays 1 of them).
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    let view = s.observe(&player);
    let results = view["results"].as_array().unwrap();
    assert_eq!(results.len(), 1, "one action so far");
    assert_eq!(results[0]["faction"], "M26");
    assert_eq!(results[0]["action"], "terror");
    assert_eq!(results[0]["complete"], true);
    assert_eq!(results[0]["articles"][0]["die"], 3);
    assert_eq!(
        results[0]["articles"][0]["lines"][1],
        "26July takes 3 Resources from Government: Government 6 → 3, 26July 0 → 3."
    );
    assert_eq!(
        results[0]["standings"][1]["resources"],
        json!({"from": 0, "to": 2})
    );
    // Every seat reads the same reports, of an action in progress too.
    s.human("event:unshaded");
    s.human("rally:beneficiary:26july");
    let government = s.seat(Government);
    let results = s.observe(&government)["results"].clone();
    assert_eq!(s.observe(&player)["results"], results);
    assert_eq!(results[0], view["results"][0]);
    assert_eq!(results[1]["faction"], "Directorio");
    assert_eq!(results[1]["complete"], false);
    assert_eq!(
        results[1]["summary"],
        "Directorio grants the free Rally to 26July."
    );
    assert_eq!(view["state"]["resources"], json!([3, 2, 5, 15]));
    assert_eq!(view["decision"]["yours"], true);
    let pass = &view["choices"][0];
    assert_eq!(pass["id"], "5:directorio:pass");
    assert_eq!(pass["supported"], true);
    assert!(pass["explanation"].as_str().unwrap().contains("2.3.3"));
    let shaded = view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "5:event:shaded")
        .unwrap();
    // Two Guerrillas stand in Santiago, one flipped by Terror, and one in Oriente: two
    // are Underground still (R 5.1). Choosing the Event flips none of them: Resolve
    // shaded Event does, and the preview says so in a note (OPS-4 resume, item 1).
    assert_eq!(shaded["preview"]["flips"], json!([]));
    let notes = shaded["preview"]["notes"].to_string();
    assert!(
        notes.contains(
            "Resolving it then flips 1 Underground 26July Guerrilla in Santiago de Cuba and 1 in Oriente"
        ),
        "{notes}"
    );
}

/// What each text of a face-up card's Event does can be read in every view, in the
/// authority's own words: card 17's two texts and card 18 in preview, then card 18 and card
/// 19 in preview. Expectations are from the three faces and R 5.1 to 5.3, worked by hand. An
/// Event option that previews nothing else previews its text.
#[test]
fn a_view_says_what_each_text_of_the_face_up_cards_does() {
    /// Each text's name, what it must say, and where this build plays it.
    type Text<'a> = (Value, &'a [&'a str], &'a str);
    let seventeen: [Text; 2] = [
        (
            json!("Unshaded"),
            // The executing faction selects which of the two (R 5.1); free (R 5.5); "as if
            // spaces Neutral" lifts R 3.3.1's limits.
            &[
                "selects 26July or Directorio",
                "free",
                "each space where it has a Base",
                "whatever the Support or Opposition there",
            ],
            "in this build, by Government or 26July or Directorio or Syndicate",
        ),
        (
            json!("Shaded"),
            &[
                "26July Guerrilla",
                "becomes Active",
                "Ineligible until the next card has been played",
            ],
            "in this build, by Government or 26July or Directorio or Syndicate",
        ),
    ];
    let eighteen: [Text; 1] = [(
        Value::Null,
        // This build does not play it, so only its box is told (R 5.3).
        &["does not play this Event yet"],
        "not in this build",
    )];
    let nineteen: [Text; 1] = [(
        Value::Null,
        &[
            "card's faction order",
            "2 pieces",
            "other than Casinos",
            "already has a piece",
            "stays Eligible",
        ],
        "in this build, by Government or 26July or Directorio or Syndicate",
    )];
    let check = |card: &Value, number: u64, title: &str, texts: &[Text]| {
        assert_eq!(card["number"], number);
        assert_eq!(card["title"], title);
        assert_eq!(card["order"].as_array().unwrap().len(), 4);
        assert!(card["kind"].is_string());
        let told = card["texts"].as_array().unwrap();
        assert_eq!(told.len(), texts.len(), "{card}");
        for (told, (text, says, played)) in told.iter().zip(texts) {
            assert_eq!(told["text"], *text);
            assert_eq!(told["played"], *played);
            assert!(told["rules"].as_str().unwrap().contains("5.1"), "{told}");
            let statement = told["statement"].as_str().unwrap();
            for said in *says {
                assert!(statement.contains(said), "{said}: {statement}");
            }
            // Own words: no run of the printed text.
            for printed in [
                "free Rallies",
                "as if spaces Neutral",
                "Guerrillas Active.",
                "through next card",
                "affect placed Opposition",
                "cancel Capability",
                "may place 2 non-Casino",
            ] {
                assert!(!statement.contains(printed), "{statement}");
            }
        }
    };
    let option = |view: &Value, action: &str| -> Value {
        let choices = view["choices"].as_array().unwrap();
        let ends = format!(":{action}");
        let found = choices
            .iter()
            .find(|c| c["id"].as_str().unwrap().ends_with(&ends));
        found.unwrap_or_else(|| panic!("{action}")).clone()
    };
    let notes = |view: &Value, action: &str| option(view, action)["preview"]["notes"].clone();

    // 26July, at its opening decision, which lists both texts refused.
    let mut s = Sitting::new();
    let players: Vec<String> = Faction::ALL.map(|f| s.seat(f)).into();
    let view = s.observe(&players[M26.index()]);
    check(
        &view["state"]["current_card"],
        17,
        "Alberto Bayo",
        &seventeen,
    );
    let texts = &view["state"]["current_card"]["texts"];
    assert_eq!(
        notes(&view, "event:unshaded"),
        json!([texts[0]["statement"]])
    );
    // Shaded is now playable at 26July's opening, so its preview notes carry its live preview.
    let shaded_notes = notes(&view, "event:shaded");
    let shaded_notes = shaded_notes.as_array().expect("shaded preview notes");
    assert!(
        shaded_notes
            .iter()
            .any(|n| n.as_str().unwrap().contains("All 26July Guerrillas Active")),
        "shaded opening preview notes: {shaded_notes:?}"
    );
    assert!(
        shaded_notes
            .iter()
            .any(|n| n.as_str().unwrap().contains("Santiago de Cuba")
                && n.as_str().unwrap().contains("Oriente")),
        "shaded opening preview notes should name flips: {shaded_notes:?}"
    );

    // Directorio, at the handoff; and every other faction reads the same of the cards.
    for action in HANDOFF {
        s.applied(&players[M26.index()], action);
    }
    for player in &players {
        let view = s.observe(player);
        check(
            &view["state"]["current_card"],
            17,
            "Alberto Bayo",
            &seventeen,
        );
        check(
            &view["state"]["preview_card"],
            18,
            "Pact of Caracas",
            &eighteen,
        );
        assert!(!view.to_string().contains("Sierra Maestra Manifesto"));
    }
    let view = s.observe(&players[Directorio.index()]);
    assert_eq!(
        notes(&view, "event:unshaded"),
        json!([texts[0]["statement"]])
    );
    // The shaded option has its own preview, as the authority computes it: choosing
    // it flips nothing; its note says what resolving it will flip (OPS-4 resume).
    let preview = &option(&view, "event:shaded")["preview"];
    assert_eq!(preview["flips"], json!([]));
    assert!(
        preview["notes"].to_string().contains("Resolving it then"),
        "{preview}"
    );

    // The Government, on card 18.
    s.applied(&players[Directorio.index()], "event:shaded");
    s.applied(&players[Directorio.index()], "resolve-shaded");
    s.human("advance-card");
    let view = s.observe(&players[Government.index()]);
    check(
        &view["state"]["current_card"],
        18,
        "Pact of Caracas",
        &eighteen,
    );
    check(
        &view["state"]["preview_card"],
        19,
        "Sierra Maestra Manifesto",
        &nineteen,
    );
    let statement = &view["state"]["current_card"]["texts"][0]["statement"];
    assert_eq!(notes(&view, "event"), json!([statement]));
    // The Syndicate, after the Government's Pass.
    s.applied(&players[Government.index()], "government:pass");
    let view = s.observe(&players[Syndicate.index()]);
    assert_eq!(notes(&view, "event"), json!([statement]));
}

/// A waiting seat stays asleep as a card settles, as the human turns it and as the next card
/// opens to another faction (R 2.3.7, 2.3.8).
#[test]
fn waiting_seats_stay_asleep_while_the_human_turns_the_card() {
    // Each case's ending, who made it, and the 1st Eligible of the card that follows.
    for (from, ending, decider, first) in [
        (
            &["pass", "directorio:pass", "government:pass"][..],
            "syndicate:pass",
            Syndicate,
            M26,
        ),
        (
            // Finish Terror follows a resolved space (#563): Syndicate funds Oriente's.
            &[
                "terror",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:oriente:opposition",
                "terror:finish",
                "directorio:pass",
                "government:pass",
            ][..],
            "syndicate:pass",
            Syndicate,
            Directorio,
        ),
        (
            &[
                "terror",
                "kidnap",
                "kidnap:roll",
                "terror:santiago:opposition",
                "terror:finish",
                "event:shaded",
                "resolve-shaded",
                "advance-card",
                "government:pass",
            ],
            "syndicate:pass",
            Syndicate,
            M26,
        ),
        (
            &[
                "terror",
                "kidnap",
                "kidnap:roll",
                "terror:santiago:opposition",
                "terror:finish",
                "event:shaded",
                "resolve-shaded",
                "advance-card",
                // Government's 1 Resource cannot pay a space, and Finish needs one
                // (#563): Syndicate funds a Havana space that removes nothing.
                "government:assault",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "assault:havana:none",
                "end-assault",
            ],
            "syndicate:pass",
            Syndicate,
            M26,
        ),
    ] {
        let mut s = Sitting::new();
        for action in from {
            s.human(action);
        }
        let player = s.seat(decider);
        // An unrelated waiting seat must not wake as the current card ends.
        let government = s.seat(Government);
        let waiting = s.wait(&government);
        s.human(ending);
        s.pass(3600);
        assert!(s.answer(waiting).is_none(), "{ending} woke {decider:?}");
        let view = s.observe(&player);
        assert_eq!(view["decision"]["stands"], "card", "{ending}");
        assert_eq!(view["decision"]["faction"], json!(decider));
        assert_eq!(view["decision"]["yours"], false);
        let note = view["decision"]["note"].as_str().unwrap();
        assert!(note.contains("The human turns the card"), "{note}");
        assert_eq!(view["choices"], json!([]), "{ending}");
        assert_eq!(s.state(decider), SeatState::AtTable);
        // Every other view says so too, and no submission is taken.
        assert_eq!(s.observe(&government)["decision"]["stands"], "card");
        for action in ["advance-card", "syndicate:pass"] {
            let request = s.choice(&player, action);
            s.refused(request);
        }
        s.human("advance-card");
        s.pass(3600);
        assert!(s.answer(waiting).is_none(), "the advance woke Government");
        let opened = &s.observe(&government)["decision"];
        assert_eq!(opened["stands"], "open");
        assert_eq!(opened["faction"], json!(first));
    }
}

// --- Held choices -------------------------------------------------------------------

#[test]
fn a_wait_reports_the_replacement_committed_when_the_table_settles() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    s.room.settled = false;
    let waiting = s.choose_and_wait(&player, "event:shaded");
    assert!(s.answer(waiting).is_none());
    assert_eq!(s.choose(&player, "event:unshaded")["status"], "held");

    s.room.settled = true;
    s.poll();
    assert_eq!(s.room.commits.len(), 1);
    assert_eq!(s.room.commits[0].1, "5:event:unshaded");
    assert_eq!(
        decisions(&s.room.path).last().map(String::as_str),
        Some("event:unshaded")
    );
    let answer = s.answer(waiting).expect("The next decision was told");
    assert_eq!(answer["status"], "decision");
    assert_eq!(
        answer["choice"],
        json!({"id":"5:event:unshaded","label":"Event · unshaded","status":"applied"})
    );
}

#[test]
fn a_choice_waits_for_the_table_and_is_applied_when_it_settles() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    s.room.settled = false;
    let before = s.standing();
    let answer = s.choose(&player, "event:shaded");
    assert_eq!(answer["status"], "held", "{answer}");
    assert_eq!(s.standing(), before);
    assert!(s.host.holds_choice(Directorio));
    assert!(!s.host.due(s.room.session.game(), false, |_| false, s.now));
    s.pass(600);
    assert_eq!(s.standing(), before);
    assert_eq!(s.state(Directorio), SeatState::Thinking, "its choice is in");
    s.room.settled = true;
    assert!(s.host.due(s.room.session.game(), true, |_| false, s.now));
    s.poll();
    assert_eq!(s.revision(), 6);
    assert_eq!(s.room.commits.len(), 1);
    // Its next decision is told by its wait.
    let waiting = s.wait(&player);
    assert_eq!(s.answer(waiting).unwrap()["status"], "decision");
}

/// A choice the rules refuse is not held for a moving table, and leaves the one held.
#[test]
fn an_illegal_choice_is_refused_while_the_table_moves() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    let government = s.seat(Government);
    s.room.settled = false;
    assert_eq!(s.choose(&player, "event:shaded")["status"], "held");
    for (who, action) in [
        (&player, "directorio:assassinate"),
        (&player, "terror"),
        (&government, "event:shaded"),
    ] {
        let request = s.choice(who, action);
        s.refused(request);
    }
    assert!(s.host.holds_choice(Directorio) && !s.host.holds_choice(Government));
    s.room.settled = true;
    s.poll();
    assert_eq!(s.room.commits[0].1, "5:event:shaded");
}

/// A choice held first is applied first, also when the next arrives in the frame the
/// table settles.
#[test]
fn choices_are_applied_in_the_order_they_were_made() {
    let mut s = Sitting::new();
    let m26 = s.seat(M26);
    let syndicate = s.seat(Syndicate);
    for action in ["terror", "transfer", "ask:3:2"] {
        s.applied(&m26, action);
    }
    s.room.settled = false;
    // Going back withdraws the request (Finish Terror waits for a resolved space, #563).
    assert_eq!(s.choose(&m26, "back-to-choice")["status"], "held");
    s.room.settled = true;
    let late = s.choice(&syndicate, "authorize:2");
    let answer = s.ask(late);
    assert_eq!(answer["status"], "refused", "{answer}");
    assert!(error(&answer).contains("the match is at revision 4"));
    assert_eq!(s.room.session.observe().resources, [6, 0, 5, 15]);
}

#[test]
fn a_held_choice_the_match_passed_is_released_with_the_reason() {
    let mut s = Sitting::new();
    let m26 = s.seat(M26);
    s.applied(&m26, "terror");
    s.applied(&m26, "transfer");
    s.applied(&m26, "ask:3:2");
    // 26July withdraws by going back while the human, as Syndicate, reads the request
    // (Finish Terror waits for a resolved space, #563).
    s.room.settled = false;
    let request = s.choice(&m26, "back-to-choice");
    let mut request = request;
    request["wait"] = json!(true);
    let sent = s.send(request);
    assert!(s.answer(sent).is_none());
    s.human("authorize:2");
    let told = s.answer(sent).unwrap();
    assert_eq!(told["status"], "released", "{told}");
    assert!(
        told["reason"]
            .as_str()
            .unwrap()
            .contains("the match moved on")
    );
    assert_eq!(told["choice"]["id"], "3:back-to-choice");
    assert_eq!(told["choice"]["status"], "released");
    assert_eq!(told["view"]["state"]["resources"], json!([6, 2, 5, 13]));
    assert!(s.room.commits.iter().all(|c| c.1 != "3:back-to-choice"));

    // Without a wait, the next answer of any kind says it.
    s.room.settled = true;
    s.applied(&m26, "transfer");
    s.applied(&m26, "ask:3:1");
    s.room.settled = false;
    assert_eq!(s.choose(&m26, "back-to-choice")["status"], "held");
    s.human("decline");
    let seen = s.ask(json!({"op":"observe","player":m26}));
    assert_eq!(seen["released"][0]["id"], "6:back-to-choice", "{seen}");
    let seen = s.ask(json!({"op":"observe","player":m26}));
    assert!(seen.get("released").is_none());
}

#[test]
fn taking_back_cancels_a_held_choice_and_ends_the_session() {
    // Before a choice, and with the session waiting.
    let mut s = Sitting::new();
    let player = s.seat(Directorio);
    let waiting = s.wait(&player);
    s.take_back(Directorio);
    assert!(s.answer(waiting).is_none(), "its client is closed instead");
    let told = s.ask(json!({"op":"observe","player":player}));
    assert_eq!(told["status"], "closed");
    assert!(
        told["reason"]
            .as_str()
            .unwrap()
            .contains("The human plays Directorio now")
    );
    assert!(told.get("view").is_none());
    assert_eq!(s.host.player(Directorio), Player::Human);

    // With one held.
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    s.room.settled = false;
    let sent = s.choose_and_wait(&player, "event:shaded");
    let before = s.standing().0;
    s.take_back(Directorio);
    assert!(s.answer(sent).is_none(), "its client is closed instead");
    let told = s.ask(json!({"op":"observe","player":player}));
    assert_eq!(told["status"], "closed");
    assert!(
        told["reason"]
            .as_str()
            .unwrap()
            .contains("Event · shaded, was not applied")
    );
    s.room.settled = true;
    s.pass(60);
    assert_eq!(
        s.standing().0,
        before,
        "nothing happens after the human took over"
    );
    // Every later request of the ended session is told so.
    for request in [
        json!({"op":"wait","player":player}),
        json!({"op":"observe","player":player}),
        s.choice(&player, "event:shaded"),
    ] {
        assert_eq!(s.ask(request)["status"], "closed");
    }
    assert_eq!(s.standing().0, before);
    // Handed over again, it is another session's.
    let next = s.seat(Directorio);
    assert_ne!(next, player);
    s.applied(&next, "event:shaded");
}

#[test]
fn a_session_that_leaves_gives_its_seat_to_the_next() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    s.room.settled = false;
    let waiting = s.choose_and_wait(&player, "event:shaded");
    let left = s.ask(json!({"op":"leave","player":player}));
    assert_eq!(left["status"], "left");
    assert_eq!(s.answer(waiting).unwrap()["status"], "closed");
    assert_eq!(s.host.player(Directorio), Player::Nobody);
    s.room.settled = true;
    s.pass(600);
    assert_eq!(s.revision(), 5, "an empty seat never acts");
    s.refused(json!({"op":"observe","player":player}));
    // The next is its client's next tool server.
    let sat = s.ask(json!({"op":"sit","key":seated::key(Directorio)}));
    assert_eq!(sat["status"], "joined");
    assert_ne!(sat["player"], json!(player));
}

#[test]
fn closing_the_table_ends_every_session() {
    let mut s = Sitting::new();
    let directorio = s.seat(Directorio);
    let government = s.seat(Government);
    let waits = [s.wait(&directorio), s.wait(&government)];
    let answers = s.host.close("The table closed.");
    s.collect(answers);
    for wait in waits {
        let told = s.answer(wait).unwrap();
        assert_eq!(
            (&told["status"], &told["reason"]),
            (&json!("closed"), &json!("The table closed."))
        );
    }
    assert_eq!(
        s.ask(json!({"op":"wait","player":government}))["status"],
        "closed"
    );
}

// --- Waiting ------------------------------------------------------------------------

#[test]
fn a_decision_is_told_once() {
    let mut s = Sitting::new();
    let player = s.seat(Directorio);
    let waiting = s.wait(&player);
    for action in &HANDOFF[..4] {
        s.human(action);
        assert!(s.answer(waiting).is_none(), "{action} is 26July's");
    }
    s.human(HANDOFF[4]);
    let told = s.answer(waiting).unwrap();
    assert_eq!(told["status"], "decision");
    assert_eq!(told["view"]["revision"], 5);
    assert!(told.get("choice").is_none());
    // The wait may be one nobody read: the next tells it again, whole.
    let again = s.wait(&player);
    assert_eq!(s.answer(again).unwrap()["status"], "decision");
    // Told by an answer it read, it is not told again, and waiting for it is refused.
    s.observe(&player);
    let answer = s.refused(json!({"op":"wait","player":player}));
    assert!(error(&answer).contains("it waits for you"), "{answer}");
    assert_eq!(answer["view"]["decision"]["yours"], true);
}

#[test]
fn sitting_and_observing_show_a_decision_without_telling_it() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    s.observe(&player);
    let waiting = s.wait(&player);
    assert_eq!(s.answer(waiting).unwrap()["status"], "decision");
}

#[test]
fn a_submission_that_waits_is_answered_with_what_comes_next() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    // A refusal is answered at once, and so is a decision of its own that follows.
    let sent = s.choose_and_wait(&player, "directorio:assassinate");
    assert_eq!(s.answer(sent).unwrap()["status"], "refused");
    let sent = s.choose_and_wait(&player, "event:unshaded");
    let answer = s.answer(sent).unwrap();
    assert_eq!(answer["status"], "applied");
    assert_eq!(answer["view"]["decision"]["yours"], true);
    // Granting 26July the Rally passes the decision on: the wait is held.
    let sent = s.choose_and_wait(&player, "rally:beneficiary:26july");
    assert!(s.answer(sent).is_none());
    assert_eq!(s.revision(), 7);
    assert!(s.host.waits(Directorio));
    // A newer wait takes its place.
    let newer = s.wait(&player);
    assert_eq!(s.answer(sent).unwrap()["status"], "replaced");
    // It has no period.
    s.refused(json!({"op":"wait","player":player,"timeout_seconds":30}));
    s.pass(3600);
    assert!(s.answer(newer).is_none());
    // 26July's request to Directorio needs it, and names nothing it submitted.
    let waiting = s.wait(&player);
    assert_eq!(s.answer(newer).unwrap()["status"], "replaced");
    s.human("transfer");
    s.human("ask:2:1");
    let told = s.answer(waiting).unwrap();
    assert_eq!(told["status"], "decision");
    // A submission held by the table, told with how it stands when the next comes.
    s.room.settled = false;
    let sent = s.choose_and_wait(&player, "authorize:1");
    s.room.settled = true;
    s.poll();
    assert!(s.answer(sent).is_none(), "26July decides");
    s.human("transfer");
    s.human("ask:2:1");
    let told = s.answer(sent).unwrap();
    assert_eq!(told["status"], "decision");
    assert_eq!(
        told["choice"],
        json!({"id":"9:authorize:1","label":"Directorio authorizes 1","status":"applied"})
    );
    assert_eq!(told["view"]["state"]["resources"][2], 4);
}

#[test]
fn a_dead_clients_wait_ends_and_its_event_is_told_to_the_next() {
    let mut s = Sitting::new();
    let player = s.seat(Directorio);
    let dead = s.wait(&player);
    assert!(!s.host.due(s.room.session.game(), true, |_| false, s.now));
    assert!(
        s.host
            .due(s.room.session.game(), true, |reply| *reply == dead, s.now)
    );
    let answers = s.host.poll(&mut s.room, |reply| *reply == dead, s.now);
    s.collect(answers);
    assert!(!s.host.waits(Directorio));
    for action in HANDOFF {
        s.human(action);
    }
    assert!(s.answer(dead).is_none());
    assert_eq!(s.state(Directorio), SeatState::Thinking);
    s.pass(125);
    assert_eq!(s.state(Directorio), SeatState::Silent { minutes: 2 });
    let next = s.wait(&player);
    assert_eq!(s.answer(next).unwrap()["status"], "decision");
    assert_eq!(s.state(Directorio), SeatState::Thinking);
}

#[test]
fn each_seats_state_is_shown() {
    let mut s = Sitting::new();
    assert_eq!(s.state(Directorio), SeatState::Human);
    s.host.launch(Directorio, &seated::key(Directorio));
    assert_eq!(s.state(Directorio), SeatState::Starting);
    let player = s.seat(Directorio);
    let waiting = s.wait(&player);
    s.pass(600);
    assert_eq!(
        s.state(Directorio),
        SeatState::AtTable,
        "nothing is asked of it"
    );
    for action in HANDOFF {
        s.human(action);
    }
    assert_eq!(s.answer(waiting).unwrap()["status"], "decision");
    assert_eq!(s.state(Directorio), SeatState::Thinking);
    s.pass(600);
    assert_eq!(s.state(Directorio), SeatState::Silent { minutes: 10 });
    s.observe(&player);
    assert_eq!(s.state(Directorio), SeatState::Thinking);
    s.pass(59);
    assert_eq!(s.state(Directorio), SeatState::Thinking);
    s.pass(1);
    assert_eq!(s.state(Directorio), SeatState::Silent { minutes: 1 });
    // With no session at its own decision, it never acts.
    s.ask(json!({"op":"leave","player":player}));
    s.pass(3600);
    assert_eq!(s.state(Directorio), SeatState::Gone);
    assert_eq!(s.revision(), 5);
}

// --- Transfers ----------------------------------------------------------------------

/// R 1.5.1: 26July asks; only the giver decides what moves.
#[test]
fn an_agent_as_giver_authorizes_and_declines() {
    let mut s = Sitting::new();
    let syndicate = s.seat(Syndicate);
    let waiting = s.wait(&syndicate);
    s.human("terror");
    s.human("transfer");
    s.human("ask:3:2");
    let told = s.answer(waiting).unwrap();
    assert_eq!(told["status"], "decision");
    // Its whole range, from nothing to all 15, and no more (R 1.5.1).
    let offered = actions(&told["view"]);
    for amount in 0..=15 {
        assert!(
            offered.contains(&format!("authorize:{amount}")),
            "{offered:?}"
        );
    }
    assert!(!offered.contains(&"authorize:16".into()));
    assert!(
        !offered.contains(&"terror:finish".into()),
        "26July's withdrawal"
    );
    s.applied(&syndicate, "authorize:14");
    assert_eq!(s.room.session.observe().resources, [6, 14, 5, 1]);
    s.human("transfer");
    s.human("ask:3:1");
    assert!(!actions(&s.observe(&syndicate)).contains(&"authorize:2".into()));
    s.applied(&syndicate, "decline");
    assert_eq!(s.room.session.observe().owner, M26);
}

/// A giver that answers Wait still decides. Its next wait is held, not refused, and it is
/// not told again; 26July's withdrawal ends it.
#[test]
fn a_giver_that_set_its_decision_aside_is_held_and_not_told_again() {
    let mut s = Sitting::new();
    let syndicate = s.seat(Syndicate);
    let waiting = s.wait(&syndicate);
    s.human("terror");
    s.human("transfer");
    s.human("ask:3:2");
    s.answer(waiting).unwrap();
    let answer = s.applied(&syndicate, "wait");
    assert_eq!(answer["view"]["decision"]["yours"], true);
    let note = answer["view"]["decision"]["note"].as_str().unwrap();
    assert!(note.contains("set this Transfer request aside"), "{note}");
    let held = s.wait(&syndicate);
    s.pass(3600);
    assert!(s.answer(held).is_none());
    assert_eq!(
        s.state(Syndicate),
        SeatState::Thinking,
        "it waits to be told"
    );
    // It may still answer, from the same view.
    let offered = actions(&s.observe(&syndicate));
    assert!(offered.contains(&"reopen".into()) && offered.contains(&"authorize:2".into()));
    // 26July withdraws by going back; its wait is still held for what comes next.
    s.human("back-to-choice");
    s.pass(1);
    assert!(s.answer(held).is_none());

    // In the second form too, and reopening is a decision of its own.
    let mut s = Sitting::new();
    let syndicate = s.seat(Syndicate);
    s.human("terror");
    s.human("transfer");
    s.human("ask:3:2");
    let sent = s.choose_and_wait(&syndicate, "wait");
    s.pass(60);
    assert!(s.answer(sent).is_none());
    let reopened = s.applied(&syndicate, "reopen");
    assert_eq!(reopened["view"]["decision"]["yours"], true);
    assert!(s.answer(sent).is_none(), "its own answer told it");
    // That wait cannot tell it the decision it was told, so it does not hide a silence.
    assert!(s.host.waits(Syndicate));
    s.pass(120);
    assert_eq!(s.state(Syndicate), SeatState::Silent { minutes: 2 });
    // Held while the table moves, and set aside when it is applied.
    s.room.settled = false;
    assert_eq!(s.choose(&syndicate, "wait")["status"], "held");
    s.room.settled = true;
    s.poll();
    s.pass(60);
    assert!(s.answer(sent).is_none());
    // A request set aside by someone else is a new session's to be told of.
    s.ask(json!({"op":"leave","player":syndicate}));
    let next = s.ask(json!({"op":"sit","key":seated::key(Syndicate)}));
    let waiting = s.wait(next["player"].as_str().unwrap());
    assert_eq!(s.answer(waiting).unwrap()["status"], "decision");
}

/// During the free Rally that Directorio's Event grants 26July both execute (R 3.1.2, #737):
/// each player's view says so, Directorio plays its own side choices while 26July decides,
/// and neither can play the other's. Nobody is called for a choice that may be left alone.
#[test]
fn both_agents_are_told_that_they_may_act_during_the_free_rally() {
    let mut s = Sitting::new();
    let m26 = s.seat(M26);
    let directorio = s.seat(Directorio);
    s.applied(&m26, "pass");
    s.applied(&directorio, "event:unshaded");
    let sent = s.choose_and_wait(&directorio, "rally:beneficiary:26july");
    s.pass(60);
    assert!(s.answer(sent).is_none(), "a side choice wakes nobody");

    let both = "While 26July Rallies, 26July and Directorio may each transfer Resources or remove their own pieces (R 1.4.1, 1.5.1).";
    let note = |view: &Value| view["decision"]["note"].as_str().unwrap().to_owned();
    let deciding = s.observe(&m26);
    assert_eq!(deciding["decision"]["yours"], true);
    assert_eq!(
        note(&deciding),
        format!("You decide: make one of your supported choices. {both}")
    );
    assert!(actions(&deciding).contains(&"remove".to_owned()));
    assert!(
        !actions(&deciding)
            .iter()
            .any(|a| a.starts_with("executor:"))
    );
    let beside = s.observe(&directorio);
    assert_eq!(beside["decision"]["yours"], false);
    assert_eq!(
        note(&beside),
        format!(
            "26July decides its free Rally. You are executing the Event meanwhile, so you may make one of your choices below first, or none: nothing waits for them, and they end with the Rally. {both}"
        )
    );
    assert_eq!(actions(&beside), ["executor:transfer", "executor:remove"]);

    s.applied(&directorio, "executor:remove");
    let resumes = "26July’s free Rally remains open during this decision.";
    let own = s.observe(&directorio);
    assert_eq!(own["decision"]["yours"], true);
    assert!(note(&own).ends_with(resumes), "{}", note(&own));
    let waiting = s.observe(&m26);
    assert_eq!(waiting["decision"]["yours"], false);
    assert_eq!(note(&waiting), format!("Directorio decides. {resumes}"));
    assert_eq!(actions(&waiting), [""; 0]);
    s.applied(&directorio, "remove:havana:underground:1");
    s.applied(&directorio, "done-removal");
    assert_eq!(s.room.session.observe().owner, M26);
    s.applied(&m26, "rally:sierra-maestra:place:4");
    assert_eq!(actions(&s.observe(&directorio)), [""; 0]);
}
/// 26July keeps its withdrawal while another giver decides (local policy, #58): it sees
/// it, may submit it, and is not woken for it.
#[test]
fn an_agent_26july_asks_the_human_and_another_seat_and_may_withdraw() {
    let mut s = Sitting::new();
    let m26 = s.seat(M26);
    s.applied(&m26, "terror");
    s.applied(&m26, "transfer");
    let sent = s.choose_and_wait(&m26, "ask:0:3");
    assert_eq!(s.room.session.observe().owner, Government);
    s.pass(60);
    assert!(s.answer(sent).is_none(), "a withdrawal wakes nobody");
    assert_eq!(s.state(M26), SeatState::AtTable);
    let view = s.observe(&m26);
    assert_eq!(view["decision"]["yours"], false);
    assert_eq!(actions(&view), ["back-to-choice"]);
    assert!(
        view["decision"]["note"]
            .as_str()
            .unwrap()
            .contains("stay offered")
    );
    // The human gives 2 of Government's 6.
    s.human("authorize:2");
    let told = s.answer(sent).unwrap();
    assert_eq!(told["status"], "decision");
    assert_eq!(told["choice"]["status"], "applied");
    assert_eq!(told["view"]["state"]["resources"], json!([4, 2, 5, 15]));
    // Another seat decides the next, and 26July withdraws from it.
    let syndicate = s.seat(Syndicate);
    let waiting = s.wait(&syndicate);
    s.applied(&m26, "terror:oriente:opposition");
    s.applied(&m26, "transfer");
    s.applied(&m26, "ask:3:5");
    assert_eq!(s.answer(waiting).unwrap()["status"], "decision");
    s.applied(&m26, "withdraw-request");
    assert_eq!(s.room.session.observe().transfer, None);
    assert_eq!(s.room.session.observe().resources, [4, 1, 5, 15]);
    let request = s.choice(&syndicate, "authorize:5");
    s.refused(request);

    // The human's withdrawal stays his while an agent gives.
    let mut s = Sitting::new();
    let syndicate = s.seat(Syndicate);
    s.human("terror");
    s.human("transfer");
    s.human("ask:3:5");
    s.room.settled = false;
    assert_eq!(s.choose(&syndicate, "authorize:5")["status"], "held");
    s.human("back-to-choice");
    s.room.settled = true;
    let seen = s.ask(json!({"op":"observe","player":syndicate}));
    assert_eq!(seen["released"][0]["label"], "Syndicate authorizes 5");
    assert_eq!(s.room.session.observe().resources, [6, 0, 5, 15]);
}

/// R 2.3.6, #808: an agent asks the human for Cash to Launder with and is told what comes of it,
/// and an agent is asked by the human, agrees and declines. Each side is offered its own part, and
/// the faction that asks is not asked anything again while the owner decides.
#[test]
fn a_person_and_an_agent_each_ask_for_cash_and_answer() {
    // Agent 26July asks human Directorio.
    let mut s = Sitting::starting(super::launder_requests::directorio_has_the_cash());
    let m26 = s.seat(M26);
    s.applied(&m26, "rally");
    s.applied(&m26, "paid-rally:oriente:place:1");
    s.applied(&m26, "launder");
    let sent = s.choose_and_wait(&m26, "launder:ask:directorio");
    assert_eq!(s.room.session.observe().owner, Directorio);
    s.pass(60);
    assert!(s.answer(sent).is_none(), "a withdrawal wakes nobody");
    let view = s.observe(&m26);
    assert_eq!(view["decision"]["yours"], false);
    assert_eq!(actions(&view), ["withdraw-request"]);
    let note = view["decision"]["note"].as_str().unwrap();
    assert!(note.contains("Directorio decides"), "{note}");
    assert!(note.contains("You may withdraw"), "{note}");
    // The human agrees with one of two markers, and 26July chooses its free Operation.
    s.human("launder:cash:las-villas:directorio:underground:1");
    let told = s.answer(sent).unwrap();
    assert_eq!(told["status"], "decision");
    assert_eq!(told["choice"]["status"], "applied");
    assert!(actions(&told["view"]).contains(&"march".into()));

    // The same, and the human declines. The agent asks again after its next payment, and this time
    // it withdraws the request.
    let mut s = Sitting::starting(super::launder_requests::directorio_has_the_cash());
    let m26 = s.seat(M26);
    for action in ["rally", "paid-rally:oriente:place:1", "launder"] {
        s.applied(&m26, action);
    }
    let sent = s.choose_and_wait(&m26, "launder:ask:directorio");
    s.human("launder:decline");
    let told = s.answer(sent).unwrap();
    assert_eq!(told["status"], "decision");
    let choices = told["view"]["choices"].as_array().unwrap();
    let named = |c: &&Value| c["id"].as_str().unwrap().ends_with(":launder");
    let launder = choices.iter().find(named).unwrap();
    assert_eq!(launder["supported"], false, "{launder}");
    s.applied(&m26, "paid-rally:camaguey-province:place:1");
    s.applied(&m26, "launder");
    s.applied(&m26, "launder:ask:directorio");
    assert_eq!(s.room.session.observe().owner, Directorio);
    let held = s.room.session.observe().cash_available;
    s.applied(&m26, "withdraw-request");
    assert_eq!(s.room.session.observe().owner, M26);
    assert_eq!(s.room.session.observe().cash_available, held);

    // Human 26July asks agent Directorio.
    let mut s = Sitting::starting(super::launder_requests::directorio_has_the_cash());
    let directorio = s.seat(Directorio);
    let waiting = s.wait(&directorio);
    for action in ["rally", "paid-rally:oriente:place:1", "launder"] {
        s.human(action);
    }
    assert!(s.answer(waiting).is_none(), "nothing is asked yet");
    s.human("launder:ask:directorio");
    let told = s.answer(waiting).unwrap();
    assert_eq!(told["status"], "decision");
    let view = &told["view"];
    assert_eq!(view["decision"]["yours"], true);
    let note = view["decision"]["note"].as_str().unwrap();
    assert!(note.contains("26July asks you to spend 1"), "{note}");
    let own = |view: &Value| -> Vec<String> {
        let all = actions(view).into_iter();
        all.filter(|action| !action.starts_with("cash-transfer:"))
            .collect()
    };
    assert_eq!(
        own(view),
        [
            "launder:cash:las-villas:directorio:underground:1",
            "launder:cash:camaguey-province:directorio:underground:1",
            "launder:decline",
        ]
    );
    let withdrawal = s.choice(&directorio, "withdraw-request");
    s.refused(withdrawal);
    s.applied(&directorio, "launder:decline");
    assert_eq!(own(&s.observe(&directorio)), [""; 0]);
    let table = s.room.session.observe();
    assert_eq!(table.owner, M26);
    // The human cannot ask it the same thing again on this decision.
    let asks = |s: &Sitting| {
        let choices = s.room.session.observe().choices.into_iter();
        let mut open = choices.filter(|c| c.supported);
        open.any(|c| c.action() == "launder" || c.action().starts_with("launder:ask:"))
    };
    assert!(!asks(&s));
    // After the next payment it can, and this time Directorio agrees.
    s.human("paid-rally:camaguey-province:place:1");
    s.human("launder");
    s.human("launder:ask:directorio");
    s.applied(
        &directorio,
        "launder:cash:camaguey-province:directorio:underground:1",
    );
    s.human("march");
    assert_eq!(s.room.session.observe().cash_available, 1);
}

/// The seat is offered what the table offers, each choice playable or refused alike.
fn same_choices_as_the_table(s: &mut Sitting, player: &str, after: &str) {
    let table: Vec<_> = s
        .room
        .session
        .observe()
        .choices
        .iter()
        .map(|c| (c.id.clone(), c.supported))
        .collect();
    let seat: Vec<_> = s.observe(player)["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["id"].as_str().unwrap().to_owned(),
                c["supported"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(seat, table, "{after}");
}

/// Syndicate's seat plays Bribe inside Rally with the table's own choices (#559), and the
/// seats of the factions whose pieces it affected see what happened to them.
#[test]
fn syndicate_s_seat_plays_bribe_and_the_affected_factions_see_it() {
    for (picks, seat, others_line) in [
        (
            [
                "bribe:remove:santiago:troops",
                "bribe:remove:santiago:troops",
            ],
            Government,
            &["Government: 2 Troops return to Available Forces."][..],
        ),
        (
            [
                "bribe:remove:santiago:26july-underground",
                "bribe:flip:santiago:26july-underground",
            ],
            M26,
            &[
                "26July: 1 Underground Guerrilla returns to Available Forces.",
                "26July: 1 Guerrilla turns Underground → Active.",
            ],
        ),
        (
            [
                "bribe:remove:havana:directorio-underground",
                "bribe:flip:havana:directorio-underground",
            ],
            Directorio,
            &[
                "Directorio: 1 Underground Guerrilla returns to Available Forces.",
                "Directorio: 1 Guerrilla turns Underground → Active.",
            ],
        ),
    ] {
        let mut s = Sitting::new();
        for action in ["pass", "directorio:pass", "government:pass"] {
            s.human(action);
        }
        let syndicate = s.seat(Syndicate);
        let affected = s.seat(seat);
        for action in ["syndicate:rally", "paid-rally:havana:place:1", "bribe"]
            .into_iter()
            .chain(picks)
        {
            s.applied(&syndicate, action);
            same_choices_as_the_table(&mut s, &syndicate, action);
        }
        // The affected faction's seat cannot commit it.
        let wrong = s.choice(&affected, "bribe:commit");
        s.refused(wrong);
        s.applied(&syndicate, "bribe:commit");
        s.applied(&syndicate, "paid-rally:finish");
        let told = s.observe(&affected).to_string();
        for line in ["Syndicate pays 3 Resources, 14 → 11."]
            .iter()
            .chain(others_line)
        {
            assert!(told.contains(line), "{seat:?}: {line}");
        }
    }
}

/// #845: Syndicate's seat reads why Bribe does not split two enemy factions that each have
/// another Guerrilla there, and how to go on, is refused if it submits the second one, and
/// commits with the first alone. So does one cube of several.
#[test]
fn syndicate_s_seat_is_refused_a_split_bribe_and_commits_one_piece() {
    let guerrilla = |faction, state, count| (faction, Kind::Guerrilla, state, count);
    for (pick, splits) in [
        ("remove:las-villas:26july-underground", true),
        ("flip:las-villas:26july-underground", true),
        ("flip:las-villas:26july-active", true),
        ("remove:las-villas:troops", false),
    ] {
        // Card 40, Ambassador Smith, prints Syndicate first.
        let start = board(
            &[40, 5],
            &[(
                "las-villas",
                0,
                &[
                    (Government, Kind::Troops, State::Ordinary, 2),
                    guerrilla(M26, State::Underground, 2),
                    guerrilla(M26, State::Active, 1),
                    guerrilla(Directorio, State::Underground, 2),
                ],
            )],
        );
        let mut s = Sitting::starting(start);
        let syndicate = s.seat(Syndicate);
        for action in ["syndicate:rally", "bribe", &format!("bribe:{pick}")] {
            s.applied(&syndicate, action);
            same_choices_as_the_table(&mut s, &syndicate, action);
        }
        for effect in ["remove", "flip"].iter().filter(|_| splits) {
            let second = format!("bribe:{effect}:las-villas:directorio-underground");
            let request = s.choice(&syndicate, &second);
            let view = s.observe(&syndicate);
            let choices = view["choices"].as_array().unwrap();
            let row = choices.iter().find(|c| c["id"] == request["id"]).unwrap();
            assert_eq!(row["supported"], false, "{row}");
            assert_eq!(row["remedies"], json!(["Clear Bribe's selection"]), "{row}");
            let why = row["explanation"].as_str().unwrap();
            assert!(
                why.contains("26July and Directorio each have another"),
                "{why}"
            );
            s.refused(request);
        }
        s.applied(&syndicate, "bribe:commit");
        let view = s.room.session.observe();
        assert!(view.bribe.unwrap().committed, "{pick}");
        assert_eq!(view.resources[Syndicate.index()], 12, "{pick}");
    }
}

/// #850: a faction's seat ends its success before the first piece or after one of two, with the
/// table's own choices, whether it rolled or Ambushed.
#[test]
fn directorio_s_seat_stops_an_attack_before_the_first_piece_and_after_one() {
    let hidden = |faction| (faction, Kind::Guerrilla, State::Underground, 2);
    for method in ["attack:roll", "attack:ambush"] {
        for taken in 0..2 {
            // Card 26, Rodríguez Loeches, prints Directorio first.
            let mut start = board(
                &[26, 5],
                &[("las-villas", 0, &[hidden(M26), hidden(Directorio)])],
            );
            // The first roll of this random state is a 1.
            start.random = 19;
            let mut s = Sitting::starting(start);
            let directorio = s.seat(Directorio);
            let mut decisions = vec!["directorio:attack", "attack:las-villas", method];
            decisions.extend(vec!["attack:remove:26july:underground"; taken]);
            decisions.push("attack:remove-no-more");
            for action in decisions {
                s.applied(&directorio, action);
                same_choices_as_the_table(&mut s, &directorio, action);
            }
            let view = s.room.session.observe();
            let there = view.spaces.iter().find(|s| s.id == "las-villas").unwrap();
            let left = there.pieces.iter().filter(|group| group.faction == M26);
            let left: usize = left.map(|group| usize::from(group.count)).sum();
            assert_eq!(left, 2 - taken, "{method}, {taken}");
            s.applied(&directorio, "attack:finish");
        }
    }
}

/// #796: 26July's seat plays a whole Terror with the table's own choices, as 1st Eligible in a
/// Province, a City and an economic center, and as 2nd Eligible in one space. Directorio's seat
/// then sees the results.
#[test]
fn m26_s_seat_plays_terror_as_1st_and_as_2nd_eligible() {
    let hidden = |faction| (faction, Kind::Guerrilla, State::Underground, 1);
    let spaces: [(&str, i8, &[_]); 4] = [
        ("las-villas", 0, &[hidden(M26)]),
        ("santiago", -1, &[hidden(M26)]),
        ("ec-oriente-sierra", 0, &[hidden(M26)]),
        ("havana", 2, &[hidden(Directorio)]),
    ];
    // Operation Fisherman prints 26July first, and Fat Butcher prints Directorio before it.
    let full: &[&str] = &[
        "terror",
        "terror:las-villas:opposition",
        "terror:santiago:neutral",
        "terror:ec-oriente-sierra",
        "terror:finish",
    ];
    let limited: &[&str] = &["terror", "terror:las-villas:opposition", "terror:finish"];
    let directorio_s: &[&str] = &["directorio:terror", "terror:havana", "terror:finish"];
    // The level and Terror markers in Las Villas and Santiago, and whether the center is Sabotaged.
    type Left = ([(i64, u64); 2], bool);
    let after_full: Left = ([(-1, 1), (0, 1)], true);
    let after_limited: Left = ([(-1, 1), (-1, 0)], false);
    for (card, before, decisions, left) in [
        (14, &[][..], full, after_full),
        (29, directorio_s, limited, after_limited),
    ] {
        let mut s = Sitting::starting(board(&[card, 5], &spaces));
        for action in before {
            s.human(action);
        }
        let m26 = s.seat(M26);
        let directorio = s.seat(Directorio);
        for action in decisions {
            same_choices_as_the_table(&mut s, &m26, action);
            s.applied(&m26, action);
        }
        let view = s.observe(&directorio);
        let spaces = view["state"]["spaces"].as_array().unwrap();
        let space = |id: &str| spaces.iter().find(|s| s["id"] == id).unwrap();
        let level = |id: &str| {
            let space = space(id);
            (
                space["support"].as_i64().unwrap(),
                space["terror"].as_u64().unwrap(),
            )
        };
        let seen = ["las-villas", "santiago"].map(level);
        let sabotaged = space("ec-oriente-sierra")["sabotage"] == true;
        assert_eq!((seen, sabotaged), left, "card {card}");
    }
}

/// The same Havana position as the table (#797). 26July can reconsider Government,
/// then roll against Syndicate. The other seat reads the result and the new balances.
#[test]
fn m26_s_seat_kidnaps_from_syndicate_in_havana() {
    let mut s = Sitting::starting(super::kidnap::havana());
    let july = s.seat(M26);
    let syndicate = s.seat(Syndicate);
    for action in [
        "terror",
        "kidnap:havana:government",
        "kidnap:cancel",
        "kidnap:havana:syndicate",
        "kidnap:roll",
    ] {
        same_choices_as_the_table(&mut s, &july, action);
        s.applied(&july, action);
    }
    let view = s.observe(&july);
    assert_eq!(view["state"]["owed_terror"], "havana");
    assert_eq!(view["state"]["resources"], json!([2, 3, 5, 12]));
    s.applied(&july, "terror:havana");
    s.applied(&july, "terror:finish");
    let after = s.observe(&syndicate);
    assert_eq!(after["state"]["resources"], json!([2, 2, 5, 12]));
    let report = after["results"].to_string();
    for fact in [
        "Kidnap in Havana",
        "3 Resources from Syndicate",
        "1 open Casino closes",
    ] {
        assert!(report.contains(fact), "{fact} in {report}");
    }
}

/// Syndicate's seat plays Muscle inside Construct with the table's own choices (#558),
/// and Government's seat then sees where its cubes went, on the map and in the report.
#[test]
fn syndicate_s_seat_plays_muscle_and_government_s_sees_its_cubes_move() {
    let mut s = Sitting::new();
    for action in ["pass", "directorio:pass", "government:pass"] {
        s.human(action);
    }
    let syndicate = s.seat(Syndicate);
    let government = s.seat(Government);
    let police = |view: &Value, space: &str| -> u64 {
        let space = view["state"]["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == space)
            .unwrap();
        space["pieces"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["faction"] == "Government" && p["kind"] == "Police")
            .map(|p| p["count"].as_u64().unwrap())
            .sum()
    };
    let spaces = ["camaguey-city", "santiago", "havana"];
    let before = s.observe(&government);
    assert_eq!(spaces.map(|space| police(&before, space)), [2, 1, 4]);
    for action in [
        "syndicate:construct",
        "construct:havana:place",
        "muscle",
        "muscle:to:havana",
        "muscle:take:camaguey-city:1",
        "muscle:take:santiago:1",
    ] {
        s.applied(&syndicate, action);
        same_choices_as_the_table(&mut s, &syndicate, action);
    }
    // Government's seat cannot commit it.
    let wrong = s.choice(&government, "muscle:commit");
    s.refused(wrong);
    s.applied(&syndicate, "muscle:commit");
    s.applied(&syndicate, "end-construct");
    let after = s.observe(&government);
    assert_eq!(spaces.map(|space| police(&after, space)), [1, 0, 6]);
    let told = after.to_string();
    for line in [
        "Syndicate moved 1 Police from Camagüey City to Havana: Camagüey City 2 → 1.",
        "Syndicate moved 1 Police from Santiago de Cuba to Havana: Santiago de Cuba 1 → 0.",
        "Havana: Government Police 4 → 6.",
    ] {
        assert!(told.contains(line), "{line}");
    }
}

/// #560, #801: Cash that reaches a seat's faction does not wake it, and its view names the
/// Cash, the piece that holds it and the transfers it may make while another faction decides.
/// An agent moves Cash during a human's turn, a human moves Cash during an agent's turn, a
/// stale request is refused without effect, and Syndicate's Finish settles directly without
/// asking separately.
#[test]
fn a_cash_owner_s_seat_and_the_human_transfer_during_each_other_s_turns() {
    let mut s = Sitting::new();
    for action in [
        "pass",
        "directorio:pass",
        "government:pass",
        "syndicate:construct",
        "construct:havana:place",
        "profit",
        "profit:place:havana:directorio:underground",
    ] {
        s.human(action);
    }
    let government = s.seat(Government);
    let directorio = s.seat(Directorio);
    let holders = |view: &Value| -> Vec<(String, String, u64)> {
        let held = view["state"]["cash"].as_array().unwrap().iter();
        held.map(|c| {
            let text = |field: &str| c[field].as_str().unwrap().to_owned();
            (text("owner"), text("kind"), c["cash"].as_u64().unwrap())
        })
        .collect()
    };
    assert_eq!(actions(&s.observe(&directorio)), [""; 0]);
    let asleep = [s.wait(&government), s.wait(&directorio)];

    // Profit gives Directorio the Cash: human Syndicate still decides, so nobody wakes.
    s.human("profit:commit");
    assert_eq!(asleep.map(|wait| s.answer(wait)), [None, None]);
    let view = s.observe(&directorio);
    assert_eq!(view["decision"]["yours"], false);
    assert_eq!(
        holders(&view),
        [("Directorio".into(), "Guerrilla".into(), 1)]
    );
    let to_police = "cash-transfer:havana:directorio:underground:1:to:government:police";
    let to_troops = "cash-transfer:havana:directorio:underground:1:to:government:troops";
    assert_eq!(actions(&view), [to_troops, to_police]);
    assert_eq!(actions(&s.observe(&government)), [""; 0]);
    // Only its owner's seat moves it.
    let wrong = s.choice(&government, to_police);
    s.refused(wrong);

    // Agent Directorio gives Cash to agent Government during human Syndicate's turn.
    let rev_before_transfer = s.room.session.observe().revision;
    s.applied(&directorio, to_police);
    assert_eq!(asleep.map(|wait| s.answer(wait)), [None, None]);
    assert_eq!(actions(&s.observe(&directorio)), [""; 0]);
    // Stale transfer request at the earlier revision is refused without effect.
    let stale_id = format!("{rev_before_transfer}:{to_troops}");
    let before_stale = s.room.session.observe();
    s.refused(json!({
        "op": "choose",
        "player": directorio,
        "revision": rev_before_transfer,
        "id": stale_id,
    }));
    assert_eq!(s.room.session.observe(), before_stale);

    let view = s.observe(&government);
    assert_eq!(view["decision"]["yours"], false);
    assert_eq!(holders(&view), [("Government".into(), "Police".into(), 1)]);
    let back = "cash-transfer:havana:government:police:1:to:directorio:underground";
    let own = "cash-transfer:havana:government:police:1:to:government:troops";
    assert_eq!(actions(&view), [own, back]);

    // Its brief says that it may, and mentions no separate Finish question.
    let brief = json!(Brief::of(&s.room.session.observe(), Government)).to_string();
    let said = "Until the card settles, the owner of Cash may also transfer any number of a holder's markers";
    assert!(brief.contains(said), "{brief}");
    assert!(!brief.contains("asked once"), "{brief}");

    // Hand Syndicate to an agent and take Government back: now the human moves Government's
    // Cash during agent Syndicate's turn, and agent Syndicate's stale Finish is refused.
    let syndicate = s.seat(Syndicate);
    s.take_back(Government);
    let syn_view = s.observe(&syndicate);
    assert_eq!(syn_view["decision"]["yours"], true);
    let stale_rev = syn_view["revision"].as_u64().unwrap();
    // Human moves Government's Cash from Police to Troops while agent Syndicate decides.
    let rev = s.room.session.observe().revision;
    s.room
        .session
        .submit(Government, rev, &format!("{rev}:{own}"))
        .unwrap();
    assert_eq!(s.room.session.observe().owner, Syndicate);
    // Agent Syndicate's stale submission at `stale_rev` is refused without mutating state.
    let before_stale = s.room.session.observe();
    s.refused(json!({
        "op": "choose",
        "player": syndicate,
        "revision": stale_rev,
        "id": format!("{stale_rev}:end-construct"),
    }));
    assert_eq!(s.room.session.observe(), before_stale);
    // Agent Syndicate finishes at the new revision -> settles card 17 directly (#801).
    let settled = s.applied(&syndicate, "end-construct");
    assert_eq!(settled["view"]["decision"]["stands"], "card");
    assert_eq!(
        holders(&settled["view"]),
        [("Government".into(), "Troops".into(), 1)]
    );
    let line = "Havana: 1 Cash goes from Directorio's Guerrilla (Underground) to Government's Police, Government owns it.";
    assert!(settled["view"]["results"].to_string().contains(line));
    assert_eq!(s.room.session.game().observe().current_card, 17);
}

/// #801 (AC 6, AC 7): Partial stacked Cash transfers work across human and agent seats in
/// both directions (agent during human's turn, human during agent's turn), stale requests are
/// refused without effect, and reopening the save restores the exact same open decision.
#[test]
fn partial_cash_transfers_work_between_human_and_agent_and_reopen_same_decision() {
    let mut start = cuba_libre_unfolded::Start {
        current_card: 7,
        draw_deck: vec![45],
        eligible: [false, false, false, true],
        resources: [20; 4],
        ..cuba_libre_unfolded::Start::standard(1)
    };
    let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
    havana.cash.push(cuba_libre_unfolded::CashHolder {
        faction: Government,
        kind: Kind::Police,
        state: State::Ordinary,
        cash: 2,
    });
    let mut s = Sitting::starting(start);
    s.human("syndicate:construct");
    s.human("construct:havana:place");
    let government = s.seat(Government);

    // 1. Agent Government moves 1 of 2 Cash during human Syndicate's open Construct.
    let split = "cash-transfer:havana:government:police:1:to:directorio:underground:amount:1";
    let all = "cash-transfer:havana:government:police:1:to:directorio:underground";
    let rev_before = s.room.session.observe().revision;
    s.applied(&government, split);
    assert_eq!(s.room.session.observe().owner, Syndicate);
    assert_eq!(s.room.session.observe().executing, Some(Syndicate));
    // Stale transfer at the earlier revision is refused without mutating state.
    let snapshot = s.room.session.observe();
    s.refused(json!({
        "op": "choose",
        "player": government,
        "revision": rev_before,
        "id": format!("{rev_before}:{all}"),
    }));
    assert_eq!(s.room.session.observe(), snapshot);

    // 2. Hand Syndicate to an agent, take Government back: human Government moves its remaining
    // 1 Cash during agent Syndicate's open Construct, and agent Syndicate's stale Finish fails.
    let syndicate = s.seat(Syndicate);
    s.take_back(Government);
    let stale_rev = s.observe(&syndicate)["revision"].as_u64().unwrap();
    let rev = s.room.session.observe().revision;
    s.room
        .session
        .submit(
            Government,
            rev,
            &format!("{rev}:cash-transfer:havana:government:police:1:to:government:troops"),
        )
        .unwrap();
    assert_eq!(s.room.session.observe().owner, Syndicate);
    let after_human = s.room.session.observe();
    s.refused(json!({
        "op": "choose",
        "player": syndicate,
        "revision": stale_rev,
        "id": format!("{stale_rev}:end-construct"),
    }));
    assert_eq!(s.room.session.observe(), after_human);

    // 3. Save reopens with the exact same open Construct decision and split Cash holders.
    let reopened = Session::open(&s.room.path, None).unwrap();
    assert_eq!(reopened.observe(), after_human);
    drop(reopened);

    // Agent Syndicate finishes at the new revision cleanly.
    let settled = s.applied(&syndicate, "end-construct");
    assert_eq!(settled["view"]["decision"]["stands"], "card");
}

// --- Recovery -----------------------------------------------------------------------

#[test]
fn a_session_that_lost_its_answer_comes_back_with_its_identity() {
    let mut s = Sitting::at_the_handoff();
    let player = s.seat(Directorio);
    s.applied(&player, "event:shaded");
    // Its answer was lost; the same choice again is refused, with the view it lost.
    let answer =
        s.refused(json!({"op":"choose","player":player,"revision":5,"id":"5:event:shaded"}));
    assert_eq!(answer["view"]["revision"], 6);
    assert_eq!(s.observe(&player)["revision"], 6);
    s.applied(&player, "resolve-shaded");
}

/// A session is given its own faction's brief with its first view, and again, as the match
/// then stands, each time it asks for one: a compacted session need not remember it. No
/// other answer holds one.
#[test]
fn a_session_is_given_its_seat_brief_as_it_looks() {
    let mut s = Sitting::new();
    for faction in Faction::ALL {
        let player = s.seat(faction);
        let looked = s.ask(json!({"op":"observe","player":player}));
        assert_eq!(looked["status"], "observed", "{looked}");
        let brief = Brief::of(&s.room.session.observe(), faction);
        assert_eq!(looked["brief"], serde_json::to_value(&brief).unwrap());
        assert_eq!(looked["brief"]["revision"], looked["view"]["revision"]);
    }

    let mut s = Sitting::new();
    let directorio = s.seat(Directorio);
    let m26 = s.seat(M26);
    for player in [&directorio, &m26] {
        s.observe(player);
    }
    for action in HANDOFF {
        let applied = s.applied(&m26, action);
        assert!(applied.get("brief").is_none(), "{applied}");
    }
    let waited = s.wait(&directorio);
    assert!(s.answer(waited).unwrap().get("brief").is_none());

    // It looks after a compacted context: the brief of now, at 26July's 8 − 15.
    let again = s.ask(json!({"op":"observe","player":directorio}));
    assert_eq!(again["brief"]["faction"], "Directorio");
    assert_eq!(again["brief"]["revision"], 5);
    let rivals = again["brief"]["rivals"].as_array().unwrap();
    let m26 = rivals.iter().find(|r| r["name"] == "26July").unwrap();
    assert_eq!(m26["standing"]["margin"], -7);
    // A stranger is told no brief, nor is a tool server as it takes the seat.
    for player in ["directorio", "the key of Directorio's launch"] {
        let stranger = s.refused(json!({"op":"observe","player":player}));
        assert!(stranger.get("brief").is_none(), "{stranger}");
    }
    let sat = s.ask(json!({"op":"sit","key":seated::key(Directorio)}));
    assert_eq!(sat["status"], "joined");
    assert!(sat.get("brief").is_none(), "{sat}");
}

/// The save the sessions made is, byte for byte, the one the same decisions by hand
/// produce, and it opens by exact replay.
#[test]
fn the_same_decisions_by_hand_write_the_same_save() {
    let mut s = Sitting::new();
    let players: Vec<String> = Faction::ALL.map(|f| s.seat(f)).into();
    let played = [
        (M26, "terror"),
        (M26, "transfer"),
        (M26, "ask:3:1"),
        (Syndicate, "wait"),
        (Syndicate, "reopen"),
        (Syndicate, "authorize:1"),
        (M26, "kidnap"),
        (M26, "kidnap:roll"),
        (M26, "terror:santiago:opposition"),
        (M26, "terror:finish"),
        (Directorio, "event:unshaded"),
        (Directorio, "rally:beneficiary:26july"),
        (M26, "rally:sierra-maestra:place:4"),
    ];
    for (faction, action) in played {
        s.applied(&players[faction.index()], action);
    }
    s.human("advance-card");
    s.applied(&players[Government.index()], "government:assault");
    s.applied(&players[Government.index()], "assault:santiago:26july");
    s.applied(&players[Government.index()], "end-assault");

    let by_hand = s._dir.path().join("by-hand.json");
    let mut session = Session::create_seeded(&by_hand, 5).unwrap();
    for action in decisions(&s.room.path) {
        act(&mut session, &action);
    }
    assert_eq!(
        std::fs::read(&s.room.path).unwrap(),
        std::fs::read(&by_hand).unwrap()
    );
    assert_eq!(
        Session::open(&s.room.path, None).unwrap().game(),
        s.room.session.game()
    );
    assert!(
        !String::from_utf8(std::fs::read(&by_hand).unwrap())
            .unwrap()
            .contains("agent")
    );
}
