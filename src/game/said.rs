//! How the rules authority words a choice's explanation and a preview's notes (#508), as
//! data the table reads: no surface recovers a citation, a heading or a sentence from
//! the words. A choice's explanation is composed from its rule and the parts below, so
//! a faction seat's words and the table's never drift.
use serde::{Serialize, Serializer};
use std::fmt;

/// "Havana", "Havana and Oriente", "Havana, Santiago de Cuba and Oriente".
pub(super) fn and_list(parts: &[impl AsRef<str>]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.as_ref().to_owned(),
        [init @ .., last] => {
            let init: Vec<&str> = init.iter().map(AsRef::as_ref).collect();
            format!("{} and {}", init.join(", "), last.as_ref())
        }
    }
}

/// How a choice's explanation opens: with the choice's rule and a colon ("R 3.3.1: pay
/// …"), with the rule and a full stop ("R 3.3.4. Terror already resolved here: …"), or
/// with its own words, which cite rules where they need to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lead {
    #[default]
    Words,
    Colon,
    Stop,
}

/// What one part of an explanation states, for a surface that shows that part alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gist {
    #[default]
    Plain,
    /// What a Kidnap needs in its space: more 26July Guerrillas than Police (R 4.3.3).
    Requirement,
    /// Whether the Terror a Kidnap accompanies is resolved, or guaranteed feasible on
    /// every roll (R 4.1, 4.3.3).
    Guaranteed(bool),
    /// No Guerrilla or cube of the returning faction stays in the space to receive its
    /// Cash (R 4.5.2).
    NoHolderStays,
    /// That Cash blocks the choice and this build cannot play it yet (R 4.5.2).
    CashBlocks,
    /// That Attack takes another piece of the faction it has targeted first (R 3.1).
    TargetedFirst,
    /// What lifts a refusal: when the refused choice becomes possible.
    Until,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Part {
    gist: Gist,
    text: String,
    /// Whether the part starts a new line rather than following a space.
    line: bool,
    /// Whether the explanation cites the choice's rule at the end of this part, before
    /// its closing stop: "Attack targets enemy pieces (R 3.3.3)." A surface headed by
    /// the rule gives the part without it.
    cites: bool,
}

impl Part {
    /// The part's words, citing `rule` where the part does.
    fn said(&self, rule: Option<&str>) -> String {
        match rule.filter(|_| self.cites) {
            None => self.text.clone(),
            Some(rule) => match self.text.char_indices().last() {
                Some((at, stop)) if matches!(stop, '.' | ',' | ':' | ';') => {
                    format!("{} ({rule}){stop}", &self.text[..at])
                }
                _ => format!("{} ({rule})", self.text),
            },
        }
    }
}

/// A choice's explanation as the rules authority composes it: how it opens, then its
/// parts in order. `Choice::explanation` is its composed text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    lead: Lead,
    parts: Vec<Part>,
}

impl Said {
    /// Words that open the explanation themselves.
    pub(crate) fn words(text: impl Into<String>) -> Self {
        Self::default().then(text)
    }
    /// Words after the choice's rule and a colon: "R 3.3.1: pay …".
    pub(crate) fn colon(text: impl Into<String>) -> Self {
        Self {
            lead: Lead::Colon,
            ..Self::words(text)
        }
    }
    /// Words after the choice's rule and a full stop: "R 3.3.4. Terror already …".
    pub(crate) fn stop(text: impl Into<String>) -> Self {
        Self {
            lead: Lead::Stop,
            ..Self::words(text)
        }
    }
    /// The next part, after a space. Empty words add nothing.
    pub(crate) fn then(self, text: impl Into<String>) -> Self {
        self.part(text.into(), false)
    }
    /// The next part, on a new line. Empty words add nothing.
    pub(crate) fn line(self, text: impl Into<String>) -> Self {
        self.part(text.into(), true)
    }
    /// The next part, after a space, stating `gist`, if there is one.
    pub(crate) fn then_any(self, gist: Gist, text: Option<String>) -> Self {
        match text.filter(|text| !text.is_empty()) {
            Some(text) => self.then(text).gist(gist),
            None => self,
        }
    }
    /// Marks what the last part states. The last part must be the one just added.
    pub(crate) fn gist(mut self, gist: Gist) -> Self {
        if let Some(last) = self.parts.last_mut() {
            last.gist = gist;
        }
        self
    }
    /// Cites the choice's rule at the end of the last part, before its closing stop.
    /// The last part must be the one just added.
    pub(crate) fn cites(mut self) -> Self {
        if let Some(last) = self.parts.last_mut() {
            last.cites = true;
        }
        self
    }
    fn part(mut self, text: String, line: bool) -> Self {
        debug_assert!(
            !text.contains('\n'),
            "a new line starts a part of its own: {text:?}"
        );
        if !text.is_empty() {
            self.parts.push(Part {
                gist: Gist::Plain,
                text,
                line,
                cites: false,
            });
        }
        self
    }
    /// How the explanation opens.
    pub fn lead(&self) -> Lead {
        self.lead
    }
    /// The parts' words joined, keeping each part that `keep` accepts, and citing
    /// `rule` where a part does.
    fn joined(&self, rule: Option<&str>, keep: impl Fn(&Part) -> bool) -> String {
        let mut words = String::new();
        for part in self.parts.iter().filter(|part| keep(part)) {
            if !words.is_empty() {
                words.push(if part.line { '\n' } else { ' ' });
            }
            words.push_str(&part.said(rule));
        }
        words
    }
    /// `words` after the opening `rule` gives them.
    fn opened(&self, rule: &str, words: String) -> String {
        match (self.lead, words.is_empty()) {
            (Lead::Words, _) => words,
            (Lead::Colon, false) => format!("{rule}: {words}"),
            (Lead::Stop, false) => format!("{rule}. {words}"),
            (Lead::Colon | Lead::Stop, true) => format!("{rule}."),
        }
    }
    /// The whole explanation, opened by `rule` where its lead says so.
    pub(crate) fn compose(&self, rule: &str) -> String {
        self.opened(rule, self.joined(Some(rule), |_| true))
    }
    /// The explanation without its rule, where it opens with it or cites it, for a
    /// surface that heads it with the rule already.
    pub fn words_alone(&self) -> String {
        self.joined(None, |_| true)
    }
    /// The explanation's first line, opened by `rule` where its lead says so.
    pub(crate) fn first_line(&self, rule: &str) -> String {
        let ends = self
            .parts
            .iter()
            .skip(1)
            .position(|part| part.line)
            .map_or(self.parts.len(), |at| at + 1);
        let first = Self {
            lead: self.lead,
            parts: self.parts[..ends].to_vec(),
        };
        first.compose(rule)
    }
    /// The words of the part that states `gist`.
    pub fn part_of(&self, gist: Gist) -> Option<&str> {
        self.parts
            .iter()
            .find(|part| part.gist == gist)
            .map(|part| part.text.as_str())
    }
    /// Whether a part states that the Terror a Kidnap accompanies is guaranteed.
    pub fn guaranteed(&self) -> Option<bool> {
        self.parts.iter().find_map(|part| match part.gist {
            Gist::Guaranteed(sure) => Some(sure),
            _ => None,
        })
    }
    /// The explanation, opened by `rule`, without the part that states `gist`.
    pub(crate) fn without(&self, rule: &str, gist: Gist) -> String {
        self.opened(rule, self.joined(Some(rule), |part| part.gist != gist))
    }
}

impl From<String> for Said {
    fn from(text: String) -> Self {
        Self::words(text)
    }
}
impl From<&str> for Said {
    fn from(text: &str) -> Self {
        Self::words(text)
    }
}
impl From<&String> for Said {
    fn from(text: &String) -> Self {
        Self::words(text.as_str())
    }
}

/// What a preview's note tells, which decides where a surface places it: under a label
/// of its own, such as NO EVENT, or unlabelled with the other rule notes. Seats read it
/// in `preview.note_kinds`, such as `no-event`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum NoteKind {
    /// A rule the step follows or a fact it keeps, placed unlabelled with the other rule
    /// notes.
    #[default]
    Rule,
    /// The procedure the step's own surface already states: Kidnap's roll (R 4.3.3).
    Procedure,
    /// That no Event follows for the 2nd Eligible faction (R 2.3.4).
    NoEvent,
    /// That the 2nd Eligible faction may then execute card 17's Event (R 2.3.4, 5.2).
    Event,
    /// That rolling before Santiago's Terror owes it (accepted commitment policy).
    OwesTerror,
    /// That Cash moves Underground with the Guerrillas a Rally flips, staying their
    /// owner's (R 4.5.2).
    CarriedCash,
}

/// One of a preview's notes: a fact with its rule references, and what it tells. It
/// serializes as its words alone, so seats read the notes as before; the preview gives
/// their kinds beside them ([`notes_with_kinds`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub kind: NoteKind,
    pub text: String,
}

impl Note {
    pub(crate) fn of(kind: NoteKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }
}
/// A preview's notes as their builder adds them: words alone are rule notes, and a
/// [`Note`] keeps the kind its author gave it.
#[derive(Default)]
pub(crate) struct Notes(Vec<Note>);

impl Notes {
    pub(crate) fn push(&mut self, note: impl Into<Note>) {
        self.0.push(note.into());
    }
    pub(crate) fn extend<N: Into<Note>>(&mut self, notes: impl IntoIterator<Item = N>) {
        self.0.extend(notes.into_iter().map(Into::into));
    }
    pub(crate) fn into_vec(self) -> Vec<Note> {
        self.0
    }
}

impl From<String> for Note {
    fn from(text: String) -> Self {
        Self::of(NoteKind::Rule, text)
    }
}
impl From<&str> for Note {
    fn from(text: &str) -> Self {
        Self::of(NoteKind::Rule, text)
    }
}
impl From<Note> for String {
    fn from(note: Note) -> Self {
        note.text
    }
}
impl std::ops::Deref for Note {
    type Target = str;
    fn deref(&self) -> &str {
        &self.text
    }
}
impl std::borrow::Borrow<str> for Note {
    fn borrow(&self) -> &str {
        &self.text
    }
}
impl PartialEq<str> for Note {
    fn eq(&self, other: &str) -> bool {
        self.text == other
    }
}
impl PartialEq<&str> for Note {
    fn eq(&self, other: &&str) -> bool {
        self.text == *other
    }
}
impl PartialEq<String> for Note {
    fn eq(&self, other: &String) -> bool {
        &self.text == other
    }
}
impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}
impl Serialize for Note {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text)
    }
}

/// A preview's notes as `notes`, their words, and `note_kinds`, what each tells, in the
/// same order (#508).
pub(crate) fn notes_with_kinds<S: Serializer>(
    notes: &[Note],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeMap;
    let kinds: Vec<NoteKind> = notes.iter().map(|note| note.kind).collect();
    let mut map = serializer.serialize_map(Some(2))?;
    map.serialize_entry("notes", notes)?;
    map.serialize_entry("note_kinds", &kinds)?;
    map.end()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #508: a seat reads each note's kind beside its words, in the same order.
    #[test]
    fn a_preview_gives_each_note_s_kind_beside_its_words() {
        let preview = crate::game::Preview {
            notes: vec![
                Note::of(NoteKind::NoEvent, "No Event for Directorio (R 2.3.4)."),
                "26July is at the 49-Resource cap (R 1.8).".into(),
            ],
            ..Default::default()
        };
        let json = serde_json::to_value(&preview).unwrap();
        assert_eq!(
            json["notes"],
            serde_json::json!([
                "No Event for Directorio (R 2.3.4).",
                "26July is at the 49-Resource cap (R 1.8)."
            ])
        );
        assert_eq!(json["note_kinds"], serde_json::json!(["no-event", "rule"]));
    }

    #[test]
    fn an_explanation_opens_with_its_rule_as_its_lead_says() {
        assert_eq!(Said::words("Pay (R 3.1).").compose("R 3.1"), "Pay (R 3.1).");
        assert_eq!(Said::colon("pay 1").compose("R 3.3.1"), "R 3.3.1: pay 1");
        assert_eq!(
            Said::stop("Needs 1 Resource.").compose("R 3.3.1"),
            "R 3.3.1. Needs 1 Resource."
        );
        assert_eq!(Said::stop("").compose("R 3.2.4"), "R 3.2.4.");
    }

    #[test]
    fn a_cited_part_gives_its_rule_before_its_stop_and_alone_without_it() {
        let said = Said::words("Attack targets enemy pieces.")
            .cites()
            .then("Needs 1 Resource.");
        assert_eq!(
            said.compose("R 3.3.3"),
            "Attack targets enemy pieces (R 3.3.3). Needs 1 Resource."
        );
        assert_eq!(
            said.words_alone(),
            "Attack targets enemy pieces. Needs 1 Resource."
        );
        assert_eq!(
            Said::words("No stop").cites().compose("R 1.4.1"),
            "No stop (R 1.4.1)"
        );
    }

    #[test]
    fn parts_join_by_space_or_line_and_are_found_by_what_they_state() {
        let said = Said::stop("Cost: 1.")
            .then("Owed.")
            .gist(Gist::NoHolderStays)
            .line("Pay first.")
            .gist(Gist::Until);
        assert_eq!(
            said.compose("R 3.3.1"),
            "R 3.3.1. Cost: 1. Owed.\nPay first."
        );
        assert_eq!(said.words_alone(), "Cost: 1. Owed.\nPay first.");
        assert_eq!(said.first_line("R 3.3.1"), "R 3.3.1. Cost: 1. Owed.");
        assert_eq!(said.part_of(Gist::NoHolderStays), Some("Owed."));
        assert_eq!(
            said.without("R 3.3.1", Gist::Until),
            "R 3.3.1. Cost: 1. Owed."
        );
        assert_eq!(said.part_of(Gist::Requirement), None);
    }

    #[test]
    fn a_note_serializes_and_compares_as_its_words() {
        let note = Note::of(NoteKind::NoEvent, "No Event for Directorio.");
        assert_eq!(
            serde_json::to_string(&note).unwrap(),
            "\"No Event for Directorio.\""
        );
        assert_eq!(note, "No Event for Directorio.");
        assert!(note.starts_with("No Event"));
        assert_eq!(
            [note.clone(), Note::from("R 2.3.4.")].join(" "),
            "No Event for Directorio. R 2.3.4."
        );
    }
}
