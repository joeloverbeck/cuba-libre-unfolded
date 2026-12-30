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
use crate::ResultItem;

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
    /// A move that the player has planned and may still remove ([`planned`]).
    Planned,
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
            Self::Planned => "planned",
            Self::RuleNote => "rule-note",
        })
    }
}

/// The words of `items`, as the authority says them.
pub(super) fn said(items: &[ResultItem]) -> Vec<String> {
    items.iter().map(|item| item.text.clone()).collect()
}

/// An offered commit's ON COMMIT list: the rules authority's `Preview::on_commit` for
/// that commit (`Choice::on_commit`), whole and in its order (foundation 2; spec #353).
/// [`super::pieces`] then decides which lines draw the items, those with pieces first.
/// An ON COMMIT line kind can only originate here, paired with that commit's item.
/// The kind is `Copy`, though, and `briefing::on_commit`, `PanelText::on_commit` and
/// The Twelve's drawing copy it to label a list beside its words; the type does not
/// bind the copy to those words, nor stop a surface from dropping, repeating or
/// reordering items: the tests
/// `every_drawn_on_commit_list_is_its_offered_commit_s_own` and
/// `every_on_commit_item_happens_and_every_listed_kind_of_change_is_listed` hold
/// that each list has all of its commit's items, in order, and that they state what the commit makes.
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
    pub(super) fn lines(self) -> impl Iterator<Item = (LineKind, ResultItem)> + 'a {
        self.choice
            .on_commit()
            .iter()
            .map(|item| (LineKind::OnCommitResult(Offered(())), item.clone()))
    }
}

/// How a list of results is drawn: its heading, its word in part names, and the
/// admitted VectorCraft mark before each item (`atlas-results.vectorcraft`, CHOICE.md), if any.
struct ListStyle {
    heading: &'static str,
    slug: &'static str,
    mark: Option<&'static str>,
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
                mark: Some("atlas-result-done.png"),
            }),
            Self::OnCommitResult(_) => Some(ListStyle {
                heading: "ON COMMIT",
                slug: "on-commit",
                mark: Some("atlas-result-on-commit.png"),
            }),
            Self::Planned => Some(ListStyle {
                heading: "PLANNED",
                slug: "planned",
                mark: None,
            }),
            Self::Instruction | Self::RuleNote => None,
        }
    }

    /// The place of a line of this kind on its surface (spec #353, "Placement"): the
    /// instruction, then the results, DONE before what has not happened yet, then the rule
    /// notes.
    pub(super) fn place(self) -> u8 {
        match self {
            Self::Instruction => 0,
            Self::DoneResult => 1,
            Self::OnCommitResult(_) | Self::Planned => 2,
            Self::RuleNote => 3,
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
        self.list().and_then(|l| l.mark)
    }

    /// The image the list's rule repeats along its length in `faction`'s colour: none
    /// for DONE's solid rule, and one authored dash per faction for what has not happened yet:
    /// ON COMMIT's and PLANNED's.
    pub(super) fn dash(self, faction: Faction) -> Option<String> {
        matches!(self, Self::OnCommitResult(_) | Self::Planned)
            .then(|| format!("atlas-result-on-commit-dash-{}.png", faction.slug()))
    }
}

/// A drawn result list as the development seat reads it, on its heading's entity.
#[derive(Component, Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Listed {
    /// The heading's part name.
    pub part: String,
    pub kind: LineKind,
    /// The items in the authority's order and words, however the list draws them: with a line
    /// of pieces, on another page, or with the lines of pieces first.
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

/// The least height of a window in reference px: a reference pixel is the smaller of
/// the window's width over 1920 and its height over 1280, so no window is less than
/// 1280 reference px high (`nothing_is_letterboxed`; ADR 0002).
#[cfg(test)]
pub(super) const WINDOW_HEIGHT: f32 = 1280.;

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
            (LineKind::Planned, "planned"),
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

    /// The least space between the decision panel's last row and what stands beneath
    /// it, in reference px (the owner's ruling on the #363 playtest, 2026-12-01).
    const ROWS_CLEARANCE: f32 = 16.;

    /// What [`check_panel_layout`] saw across the commit oracle's states.
    #[derive(Default)]
    struct PanelLayouts {
        /// The states offered to the check: route positions and applied commits' states.
        states: usize,
        /// Of those, the states that draw the decision panel.
        decision: usize,
        /// The distinct layouts checked: each decision panel state with the human
        /// deciding, and again with an agent seated for the deciding faction when that
        /// places the panel differently.
        layouts: usize,
        /// The largest growth reached, and where.
        largest: Option<(f32, String)>,
    }

    /// Checks the decision panel's layout invariants at `view` (#370), with the human
    /// deciding and with the deciding faction's agent thinking, which draws the inert strip
    /// where the commit stands. The last option row must end at least [`ROWS_CLEARANCE`]
    /// above the commit, or above the strip's hint place; and the grown plate and the
    /// commit or strip must end inside [`WINDOW_HEIGHT`]. A state that draws another panel
    /// is not checked.
    ///
    /// Which of the commit or the strip stands beneath the rows comes from
    /// `seat_cards::strip`, as it does for the renderer and for `panel_growth`, so the
    /// clearance check guards the amount the panel grows, not that choice.
    fn check_panel_layout(
        at: &str,
        view: &Observation,
        layouts: &mut PanelLayouts,
        failures: &mut Vec<String>,
    ) {
        layouts.states += 1;
        if !crate::tabletop::execution::decision_panel(view) {
            return;
        }
        layouts.decision += 1;
        let human = crate::tabletop::Interface::default();
        let mut agent = crate::tabletop::Interface::default();
        agent.seats[view.owner.index()] = crate::faction_seats::SeatState::Thinking;
        let human = crate::tabletop::choice::panel_extents(view, &human);
        let agent = crate::tabletop::choice::panel_extents(view, &agent);
        let distinct = if agent == human {
            vec![("the human", human)]
        } else {
            vec![("the human", human), ("an agent", agent)]
        };
        for (who, extents) in distinct {
            layouts.layouts += 1;
            if let Some(last) = extents.last_row
                && last + ROWS_CLEARANCE > extents.beneath + 1e-3
            {
                failures.push(format!(
                    "{at}, {who} deciding: the last row ends at {last:.1}, less than \
                     {ROWS_CLEARANCE} reference px above {:.1}",
                    extents.beneath
                ));
            }
            if extents.bottom > WINDOW_HEIGHT {
                failures.push(format!(
                    "{at}, {who} deciding: the panel grows {:.1} reference px and ends at \
                     {:.1}, past the window's {WINDOW_HEIGHT}",
                    extents.growth, extents.bottom
                ));
            }
            if extents.growth > layouts.largest.as_ref().map_or(0., |(g, _)| *g) {
                layouts.largest = Some((extents.growth, format!("{at}, {who} deciding")));
            }
        }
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

    /// Decides `action`, and then that each owner asked about its Cash keeps it.
    fn step(game: &mut Game, route: &str, action: &str, out: &mut Vec<(String, Game)>) {
        decide(game, action);
        out.push((format!("{route}:{action}"), game.clone()));
        keep(game, route, out);
    }

    /// Decides that each owner asked about its Cash keeps it.
    fn keep(game: &mut Game, route: &str, out: &mut Vec<(String, Game)>) {
        while game.observe().cash_ask.is_some() {
            decide(game, "keep-cash");
            out.push((format!("{route}:keep-cash"), game.clone()));
        }
    }

    /// The real positions the tests reach on cards 17 to 22, each after the actions
    /// that lead to it:
    /// - the played Havana tie (seed `KIDNAP_ROLLS_1`, #300): card 17's Terror with
    ///   Kidnap and the shaded Event, card 18's Passes, card 19's Manifesto and paid
    ///   Rally; then card 20's Event, The Twelve's split return, and either
    ///   Syndicate's Pass or Construct with Profit, both Profit sides and Finish;
    ///   then card 21's *Fangio*, both shaded and unshaded Events;
    /// - card 17's Muscle (seed 5, #558) and Bribe (#559) inside Syndicate's Rally and
    ///   Construct;
    /// - card 18's Assault (seed 2, as `choice.rs`'s Assault tests reach it), each
    ///   offered Assault plan paid in turn, and Finish.
    fn positions() -> Vec<(String, Game)> {
        let mut out = vec![];
        let walk = |mut game: Game, route: &[&str], out: &mut Vec<(String, Game)>| {
            out.push(("start".to_owned(), game.clone()));
            for action in route {
                decide(&mut game, action);
                out.push(((*action).to_owned(), game.clone()));
                keep(&mut game, action, out);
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
                "syndicate:construct",
                "construct:santiago:place",
                "profit",
                "profit:place:havana:syndicate:underground",
                "profit:side:close",
                "profit:close:la-habana:casino:1",
                "profit:close:pinar-del-rio:casino:1",
                "profit:commit",
                "end-construct",
                "advance-card",
                "event:shaded",
                "fangio:shaded:open:la-habana",
                "fangio:shaded:cash:havana:directorio:underground",
                "fangio:shaded:commit",
                "directorio:pass",
            ],
            &mut out,
        );
        // Also walk unshaded Fangio with side decisions, and shaded Fangio with a
        // carried Government Cash holder removed mid-Event (obsolete -> replaced -> commit).
        let mut fangio_unshaded = out
            .iter()
            .rev()
            .find(|(action, _)| action == "advance-card")
            .unwrap()
            .1
            .clone();
        // Walk the no-Cash two-Casino shaded Fangio route through Directorio's paid Rally
        // and Finish so the commit oracle and PanelExtents layout checks cover card 21 Rally too.
        let mut fangio_rally = fangio_unshaded.clone();
        for action in [
            "event:shaded",
            "fangio:shaded:open:la-habana",
            "fangio:shaded:open:pinar-del-rio",
            "fangio:shaded:commit",
            "directorio:rally",
            "paid-rally:camaguey-province:place:2",
            "paid-rally:matanzas:place:1",
            "paid-rally:finish",
            "advance-card",
            "rally",
            // Finish needs a paid space (#563): Government funds 26July's Sierra Maestra
            // space, which places nothing.
            "transfer",
            "ask:0:1",
            "authorize:1",
            "paid-rally:sierra-maestra:place:0",
            "paid-rally:finish",
            "syndicate:pass",
        ] {
            step(&mut fangio_rally, "raul-settle", action, &mut out);
        }
        for action in [
            "event:unshaded",
            "transfer",
            "ask:2:1",
            "authorize:1",
            "remove",
            "remove:havana:troops:1",
            "done-removal",
            "fangio:shift:havana",
            "directorio:pass",
            "advance-card",
            "rally",
            "transfer",
            "ask:0:1",
            "authorize:1",
            "paid-rally:sierra-maestra:place:0",
            "paid-rally:finish",
        ] {
            step(&mut fangio_unshaded, "raul-handoff", action, &mut out);
        }
        let mut raul_open = fangio_unshaded.clone();
        for action in [
            "syndicate:limited-operation",
            "construct:santiago:open",
            "end-construct",
        ] {
            decide(&mut raul_open, action);
            out.push((format!("raul-construct-open:{action}"), raul_open.clone()));
        }
        let mut raul_place = fangio_unshaded.clone();
        for action in [
            "syndicate:limited-operation",
            "construct:las-villas:place",
            "end-construct",
        ] {
            decide(&mut raul_place, action);
            out.push((format!("raul-construct-place:{action}"), raul_place.clone()));
        }
        let mut raul_manage = fangio_unshaded.clone();
        for action in [
            "syndicate:limited-operation",
            "remove",
            "close-casino:havana:open-casino:1",
            "done-removal",
            "construct:las-villas:place",
            "remove",
            "remove:las-villas:closed-casino:1",
            "done-removal",
            "end-construct",
        ] {
            decide(&mut raul_manage, action);
            out.push((
                format!("raul-construct-manage:{action}"),
                raul_manage.clone(),
            ));
        }
        decide(&mut fangio_unshaded, "syndicate:pass");
        out.push((
            "raul-handoff:syndicate:pass".to_owned(),
            fangio_unshaded.clone(),
        ));
        let mut fangio_holder = crate::game::the_twelve::fixture::holder_route(
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        );
        for action in [
            "remove:havana:underground:1:holder:1:cash:government:troops",
            "done-removal",
            "end-construct",
            "advance-card",
            "event:shaded",
            "fangio:shaded:open:las-villas",
            "fangio:shaded:cash:havana:government:troops:1",
            "remove",
            "remove:havana:troops:1:holder:1:cash:government:police",
            "done-removal",
            "fangio:shaded:cash:havana:government:police:1",
            "fangio:shaded:commit",
            "directorio:rally",
            "paid-rally:camaguey-province:place:2",
            "paid-rally:matanzas:place:1",
            "paid-rally:finish",
            "paid-rally:decline-launder",
        ] {
            step(&mut fangio_holder, "fangio-holder", action, &mut out);
        }
        // Cash-bearing Limited Construct on Raúl, with each owner's answer about its Cash
        // (checking ON COMMIT & PanelExtents).
        let mut raul_cash_construct = fangio_holder;
        for action in [
            "advance-card",
            "rally",
            "transfer",
            "ask:0:1",
            "authorize:1",
            "paid-rally:sierra-maestra:place:0",
            "paid-rally:finish",
            "paid-rally:decline-launder",
            "syndicate:limited-operation",
            "construct:havana:place",
            "end-construct",
        ] {
            step(
                &mut raul_cash_construct,
                "raul-cash-construct",
                action,
                &mut out,
            );
        }
        // 26July gives Government 4 of the Kidnap's 5 back, so Government can pay.
        let mut assault = crate::terror_chosen(Game::opening_with_seed(2));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "transfer",
            "give:0:4",
            "terror:finish",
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
        // The played route of #219: Havana's Syndicate pieces
        // assaulted, then Syndicate's Limited Construct and removal mode, where the
        // Casino piece popover offers closing and returning.
        let pinar = crate::terror_chosen(Game::opening_with_seed(2));
        walk(
            pinar,
            &[
                "kidnap",
                "kidnap:roll",
                "terror:santiago:opposition",
                "transfer",
                "give:0:4",
                "terror:finish",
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
        // Card 17's Muscle (#558), inside Rally and inside Construct (seed 5): Police from
        // one and two spaces to Havana, and Troops to a Province.
        for (open, chosen) in [
            (
                "syndicate:rally",
                &[
                    "muscle",
                    "muscle:to:havana",
                    "muscle:take:camaguey-city:1",
                    "muscle:take:santiago:1",
                ][..],
            ),
            (
                "syndicate:construct",
                &["muscle", "muscle:to:la-habana", "muscle:take:havana:2"][..],
            ),
        ] {
            walk(
                Game::opening_with_seed(5),
                &[
                    &["pass", "directorio:pass", "government:pass", open],
                    chosen,
                ]
                .concat(),
                &mut out,
            );
        }
        // Card 17's Bribe (#559), inside each (seed 5): a Troop and the Police cube of
        // Santiago; there also a Guerrilla removed and another Activated; Directorio's lone
        // Guerrilla removed beside Syndicate's own, Activated; and a Base.
        for (open, chosen) in [
            (
                "syndicate:construct",
                &[
                    "bribe",
                    "bribe:remove:santiago:troops",
                    "bribe:remove:santiago:police",
                ][..],
            ),
            (
                "syndicate:construct",
                &[
                    "bribe",
                    "bribe:remove:santiago:26july-underground",
                    "bribe:flip:santiago:26july-underground",
                ][..],
            ),
            (
                "syndicate:rally",
                &[
                    "paid-rally:camaguey-province:place:1",
                    "bribe",
                    "bribe:remove:camaguey-province:directorio-underground",
                    "bribe:flip:camaguey-province:syndicate-underground",
                ][..],
            ),
            (
                "syndicate:rally",
                &["bribe", "bribe:remove:sierra-maestra:26july-base"][..],
            ),
        ] {
            walk(
                Game::opening_with_seed(5),
                &[
                    &["pass", "directorio:pass", "government:pass", open],
                    chosen,
                ]
                .concat(),
                &mut out,
            );
        }
        // Card 17's unshaded Event (seed 5): Directorio gives 26July the free Rally,
        // whose spaces offer the Rally procedures.
        walk(
            crate::terror_chosen(Game::opening_with_seed(5)),
            &[
                "kidnap",
                "kidnap:roll",
                "terror:santiago:opposition",
                "terror:finish",
                "event:unshaded",
                "rally:beneficiary:26july",
            ],
            &mut out,
        );
        // 26July's own removal during Terror: plain returns of Guerrillas and a Base,
        // after the Resource Terror's first space needs (#563).
        walk(
            crate::terror_chosen(Game::opening()),
            &["transfer", "ask:3:1", "authorize:1", "remove"],
            &mut out,
        );
        // A Resource request awaiting Government: Back withdraws it (local policy, #58);
        // Finish Terror is refused before a resolved space (#563), and withdraws it after
        // Oriente's Terror.
        walk(
            crate::terror_chosen(Game::opening()),
            &["transfer", "ask:0:2"],
            &mut out,
        );
        walk(
            crate::terror_chosen(Game::opening()),
            &[
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:oriente:opposition",
                "transfer",
                "ask:0:2",
            ],
            &mut out,
        );
        // The Havana tie's Profit Cash under Syndicate's Guerrilla, then removal
        // mode: the holder's return and its Cash destinations (#348).
        out.push((
            "holder route".to_owned(),
            crate::game::the_twelve::fixture::holder_route(
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            ),
        ));
        out
    }

    /// The items that an ON COMMIT list holds for `commit`, which must be an offered
    /// choice: they are its `Preview::on_commit`, whole and in order. Which lines draw them is
    /// `pieces::misdrawn`'s to check.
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
    /// step tag, a space popover or a piece popover holds is that choice's own
    /// `Preview::on_commit`, whole and in order; and each choice whose list is not
    /// empty has it whole in its briefing or popover.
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
                check(&view, &at, "the decision panel", id, &list.said());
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
                            check(&view, &at, surface, id, &said(&e.items));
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
                        .map(|(_, item)| item.text.clone())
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
                // Each row draws its ON COMMIT list once chosen (a holder's Cash
                // destinations), so the card is drawn with each of its commits chosen.
                let chosen = std::iter::once(None).chain(
                    view.choices
                        .iter()
                        .filter(|c| {
                            c.space() == Some(target.space.as_str()) || c.removal().is_some()
                        })
                        .map(|c| Some(c.action())),
                );
                let cards: Vec<_> = chosen
                    .flat_map(|selected| {
                        (1..=target.count).map(move |quantity| (quantity, selected))
                    })
                    .collect();
                for (quantity, selected) in cards {
                    let card = popover::piece_content(&view, target, quantity, selected);
                    for row in card.iter().flat_map(|card| &card.rows) {
                        let items: Vec<String> = row
                            .lines
                            .iter()
                            .filter(|(kind, _)| kind.is_on_commit())
                            .map(|(_, item)| item.text.clone())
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
            ("terror:finish", "a step tag"),
            ("terror:santiago:opposition", "space popover"),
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

    // The oracle that closes family (b) (OPS-4 resume, item 2): what a commit lists
    // ON COMMIT happens when it is committed, and what it changes of the kinds a list
    // states is listed. Each check reads the match as the seat observes it before and
    // after the real commit (`Game::submit`), not the preview that built the list.

    fn faction_named(name: &str) -> Option<Faction> {
        Faction::ALL.into_iter().find(|f| f.name() == name)
    }

    fn space_named<'a>(view: &'a Observation, name: &str) -> Option<&'a crate::Space> {
        view.spaces.iter().find(|s| s.name == name)
    }

    /// The pieces of `faction` in `space`, of one face or all.
    fn pieces_of(space: &crate::Space, faction: Faction, state: Option<crate::State>) -> u8 {
        space
            .pieces
            .iter()
            .filter(|p| p.faction == faction && state.is_none_or(|s| s == p.state))
            .map(|p| p.count)
            .sum()
    }

    fn standing(view: &Observation, faction: Faction) -> (i16, i16) {
        let s = &view.standings[faction.index()];
        (s.score, s.margin)
    }

    fn available_of(view: &Observation, faction: Faction, kind: crate::Kind) -> u8 {
        view.available
            .iter()
            .filter(|g| g.faction == faction && g.kind == kind)
            .map(|g| g.count)
            .sum()
    }

    fn control_words(c: Option<Faction>) -> String {
        c.map_or("none".to_owned(), |f| format!("{} Control", f.name()))
    }

    /// The box `faction` is recorded in on this card, as the observation holds it.
    fn box_of(view: &Observation, faction: Faction) -> Option<crate::SequenceBox> {
        let e = &view.eligibility;
        match faction {
            Faction::M26 => e.m26_box,
            Faction::Government => e.government_box,
            Faction::Syndicate => e.syndicate_box,
            Faction::Directorio => e.directorio_box,
        }
    }

    /// Whether `item` happened between `before` and `after`, for a commit in `actor`'s
    /// action (whose box it records),
    /// or `None` when the item is of a form this oracle does not read.
    fn happened(
        before: &Observation,
        after: &Observation,
        actor: Faction,
        item: &str,
    ) -> Option<bool> {
        use crate::{Kind, State};
        let num = |s: &str| s.trim().parse::<i16>().ok();
        // "Syndicate Resources 16 → 11", with Profit's cap note after it.
        if let Some((who, rest)) = item.split_once(" Resources ")
            && let Some(f) = faction_named(who)
            && let Some((a, b)) = rest.split_once(" → ")
        {
            let b = b.split(" (").next().unwrap_or(b);
            return Some(
                num(a) == Some(before.resources[f.index()].into())
                    && num(b) == Some(after.resources[f.index()].into()),
            );
        }
        // "26July takes 1–6 Resources from Government by the die, at least 1".
        if let Some((who, rest)) = item.split_once(" takes ")
            && let Some(f) = faction_named(who)
            && let Some((range, rest)) = rest.split_once(" Resources from ")
            && let Some(from) = faction_named(rest.split(" by ").next().unwrap_or(""))
            && let Some((lo, hi)) = range.split_once('–')
        {
            let took =
                i16::from(after.resources[f.index()]) - i16::from(before.resources[f.index()]);
            let gave = i16::from(before.resources[from.index()])
                - i16::from(after.resources[from.index()]);
            return Some(
                took == gave
                    && num(lo).is_some_and(|l| took >= l)
                    && num(hi).is_some_and(|h| took <= h),
            );
        }
        // "Syndicate 3 → 2 (margin -20 → -20)".
        if let Some((head, margin)) = item.split_once(" (margin ")
            && let Some((who, scores)) = head.split_once(' ')
            && let Some(f) = faction_named(who)
            && let Some((s0, s1)) = scores.split_once(" → ")
            && let Some((m0, m1)) = margin.trim_end_matches(')').split_once(" → ")
        {
            return Some(
                (num(s0), num(m0)) == (Some(standing(before, f).0), Some(standing(before, f).1))
                    && (num(s1), num(m1))
                        == (Some(standing(after, f).0), Some(standing(after, f).1)),
            );
        }
        // Profit's wording of the same standing: "Open Casinos 3 → 0", "Syndicate
        // margin -24 → -15".
        if let Some(rest) = item.strip_prefix("Open Casinos ")
            && let Some((a, b)) = rest.split_once(" → ")
        {
            let f = Faction::Syndicate;
            return Some(
                num(a) == Some(standing(before, f).0) && num(b) == Some(standing(after, f).0),
            );
        }
        if let Some((who, rest)) = item.split_once(" margin ")
            && let Some(f) = faction_named(who)
            && let Some((a, b)) = rest.split_once(" → ")
        {
            return Some(
                num(a) == Some(standing(before, f).1) && num(b) == Some(standing(after, f).1),
            );
        }
        // "Cash Available 4 → 3".
        if let Some(rest) = item.strip_prefix("Cash Available ")
            && let Some((a, b)) = rest.split_once(" → ")
        {
            return Some(
                num(a) == Some(before.cash_available.into())
                    && num(b) == Some(after.cash_available.into()),
            );
        }
        // "26July Guerrillas Available 13 → 11".
        if let Some((head, counts)) = item.split_once(" Available ")
            && let Some((who, kind)) = head.split_once(' ')
            && let Some(f) = faction_named(who)
            && let Some((a, b)) = counts.split_once(" → ")
        {
            let kind = match kind {
                "Guerrillas" => Kind::Guerrilla,
                "Troops" => Kind::Troops,
                "Police" | "Police cubes" => Kind::Police,
                "Bases" => Kind::Base,
                "Casinos" => Kind::Casino,
                _ => return None,
            };
            return Some(
                num(a) == Some(available_of(before, f, kind).into())
                    && num(b) == Some(available_of(after, f, kind).into()),
            );
        }
        // "Records Operation Only (R 2.3.4)", "Takes the Operation after the Event box (R
        // 2.3.4)". The acting faction's box, recorded by this commit.
        let taken = item.strip_prefix("Takes the ");
        let taken = taken.and_then(|rest| rest.split_once(" box ("));
        let recorded = item.strip_prefix("Records ");
        let recorded = recorded.and_then(|rest| rest.split_once(" ("));
        if let Some((name, _)) = taken.or(recorded) {
            return Some(
                box_of(before, actor) != box_of(after, actor)
                    && box_of(after, actor).is_some_and(|b| b.name() == name),
            );
        }
        // "Directorio · Ineligible for card 18 · executed the Event".
        if let Some((who, rest)) = item.split_once(" · ")
            && let Some(f) = faction_named(who)
            && let Some((status, rest)) = rest.split_once(" for card ")
        {
            let card = rest.split(" · ").next().and_then(num);
            let Some(next) = after.eligibility.next_card else {
                return Some(false);
            };
            return Some(
                card == after.preview_card.map(i16::from)
                    && next[f.index()].eligible == (status == "Eligible"),
            );
        }
        // "26July becomes Ineligible for card 18", "Government stays Eligible for
        // card 19": the faction's recorded box decides it (R 2.3.3, 2.3.7).
        for (verb, eligible) in [
            (" stays Eligible for card ", true),
            (" becomes Ineligible for card ", false),
        ] {
            if let Some((who, card)) = item.split_once(verb)
                && let Some(f) = faction_named(who)
            {
                let e = &after.eligibility;
                let recorded = match f {
                    Faction::M26 => e.m26_box,
                    Faction::Government => e.government_box,
                    Faction::Syndicate => e.syndicate_box,
                    Faction::Directorio => e.directorio_box,
                };
                let by_box = recorded.map(|b| (b == crate::SequenceBox::Pass) == eligible);
                let by_card = e.next_card.map(|n| n[f.index()].eligible == eligible);
                let by_m26 = (f == Faction::M26)
                    .then_some(e.m26_next_card)
                    .flatten()
                    .map(|n| n == eligible);
                return Some(
                    num(card) == before.preview_card.map(i16::from)
                        && by_card.or(by_m26).or(by_box) == Some(true),
                );
            }
        }
        // "Card 17, Alberto Bayo, keeps 26July Ineligible through card 18, Pact of Caracas".
        if item.starts_with("Card ") && item.contains(" Ineligible through card ") {
            return Some(
                after.eligibility.event_restriction.is_some()
                    && before.eligibility.event_restriction.is_none(),
            );
        }
        if item == "The pending Transfer request is withdrawn (local policy, #58)" {
            return Some(
                matches!(before.transfer, Some(crate::Transfer::Authorizing { .. }))
                    && after.transfer.is_none(),
            );
        }
        // Kidnap's roll before Santiago's Terror reserves what that Terror needs.
        if item.contains(" reserved for its Terror ") {
            let space = item.split(" and ").nth(1)?.split("'s ").next()?;
            return Some(
                before.owed_terror.is_none()
                    && after
                        .owed_terror
                        .as_deref()
                        .and_then(|id| after.spaces.iter().find(|s| s.id == id))
                        .is_some_and(|s| s.name.starts_with(space)),
            );
        }
        // Muscle's destination: "Havana: Government Police 4 → 6" (#558).
        if let Some((space, counts)) = item.split_once(": Government ")
            && let Some((kind, counts)) = counts.split_once(' ')
            && let Some(kind) = [("Police", Kind::Police), ("Troops", Kind::Troops)]
                .into_iter()
                .find_map(|(name, k)| (name == kind).then_some(k))
            && let Some((a, b)) = counts.split_once(" → ")
            && let (Some(a), Some(b)) = (num(a), num(b))
        {
            let held = |v: &Observation| -> i16 {
                space_named(v, space).map_or(0, |s| {
                    s.pieces
                        .iter()
                        .filter(|p| p.faction == Faction::Government && p.kind == kind)
                        .map(|p| i16::from(p.count))
                        .sum()
                })
            };
            return Some((a, b) == (held(before), held(after)));
        }
        // "Muscle moves 1 Police from Camagüey City (2 → 1)".
        if let Some((moved, rest)) = item
            .strip_prefix("Muscle moves ")
            .and_then(|rest| rest.split_once(" from "))
            && let Some((space, counts)) = rest.split_once(" (")
            && let Some((a, b)) = counts.trim_end_matches(')').split_once(" → ")
            && let Some((n, kind)) = moved.split_once(' ')
        {
            let kind = if kind == "Police" {
                Kind::Police
            } else {
                Kind::Troops
            };
            let held = |v: &Observation| -> i16 {
                space_named(v, space).map_or(0, |s| {
                    s.pieces
                        .iter()
                        .filter(|p| p.faction == Faction::Government && p.kind == kind)
                        .map(|p| i16::from(p.count))
                        .sum()
                })
            };
            return Some(
                num(a) == Some(held(before))
                    && num(b) == Some(held(after))
                    && num(n) == Some(held(before) - held(after)),
            );
        }
        // "Government keeps its Cash", which the question asked of it.
        if let Some(f) = item.strip_suffix(" keeps its Cash").and_then(faction_named) {
            let held =
                |v: &Observation| v.spaces.iter().map(|s| s.cash.clone()).collect::<Vec<_>>();
            return Some(
                before.cash_ask == Some(f)
                    && after.cash_ask != Some(f)
                    && held(before) == held(after),
            );
        }
        // "Government transfers its Cash or keeps it before Syndicate's action ends".
        if let Some((who, acts)) = item.split_once(" transfers its Cash or keeps it before ") {
            let acts = acts.strip_suffix("'s action ends").and_then(faction_named);
            return Some(
                after.cash_ask == Some(faction_named(who)?)
                    && acts.is_some()
                    && after.executing == acts,
            );
        }
        if item == "Profit is then used for this action (R 4.1, 4.5.1)" {
            return Some(after.profit.as_ref().is_some_and(|p| p.committed));
        }
        // "Syndicate holds 1 Cash in Havana".
        if let Some((who, space)) = item.split_once(" holds 1 Cash in ")
            && let Some(f) = faction_named(who)
        {
            let held = |v: &Observation| -> u8 {
                space_named(v, space).map_or(0, |s| {
                    s.cash
                        .iter()
                        .filter(|c| c.faction == f)
                        .map(|c| c.cash)
                        .sum()
                })
            };
            return Some(held(after) == held(before) + 1);
        }
        // Space items: "Havana: …".
        let (place, rest) = item.split_once(": ")?;
        let (b, a) = (space_named(before, place)?, space_named(after, place)?);
        if rest == "Terror marker placed" {
            return Some(a.terror == b.terror + 1);
        }
        if let Some((from, to)) = rest.split_once(" → ") {
            // A change of Control, or of support.
            if (from == "none" || from.ends_with(" Control"))
                && (to == "none" || to.ends_with(" Control"))
            {
                return Some(
                    control_words(b.control()) == from && control_words(a.control()) == to,
                );
            }
            let levels = |l: i8| crate::game::support_level(l);
            if levels(b.support) == from && levels(a.support) == to {
                return Some(true);
            }
        }
        // Cash that moves with a returned holder: "Havana: 1 Cash goes back to
        // Available", "Havana: 1 Cash goes under Government's Troops, Government
        // owns it".
        if let Some((cash, dest)) = rest.split_once(" Cash goes ") {
            let n = num(cash)?;
            let total = |v: &Observation, s: &crate::Space| -> i16 {
                let _ = v;
                s.cash.iter().map(|c| i16::from(c.cash)).sum()
            };
            return Some(if dest.starts_with("back to Available") {
                total(after, a) == total(before, b) - n
                    && after.cash_available > before.cash_available
            } else {
                let owner = dest
                    .rsplit(", ")
                    .next()
                    .and_then(|o| {
                        o.strip_suffix(" still owns it")
                            .or_else(|| o.strip_suffix(" owns it"))
                    })
                    .and_then(faction_named)?;
                let owned = |s: &crate::Space| -> i16 {
                    s.cash
                        .iter()
                        .filter(|c| c.faction == owner)
                        .map(|c| i16::from(c.cash))
                        .sum()
                };
                let kept = dest.ends_with(" still owns it");
                // A transfer names its giver; a returned holder's Cash does not.
                let given = dest.starts_with("from ");
                let receiver = dest.split_once(" to ").map_or(dest, |(_, to)| to);
                let receiver_kind = if receiver.contains("Troops") {
                    Some(Kind::Troops)
                } else if receiver.contains("Police") {
                    Some(Kind::Police)
                } else if receiver.contains("Guerrilla") {
                    Some(Kind::Guerrilla)
                } else {
                    None
                };
                if kept || (!given && before.executing == Some(owner)) {
                    total(after, a) == total(before, b)
                        && owned(a) == owned(b)
                        && a.cash.iter().any(|c| {
                            c.faction == owner && receiver_kind.is_none_or(|k| c.kind == k)
                        })
                } else {
                    total(after, a) == total(before, b) && owned(a) == owned(b) + n
                }
            });
        }
        // Pieces: "2 Underground 26July Guerrillas placed", "1 26July Base returns to
        // Available", "1 Syndicate Casino open → closed", "1 26July Guerrilla
        // Underground → Active".
        let (n, words) = rest.split_once(' ')?;
        let n = num(n)?;
        let f = words.split(' ').find_map(faction_named)?;
        // The kind and, before the faction, the face the item names.
        let kind = words.split(' ').find_map(|w| match w {
            "Troop" | "Troops" => Some(Kind::Troops),
            "Police" => Some(Kind::Police),
            "Guerrilla" | "Guerrillas" => Some(Kind::Guerrilla),
            "Base" | "Bases" => Some(Kind::Base),
            "Casino" | "Casinos" => Some(Kind::Casino),
            _ => None,
        })?;
        let face = match words.split(' ').next() {
            Some("Underground") => Some(State::Underground),
            Some("Active") => Some(State::Active),
            Some("open") => Some(State::Open),
            Some("closed") => Some(State::Closed),
            _ => None,
        };
        let of_kind = |s: &crate::Space, state: Option<State>| -> i16 {
            s.pieces
                .iter()
                .filter(|p| {
                    p.faction == f && p.kind == kind && state.is_none_or(|st| st == p.state)
                })
                .map(|p| i16::from(p.count))
                .sum()
        };
        if words.ends_with(" placed") {
            return Some(of_kind(a, face) - of_kind(b, face) == n);
        }
        if words.ends_with(" to Available") {
            // Bribe may turn others of the same face over beside the removal (#559), so
            // the Guerrillas its other face gained did not return.
            let turned = match face {
                Some(face @ (State::Underground | State::Active)) => {
                    let other = Some(match face {
                        State::Underground => State::Active,
                        _ => State::Underground,
                    });
                    (of_kind(a, other) - of_kind(b, other)).max(0)
                }
                _ => 0,
            };
            return Some(of_kind(b, face) - of_kind(a, face) - turned == n);
        }
        if let Some((_, to)) = words.rsplit_once(" → ") {
            let state = match to {
                "Active" => State::Active,
                "Underground" => State::Underground,
                "closed" => State::Closed,
                "open" => State::Open,
                _ => return None,
            };
            let faced = |s: &crate::Space| i16::from(pieces_of(s, f, Some(state)));
            return Some(faced(a) - faced(b) == n);
        }
        None
    }

    /// One change, and the words some item must hold to name it: any of the
    /// alternatives, each a set of words one item holds together.
    type Change = (String, Vec<Vec<String>>);

    fn words(alternatives: &[&[&str]]) -> Vec<Vec<String>> {
        alternatives
            .iter()
            .map(|all| all.iter().map(|w| (*w).to_owned()).collect())
            .collect()
    }

    /// The changes of the kinds a list states, from `before` to `after`, with the
    /// words that must appear in some item: each Resource balance, each standing,
    /// each Control change, each Terror marker, each space whose pieces or Cash
    /// changed, the Cash and Available Forces counts, each box recorded, the
    /// card-end Eligibility, 26July's own Eligibility and an Event's restriction.
    ///
    /// The current card's `passed` flag changes at the Pass commit itself and must be
    /// named by its box item ("Records Pass"); its `eligible` flags change when the card
    /// ends, with the card-end Eligibility above. Nothing of these kinds is left out.
    fn listed_kind_changes(before: &Observation, after: &Observation) -> Vec<Change> {
        let mut out: Vec<Change> = vec![];
        for f in Faction::ALL {
            let (b, a) = (before.resources[f.index()], after.resources[f.index()]);
            if b != a {
                let name = f.name();
                out.push((
                    format!("{name} Resources {b} → {a}"),
                    words(&[
                        &[&format!("{name} Resources {b} → {a}")],
                        // Kidnap's roll names the taker and the payer of its range.
                        &[&format!("{name} takes "), " by the die"],
                        &[" takes ", &format!(" Resources from {name} by the die")],
                    ]),
                ));
            }
            let (b, a) = (standing(before, f), standing(after, f));
            if b != a {
                out.push((
                    format!("{} standing {b:?} → {a:?}", f.name()),
                    words(&[
                        &[&format!(
                            "{} {} → {} (margin {} → {})",
                            f.name(),
                            b.0,
                            a.0,
                            b.1,
                            a.1
                        )],
                        &[&format!("Open Casinos {} → {}", b.0, a.0)],
                        &[&format!("{} margin {} → {}", f.name(), b.1, a.1)],
                    ]),
                ));
            }
            // A box this commit records.
            if box_of(before, f) != box_of(after, f)
                && let Some(recorded) = box_of(after, f)
            {
                let name = recorded.name();
                let taken = format!("Takes the {name} box (");
                out.push((
                    format!("{} box {name}", f.name()),
                    words(&[&[&format!("Records {name} (")], &[&taken]]),
                ));
            }
            // Available Forces, by kind: an Available item, or a return to Available
            // naming the faction and kind (a returned piece adds to Available).
            for (kind, plural, one) in [
                (crate::Kind::Guerrilla, "Guerrillas", "Guerrilla"),
                (crate::Kind::Troops, "Troops", "Troop"),
                (crate::Kind::Police, "Police cubes", "Police"),
                (crate::Kind::Base, "Bases", "Base"),
                (crate::Kind::Casino, "Casinos", "Casino"),
            ] {
                let (b, a) = (available_of(before, f, kind), available_of(after, f, kind));
                if b != a {
                    let name = f.name();
                    out.push((
                        format!("{name} {plural} Available {b} → {a}"),
                        words(&[
                            &[&format!("{name} {plural} Available {b} → {a}")],
                            &[name, one, "to Available"],
                        ]),
                    ));
                }
            }
        }
        for f in Faction::ALL {
            // A Pass on this card (R 2.3.3).
            if !before.passed[f.index()] && after.passed[f.index()] {
                out.push((
                    format!("{} passed", f.name()),
                    words(&[&["Records Pass ("]]),
                ));
            }
            // The current card's Eligibility flags, set when the card ends.
            if before.eligible[f.index()] != after.eligible[f.index()] {
                let item = format!("{} · ", f.name());
                out.push((
                    format!("{} eligible flag", f.name()),
                    words(&[&[&item, " for card "]]),
                ));
            }
        }
        // Cash Available.
        if before.cash_available != after.cash_available {
            let item = format!(
                "Cash Available {} → {}",
                before.cash_available, after.cash_available
            );
            out.push((item.clone(), words(&[&[&item]])));
        }
        // The card-end Eligibility, once this commit ends the card (R 2.3.7).
        if before.eligibility.next_card.is_none()
            && let Some(next) = after.eligibility.next_card
            && let Some(card) = after.preview_card
        {
            for r in next {
                let status = if r.eligible { "Eligible" } else { "Ineligible" };
                let item = format!("{} · {status} for card {card} · ", r.faction.name());
                out.push((item.clone(), words(&[&[&item]])));
            }
        }
        // 26July's own Eligibility for the next card, recorded when its action ends.
        if before.eligibility.m26_next_card != after.eligibility.m26_next_card
            && let Some(eligible) = after.eligibility.m26_next_card
            && after.preview_card.is_some()
        {
            let item = if eligible {
                "26July stays Eligible for card "
            } else {
                "26July becomes Ineligible for card "
            };
            out.push((item.to_owned(), words(&[&[item]])));
        }
        // An Event's restriction (card 17's shaded text).
        if before.eligibility.event_restriction.is_none()
            && after.eligibility.event_restriction.is_some()
        {
            out.push((
                "the Event's restriction".into(),
                words(&[&["Ineligible through card "]]),
            ));
        }
        for (b, a) in before.spaces.iter().zip(&after.spaces) {
            if b.control() != a.control() {
                let words = format!(
                    "{}: {} → {}",
                    b.name,
                    control_words(b.control()),
                    control_words(a.control())
                );
                out.push((words.clone(), vec![vec![words]]));
            }
            if a.terror > b.terror {
                let words = format!("{}: Terror marker placed", b.name);
                out.push((words.clone(), vec![vec![words]]));
            }
            // Each faction's pieces of a kind that changed in number or face here: an
            // item naming the space, the faction and the kind.
            for f in Faction::ALL {
                for (kind, word) in [
                    (crate::Kind::Guerrilla, "Guerrilla"),
                    (crate::Kind::Troops, "Troop"),
                    (crate::Kind::Police, "Police"),
                    (crate::Kind::Base, "Base"),
                    (crate::Kind::Casino, "Casino"),
                ] {
                    let faces = |s: &crate::Space| -> Vec<(crate::State, u8)> {
                        let mut faces: Vec<_> = s
                            .pieces
                            .iter()
                            .filter(|p| p.faction == f && p.kind == kind && p.count > 0)
                            .map(|p| (p.state, p.count))
                            .collect();
                        faces.sort_by_key(|(state, _)| *state as u8);
                        faces
                    };
                    if faces(a) != faces(b) {
                        let space = format!("{}: ", b.name);
                        // Profit's Close side, as the owner selected it (#358), counts
                        // the Casinos it closes ("Open Casinos 3 → 1") and names each
                        // space by its Control change and its selection row, not by a
                        // flip item: a closed Casino is named by that count.
                        let profit_count = kind == crate::Kind::Casino && f == Faction::Syndicate;
                        let mut alternatives =
                            vec![vec![space.clone(), f.name().to_owned(), word.to_owned()]];
                        if profit_count {
                            alternatives.push(vec!["Open Casinos ".to_owned()]);
                        }
                        // Muscle names what each origin gives (#558).
                        if f == Faction::Government {
                            alternatives.push(vec![
                                "Muscle moves ".to_owned(),
                                word.to_owned(),
                                format!(" from {} (", b.name),
                            ]);
                        }
                        out.push((format!("{space}{} {word}", f.name()), alternatives));
                    }
                }
            }
            // Cash moved onto or off a holder in this space.
            if a.cash != b.cash {
                out.push((
                    format!("{}: Cash", b.name),
                    words(&[
                        &[&format!("{}: ", b.name), " Cash "],
                        &[&format!("Cash in {}", b.name)],
                    ]),
                ));
            }
        }
        out
    }

    /// The final review's close (OPS-4 resume, item 2): for every commit offered in
    /// the real positions the tests reach, `positions()` with the free Rally after
    /// the unshaded Event, 26July's plain removal, Finish Terror's withdrawal of a
    /// pending request after a resolved space (#563) and the Profit holder's return with its Cash destinations, the commit is applied
    /// to a copy and each ON COMMIT item must have happened; and every change of a
    /// kind a list states (Resources, standings, Control, Terror markers, pieces in a
    /// space) must be named by an item.
    ///
    /// At each position and each applied commit's state, the decision panel's layout is
    /// checked ([`check_panel_layout`], #370): its rows' clearance, which guards how far
    /// it grows, and its fit in the window. The output reports its largest growth, a
    /// bound over the states reached, not over all play.
    ///
    /// Not checked: commits that state their results elsewhere by the owner's ruling
    /// (the Resource transfer modal's give, ask and authorize, S2; the paid Rally
    /// popover's grid, S1, whose commit still lists its items and is checked), and
    /// the card advance, which commits no action's result.
    #[test]
    fn every_on_commit_item_happens_and_every_listed_kind_of_change_is_listed() {
        let mut checked = 0;
        // What each case the 94-commit test missed was checked with.
        let mut cases: std::collections::BTreeMap<&str, usize> = Default::default();
        let mut forms: std::collections::BTreeSet<String> = Default::default();
        let mut failures: Vec<String> = vec![];
        let mut layouts = PanelLayouts::default();
        for (at, game) in positions() {
            let before = game.observe();
            let at = format!("card {} after {at}", before.current_card);
            check_panel_layout(&at, &before, &mut layouts, &mut failures);
            for choice in before.choices.iter().filter(|c| c.supported) {
                let action = choice.action();
                if action == "advance-card"
                    || choice.transfer().is_some()
                    || matches!(action, "transfer" | "authorize")
                    || action.starts_with("authorize:")
                {
                    continue;
                }
                let mut copy = game.clone();
                if let Err(refusal) = copy.submit(choice.owner, before.revision, &choice.id) {
                    // A supported commit the authority refuses is a finding itself.
                    failures.push(format!("{at}: {action}: refused on submit: {refusal}"));
                    continue;
                }
                let after = copy.observe();
                checked += 1;
                check_panel_layout(
                    &format!("{at} + {action}"),
                    &after,
                    &mut layouts,
                    &mut failures,
                );
                let items: Vec<&str> = choice.on_commit().iter().map(|i| i.text.as_str()).collect();
                let has = |words: &str| items.iter().any(|i| i.contains(words));
                for (case, applies) in [
                    (
                        "free Rally after the unshaded Event",
                        action.starts_with("rally:") && !items.is_empty(),
                    ),
                    (
                        "holder return with its Cash destination",
                        action.contains(":holder:") && has(" Cash goes "),
                    ),
                    (
                        "plain removal",
                        action.starts_with("remove:") && has("to Available") && !has("Cash"),
                    ),
                    (
                        "Finish Terror withdrawing a pending request",
                        action == "terror:finish" && has("request is withdrawn"),
                    ),
                ] {
                    if applies {
                        *cases.entry(case).or_default() += 1;
                    }
                }
                for item in &items {
                    // The faction whose action the commit records: the Event's executor
                    // during the free Rally and the Manifesto, else the deciding faction.
                    let executor = before.also_executing.or(before.executing);
                    let actor = executor.unwrap_or(choice.owner);
                    match happened(&before, &after, actor, item) {
                        Some(true) => {}
                        Some(false) => {
                            failures.push(format!("{at}: {action}: \"{item}\" did not happen"))
                        }
                        None => {
                            forms.insert(item.to_string());
                        }
                    }
                }
                for (change, alternatives) in listed_kind_changes(&before, &after) {
                    if !items.iter().any(|item| {
                        alternatives
                            .iter()
                            .any(|all| all.iter().all(|w| item.contains(w.as_str())))
                    }) {
                        failures.push(format!(
                            "{at}: {action}: {change} is not listed ({items:?})"
                        ));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        assert_eq!(cases.len(), 4, "cases checked: {cases:?}");
        eprintln!("cases: {cases:?}");
        assert!(
            forms.is_empty(),
            "items of a form the oracle does not read: {forms:?}"
        );
        eprintln!("commits checked: {checked}");
        eprintln!(
            "decision panel: {} states ({} route positions, {checked} applied commits), {} \
             draw the decision panel, {} distinct layouts checked",
            layouts.states,
            layouts.states - checked,
            layouts.decision,
            layouts.layouts
        );
        match &layouts.largest {
            Some((growth, at)) => {
                eprintln!("largest growth {growth:.1} reference px, at {at}")
            }
            None => eprintln!("largest growth: the panel never grows"),
        }
    }
}
