//! Cuba Libre's adapter onto the shared save record.
//!
//! `unfolded_record_replacement::save` owns the envelope, its checksum, the write
//! baseline, the unchanged shortcut, validation of the previous record, the
//! regular-file check and recovery into an unused path. This file keeps what a
//! save holds, what identifies it (format and accepted source), its admission by
//! exact replay, the size limit and the wording of Cuba Libre's refusals, a save
//! over its size limit included. Busy and file-system failures keep the shared
//! module's words.
//!
//! A save holds where the match started, deck included, every decision in order, the
//! position they produce, public proclamations and the human's read state. Opening and
//! recovery admit a save by full exact replay from its recorded start
//! ([ADR 0003](../docs/adr/0003-a-save-opens-by-exact-replay.md)) and publication check.
//! During a live session, each decision write checks only the newly accepted action from
//! the last admitted position (requiring the same start, prior history, proclamations,
//! read state and resulting position), proclamation, read-state and unchanged writes
//! validate proclamations and read state while preserving start, decisions and position,
//! and a post-candidate disk check (`.previous` before rotation, or a changed main file)
//! reuses validation only when its full decoded payload matches the previous record
//! established by an earlier successful write in this session. Every unfamiliar disk
//! record still undergoes full exact replay.
use crate::{
    Choice, Faction, Game, Observation, Start, assets,
    faction_seats::Stands,
    reports::{Report, Reports},
};
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    collections::BTreeSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Arc,
};
use unfolded_record_replacement::{
    previous_path,
    save::{self, Baseline, Format, Identity, Write},
};
/// About 4 MiB, far above a full game; a save at the limit is refused plainly.
const LIMIT: u64 = 4 * 1024 * 1024;
/// The save's shape. It changes whenever what a save holds changes shape.
const FORMAT: &str = "70";
/// Marks a refusal of the recorded start, before replay.
const START: &str = "cuba-start:";
/// Marks a refusal from exact-replay admission.
const REPLAY: &str = "cuba-replay:";

/// Why a decision or publication did not commit. Its words are the refusal's or
/// the save error's own, unchanged.
#[derive(Debug)]
pub enum Submit {
    /// The checked submission was refused.
    Refused(String),
    /// The submission was allowed, and the save could not be written.
    Save(anyhow::Error),
}

impl std::fmt::Display for Submit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(reason) => f.write_str(reason),
            Self::Save(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for Submit {}

/// One public proclamation. A published document spends its faction's allowance
/// for this card, whichever controller holds the faction now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proclamation {
    pub card: u8,
    pub author: Faction,
    pub text: String,
}

impl Proclamation {
    pub const LIMIT: usize = 400;

    pub(crate) fn spent(published: &[Self], card: u8, author: Faction) -> bool {
        published
            .iter()
            .any(|document| document.card == card && document.author == author)
    }

    fn check_length(text: &str) -> Result<(), String> {
        if text.chars().count() <= Self::LIMIT {
            Ok(())
        } else {
            Err(format!(
                "A proclamation may contain at most {} characters.",
                Self::LIMIT
            ))
        }
    }

    fn already_published(card: u8, author: Faction) -> String {
        format!(
            "{} already published a proclamation on card {card}.",
            author.name()
        )
    }
}

/// What a save holds inside the shared record's envelope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    /// Where the match started, deck and random state included.
    start: Start,
    /// Every accepted decision in order, each as its choice's action without the
    /// match revision: `terror:santiago:opposition` for the choice `3:terror:santiago:opposition`.
    decisions: Vec<String>,
    /// The position the decisions produce.
    position: Game,
    /// Public words in publication order, separate from the replayed decisions.
    proclamations: Vec<Proclamation>,
    /// Publication indices the human has acknowledged or authored.
    read_proclamations: BTreeSet<usize>,
}
impl Payload {
    /// A match at `start`, or why the rules do not allow that start.
    fn at(start: Start) -> Result<Self, String> {
        Ok(Self {
            position: start.game()?,
            start,
            decisions: vec![],
            proclamations: vec![],
            read_proclamations: BTreeSet::new(),
        })
    }
    /// Exact replay from `game`, the match at its recorded start: each decision,
    /// submitted at the then-current match revision as the owner of the offered choice,
    /// must be accepted, and the result must equal the saved position.
    fn replay(&self, mut game: Game) -> Result<(), String> {
        #[cfg(test)]
        tests::count_full_replay();
        for (index, decision) in self.decisions.iter().enumerate() {
            apply_checked(&mut game, decision, index + 1, self.decisions.len())?;
        }
        if game != self.position {
            return Err(position_mismatch(self.decisions.len()));
        }
        self.validate_proclamations(&game.cards_since(&self.start))
    }

    /// `turned` is every card that has been current in this match, in play order, which is
    /// the order its proclamations keep, whatever the cards' numbers.
    fn validate_proclamations(&self, mut turned: &[u8]) -> Result<(), String> {
        if self
            .read_proclamations
            .last()
            .is_some_and(|index| *index >= self.proclamations.len())
        {
            return Err("The human's read record names an unpublished proclamation.".to_owned());
        }
        for (index, document) in self.proclamations.iter().enumerate() {
            let Some(on) = turned.iter().position(|&card| card == document.card) else {
                return Err(format!(
                    "Proclamation {} names a card outside publication order: {}.",
                    index + 1,
                    document.card
                ));
            };
            turned = &turned[on..];
            if Proclamation::spent(&self.proclamations[..index], document.card, document.author) {
                return Err(Proclamation::already_published(
                    document.card,
                    document.author,
                ));
            }
            Proclamation::check_length(&document.text)?;
        }
        Ok(())
    }
}

fn apply_checked(
    game: &mut Game,
    decision: &str,
    number: usize,
    total: usize,
) -> Result<(), String> {
    #[cfg(test)]
    tests::count_decision();
    game.apply(decision).map_err(|refusal| {
        format!("its decision {number} of {total}, {decision}, is refused: {refusal}")
    })
}

fn position_mismatch(count: usize) -> String {
    match count {
        1 => "its 1 decision does not reproduce its position".to_owned(),
        count => format!("its {count} decisions do not reproduce its position"),
    }
}

struct Cuba;
impl Cuba {
    /// The one identity this build writes and accepts. Art is admitted at launch,
    /// before any save opens, and is not part of it.
    fn accepted() -> Identity {
        [("format", FORMAT), ("source", assets::SOURCE)]
            .into_iter()
            .collect()
    }
}
impl Format for Cuba {
    type Payload = Payload;
    const LIMIT: u64 = LIMIT;
    fn identity(&self, _: &Payload) -> Identity {
        Self::accepted()
    }
    fn accepts(&self, identity: &Identity) -> bool {
        *identity == Self::accepted()
    }
    // Marked, so a refusal can tell a start that the rules forbid and exact-replay
    // admission from a payload that does not decode; `words` removes the mark.
    fn validate(&self, payload: &Payload) -> Result<(), String> {
        let game = payload
            .start
            .game()
            .map_err(|detail| format!("{START}{detail}"))?;
        payload
            .replay(game)
            .map_err(|detail| format!("{REPLAY}{detail}"))
    }
}

/// What a live session write expects its candidate payload to change relative to
/// the session's last admitted payload.
enum Expected<'a> {
    /// One accepted decision appended to the admitted history, with start,
    /// proclamations and read markers unchanged.
    Decision { action: &'a str },
    /// Same start, decisions and position as admitted; only proclamations or read
    /// markers may change (or nothing, for an unchanged save).
    SamePosition,
}

/// Write-time [`Format`] for a live [`Session`].
///
/// The first `validate` call inside `save::write` checks the candidate being encoded
/// against `admitted` and `expected`. Any subsequent `validate` call in the same write
/// checks a disk record (`.previous` before rotation, or a changed main file): it skips
/// full replay only when the entire decoded payload equals `known_previous` established
/// by an earlier successful rotation in this session, and runs full exact replay via
/// [`Cuba`] otherwise.
struct SessionFormat<'a> {
    admitted: &'a Payload,
    known_previous: Option<&'a Payload>,
    expected: Expected<'a>,
    candidate_checked: Cell<bool>,
}

impl SessionFormat<'_> {
    fn validate_candidate(&self, payload: &Payload) -> Result<(), String> {
        if payload.start != self.admitted.start {
            return Err(format!("{START}the candidate changes the recorded start"));
        }
        match self.expected {
            Expected::Decision { action } => {
                let prefix = self.admitted.decisions.len();
                if payload.decisions.len() != prefix + 1
                    || payload.decisions[..prefix] != self.admitted.decisions[..]
                    || payload.decisions[prefix] != action
                {
                    return Err(format!(
                        "{REPLAY}the candidate does not continue the admitted decisions with {action}"
                    ));
                }
                if payload.proclamations != self.admitted.proclamations
                    || payload.read_proclamations != self.admitted.read_proclamations
                {
                    return Err(format!(
                        "{REPLAY}a decision write cannot alter proclamations or read state"
                    ));
                }
                let mut game = self.admitted.position.clone();
                apply_checked(
                    &mut game,
                    action,
                    payload.decisions.len(),
                    payload.decisions.len(),
                )
                .map_err(|detail| format!("{REPLAY}{detail}"))?;
                if game != payload.position {
                    return Err(format!(
                        "{REPLAY}{}",
                        position_mismatch(payload.decisions.len())
                    ));
                }
                payload
                    .validate_proclamations(&game.cards_since(&payload.start))
                    .map_err(|detail| format!("{REPLAY}{detail}"))
            }
            Expected::SamePosition => {
                if payload.decisions != self.admitted.decisions
                    || payload.position != self.admitted.position
                {
                    return Err(format!(
                        "{REPLAY}a proclamation or read-state write cannot alter decisions or position"
                    ));
                }
                payload
                    .validate_proclamations(&payload.position.cards_since(&payload.start))
                    .map_err(|detail| format!("{REPLAY}{detail}"))
            }
        }
    }
}

impl Format for SessionFormat<'_> {
    type Payload = Payload;
    const LIMIT: u64 = LIMIT;
    fn identity(&self, _: &Payload) -> Identity {
        Cuba::accepted()
    }
    fn accepts(&self, identity: &Identity) -> bool {
        *identity == Cuba::accepted()
    }
    fn validate(&self, payload: &Payload) -> Result<(), String> {
        if !self.candidate_checked.replace(true) {
            return self.validate_candidate(payload);
        }
        if self.known_previous == Some(payload) {
            return Ok(());
        }
        Cuba.validate(payload)
    }
}

/// What the player was doing when a save was refused, for its wording.
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Recover,
    Continue,
}

/// A save this build cannot continue: another build wrote it.
fn another_build(detail: &str) -> anyhow::Error {
    anyhow!(
        "Another build wrote this save ({detail}), and development builds promise no save compatibility. Every file was left unchanged. Start a match under an unused save name."
    )
}

/// A save whose recorded start breaks the rules or lies past what this build plays.
fn forbidden_start(reason: &str) -> anyhow::Error {
    anyhow!(
        "This save's starting position cannot be played. {reason} Every file was left unchanged. Write a new save from a corrected start, or start a match under an unused save name."
    )
}

fn words(error: save::Error, action: Action) -> anyhow::Error {
    match error {
        save::Error::Unsupported(Some(recorded)) => another_build(&match recorded.get("format") {
            Some(format) if format != FORMAT => {
                format!("in format {format}; this build reads format {FORMAT}")
            }
            Some(_) if recorded.get("source") != Some(assets::SOURCE) => {
                "for another rules source".to_owned()
            }
            _ => format!("with identity {recorded}"),
        }),
        save::Error::Unsupported(None) => another_build("before the shared save record"),
        save::Error::Malformed(detail) => {
            anyhow::Error::msg(detail).context("Malformed save; original file preserved")
        }
        save::Error::Checksum => anyhow!("Save checksum mismatch; original file preserved"),
        save::Error::TooLarge => anyhow!("Save exceeds its size limit; original file preserved"),
        // A record with the identity accepted and the checksum intact: its recorded
        // decisions do not replay to its position, or its payload does not decode
        // in this build's shape, whether a field of the save or of its position is
        // missing, unknown or of another type; so another build wrote it. On load
        // it is the save; on a write it is the kept `.previous`, or a save another
        // session replaced, and these words do not tell which.
        save::Error::Unreproducible(detail) => {
            if let Some(reason) = detail.strip_prefix(START) {
                forbidden_start(reason)
            } else if let Some(detail) = detail.strip_prefix(REPLAY) {
                another_build(detail)
            } else {
                another_build(&format!("the save is not in this build's shape: {detail}"))
            }
        }
        // Before a write: this build's own candidate failed its check.
        save::Error::Invalid(detail) => match detail
            .strip_prefix(REPLAY)
            .or_else(|| detail.strip_prefix(START))
        {
            Some(detail) => anyhow!(detail.to_owned()),
            None => anyhow::Error::msg(detail).context("Malformed save; original file preserved"),
        },
        save::Error::NotRegularFile => {
            anyhow!("Save must be a regular file, not a symlink or directory")
        }
        save::Error::Stale => anyhow!("Save changed in another session; reload before continuing"),
        save::Error::Missing => {
            anyhow!("Save disappeared; refusing to overwrite an unobserved baseline")
        }
        save::Error::Occupied | save::Error::SameRecord if action == Action::Recover => {
            anyhow!("Recovery requires an unused destination; neither record was changed")
        }
        save::Error::Orphaned if action == Action::Recover => {
            anyhow!("Destination changed before creation")
        }
        save::Error::Occupied => anyhow!("Destination changed before creation"),
        save::Error::Orphaned => anyhow!(
            "Main save is missing but recovery history exists; recover explicitly to an unused path"
        ),
        other => anyhow!(other),
    }
}

/// Selects the launcher's save path without opening a session or creating files.
/// Its implicit names are stable across restarts and skip saves this build cannot
/// replay. An explicit path is checked as requested.
pub fn play_save_path(
    directory: &Path,
    explicit: Option<&Path>,
    mut report_skipped: impl FnMut(&Path, anyhow::Error),
) -> Result<PathBuf> {
    if let Some(path) = explicit {
        check_play_slot(path).map_err(|error| play_save_refusal(path, error))?;
        return Ok(path.to_owned());
    }

    let slots = std::iter::once(directory.join("task.json"))
        .chain((2_u64..).map(|number| directory.join(format!("task-{number}.json"))));
    for (index, path) in slots.enumerate() {
        let Err(error) = check_play_slot(&path) else {
            return Ok(path);
        };
        let skip = match error {
            save::Error::Unsupported(_) | save::Error::Unreproducible(_) => true,
            // Once the incompatible primary has been skipped, a proven occupied
            // numbered path can be preserved and the next name tried.
            save::Error::Orphaned
            | save::Error::Malformed(_)
            | save::Error::Checksum
            | save::Error::TooLarge
            | save::Error::NotRegularFile => index > 0,
            _ => false,
        };
        if !skip {
            return Err(play_save_refusal(&path, error));
        }
        report_skipped(&path, words(error, Action::Continue));
    }
    unreachable!("the implicit save name sequence has no end")
}

fn check_play_slot(path: &Path) -> std::result::Result<(), save::Error> {
    if save::load(&Cuba, path)?.is_some() {
        return Ok(());
    }
    match fs::symlink_metadata(previous_path(path)) {
        Ok(_) => Err(save::Error::Orphaned),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn play_save_refusal(path: &Path, error: save::Error) -> anyhow::Error {
    words(error, Action::Continue).context(format!(
        "Cannot use {}. To choose a different save, run scripts/play --save FILE",
        path.display()
    ))
}

/// The save session: the match's save on disk and its payload in memory. It keeps
/// the decision list beside the position and adds each accepted decision; the
/// rules state carries no history of its own.
pub struct Session {
    path: PathBuf,
    baseline: Baseline,
    payload: Payload,
    /// The `.previous` payload established by the last successful replacement in this
    /// session. Absent on open, creation or recovery until this session rotates a save.
    known_previous: Option<Payload>,
    /// What the decisions did (#207). In no save: an opened one's follow from its own.
    reports: Reports,
    /// The current position's observation. In play this is the view reports read on
    /// replay or commit. A test fixture also refreshes it after editing the position.
    observation: Arc<Observation>,
    /// A source-derived rule fixture: a position for a rule case the played routes do
    /// not set up, edited in memory from a played one. It is never written, so no save
    /// holds it.
    #[cfg(test)]
    fixture: bool,
}
impl Session {
    /// Opens the save at `path`, recovers `recover_from`'s previous record into it,
    /// or creates a new save of the standard set-up, shuffled and seeded once from OS
    /// entropy (R 2.1). Native callers invoke this only after art decoding and render
    /// admission.
    pub fn open(path: &Path, recover_from: Option<&Path>) -> Result<Self> {
        if let Some(source) = recover_from {
            let (payload, baseline) =
                save::recover(&Cuba, source, path, |_| Ok::<_, save::Error>(()))
                    .map_err(|error| words(error, Action::Recover))?;
            return Ok(Self::new(path, baseline, payload));
        }
        match save::load(&Cuba, path).map_err(|error| words(error, Action::Continue))? {
            Some((payload, baseline)) => Ok(Self::new(path, baseline, payload)),
            // Draw OS entropy once. Reopening any existing save never reseeds it.
            None => Self::create_from(path, Start::standard(unfolded_random::fresh_seed()?)),
        }
    }
    /// A seed whose first Kidnap roll is 1, which leaves 26July the fewest Resources.
    pub const KIDNAP_ROLLS_1: u64 = 19;
    /// Creates a new save at `path` of the prepared card 17 position with `seed`, at
    /// 26July's action choice. A file or recovery history already there is refused. That
    /// position is for tests and verification runs, and the app never opens a game on it.
    pub fn create_seeded(path: &Path, seed: u64) -> Result<Self> {
        Self::create_from(path, Start::prepared(seed))
    }
    /// Creates a new save at `path` whose match starts at `start`, which the save records.
    /// A start that the rules do not allow is refused and nothing is written, as is a
    /// path where a file or recovery history already is.
    pub fn create_from(path: &Path, start: Start) -> Result<Self> {
        let payload = Payload::at(start).map_err(|reason| anyhow!(reason))?;
        let mut baseline = Baseline::default();
        save::write(&Cuba, path, &mut baseline, &payload, Write::Create)
            .map_err(|error| words(error, Action::Continue))?;
        Ok(Self::new(path, baseline, payload))
    }
    fn new(path: &Path, baseline: Baseline, payload: Payload) -> Self {
        let started = payload
            .start
            .game()
            .expect("a session's start was admitted with its save");
        let (reports, observation) = Reports::replayed(started, &payload.decisions);
        Self {
            path: path.to_path_buf(),
            baseline,
            reports,
            observation: Arc::new(observation),
            payload,
            known_previous: None,
            #[cfg(test)]
            fixture: false,
        }
    }
    /// Makes this session a rule fixture (#301): `edit` prepares the position in memory
    /// and the revision moves on, so a table drawing it observes a new position. Later
    /// decisions apply to the fixture through the checked submission and are not saved.
    #[cfg(test)]
    pub(crate) fn prepare_rule_fixture(&mut self, edit: impl FnOnce(&mut Game)) {
        edit(&mut self.payload.position);
        self.payload.position.revision += 1;
        self.observation = Arc::new(self.game().observe());
        self.fixture = true;
    }
    pub fn game(&self) -> &Game {
        &self.payload.position
    }
    pub fn observe(&self) -> Observation {
        (*self.observation).clone()
    }
    #[cfg(feature = "tabletop")]
    pub(crate) fn shared_observation(&self) -> Arc<Observation> {
        Arc::clone(&self.observation)
    }
    /// Every faction's public proclamation, in publication order.
    pub fn proclamations(&self) -> &[Proclamation] {
        &self.payload.proclamations
    }
    /// Whether the human has already acknowledged or authored this publication.
    pub fn proclamation_is_read(&self, index: usize) -> bool {
        self.payload.read_proclamations.contains(&index)
    }
    /// Acknowledges a publication for the human. Rereading never replaces a save.
    pub fn read_proclamation(&mut self, index: usize) -> Result<()> {
        if index >= self.proclamations().len() {
            return Err(anyhow!("No proclamation at that index."));
        }
        if self.proclamation_is_read(index) {
            return Ok(());
        }
        let mut candidate = self.payload.clone();
        candidate.read_proclamations.insert(index);
        self.commit(candidate, Expected::SamePosition)
    }
    /// A report of each action of the match so far, whole, in order (#207).
    pub fn reports(&self) -> Vec<Report> {
        self.reports.all()
    }
    /// The reports of what followed `revision`, the first of which may continue an action
    /// already reported up to there.
    pub fn reports_since(&self, revision: u64) -> Vec<Report> {
        self.reports.since(revision)
    }
    /// Submits a decision through the checked submission and saves it, with its
    /// place in the decision list, before the changed position is published. A
    /// failure says which it was: the rules refused the decision, or the save could
    /// not be written (#174: the table draws each as its own kind of notice).
    pub fn submit(
        &mut self,
        owner: Faction,
        revision: u64,
        choice: &str,
    ) -> std::result::Result<(), Submit> {
        let mut candidate = self.payload.clone();
        candidate
            .position
            .submit(owner, revision, choice)
            .map_err(Submit::Refused)?;
        // Accepted, so `choice` is an offered choice's id.
        let action = Choice::action_of(choice);
        candidate.decisions.push(action.to_owned());
        self.commit(candidate, Expected::Decision { action })
            .map_err(Submit::Save)?;
        self.observation = Arc::new(self.game().observe());
        self.reports.record_decision(&self.observation, action);
        Ok(())
    }
    /// Publishes on behalf of an author whose controller the table has checked.
    /// The document is visible only after the save succeeds. The game position,
    /// decision revision and reports all continue from the same decision.
    pub fn publish(
        &mut self,
        author: Faction,
        revision: u64,
        card: u8,
        text: &str,
    ) -> std::result::Result<(), Submit> {
        self.publish_with_read_state(author, revision, card, text, false)
    }
    /// Publishes the human controller's own words as already read in the same save.
    pub fn publish_as_human(
        &mut self,
        author: Faction,
        revision: u64,
        card: u8,
        text: &str,
    ) -> std::result::Result<(), Submit> {
        self.publish_with_read_state(author, revision, card, text, true)
    }
    fn publish_with_read_state(
        &mut self,
        author: Faction,
        revision: u64,
        card: u8,
        text: &str,
        read: bool,
    ) -> std::result::Result<(), Submit> {
        let game = self.game();
        if revision != game.revision || card != game.current_card() {
            return Err(Submit::Refused(
                "Stale proclamation view. Use the current revision and card.".into(),
            ));
        }
        let seen = &self.observation;
        if !Stands::among(&seen.choices, seen.ended).permits_proclamation(seen.card_complete()) {
            return Err(Submit::Refused(
                "The current card is closed to proclamations.".into(),
            ));
        }
        if Proclamation::spent(self.proclamations(), card, author) {
            return Err(Submit::Refused(Proclamation::already_published(
                card, author,
            )));
        }
        Proclamation::check_length(text).map_err(Submit::Refused)?;
        let mut candidate = self.payload.clone();
        if read {
            candidate
                .read_proclamations
                .insert(candidate.proclamations.len());
        }
        candidate.proclamations.push(Proclamation {
            author,
            card,
            text: text.to_owned(),
        });
        self.commit(candidate, Expected::SamePosition)
            .map_err(Submit::Save)
    }
    pub fn save(&mut self) -> Result<()> {
        #[cfg(test)]
        if self.fixture {
            return Ok(());
        }
        self.write_record(None, Expected::SamePosition)
    }
    fn commit(&mut self, candidate: Payload, expected: Expected<'_>) -> Result<()> {
        #[cfg(test)]
        if self.fixture {
            self.payload = candidate;
            return Ok(());
        }
        self.write_record(Some(&candidate), expected)?;
        let previous = std::mem::replace(&mut self.payload, candidate);
        self.known_previous = Some(previous);
        Ok(())
    }
    fn write_record(&mut self, candidate: Option<&Payload>, expected: Expected<'_>) -> Result<()> {
        let format = SessionFormat {
            admitted: &self.payload,
            known_previous: self.known_previous.as_ref(),
            expected,
            candidate_checked: Cell::new(false),
        };
        let target = candidate.unwrap_or(&self.payload);
        save::write(
            &format,
            &self.path,
            &mut self.baseline,
            target,
            Write::Replace,
        )
        .map_err(|error| words(error, Action::Continue))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    struct Counts {
        full_replays: usize,
        decisions: usize,
    }

    thread_local! {
        static VALIDATION_COUNTS: Cell<Counts> = const { Cell::new(Counts { full_replays: 0, decisions: 0 }) };
    }

    pub(super) fn count_full_replay() {
        VALIDATION_COUNTS.with(|counts| {
            let mut value = counts.get();
            value.full_replays += 1;
            counts.set(value);
        });
    }

    pub(super) fn count_decision() {
        VALIDATION_COUNTS.with(|counts| {
            let mut value = counts.get();
            value.decisions += 1;
            counts.set(value);
        });
    }

    fn take_counts() -> Counts {
        VALIDATION_COUNTS.with(|counts| counts.replace(Counts::default()))
    }

    fn act(session: &mut Session, action: &str) {
        let view = session.observe();
        let choice = view
            .choices
            .iter()
            .find(|choice| choice.action() == action)
            .unwrap_or_else(|| panic!("{action} not offered at revision {}", view.revision));
        session
            .submit(choice.owner, view.revision, &choice.id)
            .unwrap_or_else(|error| panic!("{action} failed: {error}"));
    }

    #[test]
    fn ordinary_decisions_and_known_previous_rotation_replay_no_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("match.json");
        let _ = take_counts();

        let mut session = Session::create_seeded(&path, 5).unwrap();
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 1,
                decisions: 0,
            }
        );

        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
        ] {
            act(&mut session, action);
            assert_eq!(
                take_counts(),
                Counts {
                    full_replays: 0,
                    decisions: 1,
                },
                "unexpected replay work while writing {action}"
            );
        }

        let expected = session.observe();
        drop(session);

        let reopened = Session::open(&path, None).unwrap();
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 1,
                decisions: 5,
            }
        );
        assert_eq!(reopened.observe(), expected);
    }

    fn reseal_json(record: &serde_json::Value) -> Vec<u8> {
        let identity = serde_json::from_value(record["identity"].clone()).unwrap();
        save::seal(&identity, &record["payload"])
    }

    fn read_json(path: &Path) -> serde_json::Value {
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    }

    #[test]
    fn proclamations_read_markers_and_unchanged_saves_replay_zero_decisions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("proclamations.json");
        let mut session = Session::create_seeded(&path, 5).unwrap();
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
        ] {
            act(&mut session, action);
        }
        let _ = take_counts();

        session
            .publish(Faction::M26, 4, 17, "Radio Rebelde speaks.")
            .unwrap();
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 0,
                decisions: 0,
            }
        );

        session.read_proclamation(0).unwrap();
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 0,
                decisions: 0,
            }
        );

        let before_reread_previous = fs::read(previous_path(&path)).unwrap();
        session.read_proclamation(0).unwrap();
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 0,
                decisions: 0,
            }
        );
        assert_eq!(
            fs::read(previous_path(&path)).unwrap(),
            before_reread_previous
        );

        session
            .publish_as_human(Faction::Directorio, 4, 17, "The Directorate answers.")
            .unwrap();
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 0,
                decisions: 0,
            }
        );

        let previous_before_save = fs::read(previous_path(&path)).unwrap();
        session.save().unwrap();
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 0,
                decisions: 0,
            }
        );
        assert_eq!(
            fs::read(previous_path(&path)).unwrap(),
            previous_before_save
        );

        // Unchanged `save()` kept `known_previous` intact, so the next decision rotates without full replay.
        act(&mut session, "terror:finish");
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 0,
                decisions: 1,
            }
        );

        let expected = session.observe();
        let expected_proclamations = session.proclamations().to_vec();
        drop(session);

        let reopened = Session::open(&path, None).unwrap();
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 1,
                decisions: 5,
            }
        );
        assert_eq!(reopened.observe(), expected);
        assert_eq!(reopened.proclamations(), expected_proclamations);
        assert!(reopened.proclamation_is_read(0));
        assert!(reopened.proclamation_is_read(1));
    }

    #[test]
    fn reopened_session_replays_unseen_previous_once_then_skips_known_rotation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("reopen.json");
        let mut session = Session::create_seeded(&path, 5).unwrap();
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
        ] {
            act(&mut session, action);
        }
        drop(session);
        let _ = take_counts();

        let mut reopened = Session::open(&path, None).unwrap();
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 1,
                decisions: 5,
            }
        );

        // An unchanged save preserves the unseen `.previous` and checks zero decisions.
        let unseen_previous = fs::read(previous_path(&path)).unwrap();
        reopened.save().unwrap();
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 0,
                decisions: 0,
            }
        );
        assert_eq!(fs::read(previous_path(&path)).unwrap(), unseen_previous);

        // First real write after reopen checks 1 candidate decision + full replay of unseen `.previous` (4 decisions).
        act(&mut reopened, "event:shaded");
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 1,
                decisions: 1 + 4,
            }
        );

        // Second write rotates the payload this session established: zero historical decisions.
        act(&mut reopened, "resolve-shaded");
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 0,
                decisions: 1,
            }
        );

        // Recovery still runs full exact replay on `.previous` (6 decisions).
        let recovered_path = dir.path().join("recovered.json");
        let recovered = Session::open(&recovered_path, Some(&path)).unwrap();
        let counts = take_counts();
        assert!(counts.full_replays >= 1, "{counts:?}");
        assert!(counts.decisions >= 6, "{counts:?}");
        assert_eq!(recovered.observe().revision, 6);
    }

    #[test]
    fn failed_writes_confer_no_new_trust() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("failed.json");
        let mut session = Session::create_seeded(&path, 5).unwrap();
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
        ] {
            act(&mut session, action);
        }
        drop(session);

        let mut reopened = Session::open(&path, None).unwrap();
        let valid_main = fs::read(&path).unwrap();
        let valid_previous = fs::read(previous_path(&path)).unwrap();
        let published = reopened.observe();
        let _ = take_counts();

        // Fail 1: checksum-valid `.previous` that fails replay blocks rotation.
        let mut forged_prev = read_json(&previous_path(&path));
        forged_prev["payload"]["position"]["resources"][0] = 49.into();
        let forged_prev_bytes = reseal_json(&forged_prev);
        fs::write(previous_path(&path), &forged_prev_bytes).unwrap();

        let err = reopened
            .submit(Faction::M26, 4, "4:terror:finish")
            .unwrap_err()
            .to_string();
        assert!(err.contains("Another build wrote this save"), "{err}");
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 1,
                decisions: 1 + 3,
            }
        );
        assert_eq!(reopened.observe(), published);
        assert_eq!(fs::read(&path).unwrap(), valid_main);
        assert_eq!(fs::read(previous_path(&path)).unwrap(), forged_prev_bytes);

        // Restore valid `.previous`, then fail 2: another process holds the sidecar lock.
        fs::write(previous_path(&path), &valid_previous).unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(unfolded_record_replacement::lock_path(&path))
            .unwrap();
        lock.try_lock().unwrap();
        assert!(reopened.submit(Faction::M26, 4, "4:terror:finish").is_err());
        let _ = take_counts();
        drop(lock);
        assert_eq!(reopened.observe(), published);

        // After both failed writes, `.previous` is still unseen and still gets a full replay.
        act(&mut reopened, "terror:finish");
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 1,
                decisions: 1 + 3,
            }
        );

        // Next write rotates the now-established `.previous` without full replay.
        act(&mut reopened, "event:shaded");
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 0,
                decisions: 1,
            }
        );
    }

    #[test]
    fn tampered_previous_or_changed_main_still_runs_full_replay_and_refuses() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tamper.json");
        let mut session = Session::create_seeded(&path, 5).unwrap();
        for action in ["terror", "kidnap", "kidnap:roll"] {
            act(&mut session, action);
        }
        // `known_previous` is now established at revision 2.
        let main_bytes = fs::read(&path).unwrap();
        let valid_prev_bytes = fs::read(previous_path(&path)).unwrap();
        let valid_prev_json = read_json(&previous_path(&path));
        let published = session.observe();
        let _ = take_counts();

        // Tamper `.previous` at the same revision with a valid checksum across different fields.
        let mut forged_pos = valid_prev_json.clone();
        forged_pos["payload"]["position"]["resources"][0] = 49.into();
        let mut forged_start = valid_prev_json.clone();
        forged_start["payload"]["start"]["resources"][0] = 7.into();
        let mut forged_decision = valid_prev_json.clone();
        forged_decision["payload"]["decisions"][1] = "back-to-choice".into();
        let mut forged_proclamation = valid_prev_json.clone();
        forged_proclamation["payload"]["proclamations"] = serde_json::json!([{
            "card": 18,
            "author": "M26",
            "text": "Future card."
        }]);
        let mut forged_read = valid_prev_json.clone();
        forged_read["payload"]["read_proclamations"] = serde_json::json!([0]);

        for (label, tampered) in [
            ("position", forged_pos),
            ("start", forged_start),
            ("decision", forged_decision),
            ("proclamation", forged_proclamation),
            ("read_proclamations", forged_read),
        ] {
            let bytes = reseal_json(&tampered);
            fs::write(previous_path(&path), &bytes).unwrap();
            let err = session
                .submit(Faction::M26, 3, "3:terror:santiago:opposition")
                .unwrap_err()
                .to_string();
            assert!(
                err.contains("Another build wrote this save"),
                "{label}: {err}"
            );
            let counts = take_counts();
            assert_eq!(counts.full_replays, 1, "{label}: {counts:?}");
            assert_eq!(session.observe(), published, "{label}");
            assert_eq!(fs::read(&path).unwrap(), main_bytes, "{label}");
            assert_eq!(fs::read(previous_path(&path)).unwrap(), bytes, "{label}");
        }

        // Restore valid `.previous`. Another session makes the exact same next decision on disk.
        fs::write(previous_path(&path), &valid_prev_bytes).unwrap();
        let mut other = Session::open(&path, None).unwrap();
        act(&mut other, "terror:santiago:opposition");
        let other_main = fs::read(&path).unwrap();
        let _ = take_counts();

        // Even though the changed main equals our candidate, `admit` runs full replay and refuses as stale.
        let stale = session
            .submit(Faction::M26, 3, "3:terror:santiago:opposition")
            .unwrap_err()
            .to_string();
        assert_eq!(
            stale,
            "Save changed in another session; reload before continuing"
        );
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 1,
                decisions: 1 + 4,
            }
        );
        assert_eq!(session.observe(), published);
        assert_eq!(fs::read(&path).unwrap(), other_main);

        // If `main` was replaced with an unreproducible record, full replay reports another build, not stale.
        let mut bad_main = read_json(&path);
        bad_main["payload"]["position"]["resources"][1] = 49.into();
        let bad_main_bytes = reseal_json(&bad_main);
        fs::write(&path, &bad_main_bytes).unwrap();
        let _ = take_counts();

        let err = session
            .submit(Faction::M26, 3, "3:terror:santiago:opposition")
            .unwrap_err()
            .to_string();
        assert!(err.contains("Another build wrote this save"), "{err}");
        assert_eq!(
            take_counts(),
            Counts {
                full_replays: 1,
                decisions: 1 + 4,
            }
        );
        assert_eq!(session.observe(), published);
        assert_eq!(fs::read(&path).unwrap(), bad_main_bytes);
    }

    #[test]
    fn session_format_rejects_mismatched_candidates() {
        let start = Start::prepared(5);
        let mut admitted = Payload::at(start).unwrap();
        admitted.position.apply("terror").unwrap();
        admitted.decisions.push("terror".into());

        let mut next = admitted.clone();
        next.position.apply("kidnap").unwrap();
        next.decisions.push("kidnap".into());

        let check_decision = |candidate: &Payload, action: &str| {
            let format = SessionFormat {
                admitted: &admitted,
                known_previous: None,
                expected: Expected::Decision { action },
                candidate_checked: Cell::new(false),
            };
            format.validate(candidate)
        };
        assert_eq!(check_decision(&next, "kidnap"), Ok(()));

        // Altered start.
        let mut bad = next.clone();
        bad.start.random = 19;
        assert!(check_decision(&bad, "kidnap").is_err());

        // Altered prior history.
        let mut bad = next.clone();
        bad.decisions[0] = "pass".into();
        assert!(check_decision(&bad, "kidnap").is_err());

        // Missing or extra decision.
        assert!(check_decision(&admitted, "kidnap").is_err());
        let mut bad = next.clone();
        bad.decisions.push("kidnap:roll".into());
        assert!(check_decision(&bad, "kidnap").is_err());

        // Different action than expected.
        assert!(check_decision(&next, "transfer").is_err());

        // Altered proclamation or read state on a decision write.
        let mut bad = next.clone();
        bad.proclamations.push(Proclamation {
            card: 17,
            author: Faction::M26,
            text: "Sneaked in.".into(),
        });
        assert!(check_decision(&bad, "kidnap").is_err());
        let mut bad = next.clone();
        bad.read_proclamations.insert(0);
        assert!(check_decision(&bad, "kidnap").is_err());

        // Altered position.
        let mut bad = next.clone();
        bad.position.resources[0] += 1;
        assert!(check_decision(&bad, "kidnap").is_err());

        // Same-position writes preserve start, decisions and position, and validate proclamations/read state.
        let check_same_position = |candidate: &Payload| {
            let format = SessionFormat {
                admitted: &admitted,
                known_previous: None,
                expected: Expected::SamePosition,
                candidate_checked: Cell::new(false),
            };
            format.validate(candidate)
        };
        let mut good_meta = admitted.clone();
        good_meta.proclamations.push(Proclamation {
            card: 17,
            author: Faction::M26,
            text: "Valid notice.".into(),
        });
        good_meta.read_proclamations.insert(0);
        assert_eq!(check_same_position(&good_meta), Ok(()));

        let mut bad = good_meta.clone();
        bad.start.random = 19;
        assert!(check_same_position(&bad).is_err());

        let mut bad = good_meta.clone();
        bad.decisions.push("kidnap".into());
        assert!(check_same_position(&bad).is_err());

        let mut bad = good_meta.clone();
        bad.position.resources[0] += 1;
        assert!(check_same_position(&bad).is_err());

        let mut bad = good_meta.clone();
        bad.read_proclamations.insert(1);
        assert!(check_same_position(&bad).is_err());

        let mut bad = admitted.clone();
        bad.proclamations.push(Proclamation {
            card: 18,
            author: Faction::M26,
            text: "Future card.".into(),
        });
        assert!(check_same_position(&bad).is_err());
    }

    /// Published proclamations keep the order in which their cards were turned up. Cards
    /// 22, 5 and 17, turned in that order, are in order, and by number they are not. No game
    /// of this build turns such an order yet, so the check is asked directly.
    #[test]
    fn proclamations_follow_play_order_and_not_card_numbers() {
        let refusal = |cards: &[u8]| {
            let mut payload = Payload::at(Start::prepared(5)).unwrap();
            payload.proclamations = cards
                .iter()
                .map(|&card| Proclamation {
                    card,
                    author: Faction::M26,
                    text: "Hear us.".into(),
                })
                .collect();
            payload.validate_proclamations(&[22, 5, 17]).err()
        };
        assert_eq!(refusal(&[22, 5, 17]), None);
        assert_eq!(refusal(&[22, 17]), None);
        assert_eq!(
            refusal(&[5, 22]).as_deref(),
            Some("Proclamation 2 names a card outside publication order: 22.")
        );
        // A card that was played before the match began is not one of its cards.
        assert_eq!(
            refusal(&[22, 9]).as_deref(),
            Some("Proclamation 2 names a card outside publication order: 9.")
        );
    }
}
