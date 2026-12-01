//! Line kinds and result lists in the selected design **D · Ruled headings** (#352,
//! spec #353).
//!
//! Every line a panel, briefing or popover draws is written with its kind where it is
//! built: an instruction, a done result, an on-commit result or a rule note. Nothing
//! reads the kind out of the words, as for notices (#174). Results are grouped in
//! lists under a small-capital heading, DONE or ON COMMIT; their items are the rules
//! authority's (`crate::ResultItem`), one effect each.
//!
//! The development seat reports a drawn line's kind as `line_kind` beside its part,
//! and each drawn list, with its heading's part, kind and items, in
//! `table.result_lists` (`docs/agents/seat.md`).
use super::*;

/// What a drawn line is (spec #353, "Kinds").
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum LineKind {
    /// What to do now.
    Instruction,
    /// A change this action has already committed.
    DoneResult,
    /// A change the offered commit will make.
    OnCommitResult,
    /// An explanation or rule reference.
    RuleNote,
}

impl LineKind {
    /// The heading of a list of this kind, in small capitals; none for a line that
    /// is not a result.
    pub(super) fn heading(self) -> Option<&'static str> {
        match self {
            Self::DoneResult => Some("DONE"),
            Self::OnCommitResult => Some("ON COMMIT"),
            Self::Instruction | Self::RuleNote => None,
        }
    }

    /// A list's word in its parts' names, as the layouts name them: its heading is
    /// `results-label:<slug>` and its rule `results-rule:<slug>`.
    pub(super) fn slug(self) -> Option<&'static str> {
        match self {
            Self::DoneResult => Some("done"),
            Self::OnCommitResult => Some("on-commit"),
            Self::Instruction | Self::RuleNote => None,
        }
    }

    /// The admitted VectorCraft mark drawn before each item of a list of this kind:
    /// the tick for DONE (`atlas-results.vectorcraft`, CHOICE.md). ON COMMIT's clock
    /// face is #358's.
    pub(super) fn mark(self) -> Option<&'static str> {
        match self {
            Self::DoneResult => Some("atlas-result-done.png"),
            Self::OnCommitResult | Self::Instruction | Self::RuleNote => None,
        }
    }
}

/// A drawn result list as the development seat reads it, on its heading's entity.
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Listed {
    /// The heading's part name.
    pub part: String,
    pub kind: LineKind,
    /// The items in the order drawn, each in the authority's words.
    pub items: Vec<String>,
}

/// Every drawn result list, ordered by its heading's part.
pub(super) fn observe(world: &mut World) -> serde_json::Value {
    let mut lists: Vec<Listed> = world.query::<&Listed>().iter(world).cloned().collect();
    lists.sort_by(|a, b| a.part.cmp(&b.part));
    serde_json::json!(
        lists
            .iter()
            .map(|list| serde_json::json!({
                "part": list.part,
                "kind": list.kind,
                "heading": list.kind.heading(),
                "items": list.items,
            }))
            .collect::<Vec<_>>()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The seat's words for each kind are the glossary's terms in kebab case.
    #[test]
    fn each_kind_reports_its_term() {
        for (kind, word) in [
            (LineKind::Instruction, "instruction"),
            (LineKind::DoneResult, "done-result"),
            (LineKind::OnCommitResult, "on-commit-result"),
            (LineKind::RuleNote, "rule-note"),
        ] {
            assert_eq!(serde_json::to_value(kind).unwrap(), word);
        }
        assert_eq!(LineKind::DoneResult.heading(), Some("DONE"));
        assert_eq!(LineKind::OnCommitResult.heading(), Some("ON COMMIT"));
        assert_eq!(LineKind::RuleNote.heading(), None);
    }
}
