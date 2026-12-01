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
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LineKind {
    /// What to do now.
    Instruction,
    /// A change this action has already committed.
    DoneResult,
    /// A change the offered commit will make. Only [`OnCommit::lines`] makes one, from
    /// an offered commit's own list.
    OnCommitResult(Offered),
    /// An explanation or rule reference.
    RuleNote,
}

/// The proof an ON COMMIT line carries that its words are an offered commit's own
/// list: its field is private to this module, so only [`OnCommit`] makes one, with
/// that commit's items (spec #353, "one list"; the final review's S2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Offered(());

impl serde::Serialize for LineKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(match self {
            Self::Instruction => "instruction",
            Self::DoneResult => "done-result",
            Self::OnCommitResult(_) => "on-commit-result",
            Self::RuleNote => "rule-note",
        })
    }
}

/// An offered commit's ON COMMIT list: the rules authority's `Preview::on_commit` for
/// that commit (`Choice::on_commit`), whole and in order. It is the only source of ON
/// COMMIT lines, so no surface can list anything else under that heading, split one
/// commit's list or merge two (foundation 2; spec #353).
#[derive(Clone, Copy, Debug)]
pub(super) struct OnCommit<'a> {
    choice: &'a Choice,
}

impl<'a> OnCommit<'a> {
    /// `choice`'s list.
    pub(super) fn of(choice: &'a Choice) -> Self {
        Self { choice }
    }

    /// The commit whose list it is.
    pub(super) fn choice(self) -> &'a Choice {
        self.choice
    }

    /// Each item as an ON COMMIT line, in the authority's order.
    pub(super) fn lines(self) -> impl Iterator<Item = (LineKind, String)> + 'a {
        self.choice
            .on_commit()
            .iter()
            .map(|item| (LineKind::OnCommitResult(Offered(())), item.text.clone()))
    }

    /// The items' words, in order.
    pub(super) fn texts(self) -> Vec<String> {
        self.lines().map(|(_, text)| text).collect()
    }
}

/// How a list of results is drawn: its heading, its word in part names, and the
/// admitted VectorCraft mark before each item (`atlas-results.vectorcraft`, CHOICE.md).
struct ListStyle {
    heading: &'static str,
    slug: &'static str,
    mark: &'static str,
}

impl LineKind {
    /// An ON COMMIT line's kind, for tests to compare with.
    #[cfg(test)]
    pub(super) const ON_COMMIT: Self = Self::OnCommitResult(Offered(()));

    /// Whether the line is an ON COMMIT item.
    pub(super) fn is_on_commit(self) -> bool {
        matches!(self, Self::OnCommitResult(_))
    }

    /// The list style of a result kind; none for a line that is not a result.
    fn list(self) -> Option<ListStyle> {
        match self {
            Self::DoneResult => Some(ListStyle {
                heading: "DONE",
                slug: "done",
                mark: "atlas-result-done.png",
            }),
            Self::OnCommitResult(_) => Some(ListStyle {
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
        matches!(self, Self::OnCommitResult(_))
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
            (LineKind::ON_COMMIT, "on-commit-result"),
            (LineKind::RuleNote, "rule-note"),
        ] {
            assert_eq!(serde_json::to_value(kind).unwrap(), word);
        }
        assert_eq!(LineKind::DoneResult.heading(), Some("DONE"));
        assert_eq!(LineKind::ON_COMMIT.heading(), Some("ON COMMIT"));
        assert_eq!(LineKind::RuleNote.heading(), None);
        assert_eq!(LineKind::ON_COMMIT.slug(), Some("on-commit"));
        assert_eq!(
            LineKind::ON_COMMIT.dash(Faction::M26).as_deref(),
            Some("atlas-result-on-commit-dash-26july.png")
        );
        assert_eq!(LineKind::DoneResult.dash(Faction::Syndicate), None);
    }

    fn decide(game: &mut Game, action: &str) {
        let view = game.observe();
        let id = format!("{}:{action}", view.revision);
        let owner = view
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(view.owner, |c| c.owner);
        game.submit(owner, view.revision, &id)
            .unwrap_or_else(|e| panic!("{action}: {e}"));
    }

    /// The real positions the tests reach on cards 17 to 20, each after the actions
    /// that lead to it:
    /// - the played Havana tie (seed `KIDNAP_ROLLS_1`, #300): card 17's Terror with
    ///   Kidnap and the shaded Event, card 18's Passes, card 19's Manifesto and paid
    ///   Rally; then card 20's Event, The Twelve's split return, and either
    ///   Syndicate's Pass or Construct with Profit, both Profit sides and Finish;
    /// - card 18's Assault (seed 2, as `choice.rs`'s Assault tests reach it), each
    ///   offered Assault plan paid in turn, and Finish.
    fn positions() -> Vec<(String, Game)> {
        let mut out = vec![];
        let walk = |mut game: Game, route: &[&str], out: &mut Vec<(String, Game)>| {
            out.push(("start".to_owned(), game.clone()));
            for action in route {
                decide(&mut game, action);
                out.push(((*action).to_owned(), game.clone()));
            }
            game
        };
        let tie = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        let card_20 = walk(
            tie,
            &[
                crate::game::the_twelve::HAVANA_TIE_ACTIONS,
                &[
                    "event:shaded",
                    "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                ],
            ]
            .concat(),
            &mut out,
        );
        walk(card_20.clone(), &["syndicate:pass"], &mut out);
        walk(
            card_20,
            &[
                "syndicate:construct-profit",
                "construct:santiago:place",
                "profit",
                "profit:place:havana:syndicate:underground",
                "profit:side:close",
                "profit:close:la-habana:casino:1",
                "profit:close:pinar-del-rio:casino:1",
                "profit:commit",
                "end-construct",
            ],
            &mut out,
        );
        // 26July gives Government 4 of the Kidnap's 5 back, so Government can pay.
        let mut assault = crate::terror_chosen(Game::opening_with_seed(2));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago",
            "transfer",
            "give:0:4",
            "end-terror",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:assault",
        ] {
            decide(&mut assault, action);
            out.push((action.to_owned(), assault.clone()));
        }
        loop {
            let view = assault.observe();
            let Some(plan) = view
                .choices
                .iter()
                .find(|c| c.supported && c.action().starts_with("assault:"))
            else {
                break;
            };
            let action = plan.action().to_owned();
            decide(&mut assault, &action);
            out.push((action, assault.clone()));
        }
        decide(&mut assault, "end-assault");
        out.push(("end-assault".to_owned(), assault));
        // The native Casino regression's route (#219): Havana's Syndicate pieces
        // assaulted, then Syndicate's Limited Construct and removal mode, where the
        // Casino piece popover offers closing and returning.
        let pinar = crate::terror_chosen(Game::opening_with_seed(2));
        walk(
            pinar,
            &[
                "kidnap",
                "kidnap:roll",
                "terror:santiago",
                "transfer",
                "give:0:4",
                "end-terror",
                "event:shaded",
                "resolve-shaded",
                "advance-card",
                "government:assault",
                "assault:havana:syndicate",
                "end-assault",
                "syndicate:limited-operation",
                "construct:havana:open",
                "remove",
            ],
            &mut out,
        );
        out
    }

    /// The items of an ON COMMIT list drawn for `commit`, which must be an offered
    /// choice: they are its `Preview::on_commit`, whole and in order.
    fn check(view: &Observation, at: &str, surface: &str, commit: &str, drawn: &[String]) {
        let choice = view
            .choices
            .iter()
            .find(|c| c.id == commit)
            .unwrap_or_else(|| panic!("{at}: {surface} lists ON COMMIT for {commit}, not offered"));
        let own: Vec<&str> = choice.on_commit().iter().map(|i| i.text.as_str()).collect();
        assert!(
            !own.is_empty(),
            "{at}: {surface} draws an empty list for {commit}"
        );
        assert_eq!(drawn, own.as_slice(), "{at}: {surface} for {commit}");
    }

    /// The final review's S2: for every choice offered in the real positions of cards
    /// 17 to 20 the tests reach, each ON COMMIT list the decision panel, a briefing, a
    /// step tag, a space popover or a piece popover draws is that choice's own
    /// `Preview::on_commit`, whole and in order; and each choice whose list is not
    /// empty has it drawn whole in its briefing or popover.
    #[test]
    fn every_drawn_on_commit_list_is_its_offered_commit_s_own() {
        let mut drawn_for: std::collections::BTreeMap<String, Vec<&str>> = Default::default();
        let mut offered = std::collections::BTreeSet::new();
        for (at, game) in positions() {
            let view = game.observe();
            let at = format!("card {} after {at}", view.current_card);
            let mut seen = |id: &str, surface: &'static str| {
                let action = id.split_once(':').map_or(id, |(_, a)| a).to_owned();
                drawn_for.entry(action).or_default().push(surface);
            };
            let panel = choice::panel_lines(&view);
            for list in panel.lists.iter().filter(|l| l.kind.is_on_commit()) {
                let id = list
                    .commit
                    .as_deref()
                    .expect("an ON COMMIT list names its commit");
                check(&view, &at, "the decision panel", id, &list.said);
                seen(id, "panel");
            }
            // Each offered choice's briefing and step tag, and the tabs and steps that
            // brief a choice they do not name (the Kidnap tab briefs the roll).
            let options = view
                .choices
                .iter()
                .map(|c| c.action().to_owned())
                .chain(["terror:kidnap", "kidnap", "terror", "pass"].map(String::from));
            for option in options {
                let briefings = [
                    briefing::content(&view, &option),
                    execution::tag(&view, &Interface::default(), &option),
                ];
                for (surface, shown) in ["a briefing", "a step tag"].into_iter().zip(briefings) {
                    for e in shown.iter().flat_map(|b| &b.entries) {
                        if e.kind.is_on_commit() {
                            let id = e
                                .commit
                                .as_deref()
                                .expect("an ON COMMIT list names its commit");
                            check(&view, &at, surface, id, &e.items);
                            seen(id, surface);
                        }
                    }
                }
            }
            for choice in &view.choices {
                if !choice.on_commit().is_empty() {
                    offered.insert(choice.action().to_owned());
                }
                let selected = popover::twelve_selected(&view, choice)
                    .unwrap_or_else(|| choice.action().to_owned());
                let card = choice
                    .space()
                    .and_then(|space| popover::content(&view, space, Some(&selected)));
                for row in card.iter().flat_map(|card| &card.rows) {
                    let items: Vec<String> = row
                        .lines
                        .iter()
                        .filter(|(kind, _)| kind.is_on_commit())
                        .map(|(_, text)| text.clone())
                        .collect();
                    if !items.is_empty() {
                        let id = row.choice.as_deref().expect("an ON COMMIT list is a row's");
                        check(&view, &at, "a space popover", id, &items);
                        seen(id, "space popover");
                    }
                }
            }
            for target in crate::targets::removal_targets(&view)
                .iter()
                .flat_map(|t| &t.pieces)
            {
                for quantity in 1..=target.count {
                    let card = popover::piece_content(&view, target, quantity, None);
                    for row in card.iter().flat_map(|card| &card.rows) {
                        let items: Vec<String> = row
                            .lines
                            .iter()
                            .filter(|(kind, _)| kind.is_on_commit())
                            .map(|(_, text)| text.clone())
                            .collect();
                        if !items.is_empty() {
                            let id = row.choice.as_deref().expect("an ON COMMIT list is a row's");
                            check(&view, &at, "a piece popover", id, &items);
                            seen(id, "piece popover");
                        }
                    }
                }
            }
        }
        // Every offered choice with a list has it drawn somewhere.
        let undrawn: Vec<&String> = offered
            .iter()
            .filter(|a| !drawn_for.contains_key(*a))
            .collect();
        assert!(undrawn.is_empty(), "never drawn: {undrawn:?}");
        // The surfaces the review named are among those checked.
        for (action, surface) in [
            ("profit:commit", "panel"),
            ("resolve-shaded", "panel"),
            ("pass", "a briefing"),
            ("kidnap:roll", "a briefing"),
            ("end-terror", "a step tag"),
            ("terror:santiago", "space popover"),
            ("close-casino:pinar-del-rio:open-casino:1", "piece popover"),
            ("remove:pinar-del-rio:open-casino:1", "piece popover"),
            ("syndicate:pass", "a briefing"),
            ("end-construct", "a briefing"),
            ("paid-rally:finish", "a briefing"),
            ("end-assault", "a briefing"),
        ] {
            assert!(
                drawn_for.get(action).is_some_and(|s| s.contains(&surface)),
                "{action} on {surface}: {:?}",
                drawn_for.get(action)
            );
        }
        assert!(
            drawn_for
                .iter()
                .any(|(action, surfaces)| action.starts_with("assault:")
                    && surfaces.contains(&"space popover")),
            "no Assault plan drawn: {drawn_for:?}"
        );
        eprintln!("checked: {drawn_for:?}");
    }
}
