//! Government's Air Strike Special Activity (R 4.1, 4.1.1, 4.2.2, 1.4.5).
//!
//! In exactly 1 Province or Economic Center (never a City), not necessarily one the
//! Operation selected (R 4.1.1), removes 1 Active Guerrilla of a chosen Insurgent
//! faction or, only when that faction has no Guerrillas there at all (Underground ones
//! included; Oerjan Ariander, BGG "Airstrike and Base", 13 Jul 2017), removes 1 of its
//! Bases or closes 1 open Casino (R 1.4.5). It accompanies only Garrison, Sweep or
//! Assault, once per Operation, never a Limited Operation (R 2.3.5, 4.1), and not while
//! the US Alliance is Embargoed (R 6.3.1).
use super::cash::{CashRemoval, CashRemovalStart, LetGoPolicy, RemovedPick};
use super::*;

pub(crate) const OPEN: &str = "air-strike";
pub(crate) const STRIKE_PREFIX: &str = "air-strike:strike:";
pub(crate) const CASH_PREFIX: &str = "air-strike:";
pub(crate) const CANCEL: &str = "air-strike:cancel";
/// The remedy on Train's disabled row while Back can still reach an Operation it accompanies.
pub(crate) const BACK_REMEDY: &str = "Go back and choose Garrison, Sweep or Assault";
const OPERATIONS: [&str; 3] = [
    "government:garrison",
    "government:sweep",
    "government:assault",
];

const FACTION: Faction = Faction::Government;
const RULE: &str = "R 4.1, 4.2.2";
const LIMITED_RULE: &str = "R 2.3.5, 4.1, 4.2.2";
const TRAIN_RULE: &str = "R 4.1.1, 4.2.2";
const EMBARGO_RULE: &str = "R 4.2.2, 6.3.1";
const INSURGENTS: [Faction; 3] = [Faction::M26, Faction::Directorio, Faction::Syndicate];

/// The piece an Air Strike hits (R 4.2.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AirStrikeTarget {
    /// 1 Active Guerrilla.
    Guerrilla,
    /// 1 Base, only when its faction has no Guerrillas in the space.
    Base,
    /// 1 open Casino closed, only when Syndicate has no Guerrillas in the space (R 1.4.5).
    Casino,
}

impl AirStrikeTarget {
    fn slug(self) -> &'static str {
        match self {
            Self::Guerrilla => "guerrilla",
            Self::Base => "base",
            Self::Casino => "casino",
        }
    }

    fn from_slug(slug: &str) -> Option<Self> {
        [Self::Guerrilla, Self::Base, Self::Casino]
            .into_iter()
            .find(|target| target.slug() == slug)
    }

    /// The struck piece and what happens to it: "Active Guerrilla removed".
    fn words(self) -> &'static str {
        match self {
            Self::Guerrilla => "Active Guerrilla removed",
            Self::Base => "Base removed",
            Self::Casino => "Casino closed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AirStrikeOutcome {
    pub space: String,
    pub faction: Faction,
    pub target: AirStrikeTarget,
    /// Dispositions of any Cash held by the struck Active Guerrilla (R 4.2.2, 4.5.2).
    pub cash: Vec<CashDisposition>,
}

impl AirStrikeOutcome {
    /// "Air Strike · Oriente · 26July Active Guerrilla removed".
    pub fn summary(&self, space_name: &str) -> String {
        format!(
            "Air Strike · {space_name} · {} {}",
            self.faction.name(),
            self.target.words()
        )
    }

    /// Air Strike as a DONE or ON COMMIT item.
    pub fn done(&self, space_name: &str) -> ResultItem {
        let removed = |kind, state| {
            let piece = Shown::pieces(self.faction, kind, state, 1);
            PieceLine::new(space_name, [piece]).say("removed")
        };
        let line = match self.target {
            AirStrikeTarget::Guerrilla => removed(Kind::Guerrilla, State::Active),
            AirStrikeTarget::Base => removed(Kind::Base, State::Ordinary),
            AirStrikeTarget::Casino => PieceLine::closed(space_name, 1),
        };
        ResultItem::new(self.summary(space_name)).drawn(line.say("Air Strike"))
    }

    /// Any Cash transferred or returned to Available by this Air Strike, as drawn result items.
    pub fn cash_items(&self) -> Vec<ResultItem> {
        self.cash.iter().map(CashDisposition::done).collect()
    }

    /// The newspaper and report sentence: "Government's Air Strike removed 1 Active
    /// 26July Guerrilla in Oriente."
    pub fn sentence(&self, space_name: &str) -> String {
        let faction = self.faction.name();
        match self.target {
            AirStrikeTarget::Guerrilla => format!(
                "Government's Air Strike removed 1 Active {faction} Guerrilla in {space_name}."
            ),
            AirStrikeTarget::Base => {
                format!("Government's Air Strike removed 1 {faction} Base in {space_name}.")
            }
            AirStrikeTarget::Casino => {
                format!("Government's Air Strike closed 1 Syndicate Casino in {space_name}.")
            }
        }
    }

    /// Cash disposition sentences for Action reports.
    pub fn cash_report_sentences(&self) -> Vec<String> {
        self.cash
            .iter()
            .map(CashDisposition::report_sentence)
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum AirStrikePhaseView {
    Selecting,
    ResolvingCash,
    Used,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AirStrikeView {
    pub phase: AirStrikePhaseView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<AirStrikeOutcome>,
}

impl AirStrikeView {
    /// Whether Air Strike is open, awaiting its space and target on the map.
    pub fn is_open(&self) -> bool {
        self.phase == AirStrikePhaseView::Selecting
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum AirStrike {
    Selecting,
    ResolvingCash {
        faction: Faction,
        target: AirStrikeTarget,
        removal: CashRemoval,
    },
    Used(AirStrikeOutcome),
}

/// Whether `action` selects an Air Strike target (`air-strike:strike:...`).
pub(super) fn resolves(action: &str) -> bool {
    action.starts_with(STRIKE_PREFIX)
}

/// Whether `action` answers a pending Air Strike Cash question (`air-strike:cash:...`).
pub(super) fn is_cash_action(action: &str) -> bool {
    cash::is_disposal_action(CASH_PREFIX, action)
}

fn count(space: &Space, faction: Faction, kind: Kind, state: Option<State>) -> u8 {
    space
        .pieces
        .iter()
        .filter(|p| p.faction == faction && p.kind == kind && state.is_none_or(|s| s == p.state))
        .map(|p| p.count)
        .sum()
}

/// Whether Air Strike may occur in `space` at all: a Province or Economic Center (R 4.2.2).
fn strikable_terrain(space: &Space) -> bool {
    space.terrain != Terrain::City
}

/// `faction`'s piece an Air Strike could hit in `space`, if any (R 4.2.2, 1.4.5): an
/// Active Guerrilla, or with no Guerrilla of that faction there, a Base or an open
/// Casino. A closed Casino alone is no target, since closing it has no effect (local
/// policy, #554).
fn target_of(space: &Space, faction: Faction) -> Option<AirStrikeTarget> {
    if !strikable_terrain(space) {
        return None;
    }
    if count(space, faction, Kind::Guerrilla, Some(State::Active)) > 0 {
        return Some(AirStrikeTarget::Guerrilla);
    }
    if count(space, faction, Kind::Guerrilla, None) > 0 {
        return None;
    }
    if count(space, faction, Kind::Base, None) > 0 {
        return Some(AirStrikeTarget::Base);
    }
    if faction == Faction::Syndicate && count(space, faction, Kind::Casino, Some(State::Open)) > 0 {
        return Some(AirStrikeTarget::Casino);
    }
    None
}

/// Every exposed target the map offers in `space` (R 4.2.2, 1.4.5).
fn targets(space: &Space) -> Vec<(Faction, AirStrikeTarget)> {
    INSURGENTS
        .into_iter()
        .filter_map(|faction| Some((faction, target_of(space, faction)?)))
        .collect()
}

fn strike_action(space: &Space, faction: Faction, target: AirStrikeTarget, suffix: &str) -> String {
    format!(
        "{STRIKE_PREFIX}{}:{}:{}{suffix}",
        space.id,
        faction.slug(),
        target.slug()
    )
}

fn strike_label(faction: Faction, target: AirStrikeTarget) -> String {
    match target {
        AirStrikeTarget::Guerrilla => format!("Remove {} Active Guerrilla", faction.name()),
        AirStrikeTarget::Base => format!("Remove {} Base", faction.name()),
        AirStrikeTarget::Casino => "Close Syndicate Casino".into(),
    }
}

fn strike_explanation(
    space: &Space,
    faction: Faction,
    target: AirStrikeTarget,
    cash_held: u8,
    has_other_piece: bool,
) -> String {
    let name = faction.name();
    match target {
        AirStrikeTarget::Guerrilla if cash_held > 0 && has_other_piece => format!(
            "Remove 1 Active {name} Guerrilla holding {} from {} to Available (R 4.2.2). Before it leaves, {name} chooses where each Cash marker goes in {} or removes it to Available (R 4.5.2). Control updates immediately (R 1.7).",
            cash::cash_words(cash_held),
            space.name,
            space.name
        ),
        AirStrikeTarget::Guerrilla if cash_held > 0 => format!(
            "Remove 1 Active {name} Guerrilla holding {} from {} to Available (R 4.2.2). With no other Guerrilla or cube in {}, its Cash goes back to Available (R 4.5.2). Control updates immediately (R 1.7).",
            cash::cash_words(cash_held),
            space.name,
            space.name
        ),
        AirStrikeTarget::Guerrilla => format!(
            "Remove 1 Active {name} Guerrilla from {} to Available (R 4.2.2). Control updates immediately (R 1.7).",
            space.name
        ),
        AirStrikeTarget::Base => format!(
            "{name} has no Guerrilla in {}, so its Base is exposed: remove 1 {name} Base to Available (R 4.2.2). Control updates immediately (R 1.7).",
            space.name
        ),
        AirStrikeTarget::Casino => format!(
            "Syndicate has no Guerrilla in {}, so close 1 open Casino there (R 4.2.2, 1.4.5). A closed Casino counts for neither Control nor Syndicate's open Casinos (R 1.7).",
            space.name
        ),
    }
}

impl Game {
    pub(crate) fn selecting_air_strike(&self) -> bool {
        self.operations.air_strike() == Some(&AirStrike::Selecting)
    }

    pub(crate) fn resolving_air_strike_cash(&self) -> bool {
        matches!(
            self.operations.air_strike(),
            Some(AirStrike::ResolvingCash { .. })
        )
    }

    pub(super) fn air_strike_cash_removal(&self) -> Option<&CashRemoval> {
        match self.operations.air_strike() {
            Some(AirStrike::ResolvingCash { removal, .. }) => Some(removal),
            _ => None,
        }
    }

    pub(super) fn air_strike_outcome(&self) -> Option<&AirStrikeOutcome> {
        match self.operations.air_strike() {
            Some(AirStrike::Used(outcome)) => Some(outcome),
            _ => None,
        }
    }

    pub(super) fn air_strike_view(&self) -> Option<AirStrikeView> {
        self.operations.air_strike().map(|state| match state {
            AirStrike::Selecting => AirStrikeView {
                phase: AirStrikePhaseView::Selecting,
                outcome: None,
            },
            AirStrike::ResolvingCash { .. } => AirStrikeView {
                phase: AirStrikePhaseView::ResolvingCash,
                outcome: None,
            },
            AirStrike::Used(outcome) => AirStrikeView {
                phase: AirStrikePhaseView::Used,
                outcome: Some(outcome.clone()),
            },
        })
    }

    /// Whether any Province or Economic Center holds a target Air Strike may hit now.
    fn air_strike_has_target(&self) -> bool {
        self.spaces.iter().any(|space| !targets(space).is_empty())
    }

    /// Why Air Strike cannot be opened in the open Government Operation, before payment
    /// is considered: Train, a Limited Operation, Embargo, or no target on the map.
    fn air_strike_refusal(&self) -> Option<(&'static str, Said)> {
        if self.operations.train().is_some() {
            Some((
                TRAIN_RULE,
                "Air Strike does not accompany Train (R 4.2.2).".into(),
            ))
        } else if self.operations.limited() {
            Some((
                LIMITED_RULE,
                "A Limited Operation takes no Special Activity.".into(),
            ))
        } else if !self.alliance.allows_air_strike() {
            Some((
                EMBARGO_RULE,
                "The US Alliance is Embargoed: no Air Strike (R 4.2.2, 6.3.1).".into(),
            ))
        } else if self.air_strike_has_target() {
            None
        } else {
            Some((
                RULE,
                "No Province or economic center holds an Active Guerrilla, or a Base or open Casino whose faction has no Guerrilla there (R 4.2.2).".into(),
            ))
        }
    }

    /// Whether Government, still free to leave an uncommitted Train, could take Back and
    /// open an Operation in which Air Strike is offered. Built from the action choice that
    /// Back returns to, as `train_back_choice` lists its options, so that asking never
    /// replays Back through this Train's own choices.
    fn air_strike_after_back(&self) -> bool {
        if self.operations.train().is_none() || !self.operation_may_go_back() {
            return false;
        }
        let mut left = self.clone();
        left.leave_operation();
        OPERATIONS.into_iter().any(|operation| {
            let mut opened = left.clone();
            opened.apply(operation).is_ok()
                && opened
                    .air_strike_offer()
                    .is_some_and(|choice| choice.supported)
        })
    }

    /// The Air Strike row inside Government's Train, Garrison, Sweep or Assault.
    ///
    /// It stays listed and disabled, with its rule, where it cannot be taken: in Train
    /// (R 4.2.2), in a Limited Operation (R 2.3.5), while Embargoed (R 6.3.1) or with no
    /// target. Before the Operation's first paid space, opening it waits until Government
    /// holds the Operation's cost (local policy extending #563 and #553).
    pub(super) fn air_strike_offer(&self) -> Option<Choice> {
        if !self.government_activity_phase() {
            return None;
        }
        if let Some((rule, why)) = self.air_strike_refusal() {
            let mut choice = self.offer(OPEN, "Air Strike", false, rule, why);
            if !self.air_strike_after_back() {
                return Some(choice.refused_as(Refusal::Rules));
            }
            choice.remedies.push(BACK_REMEDY.into());
            return Some(choice.refused_as(Refusal::OtherOperation));
        }
        let cost = self.coin_cost();
        let balance = self.resources[FACTION.index()];
        let possible = self.government_operation_paid() || balance >= cost;
        let mut choice = self.offer(
            OPEN,
            "Air Strike",
            possible,
            RULE,
            if possible {
                "In 1 Province or economic center, remove 1 Active Guerrilla or, where its faction has no Guerrilla, 1 of its Bases or open Casinos (R 4.2.2).".to_owned()
            } else {
                format!(
                    "Government has {} and needs {} for its accompanying Operation before committing an early Air Strike (R 4.1, 6.3.1; local policy, #554).",
                    resources(balance),
                    resources(cost)
                )
            },
        )
        .refused_as(Refusal::Rules);
        if !possible && self.balance_after_transfers(FACTION) >= cost {
            choice.needs_transfer();
        }
        Some(choice)
    }

    /// The one-line map reason for `space` while Air Strike is open.
    pub(super) fn air_strike_reason(&self, space: &Space) -> String {
        if !strikable_terrain(space) {
            return "City: no Air Strike".into();
        }
        if !targets(space).is_empty() {
            return "Air Strike here".into();
        }
        let protected = INSURGENTS.into_iter().any(|faction| {
            count(space, faction, Kind::Guerrilla, Some(State::Underground)) > 0
                && (count(space, faction, Kind::Base, None) > 0
                    || count(space, faction, Kind::Casino, Some(State::Open)) > 0)
        });
        if protected {
            "Guerrillas protect the Base".into()
        } else {
            "No exposed piece".into()
        }
    }

    pub(super) fn air_strike_choices(&self) -> Vec<Choice> {
        if let Some(removal) = self.air_strike_cash_removal() {
            return removal.choices(
                self,
                CASH_PREFIX,
                "R 4.2.2, 4.5.2",
                CashQuestionAction::AirStrike,
            );
        }
        let mut choices = Vec::new();
        if !self.selecting_air_strike() {
            return choices;
        }
        for space in &self.spaces {
            for (faction, target) in targets(space) {
                if target == AirStrikeTarget::Guerrilla {
                    let piece = (faction, Kind::Guerrilla, State::Active);
                    for way in Pick::one(space, piece) {
                        let cash_held = way.pick.cash(space);
                        let has_other = cash_held > 0
                            && space
                                .without(&way.pick)
                                .is_some_and(|after| !cash::cash_holders(&after).is_empty());
                        let rule = if cash_held > 0 {
                            "R 4.2.2, 4.5.2"
                        } else {
                            RULE
                        };
                        choices.push(
                            self.offer(
                                &strike_action(space, faction, target, &way.id),
                                strike_label(faction, target),
                                true,
                                rule,
                                strike_explanation(space, faction, target, cash_held, has_other),
                            )
                            .picking(way.words.as_deref())
                            .at(&space.id, true),
                        );
                    }
                } else {
                    choices.push(
                        self.offer(
                            &strike_action(space, faction, target, ""),
                            strike_label(faction, target),
                            true,
                            RULE,
                            strike_explanation(space, faction, target, 0, false),
                        )
                        .at(&space.id, true),
                    );
                }
            }
        }
        choices.push(self.offer(
            CANCEL,
            "Back to Operation",
            true,
            RULE,
            "Leave Air Strike without striking. Air Strike stays unused.",
        ));
        choices
    }

    pub(super) fn apply_air_strike_open(&mut self) -> Result<(), String> {
        if !self.government_activity_phase() {
            return Err("Air Strike is not available in this state (R 4.1, 4.2.2).".into());
        }
        if let Some((_, why)) = self.air_strike_refusal() {
            return Err(why.words_alone());
        }
        if !self.government_operation_paid() && self.resources[FACTION.index()] < self.coin_cost() {
            return Err(format!(
                "Government needs {} for its accompanying Operation before committing an early Air Strike (R 4.1, 6.3.1; local policy, #554).",
                resources(self.coin_cost())
            ));
        }
        self.operations
            .set_activity(Activity::AirStrike(AirStrike::Selecting));
        Ok(())
    }

    pub(super) fn apply_air_strike_cancel(&mut self) -> Result<(), String> {
        if !self.selecting_air_strike() {
            return Err("Air Strike is not open.".into());
        }
        self.operations.clear_activity();
        Ok(())
    }

    pub(super) fn apply_air_strike(&mut self, action: &str) -> Result<(), String> {
        if !self.selecting_air_strike() {
            return Err("Air Strike is not open.".into());
        }
        let (base, holder) = cash::split_holder(action);
        let mut parts = base
            .strip_prefix(STRIKE_PREFIX)
            .ok_or("Unknown Air Strike choice.")?
            .split(':');
        let (Some(space_id), Some(faction), Some(target), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err("Unknown Air Strike choice.".into());
        };
        let faction = INSURGENTS
            .into_iter()
            .find(|f| f.slug() == faction)
            .ok_or("Air Strike targets 26July, Directorio or Syndicate (R 4.2.2).")?;
        let target = AirStrikeTarget::from_slug(target).ok_or("Unknown Air Strike target.")?;
        if holder.is_some() && target != AirStrikeTarget::Guerrilla {
            return Err("Only an Active Guerrilla can hold Cash (R 4.5.2).".into());
        }
        let index = self
            .spaces
            .iter()
            .position(|s| s.id == space_id)
            .ok_or("Unknown Air Strike space.")?;
        let space = &self.spaces[index];
        if !strikable_terrain(space) {
            return Err(
                "Air Strike occurs in a Province or economic center, not a City (R 4.2.2).".into(),
            );
        }
        if target_of(space, faction) != Some(target) {
            return Err(format!(
                "{} has no such exposed piece in {} (R 4.2.2).",
                faction.name(),
                space.name
            ));
        }
        match target {
            AirStrikeTarget::Guerrilla => {
                let piece = (faction, Kind::Guerrilla, State::Active);
                let pick = Pick::named(space, piece, holder).ok_or_else(|| {
                    format!(
                        "{} has no such Active Guerrilla in {} (R 4.2.2, 4.5.2).",
                        faction.name(),
                        space.name
                    )
                })?;
                match CashRemoval::start(
                    space,
                    LetGoPolicy::Remove,
                    vec![RemovedPick::from_pick(&pick)],
                ) {
                    CashRemovalStart::NoCash => {
                        self.spaces[index]
                            .take(&pick)
                            .ok_or("The Air Strike target is not in the space.")?;
                        rally::adjust(
                            &mut self.available,
                            faction,
                            Kind::Guerrilla,
                            State::Underground,
                            1,
                        )?;
                        self.finish_air_strike(space_id, faction, target, vec![]);
                    }
                    CashRemovalStart::Immediate(removal) => {
                        let cash = removal.commit(&mut self.spaces[index]);
                        rally::adjust(
                            &mut self.available,
                            faction,
                            Kind::Guerrilla,
                            State::Underground,
                            1,
                        )?;
                        self.finish_air_strike(space_id, faction, target, cash);
                    }
                    CashRemovalStart::Pending(removal) => {
                        self.operations.set_activity(Activity::AirStrike(
                            AirStrike::ResolvingCash {
                                faction,
                                target,
                                removal,
                            },
                        ));
                        self.operations.mark_side_effect();
                    }
                }
            }
            AirStrikeTarget::Base => {
                let mut pieces = self.spaces[index].pieces.clone();
                let mut available = self.available.clone();
                rally::adjust(&mut pieces, faction, Kind::Base, State::Ordinary, -1)
                    .map_err(|_| "The Air Strike target is not in the space.".to_owned())?;
                rally::adjust(&mut available, faction, Kind::Base, State::Ordinary, 1)?;
                pieces.retain(|p| p.count > 0);
                self.spaces[index].pieces = pieces;
                self.available = available;
                self.finish_air_strike(space_id, faction, target, vec![]);
            }
            AirStrikeTarget::Casino => {
                self.spaces[index]
                    .close_casinos(1)
                    .map_err(|_| "No open Casino to close.".to_owned())?;
                self.finish_air_strike(space_id, faction, target, vec![]);
            }
        }
        Ok(())
    }

    pub(super) fn apply_air_strike_cash(&mut self, action: &str) -> Result<(), String> {
        let Some(AirStrike::ResolvingCash {
            faction,
            target,
            mut removal,
        }) = self.operations.air_strike().cloned()
        else {
            return Err("No Air Strike Cash question is open.".into());
        };
        let index = self
            .spaces
            .iter()
            .position(|s| s.id == removal.space)
            .ok_or("Unknown Air Strike space.")?;
        removal.apply(&self.spaces[index], CASH_PREFIX, action)?;
        if removal.is_ready() {
            let space_id = removal.space.clone();
            let cash = removal.commit(&mut self.spaces[index]);
            rally::adjust(
                &mut self.available,
                faction,
                Kind::Guerrilla,
                State::Underground,
                1,
            )?;
            self.finish_air_strike(&space_id, faction, target, cash);
        } else {
            self.operations
                .set_activity(Activity::AirStrike(AirStrike::ResolvingCash {
                    faction,
                    target,
                    removal,
                }));
        }
        Ok(())
    }

    fn finish_air_strike(
        &mut self,
        space_id: &str,
        faction: Faction,
        target: AirStrikeTarget,
        cash: Vec<CashDisposition>,
    ) {
        let touched_cube = cash.iter().any(|d| {
            matches!(
                &d.destination,
                CashDestination::Holder(to)
                    if to.faction == Faction::Government
                        && matches!(to.kind, Kind::Troops | Kind::Police)
            )
        });
        let touched_troops = cash.iter().any(|d| {
            matches!(
                &d.destination,
                CashDestination::Holder(to)
                    if to.faction == Faction::Government && to.kind == Kind::Troops
            )
        });
        self.operations
            .set_activity(Activity::AirStrike(AirStrike::Used(AirStrikeOutcome {
                space: space_id.to_owned(),
                faction,
                target,
                cash,
            })));
        if touched_cube {
            self.garrison_clear_unpaid_plan_in(space_id);
        }
        if touched_troops {
            self.sweep_clear_unpaid_plan_in(space_id);
        }
        self.after_government_activity_commit(false);
    }

    /// `ON COMMIT` text for an Air Strike preview (used by `results.rs`).
    pub(super) fn air_strike_commit_items(&self, after: &Game, _action: &str) -> Vec<ResultItem> {
        if self.air_strike_outcome().is_some() {
            return vec![];
        }
        let Some(outcome) = after.air_strike_outcome() else {
            return vec![];
        };
        let mut items = vec![outcome.done(&self.space_named(&outcome.space).name)];
        items.extend(outcome.cash_items());
        if self.cash_available() != after.cash_available() {
            items.push(results::cash_available_item(
                self.cash_available(),
                after.cash_available(),
            ));
        }
        items
    }
}

#[cfg(test)]
mod tests {
    // Independently worked Air Strike rule fixtures (R 4.1, 4.1.1, 4.2.2, 1.4.5, 6.3.1),
    // starting from the prepared *Alberto Bayo* opening.
    use super::*;
    use crate::game::cash::fixture::hold;

    fn reach_1st_eligible_govt() -> Game {
        let mut game = Game::opening();
        game.apply("pass").unwrap();
        game.apply("directorio:pass").unwrap();
        game
    }

    /// Government 2nd Eligible after 26July's March, so its Operation is Limited (R 2.3.5).
    fn reach_limited_govt() -> Game {
        let mut game = Game::opening_with_seed(5);
        game.apply("march").unwrap();
        game.apply("march:origin:oriente").unwrap();
        game.apply("march:destination:ec-oriente-sierra").unwrap();
        game.apply("march:group:1:0").unwrap();
        game.apply("march:finish").unwrap();
        game.apply("directorio:pass").unwrap();
        game
    }

    /// Moves pieces between `id` and Available, keeping the inventory whole.
    fn supply(game: &mut Game, id: &str, faction: Faction, kind: Kind, state: State, delta: i16) {
        let s = game.spaces.iter_mut().find(|s| s.id == id).unwrap();
        rally::adjust(&mut s.pieces, faction, kind, state, delta).unwrap();
        s.pieces.retain(|g| g.count > 0);
        let avail_state = match kind {
            Kind::Guerrilla => State::Underground,
            Kind::Casino => State::Open,
            _ => State::Ordinary,
        };
        rally::adjust(&mut game.available, faction, kind, avail_state, -delta).unwrap();
        game.available.retain(|g| g.count > 0);
    }

    fn space<'a>(game: &'a Game, id: &str) -> &'a Space {
        game.spaces.iter().find(|s| s.id == id).unwrap()
    }

    fn on_map(game: &Game, id: &str, faction: Faction, kind: Kind, state: State) -> u8 {
        count(space(game, id), faction, kind, Some(state))
    }

    fn available(game: &Game, faction: Faction, kind: Kind) -> u8 {
        total(&game.available, faction, kind)
    }

    fn strike(space: &str, faction: Faction, target: &str) -> String {
        format!("{STRIKE_PREFIX}{space}:{}:{target}", faction.slug())
    }

    /// The supported strike actions offered while Air Strike is open.
    fn strikes(game: &Game) -> Vec<String> {
        let mut found: Vec<String> = game
            .choices()
            .iter()
            .filter(|c| resolves(c.action()) && c.supported)
            .map(|c| c.action().to_owned())
            .collect();
        found.sort();
        found
    }

    fn offer(game: &Game) -> Option<Choice> {
        game.choices().into_iter().find(|c| c.action() == OPEN)
    }

    /// From the opening: only exposed targets in Provinces and ECs are offered. Sierra
    /// Maestra's 26July Base (no Guerrilla there) and the open Casinos of Pinar del Río and
    /// La Habana (no Syndicate Guerrilla) are; Havana (a City) and the Underground Guerrillas
    /// of Oriente and Camagüey Province are not.
    #[test]
    fn the_opening_offers_only_exposed_pieces_outside_cities() {
        let mut game = reach_1st_eligible_govt();
        game.apply("government:sweep").unwrap();
        let row = offer(&game).expect("Sweep lists Air Strike");
        assert!(row.supported, "{}", row.explanation);
        game.apply(OPEN).unwrap();
        assert_eq!(
            strikes(&game),
            vec![
                strike("la-habana", Faction::Syndicate, "casino"),
                strike("pinar-del-rio", Faction::Syndicate, "casino"),
                strike("sierra-maestra", Faction::M26, "base"),
            ]
        );
        let view = game.observe();
        let reason = |id: &str| {
            view.space_reasons
                .iter()
                .find(|r| r.space == id)
                .map(|r| r.reason.clone())
                .unwrap_or_default()
        };
        assert_eq!(reason("havana"), "City: no Air Strike");
        assert_eq!(reason("oriente"), "No exposed piece");
        assert_eq!(reason("sierra-maestra"), "Air Strike here");
    }

    /// Oerjan Ariander (BGG, 13 Jul 2017): any Guerrilla of the Base's own faction, Active or
    /// Underground, protects it; another faction's Guerrillas do not. An Active Guerrilla is
    /// the target instead. A closed Casino alone is no target (R 1.4.5; local policy).
    #[test]
    fn a_base_is_exposed_only_when_its_own_faction_has_no_guerrilla_there() {
        let mut game = reach_1st_eligible_govt();
        // Sierra Maestra: Underground 26July beside its Base protects it.
        supply(
            &mut game,
            "sierra-maestra",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        // Pinar del Río: an Underground Directorio Guerrilla does not protect Syndicate's Casino.
        supply(
            &mut game,
            "pinar-del-rio",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        // La Habana: an Underground Syndicate Guerrilla protects its Casino.
        supply(
            &mut game,
            "la-habana",
            Faction::Syndicate,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        // Oriente: 1 Active 26July beside a 26July Base: the Guerrilla is the target.
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Base,
            State::Ordinary,
            1,
        );
        // Camagüey Province: Syndicate's only Casino there closed: nothing to close.
        supply(
            &mut game,
            "camaguey-province",
            Faction::Syndicate,
            Kind::Casino,
            State::Closed,
            1,
        );
        // An Active Syndicate Guerrilla in an economic center.
        supply(
            &mut game,
            "ec-las-villas-camaguey",
            Faction::Syndicate,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        // Havana (a City) with an Active Directorio Guerrilla: still no Air Strike.
        supply(
            &mut game,
            "havana",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Active,
            1,
        );

        game.apply("government:assault").unwrap();
        game.apply(OPEN).unwrap();
        assert_eq!(
            strikes(&game),
            vec![
                strike("ec-las-villas-camaguey", Faction::Syndicate, "guerrilla"),
                strike("oriente", Faction::M26, "guerrilla"),
                strike("pinar-del-rio", Faction::Syndicate, "casino"),
            ]
        );
        let view = game.observe();
        let reason = |id: &str| {
            view.space_reasons
                .iter()
                .find(|r| r.space == id)
                .map(|r| r.reason.clone())
                .unwrap_or_default()
        };
        assert_eq!(reason("sierra-maestra"), "Guerrillas protect the Base");
        assert_eq!(reason("la-habana"), "Guerrillas protect the Base");
        assert_eq!(reason("camaguey-province"), "No exposed piece");
        // A protected Base, a City or a closed Casino is refused without mutation.
        for refused in [
            strike("sierra-maestra", Faction::M26, "base"),
            strike("oriente", Faction::M26, "base"),
            strike("havana", Faction::Directorio, "guerrilla"),
            strike("camaguey-province", Faction::Syndicate, "casino"),
            strike("la-habana", Faction::Syndicate, "casino"),
        ] {
            let before = game.clone();
            assert!(game.apply(&refused).is_err(), "{refused} must be refused");
            assert_eq!(game, before, "{refused} changed the game");
        }
    }

    /// Each target's effect: a Guerrilla or Base returns to Available, a Casino closes, and
    /// Control updates at once (R 1.4.1, 1.4.5, 1.7). The Operation's Finish summary names it.
    #[test]
    fn a_strike_removes_or_closes_one_piece_and_updates_control() {
        // Sierra Maestra's 26July Base: 26July loses Control there.
        let mut game = reach_1st_eligible_govt();
        assert_eq!(space(&game, "sierra-maestra").control(), Some(Faction::M26));
        let bases = available(&game, Faction::M26, Kind::Base);
        game.apply("government:assault").unwrap();
        game.apply(OPEN).unwrap();
        game.apply(&strike("sierra-maestra", Faction::M26, "base"))
            .unwrap();
        assert_eq!(
            on_map(
                &game,
                "sierra-maestra",
                Faction::M26,
                Kind::Base,
                State::Ordinary
            ),
            0
        );
        assert_eq!(available(&game, Faction::M26, Kind::Base), bases + 1);
        assert_eq!(space(&game, "sierra-maestra").control(), None);
        assert_eq!(
            game.air_strike_outcome(),
            Some(&AirStrikeOutcome {
                space: "sierra-maestra".into(),
                faction: Faction::M26,
                target: AirStrikeTarget::Base,
                cash: vec![],
            })
        );
        assert_eq!(
            game.government_activity_summary().as_deref(),
            Some("Air Strike · Sierra Maestra · 26July Base removed")
        );

        // Pinar del Río's open Casino closes: Syndicate loses Control (R 1.7).
        let mut game = reach_1st_eligible_govt();
        assert_eq!(
            space(&game, "pinar-del-rio").control(),
            Some(Faction::Syndicate)
        );
        game.apply("government:assault").unwrap();
        game.apply(OPEN).unwrap();
        game.apply(&strike("pinar-del-rio", Faction::Syndicate, "casino"))
            .unwrap();
        assert_eq!(
            on_map(
                &game,
                "pinar-del-rio",
                Faction::Syndicate,
                Kind::Casino,
                State::Open
            ),
            0
        );
        assert_eq!(
            on_map(
                &game,
                "pinar-del-rio",
                Faction::Syndicate,
                Kind::Casino,
                State::Closed
            ),
            1
        );
        assert_eq!(space(&game, "pinar-del-rio").control(), None);

        // An Active Guerrilla: exactly 1 of 2 returns to Available Underground.
        let mut game = reach_1st_eligible_govt();
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        let guerrillas = available(&game, Faction::M26, Kind::Guerrilla);
        game.apply("government:assault").unwrap();
        game.apply(OPEN).unwrap();
        game.apply(&strike("oriente", Faction::M26, "guerrilla"))
            .unwrap();
        assert_eq!(
            on_map(
                &game,
                "oriente",
                Faction::M26,
                Kind::Guerrilla,
                State::Active
            ),
            0
        );
        assert_eq!(
            on_map(
                &game,
                "oriente",
                Faction::M26,
                Kind::Guerrilla,
                State::Underground
            ),
            1
        );
        assert_eq!(
            available(&game, Faction::M26, Kind::Guerrilla),
            guerrillas + 1
        );
    }

    /// Train takes no Air Strike (R 4.2.2), a Limited Operation none (R 2.3.5), and an
    /// Embargoed Alliance forbids it (R 6.3.1): each lists it disabled and refuses it.
    #[test]
    fn train_limited_operations_and_embargo_list_air_strike_disabled() {
        let mut game = reach_1st_eligible_govt();
        game.apply("government:train").unwrap();
        let row = offer(&game).expect("Train lists Air Strike disabled");
        assert!(!row.supported);
        assert_eq!(row.rule, TRAIN_RULE);
        assert!(game.apply(OPEN).is_err());

        for operation in [
            "government:garrison",
            "government:sweep",
            "government:assault",
        ] {
            let mut limited = reach_limited_govt();
            limited.apply(operation).unwrap();
            let row = offer(&limited).unwrap_or_else(|| panic!("{operation} lists Air Strike"));
            assert!(!row.supported, "{operation}");
            assert_eq!(row.rule, LIMITED_RULE, "{operation}");
            assert_eq!(
                row.explanation,
                "A Limited Operation takes no Special Activity."
            );
            let before = limited.clone();
            assert!(limited.apply(OPEN).is_err(), "{operation}");
            assert_eq!(limited, before);
        }

        let mut embargoed = reach_1st_eligible_govt();
        embargoed.alliance = UsAlliance::Embargoed;
        embargoed.resources[Faction::Government.index()] = 8;
        embargoed.apply("government:sweep").unwrap();
        let row = offer(&embargoed).expect("Sweep lists Air Strike under Embargo");
        assert!(!row.supported);
        assert_eq!(row.rule, EMBARGO_RULE);
        assert!(embargoed.apply(OPEN).is_err());

        // Reluctant still allows it, at 3 Resources for the Operation's first space.
        let mut reluctant = reach_1st_eligible_govt();
        reluctant.alliance = UsAlliance::Reluctant;
        reluctant.resources[Faction::Government.index()] = 2;
        reluctant.apply("government:assault").unwrap();
        let row = offer(&reluctant).unwrap();
        assert!(
            !row.supported,
            "2 Resources cannot pay a Reluctant Assault space"
        );
        assert!(reluctant.apply(OPEN).is_err());
        reluctant.resources[Faction::Government.index()] = 3;
        assert!(offer(&reluctant).unwrap().supported);
        reluctant.apply(OPEN).unwrap();
    }

    /// An Operation takes 1 type of Special Activity, once (R 4.1): after Transport no Air
    /// Strike is offered, and after Air Strike neither Transport nor a second Air Strike.
    #[test]
    fn one_special_activity_per_operation_across_transport_and_air_strike() {
        let mut game = reach_1st_eligible_govt();
        game.apply("government:assault").unwrap();
        game.apply(transport::OPEN).unwrap();
        game.apply("transport:origin:havana").unwrap();
        game.apply("transport:move:oriente:2").unwrap();
        assert!(offer(&game).is_none());
        assert!(game.apply(OPEN).is_err());

        let mut game = reach_1st_eligible_govt();
        game.apply("government:assault").unwrap();
        game.apply(OPEN).unwrap();
        // While Air Strike is open, its choices replace the Operation's.
        assert!(!game.choices().iter().any(|c| c.action() == transport::OPEN));
        game.apply(&strike("sierra-maestra", Faction::M26, "base"))
            .unwrap();
        assert!(offer(&game).is_none());
        assert!(!game.choices().iter().any(|c| c.action() == transport::OPEN));
        assert!(game.apply(OPEN).is_err());
        assert!(game.apply(transport::OPEN).is_err());
    }

    /// Before the Operation's first paid space, opening Air Strike waits until Government
    /// holds that space's cost (local policy extending #563 and #553), Back to Operation
    /// changes nothing, and committing it closes Back and reserves the cost until payment.
    #[test]
    fn early_air_strike_commits_the_operation_and_reserves_its_cost() {
        let mut game = reach_1st_eligible_govt();
        game.resources[Faction::Government.index()] = 1;
        game.apply("government:sweep").unwrap();
        let row = offer(&game).unwrap();
        assert!(!row.supported);
        assert_eq!(row.remedies, vec![TRANSFER_REMEDY.to_owned()]);
        assert!(game.apply(OPEN).is_err());

        let mut game = reach_1st_eligible_govt();
        game.apply("government:sweep").unwrap();
        assert!(
            game.choices()
                .iter()
                .any(|c| c.action() == "back-to-choice" && c.supported)
        );
        let before = game.clone();
        game.apply(OPEN).unwrap();
        game.apply(CANCEL).unwrap();
        let mut after = game.clone();
        after.revision = before.revision;
        assert_eq!(after, before, "Back to Operation leaves Air Strike unused");

        game.apply(OPEN).unwrap();
        game.apply(&strike("sierra-maestra", Faction::M26, "base"))
            .unwrap();
        assert!(game.operations.current().unwrap().side_effect());
        assert!(
            !game
                .choices()
                .iter()
                .any(|c| c.action() == "back-to-choice" && c.supported),
            "an early Air Strike commits the Sweep"
        );
        assert_eq!(
            game.government_activity_owed_note(),
            Some("Government still owes Sweep payment (R 4.1).")
        );
        // Outgoing transfers leave Government the Sweep's cost until it pays.
        let balance = game.resources[Faction::Government.index()];
        let cost = game.coin_cost();
        game.apply("transfer").unwrap();
        let most = game
            .choices()
            .iter()
            .filter_map(|c| c.action().strip_prefix("give:1:")?.parse::<u8>().ok())
            .max()
            .unwrap();
        assert_eq!(most, balance - cost);
    }

    /// An Air Strike before Assault re-evaluates the Assault there: with 1 Troop in Oriente,
    /// Assault alone removes only the Active 26July Guerrilla; after Air Strike removes it,
    /// the same Assault reaches 26July's Base (R 3.2.4 "Bases last", 4.1).
    #[test]
    fn air_strike_before_assault_lets_the_assault_reach_the_base() {
        let mut game = reach_1st_eligible_govt();
        // Oriente opens with 1 Underground 26July Guerrilla, which would protect the Base.
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            -1,
        );
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Base,
            State::Ordinary,
            1,
        );
        supply(
            &mut game,
            "oriente",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            1,
        );
        game.apply("government:assault").unwrap();
        game.apply(OPEN).unwrap();
        game.apply(&strike("oriente", Faction::M26, "guerrilla"))
            .unwrap();
        let plan = game
            .choices()
            .into_iter()
            .find(|c| {
                c.space() == Some("oriente")
                    && c.supported
                    && c.site.as_ref().is_some_and(|s| s.effect)
            })
            .expect("Assault in Oriente now removes the Base");
        game.apply(plan.action()).unwrap();
        assert_eq!(
            on_map(&game, "oriente", Faction::M26, Kind::Base, State::Ordinary),
            0
        );
        game.apply(assault::FINISH).unwrap();
        assert_eq!(
            game.sequence.action_of(Faction::Government),
            Some(CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Assault,
                special_activity: SpecialActivity::AirStrike,
            })
        );
        assert!(game.operations.air_strike().is_none());
    }

    /// During Garrison's free Assault, an Air Strike in the economic center re-evaluates the
    /// Assault's targets: 2 Troops facing 2 Active 26July Guerrillas, after the strike 1.
    #[test]
    fn air_strike_during_garrison_updates_the_free_assault() {
        let ec = "ec-oriente-sierra";
        let mut game = reach_1st_eligible_govt();
        supply(
            &mut game,
            ec,
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            2,
        );
        game.apply("government:garrison").unwrap();
        game.apply("garrison:origin:havana").unwrap();
        game.apply(&format!("garrison:destination:{ec}")).unwrap();
        game.apply("garrison:quantity:troops:add").unwrap();
        game.apply("garrison:quantity:troops:add").unwrap();
        game.apply("garrison:plan-move").unwrap();
        game.apply("garrison:commit-moves").unwrap();
        assert_eq!(
            game.observe().garrison.as_ref().unwrap().phase,
            GarrisonPhaseView::OptionalAssault
        );
        let assault = |game: &Game, n: u8| {
            game.choices()
                .iter()
                .any(|c| c.action() == format!("garrison:assault:{ec}:m26={n}") && c.supported)
        };
        assert!(assault(&game, 2));
        game.apply(OPEN).unwrap();
        game.apply(&strike(ec, Faction::M26, "guerrilla")).unwrap();
        assert_eq!(
            game.observe().garrison.as_ref().unwrap().phase,
            GarrisonPhaseView::OptionalAssault
        );
        assert!(!assault(&game, 2));
        assert!(assault(&game, 1));
    }

    /// Air Strike has no Seizure (R 3.2.4 gives it to Assault; R 4.2.2, 4.5.2): striking a
    /// Cash-holding Active Guerrilla asks its owner where each marker goes before removal when
    /// another Guerrilla or cube survives in the space, or returns the Cash to Available directly
    /// when none does. Beside a bare Active Guerrilla of the same faction, Government chooses
    /// whether to strike the bare Guerrilla or the holder.
    #[test]
    fn striking_a_cash_holder_asks_the_owner_or_returns_cash_when_alone() {
        let mut game = reach_1st_eligible_govt();
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        hold(
            &mut game,
            "oriente",
            (Faction::M26, Kind::Guerrilla, State::Active),
            1,
        );
        // Add a bare Active 26July Guerrilla alongside the holder: Government chooses between them.
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        game.apply("government:sweep").unwrap();
        game.apply(OPEN).unwrap();
        let bare = strike("oriente", Faction::M26, "guerrilla");
        let holder = format!("{bare}:holder:1");
        let offered = strikes(&game);
        assert!(offered.contains(&bare), "{offered:?}");
        assert!(offered.contains(&holder), "{offered:?}");

        // Striking the bare Guerrilla leaves the holder and its Cash untouched.
        let mut bare_game = game.clone();
        bare_game.apply(&bare).unwrap();
        assert_eq!(
            on_map(
                &bare_game,
                "oriente",
                Faction::M26,
                Kind::Guerrilla,
                State::Active
            ),
            1
        );
        assert_eq!(space(&bare_game, "oriente").held_cash(), 1);
        assert_eq!(bare_game.cash_violation(), None);

        // Striking the holder asks 26July first; removing the Cash sends it to Available.
        game.apply(&holder).unwrap();
        assert_eq!(game.owner(), Faction::M26);
        assert_eq!(space(&game, "oriente").held_cash(), 1);
        game.apply("air-strike:cash:remove").unwrap();
        assert_eq!(game.owner(), Faction::Government);
        assert_eq!(space(&game, "oriente").held_cash(), 0);
        assert_eq!(game.cash_available(), 4);
        assert_eq!(game.cash_violation(), None);
    }

    /// Unlike Transport, an early Air Strike moves no cube, so Sweep's uncommitted move plan
    /// and selected destination stand; it still commits the Sweep and closes Back. The plan
    /// then commits, and Finish records the Sweep with Air Strike.
    #[test]
    fn early_air_strike_keeps_an_uncommitted_sweep_plan() {
        let mut game = reach_1st_eligible_govt();
        game.apply("government:sweep").unwrap();
        game.apply("sweep:dest:add:camaguey-province").unwrap();
        game.apply("sweep:move:camaguey-province").unwrap();
        game.apply("sweep:origin:las-villas").unwrap();
        game.apply("sweep:quantity:troops:add").unwrap();
        game.apply("sweep:plan-move").unwrap();
        let planned = game.operations.sweep().cloned().unwrap();
        assert_eq!(planned.moves.len(), 1);
        game.apply(OPEN).unwrap();
        game.apply(&strike("sierra-maestra", Faction::M26, "base"))
            .unwrap();
        let sweep = game.operations.sweep().unwrap();
        assert_eq!(sweep.moves, planned.moves);
        assert_eq!(sweep.destinations, planned.destinations);
        assert_eq!(sweep.phase, planned.phase);
        assert!(game.operations.current().unwrap().side_effect());
        assert!(
            !game
                .choices()
                .iter()
                .any(|c| c.action() == "back-to-choice" && c.supported)
        );
        game.apply("sweep:commit").unwrap();
        assert_eq!(
            on_map(
                &game,
                "camaguey-province",
                Faction::Government,
                Kind::Troops,
                State::Ordinary
            ),
            1
        );
        // 1 Troop in Forest Activates nothing (floor(1/2) = 0), so the Sweep is done.
        game.apply("sweep:finish").unwrap();
        assert_eq!(
            game.sequence.action_of(Faction::Government),
            Some(CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Sweep,
                special_activity: SpecialActivity::AirStrike,
            })
        );
        assert_eq!(
            on_map(
                &game,
                "sierra-maestra",
                Faction::M26,
                Kind::Base,
                State::Ordinary
            ),
            0
        );
    }

    /// The first supported choice whose action starts with `prefix`.
    fn first(game: &Game, prefix: &str) -> String {
        game.choices()
            .into_iter()
            .find(|c| c.supported && c.action().starts_with(prefix))
            .unwrap_or_else(|| panic!("no supported {prefix}"))
            .action()
            .to_owned()
    }

    /// Air Strike is offered, and returns to the interrupted phase, at the timings the
    /// played routes do not reach (R 4.1: "immediately before, during, or immediately
    /// after"): Garrison `Activating` and `AssaultDone`, and Sweep `Activating`.
    #[test]
    fn air_strike_returns_to_garrison_and_sweep_activation_and_after_the_free_assault() {
        let ec = "ec-oriente-sierra";
        let garrison_into_ec = || {
            let mut game = reach_1st_eligible_govt();
            supply(
                &mut game,
                ec,
                Faction::M26,
                Kind::Guerrilla,
                State::Underground,
                2,
            );
            for action in [
                "government:garrison",
                "garrison:origin:havana",
                &format!("garrison:destination:{ec}"),
                "garrison:quantity:troops:add",
                "garrison:quantity:troops:add",
                "garrison:plan-move",
                "garrison:commit-moves",
            ] {
                game.apply(action).unwrap();
            }
            assert_eq!(
                game.observe().garrison.unwrap().phase,
                GarrisonPhaseView::Activating
            );
            game
        };

        // Garrison Activating: strike elsewhere, then Activation is still owed.
        let mut game = garrison_into_ec();
        assert!(offer(&game).unwrap().supported);
        game.apply(OPEN).unwrap();
        game.apply(&strike("sierra-maestra", Faction::M26, "base"))
            .unwrap();
        assert_eq!(
            game.observe().garrison.unwrap().phase,
            GarrisonPhaseView::Activating
        );
        game.apply(&first(&game, "garrison:activate:")).unwrap();
        assert_eq!(
            game.observe().garrison.unwrap().phase,
            GarrisonPhaseView::OptionalAssault
        );

        // Garrison AssaultDone: after the free Assault, Air Strike is still offered.
        let mut game = garrison_into_ec();
        game.apply(&first(&game, "garrison:activate:")).unwrap();
        game.apply(&first(&game, "garrison:assault:")).unwrap();
        assert_eq!(
            game.observe().garrison.unwrap().phase,
            GarrisonPhaseView::AssaultDone
        );
        assert!(offer(&game).unwrap().supported);
        game.apply(OPEN).unwrap();
        game.apply(&strike("sierra-maestra", Faction::M26, "base"))
            .unwrap();
        assert_eq!(
            game.observe().garrison.unwrap().phase,
            GarrisonPhaseView::AssaultDone
        );

        // Sweep Activating: 3 Troops into Forest Camagüey Province leave Directorio's
        // Guerrilla to Activate; Air Strike between keeps the Activation owed.
        let mut game = reach_1st_eligible_govt();
        for action in [
            "government:sweep",
            "sweep:dest:add:camaguey-province",
            "sweep:move:camaguey-province",
            "sweep:origin:las-villas",
            "sweep:quantity:troops:add",
            "sweep:quantity:troops:add",
            "sweep:quantity:troops:add",
            "sweep:plan-move",
            "sweep:commit",
        ] {
            game.apply(action).unwrap();
        }
        assert_eq!(
            game.observe().sweep.unwrap().phase,
            SweepPhaseView::Activating
        );
        assert!(offer(&game).unwrap().supported);
        game.apply(OPEN).unwrap();
        game.apply(&strike("sierra-maestra", Faction::M26, "base"))
            .unwrap();
        assert_eq!(
            game.observe().sweep.unwrap().phase,
            SweepPhaseView::Activating
        );
        game.apply("sweep:activate:camaguey-province:directorio=1")
            .unwrap();
        assert_eq!(game.observe().sweep.unwrap().phase, SweepPhaseView::Done);
    }

    /// A strike whose faction has no Available group of that piece yet creates the group
    /// rather than refusing after removing the piece.
    #[test]
    fn a_struck_guerrilla_returns_to_available_even_with_none_there() {
        let mut game = reach_1st_eligible_govt();
        let all = available(&game, Faction::M26, Kind::Guerrilla);
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        let rest = i16::from(all) - 1;
        supply(
            &mut game,
            "santiago",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            rest,
        );
        assert_eq!(available(&game, Faction::M26, Kind::Guerrilla), 0);
        game.apply("government:assault").unwrap();
        game.apply(OPEN).unwrap();
        game.apply(&strike("oriente", Faction::M26, "guerrilla"))
            .unwrap();
        assert_eq!(available(&game, Faction::M26, Kind::Guerrilla), 1);
        assert_eq!(
            on_map(
                &game,
                "oriente",
                Faction::M26,
                Kind::Guerrilla,
                State::Active
            ),
            0
        );
    }
}
