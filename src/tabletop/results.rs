//! Line kinds and result lists in the selected design **D · Ruled headings** (#352,
//! spec #353).
//!
//! Each line the decision panel draws, and each entry of a briefing tag, is written
//! with its kind where it is built: an instruction, a done result, an on-commit result
//! or a rule note. Nothing reads the kind out of the words, as for notices (#174).
//! Results are grouped in lists under a small-capital heading, DONE or ON COMMIT; their
//! items are the rules authority's (`crate::ResultItem`): one step's result, such as a paid
//! Construct space, or one effect of an outcome, such as "Open Casinos 3 → 0".
//!
//! The development seat reports a drawn line's kind as `line_kind` beside its part,
//! and each drawn list, with its heading's part, kind and the authority's items, in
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

/// How a list of results is drawn: its heading, its word in part names, and the
/// admitted VectorCraft mark before each item (`atlas-results.vectorcraft`, CHOICE.md).
struct ListStyle {
    heading: &'static str,
    slug: &'static str,
    mark: &'static str,
}

impl LineKind {
    /// The list style of a result kind; none for a line that is not a result.
    fn list(self) -> Option<ListStyle> {
        match self {
            Self::DoneResult => Some(ListStyle {
                heading: "DONE",
                slug: "done",
                mark: "atlas-result-done.png",
            }),
            Self::OnCommitResult => Some(ListStyle {
                heading: "ON COMMIT",
                slug: "on-commit",
                mark: "atlas-result-on-commit.png",
            }),
            Self::Instruction | Self::RuleNote => None,
        }
    }

    /// The heading of a list of this kind, in small capitals.
    pub(super) fn heading(self) -> Option<&'static str> {
        self.list().map(|l| l.heading)
    }

    /// A list's word in its parts' names, as the layouts name them: its heading is
    /// `results-label:<slug>` and its rule `results-rule:<slug>`.
    pub(super) fn slug(self) -> Option<&'static str> {
        self.list().map(|l| l.slug)
    }

    /// The mark drawn before each item's first line: the tick for DONE, the clock
    /// face for ON COMMIT.
    pub(super) fn mark(self) -> Option<&'static str> {
        self.list().map(|l| l.mark)
    }

    /// The image the list's rule repeats along its length in `faction`'s colour: none
    /// for DONE's solid rule, and one authored dash per faction for ON COMMIT's.
    pub(super) fn dash(self, faction: Faction) -> Option<String> {
        (self == Self::OnCommitResult)
            .then(|| format!("atlas-result-on-commit-dash-{}.png", faction.slug()))
    }
}

/// A drawn result list as the development seat reads it, on its heading's entity.
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Listed {
    /// The heading's part name.
    pub part: String,
    pub kind: LineKind,
    /// The items in the order drawn, each in the authority's words as it supplied
    /// them, however the lines break.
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

    /// The seat's words for each kind are the spec's terms ("Kinds") in kebab case.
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
        assert_eq!(LineKind::OnCommitResult.slug(), Some("on-commit"));
        assert_eq!(
            LineKind::OnCommitResult.dash(Faction::M26).as_deref(),
            Some("atlas-result-on-commit-dash-26july.png")
        );
        assert_eq!(LineKind::DoneResult.dash(Faction::Syndicate), None);
    }
}
