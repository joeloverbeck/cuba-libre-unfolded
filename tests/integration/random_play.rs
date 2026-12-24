//! Matches played decision by decision, and the one walker that plays them at random.
//! `reports` reads what each decision's report says over them; `card_17_whole` plays all of
//! *Alberto Bayo* with them.
use crate::longest::{CARD_18, HANDOFF};
use cuba_libre_unfolded::{
    Faction, Game, Observation,
    reports::{Report, Reports},
};
use std::collections::BTreeMap;

/// A match played decision by decision. Its revisions are its decisions' count.
#[derive(Clone)]
pub(super) struct Match {
    pub(super) now: Game,
    /// What was seen before each decision, and now.
    pub(super) seen: Vec<Observation>,
    /// Each decision: the faction that made it and its action.
    pub(super) decisions: Vec<(Faction, String)>,
    pub(super) reports: Reports,
}

impl Match {
    pub(super) fn opening(seed: u64) -> Self {
        Self::at(Game::opening_with_seed(seed))
    }
    pub(super) fn at(game: Game) -> Self {
        Self {
            reports: Reports::new(&game.observe()),
            seen: vec![game.observe()],
            now: game,
            decisions: vec![],
        }
    }
    pub(super) fn played(seed: u64, actions: &[&str]) -> Self {
        let mut played = Self::opening(seed);
        played.play(actions);
        played
    }
    pub(super) fn now(&self) -> &Observation {
        self.seen.last().unwrap()
    }
    pub(super) fn revision(&self) -> u64 {
        self.now().revision
    }
    pub(super) fn play(&mut self, actions: &[&str]) {
        for action in actions {
            let owner = self
                .now()
                .choices
                .iter()
                .find(|c| c.action() == *action)
                .unwrap_or_else(|| {
                    let offered: Vec<_> = self.now().choices.iter().map(|c| c.action()).collect();
                    panic!("{action} is offered among {offered:?}")
                })
                .owner;
            let revision = self.now().revision;
            self.now
                .submit(owner, revision, &format!("{revision}:{action}"))
                .unwrap_or_else(|error| panic!("{action}: {error}"));
            let seen = self.now.observe();
            self.reports.record_decision(&seen, action);
            self.seen.push(seen);
            self.decisions.push((owner, (*action).to_owned()));
        }
    }
    /// The last report of what followed `revision`.
    pub(super) fn last_since(&self, revision: u64) -> Report {
        self.reports.since(revision).pop().expect("A report")
    }
    /// The report of the last action, whole.
    pub(super) fn last(&self) -> Report {
        self.reports.all().pop().expect("A report")
    }
}

/// A deterministic source of picks.
pub(super) struct Picks(pub(super) u64);

impl Picks {
    pub(super) fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % n
    }
}

/// A choice among what the rules offer: first the kind of decision, as `kind` reads it from
/// the action, so that the many amounts of a transfer do not crowd out the rest, and a kind
/// in `rarely` more rarely. Only choices that `keep` keeps; `None` where there is none.
pub(super) fn pick_by_kind(
    view: &Observation,
    picks: &mut Picks,
    kind: impl Fn(&str) -> String,
    keep: impl Fn(&str) -> bool,
    rarely: &[&str],
) -> Option<String> {
    let mut kinds: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for choice in view.choices.iter().filter(|choice| choice.supported) {
        let action = choice.action().to_owned();
        if !keep(&action) {
            continue;
        }
        kinds.entry(kind(&action)).or_default().push(action);
    }
    for ending in rarely {
        if kinds.len() > 1 && picks.below(4) > 0 {
            kinds.remove(*ending);
        }
    }
    if kinds.is_empty() {
        return None;
    }
    let of = picks.below(kinds.len());
    let actions = kinds.into_values().nth(of).unwrap();
    Some(actions[picks.below(actions.len())].clone())
}

/// Plays on from `played` by `pick`, until it picks nothing or for `most` decisions.
/// `at` sees the match after each decision.
pub(super) fn play_on(
    played: &mut Match,
    picks: &mut Picks,
    most: usize,
    pick: impl Fn(&Match, &mut Picks) -> Option<String>,
    mut at: impl FnMut(&Match, &mut Picks),
) {
    for _ in 0..most {
        let Some(action) = pick(played, picks) else {
            break;
        };
        played.play(&[&action]);
        at(played, picks);
    }
}

/// A match played by picks to an end of the build, or for `most` decisions.
/// `at` sees the match after each decision.
pub(super) fn walk(seed: u64, most: usize, at: impl FnMut(&Match, &mut Picks)) {
    let mut picks = Picks(seed);
    let mut played = Match::opening(5 + seed % 12);
    // Most walks start where the later actions are, which a free walk seldom reaches.
    if seed % 4 >= 1 {
        played.play(&HANDOFF);
    }
    if seed % 4 == 3 {
        played.play(&CARD_18);
    }
    let first_word = |action: &str| action.split(':').next().unwrap().to_owned();
    play_on(
        &mut played,
        &mut picks,
        most,
        |played, picks| {
            pick_by_kind(
                played.now(),
                picks,
                first_word,
                |_| true,
                &["pass", "end-terror", "end-assault", "done-removal"],
            )
        },
        at,
    );
}
