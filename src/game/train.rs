//! Government's Train Operation (R 3.1, 3.2.1, 1.4.1–2, 4.5.2, 6.3.1–2).
//!
//! Procedure:
//! 1. Select any Cities or Provinces (not Economic Centers, each at most once) and pay the
//!    US Alliance rate per selected space (2 Firm, 3 Reluctant, 4 Embargoed). In each
//!    selected City and each selected Province with a Government Base, place up to 4
//!    Available cubes (any Troops/Police mix). Provinces without a Government Base may
//!    still be selected with 0 cubes placed (for a follow-up Base exchange or Civic Action,
//!    or as a zero-effect paid space).
//! 2. Then, in up to 1 already-selected space, either:
//!    - Replace any 2 Government cubes with 1 Available Government Base (within R 1.4.2
//!      stacking: fewer than 2 non-Casino Bases there), handling R 4.5.2 Cash on replaced
//!      cubes; OR
//!    - Conduct Civic Action (R 6.3.2): where Government has Troops, Police and Control,
//!      spend 4 Resources per step to remove 1 Terror marker or—once no Terror remains in
//!      that space—shift Support 1 level toward Active Support.
//!
//! Once the follow-up starts/commits, no further spaces may be selected or placed.
use super::cash::{
    CASH_MOVES, CashMoved, Exchange, Piece, Replaced, cash_words, destinations, exchange_follows,
};
use super::payment::{Price, paid_brief, paid_words};
use super::*;
use crate::game::pile_facts::ordinal;

pub(super) const OPEN: &str = "government:train";
pub(crate) const FINISH: &str = "train:finish";
const BACK: &str = super::actions::BACK_TO_CHOICE;
pub(super) const SELECT_PREFIX: &str = "train:select:";
pub(super) const PLACE_TROOPS_ADD: &str = "train:place:troops:add";
pub(super) const PLACE_TROOPS_REMOVE: &str = "train:place:troops:remove";
pub(super) const PLACE_POLICE_ADD: &str = "train:place:police:add";
pub(super) const PLACE_POLICE_REMOVE: &str = "train:place:police:remove";
pub(super) const PLACE_CONFIRM: &str = "train:place:confirm";
pub(super) const PLACE_CANCEL: &str = "train:place:cancel";
pub(crate) const FOLLOWUP_BASE: &str = "train:followup:base";
pub(crate) const FOLLOWUP_CIVIC: &str = "train:followup:civic-action";
pub(super) const BASE_SPACE_PREFIX: &str = "train:base:space:";
pub(super) const BASE_MIX_PREFIX: &str = "train:base:mix:";
pub(super) const BASE_CASH_PREFIX: &str = "train:base:cash:";
pub(super) const BASE_COMMIT: &str = "train:base:commit";
pub(super) const BASE_CANCEL: &str = "train:base:cancel";
pub(super) const CIVIC_SPACE_PREFIX: &str = "train:civic:space:";
pub(super) const CIVIC_STEP: &str = "train:civic:step";
pub(super) const CIVIC_CANCEL: &str = "train:civic:cancel";

const FACTION: Faction = Faction::Government;
const TROOP: Piece = (FACTION, Kind::Troops, State::Ordinary);
const POLICE: Piece = (FACTION, Kind::Police, State::Ordinary);
const RULE: &str = "R 3.2.1";
const CIVIC_COST: u8 = 4;
const MAX_CUBES: u8 = 4;
/// The refusal of an exchange whose cubes are not there any more.
const CUBES_GONE: &str = "The cubes chosen for this Base exchange are not all there any more. Cancel it and choose again (R 3.2.1).";
const FREE_FINISH_REQUIRED: &str = "Train in 1 space on the map before finishing (R 2.3.5).";
const MAX_NON_CASINO_BASES: u8 = 2;
pub(super) const LIMITED_POLICY: &str = "local policy, #215, #521, #530";

/// What selecting a space does before any follow-up (R 3.2.1, 2.3.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainSelection {
    ChooseCubes,
    /// No cubes to place now, but a Launder could intervene before placement.
    PayNext,
    /// Resolve with zero cubes, at the Operation's cost (including a free Train).
    ResolveNow,
}

impl TrainSelection {
    pub(crate) fn label(self, name: &str, effective: bool) -> String {
        let step = match self {
            Self::ChooseCubes => "choose cubes",
            Self::PayNext => "pay next",
            Self::ResolveNow if effective => "place 0 cubes",
            Self::ResolveNow => "no effect",
        };
        format!("Train in {name} · {step}")
    }
}

impl Choice {
    pub(super) fn resolves_train_space(&self) -> bool {
        self.action() == PLACE_CONFIRM || self.train_selection == Some(TrainSelection::ResolveNow)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrainResolution {
    pub space: String,
    pub paid: u8,
    pub troops: u8,
    pub police: u8,
}

impl TrainResolution {
    pub fn summary(&self, space_name: &str) -> String {
        let placed = cube_mix_words(self.troops, self.police);
        if self.troops + self.police == 0 {
            format!("{space_name} · {} · placed no cubes", paid_words(self.paid))
        } else {
            format!("{space_name} · {} · placed {placed}", paid_words(self.paid))
        }
    }

    /// The paid space as a DONE item, in words where it placed no cube.
    pub fn done(&self, space_name: &str) -> ResultItem {
        let item = ResultItem::new(self.summary(space_name));
        let line = PieceLine::new(space_name, Shown::cube_mix(self.troops, self.police));
        if line.pieces.is_empty() {
            return item;
        }
        item.drawn(line.say("placed").say(paid_brief(self.paid)))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingTrainBase {
    pub space: String,
    pub troops: u8,
    pub police: u8,
    pub holders: Vec<PendingHolderCash>,
}

impl PendingTrainBase {
    /// The cubes that the Base replaces, by kind.
    fn returns(&self) -> [(Piece, u8); 2] {
        [(TROOP, self.troops), (POLICE, self.police)]
    }

    fn exchange<'a>(&'a self, space: &'a Space) -> Exchange<'a> {
        Exchange {
            space,
            returns: self.returns(),
            holders: &self.holders,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrainBaseOutcome {
    pub space: String,
    pub troops: u8,
    pub police: u8,
    pub cash_moves: Vec<ReturnedCash>,
}

impl TrainBaseOutcome {
    pub fn summary(&self, space_name: &str) -> String {
        format!(
            "{space_name} · replaced {} with 1 Government Base",
            cube_mix_words(self.troops, self.police)
        )
    }

    /// The Base as a DONE item: the cubes that it replaced, then the Base (R 3.2.1).
    pub fn done(&self, space_name: &str) -> ResultItem {
        let base = Shown::pieces(Faction::Government, Kind::Base, State::Ordinary, 1);
        let cubes = Shown::cube_mix(self.troops, self.police);
        ResultItem::new(self.summary(space_name))
            .drawn(PieceLine::new(space_name, cubes).into_pieces([base]))
    }

    /// Where the Cash of each cube that it replaced went, one item per holder (R 4.5.2).
    pub fn cash_done(&self) -> Vec<ResultItem> {
        self.cash_moves
            .iter()
            .map(|moved| results::cash_item(&moved.space, moved.cash, &moved.destination))
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CivicActionStep {
    pub removed_terror: bool,
    pub support_from: i8,
    pub support_to: i8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CivicActionOutcome {
    pub space: String,
    pub steps: Vec<CivicActionStep>,
}

impl CivicActionOutcome {
    pub fn total_paid(&self) -> u8 {
        (self.steps.len() as u8).saturating_mul(CIVIC_COST)
    }

    pub fn summary(&self, space_name: &str) -> String {
        let terror = self.steps.iter().filter(|s| s.removed_terror).count();
        let shifts = self.steps.len() - terror;
        let mut effects = vec![];
        if terror > 0 {
            effects.push(format!(
                "removed {} {}",
                terror,
                if terror == 1 {
                    "Terror marker"
                } else {
                    "Terror markers"
                }
            ));
        }
        if shifts > 0 {
            let final_level = support_level(self.steps.last().unwrap().support_to);
            effects.push(format!("shifted to {final_level}"));
        }
        format!(
            "{space_name} · Civic Action · paid {} · {}",
            resources(self.total_paid()),
            effects.join(", ")
        )
    }

    /// Civic Action as a DONE item. It moves no piece, so it stays in words.
    pub fn done(&self, space_name: &str) -> ResultItem {
        ResultItem::new(self.summary(space_name))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum TrainPhase {
    #[default]
    SelectingSpace,
    PlacingCubes {
        space: String,
        troops: u8,
        police: u8,
        /// Whether the space is paid for already, so that a Launder may come before its cubes
        /// (R 2.3.6).
        paid: bool,
    },
    ChoosingBaseSpace,
    ChoosingBaseCubes {
        space: String,
    },
    AssigningBaseCash(PendingTrainBase),
    ChoosingCivicSpace,
    CivicActionActive,
    FollowUpDone,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum TrainFollowUp {
    #[default]
    None,
    Base(TrainBaseOutcome),
    CivicAction(CivicActionOutcome),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Train {
    pub(super) paid: Vec<TrainResolution>,
    pub(super) phase: TrainPhase,
    pub(super) follow_up: TrainFollowUp,
}

/// Public observation view of an open Train Operation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TrainView {
    pub paid: Vec<TrainResolution>,
    pub phase: TrainPhaseView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placing: Option<TrainPlacing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_space: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_outcome: Option<TrainBaseOutcome>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub civic_action: Option<CivicActionOutcome>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TrainPhaseView {
    SelectingSpace,
    PlacingCubes,
    ChoosingBaseSpace,
    ChoosingBaseCubes,
    AssigningBaseCash,
    ChoosingCivicSpace,
    CivicActionActive,
    FollowUpDone,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TrainPlacing {
    pub space: String,
    pub troops: u8,
    pub police: u8,
    /// Whether the space is paid for already.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub paid: bool,
}

impl Train {
    pub(super) fn committed(&self) -> bool {
        !self.paid.is_empty() || matches!(self.phase, TrainPhase::PlacingCubes { paid: true, .. })
    }

    pub(super) fn follow_up_used(&self) -> bool {
        !matches!(self.follow_up, TrainFollowUp::None)
    }

    pub(super) fn view(&self) -> TrainView {
        let (phase, placing, base_space) = match &self.phase {
            TrainPhase::SelectingSpace => (TrainPhaseView::SelectingSpace, None, None),
            TrainPhase::PlacingCubes {
                space,
                troops,
                police,
                paid,
            } => (
                TrainPhaseView::PlacingCubes,
                Some(TrainPlacing {
                    space: space.clone(),
                    troops: *troops,
                    police: *police,
                    paid: *paid,
                }),
                None,
            ),
            TrainPhase::ChoosingBaseSpace => (TrainPhaseView::ChoosingBaseSpace, None, None),
            TrainPhase::ChoosingBaseCubes { space } => {
                (TrainPhaseView::ChoosingBaseCubes, None, Some(space.clone()))
            }
            TrainPhase::AssigningBaseCash(pending) => (
                TrainPhaseView::AssigningBaseCash,
                None,
                Some(pending.space.clone()),
            ),
            TrainPhase::ChoosingCivicSpace => (TrainPhaseView::ChoosingCivicSpace, None, None),
            TrainPhase::CivicActionActive => (TrainPhaseView::CivicActionActive, None, None),
            TrainPhase::FollowUpDone => (TrainPhaseView::FollowUpDone, None, None),
        };
        let base_outcome = match &self.follow_up {
            TrainFollowUp::Base(outcome) => Some(outcome.clone()),
            _ => None,
        };
        let civic_action = match &self.follow_up {
            TrainFollowUp::CivicAction(outcome) => Some(outcome.clone()),
            _ => None,
        };
        TrainView {
            paid: self.paid.clone(),
            phase,
            placing,
            base_space,
            base_outcome,
            civic_action,
        }
    }
}

fn plural(count: u8, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

pub(crate) fn cube_mix_words(troops: u8, police: u8) -> String {
    match (troops, police) {
        (0, 0) => "0 cubes".into(),
        (t, 0) => plural(t, "Troop", "Troops"),
        (0, p) => plural(p, "Police cube", "Police cubes"),
        (t, p) => format!(
            "{} and {}",
            plural(t, "Troop", "Troops"),
            plural(p, "Police cube", "Police cubes")
        ),
    }
}

pub(super) fn short_cube_mix_words(troops: u8, police: u8) -> String {
    match (troops, police) {
        (0, 0) => "0 cubes".into(),
        (t, 0) => plural(t, "Troop", "Troops"),
        (0, p) => format!("{p} Police"),
        (t, p) => format!("{}, {p} Police", plural(t, "Troop", "Troops")),
    }
}

fn short_holder_label(kind: Kind, ord: u8, cash: u8) -> String {
    let name = if kind == Kind::Troops {
        "Troop"
    } else {
        "Police"
    };
    if ord <= 1 {
        format!("{name} ({})", cash_words(cash))
    } else {
        format!("{} {name} ({})", ordinal(ord), cash_words(cash))
    }
}

fn non_casino_bases(space: &Space) -> u8 {
    space
        .pieces
        .iter()
        .filter(|g| g.kind == Kind::Base)
        .map(|g| g.count)
        .sum()
}

fn govt_bases(space: &Space) -> u8 {
    space
        .pieces
        .iter()
        .filter(|g| g.faction == FACTION && g.kind == Kind::Base)
        .map(|g| g.count)
        .sum()
}

fn govt_cubes(space: &Space, kind: Kind) -> u8 {
    space
        .pieces
        .iter()
        .filter(|g| g.faction == FACTION && g.kind == kind)
        .map(|g| g.count)
        .sum()
}

fn can_place_cubes_in(space: &Space) -> bool {
    space.terrain == Terrain::City
        || (space.terrain != Terrain::EconomicCenter && govt_bases(space) > 0)
}

fn civic_action_block(space: &Space) -> Option<&'static str> {
    if space.terrain == Terrain::EconomicCenter {
        return Some("Economic centers cannot take Civic Action (R 6.3.2).");
    }
    let has_troops = govt_cubes(space, Kind::Troops) > 0;
    let has_police = govt_cubes(space, Kind::Police) > 0;
    let controls = space.control() == Some(FACTION);
    if !has_troops && !has_police {
        return Some("Needs Government Troops, Police and Control (R 6.3.2).");
    }
    if !has_troops {
        return Some("Needs Government Troops in the space (R 6.3.2).");
    }
    if !has_police {
        return Some("Needs Government Police in the space (R 6.3.2).");
    }
    if !controls {
        return Some("Needs Government Control in the space (R 1.7, 6.3.2).");
    }
    if space.terror == 0 && space.support >= 2 {
        return Some("Already at Active Support with no Terror marker (R 6.3.2).");
    }
    None
}

fn base_exchange_block(space: &Space, available_bases: u8) -> Option<&'static str> {
    if space.terrain == Terrain::EconomicCenter {
        return Some("Bases cannot occupy economic centers (R 1.4.2).");
    }
    let cubes = govt_cubes(space, Kind::Troops) + govt_cubes(space, Kind::Police);
    if cubes < 2 {
        return Some("Needs at least 2 Government cubes in the space (R 3.2.1).");
    }
    if available_bases == 0 {
        return Some("No Government Base is Available (R 1.4.1).");
    }
    if non_casino_bases(space) >= MAX_NON_CASINO_BASES {
        return Some("Already holds 2 non-Casino Bases (stacking limit, R 1.4.2).");
    }
    None
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BaseMixOption {
    action: String,
    label: String,
    detail: String,
    troops: u8,
    police: u8,
    /// `(Kind, 1-based holder ordinal)` of each Cash-holding cube selected.
    holders: Vec<(Kind, u8)>,
}

fn holder_tag(kind: Kind, ord: u8) -> String {
    let prefix = if kind == Kind::Troops { 't' } else { 'p' };
    format!("{prefix}{ord}")
}

/// A cube that a Base could replace, as a row calls it: "1 Troop", or "Troop (1 Cash)".
fn cube_label(cube: Replaced) -> String {
    match (cube.holder, cube.piece.1) {
        (Some((k, cash)), kind) => short_holder_label(kind, k, cash),
        (None, Kind::Troops) => "1 Troop".into(),
        (None, _) => "1 Police".into(),
    }
}

/// The same cube in a sentence: "1 Police cube", "the Troop holding Cash (1 Cash)" or, where
/// `space` has more such holders, "the 1st Troop holding Cash (1 Cash)".
fn cube_words(cube: Replaced, space: &Space) -> String {
    let name = match cube.piece.1 {
        Kind::Troops => "Troop",
        _ => "Police cube",
    };
    let Some((k, cash)) = cube.holder else {
        return format!("1 {name}");
    };
    let which = match space.holders_of(cube.piece).len() {
        1 => String::new(),
        _ => format!("{} ", ordinal(k)),
    };
    format!("the {which}{name} holding Cash ({})", cash_words(cash))
}

/// Every pair of cubes in `space` that a Base could replace.
fn base_mix_options(space: &Space) -> Vec<BaseMixOption> {
    let mut out = vec![];
    for (slug, pair, first, second) in [
        ("2t", "2 Troops", TROOP, TROOP),
        ("1t1p", "1 Troop, 1 Police", TROOP, POLICE),
        ("2p", "2 Police", POLICE, POLICE),
    ] {
        let holds = |piece| !space.holders_of(piece).is_empty();
        let some_hold = holds(first) || holds(second);
        for [a, b] in Replaced::pairs(space, first, second) {
            let holders: Vec<(Kind, u8)> = [a, b]
                .iter()
                .filter_map(|cube| Some((cube.piece.1, cube.holder?.0)))
                .collect();
            let tags: Vec<String> = holders
                .iter()
                .map(|&(kind, k)| holder_tag(kind, k))
                .collect();
            // Of two alike, the one without Cash is named first.
            let [a, b] = match (a.piece == b.piece, b.holder) {
                (true, None) => [b, a],
                _ => [a, b],
            };
            let (named, label, detail) = if holders.is_empty() {
                let label = match (some_hold, first == second) {
                    (false, _) => format!("Replace {pair} for Base"),
                    (true, true) => format!("Replace {pair} (no Cash) for Base"),
                    (true, false) => format!("Replace {pair} (no Cash)"),
                };
                let without = if some_hold { " (holding no Cash)" } else { "" };
                let cubes = match slug {
                    "2t" => "2 Troops",
                    "2p" => "2 Police cubes",
                    _ => "1 Troop and 1 Police cube",
                };
                (String::new(), label, format!("{cubes}{without}"))
            } else {
                (
                    format!(":h:{}", tags.join("-")),
                    format!("{} + {}", cube_label(a), cube_label(b)),
                    format!("{} and {}", cube_words(a, space), cube_words(b, space)),
                )
            };
            let count = |piece| u8::from(a.piece == piece) + u8::from(b.piece == piece);
            out.push(BaseMixOption {
                action: format!("{BASE_MIX_PREFIX}{slug}{named}"),
                label,
                detail: format!("Replace {detail} with 1 Government Base."),
                troops: count(TROOP),
                police: count(POLICE),
                holders,
            });
        }
    }
    out
}

impl Game {
    pub(super) fn coin_cost(&self) -> u8 {
        self.alliance.coin_cost()
    }

    pub(super) fn train_open(&self) -> bool {
        self.operations.train().is_some()
    }

    pub(super) fn train_view(&self) -> Option<TrainView> {
        self.operations.train().map(Train::view)
    }

    pub(super) fn train_back_choice(&self) -> Choice {
        if self.operations.laundered() {
            return self.laundered_back_choice(BACK);
        }
        let (rule, policy) = if self.operations.limited() {
            (LIMITED_BACK_RULE, LIMITED_POLICY)
        } else {
            (ORDINARY_BACK_RULE, ORDINARY_POLICY)
        };
        let withdrawal = if self.transfer.is_some() {
            " Withdraw the pending request."
        } else {
            ""
        };
        let mut left = self.clone();
        left.leave_operation();
        let options = Self::back_options(&left, Faction::Government);
        let mut choice = self.offer(
            BACK,
            "Back to the action choice",
            true,
            rule,
            format!(
                "Leave before the first Operation effect.{withdrawal} {TRANSFERS_STAND} Government may choose {options} ({policy})."
            ),
        );
        choice.owner = Faction::Government;
        choice
    }

    fn train_selection(&self, space: &Space) -> TrainSelection {
        if self.train_places_cubes(space) {
            TrainSelection::ChooseCubes
        } else if self.launder_possible() {
            TrainSelection::PayNext
        } else {
            TrainSelection::ResolveNow
        }
    }

    /// Whether Train may place cubes in `space`, and some are Available (R 3.2.1).
    fn train_places_cubes(&self, space: &Space) -> bool {
        let available = [Kind::Troops, Kind::Police].map(|kind| self.available_govt(kind));
        can_place_cubes_in(space) && available != [0, 0]
    }

    pub(super) fn base_mix_commits_immediately(action: &str) -> bool {
        action.starts_with(BASE_MIX_PREFIX) && !action.contains(":h:")
    }

    pub(super) fn train_notes(&self, after: &Game, choice: &Choice) -> Option<Vec<String>> {
        if choice.resolves_train_space() {
            let cost = after.coin_cost();
            let balance = after.resources[FACTION.index()];
            if after.operations.free() {
                return Some(vec![
                    "The free Train takes 1 space (R 2.3.5); Government may still take 1 follow-up in that space or Finish Train.".into(),
                ]);
            }
            let mut notes = vec![format!(
                "R 3.2.1, 6.3.1: {} US Alliance costs {} per space.",
                after.alliance.name(),
                resources(cost)
            )];
            if after.operations.limited() {
                notes.push(
                    "Limited Train pays for 1 space (R 2.3.5); Government may still take 1 follow-up in that space or Finish Train.".into(),
                );
            } else if balance < cost {
                if after.balance_after_transfers(FACTION) >= cost {
                    notes.push(format!(
                        "Government has {} left; another space needs a Resource transfer, or take a follow-up / Finish Train.",
                        resources(balance)
                    ));
                } else {
                    notes.push(format!(
                        "Government has {} left and cannot pay {} for another space.",
                        resources(balance),
                        resources(cost)
                    ));
                }
            }
            return Some(notes);
        }
        let action = choice.action();
        if Self::base_mix_commits_immediately(action) || action == BASE_COMMIT {
            return Some(vec![
                "R 3.2.1, 1.4.2: replaces 2 Government cubes with 1 Available Government Base; closes further spaces and Civic Action.".into(),
            ]);
        }
        if action.starts_with(CIVIC_SPACE_PREFIX) || action == CIVIC_STEP {
            return Some(vec![
                "R 3.2.1, 6.3.2: Civic Action costs 4 Resources per step (removes Terror markers before shifting Support); closes further spaces and Base exchange.".into(),
            ]);
        }
        if action == FINISH {
            return Some(vec![after.finished_by(FACTION).records(self.current_card)]);
        }
        if self.train_open() && action.starts_with("remove:") {
            return Some(vec![
                "R 1.4.1: after Done, Train uses the remaining forces and Available pieces.".into(),
            ]);
        }
        None
    }

    pub(super) fn train_payment_owed(&self) -> bool {
        self.operations.train().is_some_and(|op| !op.committed())
    }

    fn train_policy(&self) -> &'static str {
        if self.operations.limited() {
            LIMITED_POLICY
        } else {
            ORDINARY_POLICY
        }
    }

    fn available_govt(&self, kind: Kind) -> u8 {
        self.available
            .iter()
            .filter(|g| g.faction == FACTION && g.kind == kind)
            .map(|g| g.count)
            .sum()
    }

    pub(super) fn train_opening(&self, limited: bool) -> Choice {
        if self.operations.open_launder().is_some() {
            return self.launder_opening(
                Operation::Train,
                OPEN,
                "R 2.3.5, 2.3.6, 3.2.1",
                "Train in 1 City or Province, and then replace 2 cubes there with a Base or conduct Civic Action there, which still costs 4 Resources per step (R 6.3.2).",
            );
        }
        let alliance = self.alliance;
        let balance = self.resources[FACTION.index()];
        let cost = alliance.coin_cost();
        let cost_line = format!(
            "{} US Alliance: {} per space (R 6.3.1). Government has {}",
            alliance.name(),
            resources(cost),
            resources(balance)
        );
        let affordability = match (limited, balance >= cost) {
            (false, true) => {
                ". Select Cities or Provinces on the map, place up to 4 Available cubes in Cities and Provinces with a Government Base, then in up to 1 selected space replace 2 cubes with a Base or conduct Civic Action."
            }
            (false, false) => " and needs a Resource transfer to pay for a space.",
            (true, true) => {
                ". Select one City or Province on the map (R 2.3.5); Government may still use the Base exchange or Civic Action follow-up in that space."
            }
            (true, false) => " and needs a Resource transfer to pay for its one space (R 2.3.5).",
        };
        self.government_opening(
            Steps::Train(Train::default()),
            OPEN,
            [RULE, "R 2.3.5, 3.2.1"],
            limited,
            format!("{cost_line}{affordability}"),
            LIMITED_POLICY,
        )
    }

    pub(super) fn train_choices(&self) -> Vec<Choice> {
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }
        if self.removal.is_some() {
            return self.removal_menu();
        }
        let train = self.operations.train().expect("Train is open");
        match &train.phase {
            TrainPhase::SelectingSpace => {
                let mut choices = self.train_space_choices(train);
                choices.extend(self.train_panel_steps(train));
                choices
            }
            TrainPhase::PlacingCubes {
                space,
                troops,
                police,
                paid,
            } => self.train_placing_choices(space, *troops, *police, *paid),
            TrainPhase::ChoosingBaseSpace => self.train_base_space_choices(train),
            TrainPhase::ChoosingBaseCubes { space } => self.train_base_cube_choices(space),
            TrainPhase::AssigningBaseCash(pending) => self.train_base_cash_choices(pending),
            TrainPhase::ChoosingCivicSpace => self.train_civic_space_choices(train),
            TrainPhase::CivicActionActive => self.train_civic_active_choices(train),
            TrainPhase::FollowUpDone => self.train_panel_steps(train),
        }
    }

    fn train_space_choices(&self, train: &Train) -> Vec<Choice> {
        if train.follow_up_used() || (!train.paid.is_empty() && self.operations.limited()) {
            return vec![];
        }
        let balance = self.resources[FACTION.index()];
        let price = self.price(false);
        let cost = price.due();
        let funded = balance >= cost;
        let transfer_helps = !funded && self.balance_after_transfers(FACTION) >= cost;
        let avail_t = self.available_govt(Kind::Troops);
        let avail_p = self.available_govt(Kind::Police);

        self.spaces
            .iter()
            .filter(|space| {
                space.terrain != Terrain::EconomicCenter
                    && train.paid.iter().all(|p| p.space != space.id)
            })
            .map(|space| {
                let selection = self.train_selection(space);
                let places = selection == TrainSelection::ChooseCubes;
                let effective = places
                    || base_exchange_block(space, self.available_govt(Kind::Base)).is_none()
                    || civic_action_block(space).is_none();
                let place_note = if places {
                    format!(
                        "May place up to {} ({}, {avail_p} Police Available).",
                        plural(
                            (avail_t + avail_p).min(MAX_CUBES),
                            "Available cube",
                            "Available cubes",
                        ),
                        plural(avail_t, "Troop", "Troops"),
                    )
                } else if can_place_cubes_in(space) {
                    "No Government cubes are Available to place (R 1.4.1).".into()
                } else if effective {
                    "Province has no Government Base, so 0 cubes are placed here; qualifies for a follow-up (R 3.2.1).".into()
                } else {
                    match (price, selection, funded) {
                        (Price::Pays(_), TrainSelection::ResolveNow, true) => {
                            "Province has no Government Base and no legal follow-up here; selecting it pays the US Alliance cost with no map effect (R 3.2.1)."
                        }
                        (Price::Pays(_), TrainSelection::PayNext, true) => {
                            "Province has no Government Base and no legal follow-up here; payment waits for the next step, with no map effect on the current board (R 2.3.6, 3.2.1)."
                        }
                        _ => {
                            "Province has no Government Base and no legal follow-up here, so Train has no map effect (R 3.2.1)."
                        }
                    }
                    .into()
                };
                let explanation = if price == Price::Free {
                    format!("{} {place_note}", price.sentence(balance))
                } else if funded {
                    format!(
                        "{} US Alliance: {} per space ({balance} → {}). {place_note}",
                        self.alliance.name(),
                        resources(cost),
                        balance - cost
                    )
                } else {
                    format!(
                        "Government has {} and cannot pay {} ({} US Alliance, R 6.3.1). {place_note}",
                        resources(balance),
                        resources(cost),
                        self.alliance.name()
                    )
                };
                let mut choice = self
                    .offer(
                        &format!("{SELECT_PREFIX}{}", space.id),
                        selection.label(&space.name, effective),
                        funded,
                        "R 3.1, 3.2.1, 6.3.1",
                        explanation,
                    )
                    .at(&space.id, effective)
                    .stopped_by_cost(!funded && !transfer_helps);
                choice.train_selection = Some(selection);
                if !funded && transfer_helps {
                    choice.needs_transfer();
                }
                choice
            })
            .collect()
    }

    fn train_placing_choices(
        &self,
        space_id: &str,
        troops: u8,
        police: u8,
        paid: bool,
    ) -> Vec<Choice> {
        let space = self.space_named(space_id);
        // A Province without a Base takes no cubes (R 3.2.1).
        let places = can_place_cubes_in(space);
        let available = |kind| if places { self.available_govt(kind) } else { 0 };
        let [avail_t, avail_p] = [Kind::Troops, Kind::Police].map(available);
        let price = self.price(paid);
        let cost = price.due();
        let balance = self.resources[FACTION.index()];
        let total = troops + police;
        let can_add_t = total < MAX_CUBES && troops < avail_t;
        let can_add_p = total < MAX_CUBES && police < avail_p;
        let mut choices = vec![];
        if can_add_t {
            choices.push(self.offer(
                PLACE_TROOPS_ADD,
                format!("+1 Troop ({troops} → {})", troops + 1),
                true,
                RULE,
                format!(
                    "Add 1 Troop to the placement in {} ({} of {} Troops Available, {}/4 cubes).",
                    space.name,
                    troops + 1,
                    avail_t,
                    total + 1
                ),
            ));
        }
        if troops > 0 {
            choices.push(self.offer(
                PLACE_TROOPS_REMOVE,
                format!("-1 Troop ({troops} → {})", troops - 1),
                true,
                RULE,
                format!(
                    "Remove 1 Troop from the planned placement in {}.",
                    space.name
                ),
            ));
        }
        if can_add_p {
            choices.push(self.offer(
                PLACE_POLICE_ADD,
                format!("+1 Police ({police} → {})", police + 1),
                true,
                RULE,
                format!(
                    "Add 1 Police cube to the placement in {} ({} of {} Police Available, {}/4 cubes).",
                    space.name,
                    police + 1,
                    avail_p,
                    total + 1
                ),
            ));
        }
        if police > 0 {
            choices.push(self.offer(
                PLACE_POLICE_REMOVE,
                format!("-1 Police ({police} → {})", police - 1),
                true,
                RULE,
                format!(
                    "Remove 1 Police cube from the planned placement in {}.",
                    space.name
                ),
            ));
        }
        let mix = cube_mix_words(troops, police);
        let short_mix = short_cube_mix_words(troops, police);
        choices.push(
            self.offer(
                PLACE_CONFIRM,
                match price {
                    Price::Pays(cost) => format!("Pay {cost} · Place {short_mix}"),
                    Price::Paid => format!("Place {short_mix} · already paid"),
                    Price::Free => format!("Place {short_mix} · free"),
                },
                balance >= cost,
                "R 3.1, 3.2.1, 6.3.1",
                match price {
                    Price::Pays(cost) => format!(
                        "Pay {} ({balance} → {}) and place {mix} in {}.",
                        resources(cost),
                        balance.saturating_sub(cost),
                        space.name
                    ),
                    price => format!("{} Place {mix} in {}.", price.sentence(balance), space.name),
                },
            )
            .refused_as(Refusal::Rules),
        );
        choices.extend(self.launder_offer());
        // A paid space stays selected: what is left is to place its cubes, if any.
        let cancel_explanation = match price {
            Price::Paid => return choices,
            Price::Free => format!("Return to Train without selecting {}.", space.name),
            Price::Pays(_) => format!("Return to Train without paying for {}.", space.name),
        };
        choices.push(self.offer(
            PLACE_CANCEL,
            "Cancel space selection",
            true,
            RULE,
            cancel_explanation,
        ));
        choices
    }

    fn train_base_space_choices(&self, train: &Train) -> Vec<Choice> {
        let avail_bases = self.available_govt(Kind::Base);
        let mut choices: Vec<Choice> = train
            .paid
            .iter()
            .filter_map(|res| {
                let space = self.space_named(&res.space);
                let block = base_exchange_block(space, avail_bases);
                block.is_none().then(|| {
                    self.offer(
                        &format!("{BASE_SPACE_PREFIX}{}", space.id),
                        format!("Place Government Base in {}", space.name),
                        true,
                        "R 1.4.2, 3.2.1",
                        format!(
                            "Choose which 2 Government cubes in {} to replace with 1 Available Government Base (R 3.2.1).",
                            space.name
                        ),
                    )
                    .at(&space.id, true)
                })
            })
            .collect();
        choices.push(self.offer(
            BASE_CANCEL,
            "Cancel Base exchange",
            true,
            RULE,
            "Return to Train without replacing cubes with a Base.",
        ));
        choices
    }

    fn train_base_cube_choices(&self, space_id: &str) -> Vec<Choice> {
        let space = self.space_named(space_id);
        let mut choices: Vec<Choice> = base_mix_options(space)
            .into_iter()
            .map(|opt| {
                let cash_note = if opt.holders.is_empty() {
                    "Replaces 2 cubes with 1 Available Government Base and ends further Train space selection (R 3.2.1)."
                        .into()
                } else {
                    format!(
                        "Selected cube holds Cash: choose each holder's Cash destination next before committing ({CASH_MOVES})."
                    )
                };
                self.offer(
                    &opt.action,
                    opt.label,
                    true,
                    if opt.holders.is_empty() {
                        "R 1.4.2, 3.2.1"
                    } else {
                        "R 1.4.2, 3.2.1, 4.5.2"
                    },
                    format!("In {}: {} {cash_note}", space.name, opt.detail),
                )
            })
            .collect();
        choices.push(self.offer(
            BASE_CANCEL,
            "Cancel Base exchange",
            true,
            RULE,
            format!("Return to Train without placing a Base in {}.", space.name),
        ));
        choices
    }

    fn train_base_cash_choices(&self, pending: &PendingTrainBase) -> Vec<Choice> {
        let space = self.space_named(&pending.space);
        let mut choices = vec![];
        let walk = pending.exchange(space).walk_all().ok();
        if let Some(walk) = &walk
            && let Some(slot) = walk.asks()
        {
            let holder = &pending.holders[slot];
            let cash = cash_words(walk.cash[slot]);
            let source_kind = if holder.kind == Kind::Troops {
                "Troop"
            } else {
                "Police cube"
            };
            for dest in destinations(&walk.space) {
                let (label, explanation) = match &dest {
                    CashDestination::Available => (
                        format!("Return {cash} to Available"),
                        format!(
                            "Return {cash} from the replaced Government {source_kind} in {} to Cash Available. {CASH_MOVES}",
                            space.name
                        ),
                    ),
                    CashDestination::Holder(to) => (
                        to.compact_row_label(),
                        format!(
                            "Transfer {cash} from the replaced Government {source_kind} in {} {}{} ({} owns it). {CASH_MOVES}",
                            space.name,
                            to.under(),
                            to.face_parenthetical(),
                            to.faction.name()
                        ),
                    ),
                };
                choices.push(self.offer(
                    &format!("{BASE_CASH_PREFIX}{slot}:{}", dest.slug()),
                    label,
                    true,
                    "R 3.2.1, 4.5.2",
                    explanation,
                ));
            }
        } else if walk.is_some() {
            let cash = match pending.holders.as_slice() {
                [] => "",
                _ => " and move the replaced Cash atomically",
            };
            choices.push(self.offer(
                BASE_COMMIT,
                format!(
                    "Place Base ({})",
                    short_cube_mix_words(pending.troops, pending.police)
                ),
                true,
                "R 1.4.2, 3.2.1, 4.5.2",
                format!(
                    "Replace {} with 1 Available Government Base in {}{cash}.",
                    cube_mix_words(pending.troops, pending.police),
                    space.name
                ),
            ));
        }
        choices.push(self.offer(
            BASE_CANCEL,
            "Cancel Base exchange",
            true,
            RULE,
            format!(
                "Discard the pending Base exchange in {} without moving pieces or Cash.",
                space.name
            ),
        ));
        choices
    }

    fn train_civic_space_choices(&self, train: &Train) -> Vec<Choice> {
        let balance = self.resources[FACTION.index()];
        let funded = balance >= CIVIC_COST;
        let transfer_helps = !funded && self.balance_after_transfers(FACTION) >= CIVIC_COST;
        let mut choices: Vec<Choice> = train
            .paid
            .iter()
            .filter_map(|res| {
                let space = self.space_named(&res.space);
                civic_action_block(space).is_none().then(|| {
                    let effect = if space.terror > 0 {
                        "remove 1 Terror marker (returned to marker supply)".to_owned()
                    } else {
                        format!(
                            "shift Support from {} to {}",
                            support_level(space.support),
                            support_level(space.support + 1)
                        )
                    };
                    let explanation = if funded {
                        format!(
                            "Pay 4 Resources ({balance} → {}) for Civic Action in {}: {effect} (R 6.3.2). Locks follow-up to this space and ends further Train placements.",
                            balance - CIVIC_COST,
                            space.name
                        )
                    } else {
                        format!(
                            "Government has {} and needs 4 Resources for Civic Action in {} (R 6.3.2).",
                            resources(balance),
                            space.name
                        )
                    };
                    let mut choice = self
                        .offer(
                            &format!("{CIVIC_SPACE_PREFIX}{}", space.id),
                            format!("Civic Action in {} · Pay 4", space.name),
                            funded,
                            "R 3.2.1, 6.3.2",
                            explanation,
                        )
                        .at(&space.id, true)
                        .stopped_by_cost(!funded && !transfer_helps);
                    if !funded && transfer_helps {
                        choice.needs_transfer();
                    }
                    choice
                })
            })
            .collect();
        choices.push(self.offer(
            CIVIC_CANCEL,
            "Cancel Civic Action",
            true,
            RULE,
            "Return to Train without spending Resources on Civic Action.",
        ));
        choices
    }

    fn train_civic_active_choices(&self, train: &Train) -> Vec<Choice> {
        let TrainFollowUp::CivicAction(outcome) = &train.follow_up else {
            return self.train_panel_steps(train);
        };
        let space = self.space_named(&outcome.space);
        let balance = self.resources[FACTION.index()];
        let mut choices = vec![];
        if let Some(block) = civic_action_block(space) {
            choices.push(
                self.offer(
                    CIVIC_STEP,
                    "Civic Action step · Pay 4",
                    false,
                    "R 3.2.1, 6.3.2",
                    block,
                )
                .refused_as(Refusal::Rules),
            );
        } else {
            let funded = balance >= CIVIC_COST;
            let transfer_helps = !funded && self.balance_after_transfers(FACTION) >= CIVIC_COST;
            let effect = if space.terror > 0 {
                "remove 1 Terror marker (returned to marker supply)".to_owned()
            } else {
                format!(
                    "shift Support from {} to {}",
                    support_level(space.support),
                    support_level(space.support + 1)
                )
            };
            let mut step = self.offer(
                CIVIC_STEP,
                "Civic Action step · Pay 4",
                funded,
                "R 3.2.1, 6.3.2",
                if funded {
                    format!(
                        "Pay 4 Resources ({balance} → {}) in {} to {effect} (R 6.3.2).",
                        balance - CIVIC_COST,
                        space.name
                    )
                } else {
                    format!(
                        "Government has {} and needs 4 Resources for another Civic Action step in {} (R 6.3.2).",
                        resources(balance),
                        space.name
                    )
                },
            )
            .refused_as(Refusal::Rules);
            if !funded && transfer_helps {
                step.needs_transfer();
            }
            choices.push(step);
        }
        choices.extend(self.train_panel_steps(train));
        choices
    }

    fn train_panel_steps(&self, train: &Train) -> Vec<Choice> {
        let balance = self.resources[FACTION.index()];
        let limited = self.operations.limited();
        let owed = train.paid.is_empty();
        let policy = self.train_policy();
        let cost = self.operation_cost();
        let fundable = self.balance_after_transfers(FACTION) >= cost;

        let mut steps = vec![];

        // Follow-up offers once at least one space is paid and no follow-up has committed yet.
        if !owed && !train.follow_up_used() {
            let avail_bases = self.available_govt(Kind::Base);
            let eligible_base_spaces: Vec<&Space> = train
                .paid
                .iter()
                .map(|p| self.space_named(&p.space))
                .filter(|s| base_exchange_block(s, avail_bases).is_none())
                .collect();
            if !eligible_base_spaces.is_empty() {
                steps.push(self.offer(
                    FOLLOWUP_BASE,
                    "Replace 2 cubes for Base",
                    true,
                    "R 1.4.2, 3.2.1",
                    "In 1 selected Train space, replace any 2 Government cubes with 1 Available Government Base (within stacking, R 1.4.2). Ends further Train space selection.",
                ));
            } else {
                let reason = train
                    .paid
                    .iter()
                    .find_map(|p| base_exchange_block(self.space_named(&p.space), avail_bases))
                    .unwrap_or(
                        "No selected Train space qualifies for a Government Base (R 3.2.1).",
                    );
                steps.push(
                    self.offer(
                        FOLLOWUP_BASE,
                        "Replace 2 cubes for Base",
                        false,
                        "R 1.4.1, 1.4.2, 3.2.1",
                        reason,
                    )
                    .refused_as(Refusal::Rules),
                );
            }

            let eligible_civic_spaces: Vec<&Space> = train
                .paid
                .iter()
                .map(|p| self.space_named(&p.space))
                .filter(|s| civic_action_block(s).is_none())
                .collect();
            if !eligible_civic_spaces.is_empty() {
                let can_pay_civic = balance >= CIVIC_COST;
                let civic_fundable =
                    !can_pay_civic && self.balance_after_transfers(FACTION) >= CIVIC_COST;
                let mut civic = self.offer(
                    FOLLOWUP_CIVIC,
                    "Conduct Civic Action",
                    can_pay_civic,
                    "R 3.2.1, 6.3.2",
                    if can_pay_civic {
                        "In 1 selected Train space with Troops, Police and Government Control, spend 4 Resources per step to remove a Terror marker or shift Support toward Active Support (R 6.3.2). Ends further Train space selection."
                            .into()
                    } else {
                        format!(
                            "Government has {} and needs 4 Resources for Civic Action (R 6.3.2).",
                            resources(balance)
                        )
                    },
                )
                .refused_as(Refusal::Rules);
                if civic_fundable {
                    civic.needs_transfer();
                }
                steps.push(civic);
            } else {
                let reason = train
                    .paid
                    .iter()
                    .find_map(|p| civic_action_block(self.space_named(&p.space)))
                    .unwrap_or("No selected Train space qualifies for Civic Action (R 6.3.2).");
                steps.push(
                    self.offer(
                        FOLLOWUP_CIVIC,
                        "Conduct Civic Action",
                        false,
                        "R 3.2.1, 6.3.2",
                        reason,
                    )
                    .refused_as(Refusal::Rules),
                );
            }
        }

        // Finish Train
        let finishing = self.finishing();
        let handoff = finishing.to_record();
        let result = if owed && self.operations.free() {
            FREE_FINISH_REQUIRED.to_owned()
        } else if owed && limited {
            "Pay for one space on the map before finishing Limited Train (R 2.3.5).".to_owned()
        } else if owed {
            format!("Pay for a space on the map before finishing Train ({NEEDS_A_SPACE_SOURCE}).")
        } else {
            let mut parts: Vec<String> = train
                .paid
                .iter()
                .map(|p| p.summary(&self.space_named(&p.space).name))
                .collect();
            match &train.follow_up {
                TrainFollowUp::None => {}
                TrainFollowUp::Base(outcome) => {
                    parts.push(outcome.summary(&self.space_named(&outcome.space).name));
                }
                TrainFollowUp::CivicAction(outcome) => {
                    parts.push(outcome.summary(&self.space_named(&outcome.space).name));
                }
            }
            if let Some(t) = self.transport_outcome() {
                parts.push(t.summary(
                    &self.space_named(&t.origin).name,
                    &self.space_named(&t.destination).name,
                ));
            }
            format!(
                "{}. Government has {} left.",
                parts.join(". "),
                resources(balance)
            )
        };
        let mut finish = self
            .offer(
                FINISH,
                "Finish Train",
                !owed,
                if owed && !limited {
                    NEEDS_A_SPACE_RULE
                } else {
                    finishing.rule()
                },
                format!("{result} {handoff}"),
            )
            .refused_as(Refusal::PayFirst);
        if owed && self.operations.free() {
            finish.refusal = Some(Refusal::EarlierStep);
            finish.remedies.push("Train in 1 space first".to_owned());
        } else if owed && (balance >= cost || fundable) {
            finish.remedies.push("Pay for one space".to_owned());
        }
        steps.push(finish);

        // Transport Special Activity (R 4.1, 4.2.1; before, during, or after Train)
        steps.extend(self.transport_offer(limited, !train.paid.is_empty()));
        // Air Strike never accompanies Train: listed disabled (R 4.1.1, 4.2.2)
        steps.extend(self.air_strike_offer());
        // Reprisal never accompanies Train: listed disabled (R 4.1.1, 4.2.3)
        steps.extend(self.reprisal_offer());
        steps.extend(self.launder_offer());

        // Resource transfer
        steps.push(self.offer(
            "transfer",
            "Resource transfer",
            true,
            TRANSFER_RULE,
            Said::words("Government may give Resources or ask another faction for Resources. The giver decides how much to transfer.").cites(),
        ));

        // Remove own pieces
        let unpaid = owed && balance < cost;
        let mut remove = self.offer(
            "remove",
            "Remove own pieces",
            !unpaid,
            "R 1.4.1",
            if unpaid {
                Said::words(if limited {
                    format!(
                        "Limited Train needs {} for its one space before Government removes pieces ({policy}).",
                        resources(cost)
                    )
                } else {
                    format!(
                        "Train needs {} for a space before Government removes pieces ({policy}).",
                        resources(cost)
                    )
                })
            } else {
                Said::words("Choose Government pieces on the map to return to Available Forces.")
                    .cites()
                    .then("Train uses the remaining forces and Available pieces.")
            },
        )
        .refused_as(Refusal::Rules);
        if unpaid && fundable {
            remove.needs_transfer();
        }
        steps.push(self.laundered_removal_refusal().unwrap_or(remove));

        // Back to action choice before first committed effect
        if self.operation_may_go_back() {
            steps.push(self.train_back_choice());
        }

        steps
    }

    pub(super) fn train_reason(&self, space: &Space, here: &[&Choice]) -> Option<String> {
        let train = self.operations.train()?;
        match &train.phase {
            TrainPhase::ChoosingBaseSpace => {
                if here.iter().any(|c| c.supported) {
                    return Some("Choose for Government Base".into());
                }
                if train.paid.iter().any(|p| p.space == space.id) {
                    return Some("Cannot place Base here".into());
                }
                return Some("Not selected for Train".into());
            }
            TrainPhase::ChoosingCivicSpace => {
                if here.iter().any(|c| c.supported) {
                    return Some(if space.terror > 0 {
                        "Civic Action · Pay 4 (Terror)".into()
                    } else {
                        "Civic Action · Pay 4 (Support)".into()
                    });
                }
                if let Some(blocked) = here.iter().find(|c| !c.remedies.is_empty()) {
                    return Some(remedy_line(&blocked.remedies));
                }
                if train.paid.iter().any(|p| p.space == space.id) {
                    return Some(if civic_action_block(space).is_some() {
                        "Cannot take Civic Action".into()
                    } else {
                        "Needs 4 Resources".into()
                    });
                }
                return Some("Not selected for Train".into());
            }
            _ => {}
        }
        if let Some(paid) = train.paid.iter().find(|p| p.space == space.id) {
            return Some(format!("Trained · {}", paid_words(paid.paid)));
        }
        if space.terrain == Terrain::EconomicCenter {
            return Some("Economic center · excluded".into());
        }
        if !train.paid.is_empty() && self.operations.limited() {
            return Some("Limited Train: 1 space".into());
        }
        if train.follow_up_used() {
            return Some("Follow-up used · Finish Train".into());
        }
        let choice = here.first()?;
        if choice.supported && self.operations.free() {
            return Some("Train · free".into());
        }
        if choice.supported {
            if choice.train_selection == Some(TrainSelection::ChooseCubes) {
                return Some(format!("Train · pay {}", resources(self.coin_cost())));
            }
            if choice.site.as_ref().is_some_and(|site| site.effect) {
                return Some(format!(
                    "Train · pay {} (0 cubes)",
                    resources(self.coin_cost())
                ));
            }
            return Some(format!("Train · pay {} (no effect)", self.coin_cost()));
        }
        if !choice.remedies.is_empty() {
            return Some(remedy_line(&choice.remedies));
        }
        Some(format!("Needs {}", resources(self.coin_cost())))
    }

    pub(super) fn apply_train(&mut self, action: &str) -> Result<(), String> {
        if action == OPEN {
            self.begin_operation(Steps::Train(Train::default()));
            return Ok(());
        }
        if action == BACK && self.removal.is_none() {
            if self.operations.committed() {
                return Err("Train has already committed an effect.".into());
            }
            self.leave_operation();
            return Ok(());
        }
        if self.transfer.is_some()
            || self.removal.is_some()
            || matches!(action, "transfer" | "remove")
        {
            return self.execute(action);
        }
        if action == FINISH {
            let train = self.operations.train().ok_or("Train is not open.")?;
            if train.paid.is_empty() {
                return Err(if self.operations.free() {
                    FREE_FINISH_REQUIRED
                } else {
                    "Pay for a Train space before finishing."
                }
                .into());
            }
            self.finish_operation();
            return Ok(());
        }
        if let Some(space_id) = action.strip_prefix(SELECT_PREFIX) {
            return self.apply_train_select(space_id);
        }
        match action {
            PLACE_TROOPS_ADD => self.adjust_train_placing(1, 0),
            PLACE_TROOPS_REMOVE => self.adjust_train_placing(-1, 0),
            PLACE_POLICE_ADD => self.adjust_train_placing(0, 1),
            PLACE_POLICE_REMOVE => self.adjust_train_placing(0, -1),
            PLACE_CONFIRM => self.apply_train_place_confirm(),
            PLACE_CANCEL => {
                let train = self.operations.train_mut().ok_or("Train is not open.")?;
                train.phase = TrainPhase::SelectingSpace;
                Ok(())
            }
            FOLLOWUP_BASE => {
                let train = self.operations.train_mut().ok_or("Train is not open.")?;
                train.phase = TrainPhase::ChoosingBaseSpace;
                Ok(())
            }
            FOLLOWUP_CIVIC => {
                let train = self.operations.train_mut().ok_or("Train is not open.")?;
                train.phase = TrainPhase::ChoosingCivicSpace;
                Ok(())
            }
            BASE_CANCEL | CIVIC_CANCEL => {
                let train = self.operations.train_mut().ok_or("Train is not open.")?;
                train.phase = TrainPhase::SelectingSpace;
                Ok(())
            }
            BASE_COMMIT => self.apply_train_base_commit(),
            CIVIC_STEP => self.apply_train_civic_step(),
            _ if let Some(space_id) = action.strip_prefix(BASE_SPACE_PREFIX) => {
                let train = self.operations.train_mut().ok_or("Train is not open.")?;
                train.phase = TrainPhase::ChoosingBaseCubes {
                    space: space_id.to_owned(),
                };
                Ok(())
            }
            _ if action.starts_with(BASE_MIX_PREFIX) => self.apply_train_base_mix(action),
            _ if let Some(rest) = action.strip_prefix(BASE_CASH_PREFIX) => {
                self.apply_train_base_cash(rest)
            }
            _ if let Some(space_id) = action.strip_prefix(CIVIC_SPACE_PREFIX) => {
                self.apply_train_civic_space(space_id)
            }
            _ => Err("Unknown Train choice.".into()),
        }
    }

    /// Pays for the space whose cubes are being chosen, which are placed later (R 2.3.6).
    pub(super) fn pay_for_train(&mut self) -> Result<(), String> {
        let cost = self.operation_cost();
        let train = self.operations.train_mut().ok_or("Train is not open.")?;
        let TrainPhase::PlacingCubes { paid, .. } = &mut train.phase else {
            return Err("Not choosing cubes to place.".into());
        };
        *paid = true;
        self.operations.pay(cost, &mut self.resources);
        Ok(())
    }

    /// Keeps the cubes chosen for a paid space within what is Available now and what the space
    /// takes: a Province that has lost its Base takes none (R 3.2.1).
    pub(super) fn train_within_available(&mut self) {
        let Some(train) = self.operations.train() else {
            return;
        };
        let TrainPhase::PlacingCubes { space, .. } = &train.phase else {
            return;
        };
        let places = can_place_cubes_in(self.space_named(space));
        let most = |kind| if places { self.available_govt(kind) } else { 0 };
        let [max_t, max_p] = [Kind::Troops, Kind::Police].map(most);
        if let Some(train) = self.operations.train_mut()
            && let TrainPhase::PlacingCubes { troops, police, .. } = &mut train.phase
        {
            *troops = (*troops).min(max_t);
            *police = (*police).min(max_p);
        }
    }

    fn apply_train_select(&mut self, space_id: &str) -> Result<(), String> {
        let cost = self.operation_cost();
        if self.resources[FACTION.index()] < cost {
            return Err(format!("Needs {} for Train (R 6.3.1).", resources(cost)));
        }
        let space = self
            .spaces
            .iter()
            .find(|s| s.id == space_id)
            .ok_or("Unknown Train space.")?;
        if space.terrain == Terrain::EconomicCenter {
            return Err(
                "Train selects Provinces or Cities, not economic centers (R 3.2.1).".into(),
            );
        }
        if self.train_selection(space) != TrainSelection::ResolveNow {
            let train = self.operations.train_mut().ok_or("Train is not open.")?;
            train.phase = TrainPhase::PlacingCubes {
                space: space_id.to_owned(),
                troops: 0,
                police: 0,
                paid: false,
            };
        } else {
            self.operations.pay(cost, &mut self.resources);
            let train = self.operations.train_mut().ok_or("Train is not open.")?;
            train.paid.push(TrainResolution {
                space: space_id.to_owned(),
                paid: cost,
                troops: 0,
                police: 0,
            });
            train.phase = TrainPhase::SelectingSpace;
        }
        Ok(())
    }

    fn adjust_train_placing(&mut self, dt: i8, dp: i8) -> Result<(), String> {
        let avail_t = self.available_govt(Kind::Troops);
        let avail_p = self.available_govt(Kind::Police);
        let train = self.operations.train_mut().ok_or("Train is not open.")?;
        let TrainPhase::PlacingCubes { troops, police, .. } = &mut train.phase else {
            return Err("Not choosing cubes to place.".into());
        };
        let next_t = (*troops as i8 + dt) as u8;
        let next_p = (*police as i8 + dp) as u8;
        if next_t > avail_t || next_p > avail_p || next_t + next_p > MAX_CUBES {
            return Err(
                "Cube count exceeds Available Forces or the 4-cube limit (R 1.4.1, 3.2.1).".into(),
            );
        }
        *troops = next_t;
        *police = next_p;
        Ok(())
    }

    fn apply_train_place_confirm(&mut self) -> Result<(), String> {
        let (space_id, troops, police, paid_before) = {
            let train = self.operations.train().ok_or("Train is not open.")?;
            let TrainPhase::PlacingCubes {
                space,
                troops,
                police,
                paid,
            } = &train.phase
            else {
                return Err("Not choosing cubes to place.".into());
            };
            (space.clone(), *troops, *police, *paid)
        };
        // What the space costs, whether it is paid now or was before.
        let cost = self.operation_cost();
        if !paid_before && self.resources[FACTION.index()] < cost {
            return Err(format!("Needs {} for Train (R 6.3.1).", resources(cost)));
        }
        if troops + police > MAX_CUBES
            || troops > self.available_govt(Kind::Troops)
            || police > self.available_govt(Kind::Police)
        {
            return Err(
                "Requested cubes exceed Available Forces or 4-cube limit (R 1.4.1, 3.2.1).".into(),
            );
        }
        if troops + police > 0 && !can_place_cubes_in(self.space_named(&space_id)) {
            return Err(
                "A Province without a Government Base takes no cubes from Train (R 3.2.1).".into(),
            );
        }
        if !paid_before {
            self.operations.pay(cost, &mut self.resources);
        }
        self.place_govt_cubes(&space_id, Kind::Troops, troops);
        self.place_govt_cubes(&space_id, Kind::Police, police);
        let train = self.operations.train_mut().ok_or("Train is not open.")?;
        train.paid.push(TrainResolution {
            space: space_id,
            paid: cost,
            troops,
            police,
        });
        train.phase = TrainPhase::SelectingSpace;
        Ok(())
    }

    fn place_govt_cubes(&mut self, space_id: &str, kind: Kind, count: u8) {
        if count == 0 {
            return;
        }
        let avail = self
            .available
            .iter_mut()
            .find(|g| g.faction == FACTION && g.kind == kind)
            .expect("Available Government cubes");
        avail.count -= count;
        let space = self
            .spaces
            .iter_mut()
            .find(|s| s.id == space_id)
            .expect("Train space");
        if let Some(group) = space
            .pieces
            .iter_mut()
            .find(|g| g.faction == FACTION && g.kind == kind && g.state == State::Ordinary)
        {
            group.count += count;
        } else {
            space.pieces.push(Group {
                faction: FACTION,
                kind,
                state: State::Ordinary,
                count,
            });
        }
    }

    fn apply_train_base_mix(&mut self, action: &str) -> Result<(), String> {
        let space_id = {
            let train = self.operations.train().ok_or("Train is not open.")?;
            let TrainPhase::ChoosingBaseCubes { space } = &train.phase else {
                return Err("Not choosing cubes for Base exchange.".into());
            };
            space.clone()
        };
        let space = self.space_named(&space_id);
        let opt = base_mix_options(space)
            .into_iter()
            .find(|o| o.action == action)
            .ok_or("Invalid Base exchange mix.")?;
        if opt.holders.is_empty() {
            let pending = PendingTrainBase {
                space: space_id,
                troops: opt.troops,
                police: opt.police,
                holders: vec![],
            };
            self.commit_train_base(pending)
        } else {
            let holders = opt
                .holders
                .iter()
                .map(|&(kind, k)| PendingHolderCash::new((FACTION, kind, State::Ordinary), k));
            let holders = holders.collect();
            let train = self.operations.train_mut().ok_or("Train is not open.")?;
            train.phase = TrainPhase::AssigningBaseCash(PendingTrainBase {
                space: space_id,
                troops: opt.troops,
                police: opt.police,
                holders,
            });
            Ok(())
        }
    }

    fn apply_train_base_cash(&mut self, rest: &str) -> Result<(), String> {
        let (slot_str, slug) = rest.split_once(':').ok_or("Invalid Base Cash choice.")?;
        let slot: usize = slot_str.parse().map_err(|_| "Invalid holder slot.")?;
        let pending = {
            let train = self.operations.train().ok_or("Train is not open.")?;
            let TrainPhase::AssigningBaseCash(pending) = &train.phase else {
                return Err("No Base exchange Cash assignment is pending.".into());
            };
            pending.clone()
        };
        let dest = CashDestination::parse(&pending.space, slug).ok_or(
            "Bases and Casinos cannot hold Cash; choose a surviving Guerrilla or cube in the space or Available (R 4.5.2).",
        )?;
        let space = self.space_named(&pending.space);
        let walk = pending.exchange(space).walk_all().map_err(|_| CUBES_GONE)?;
        if walk.asks() != Some(slot) {
            return Err("Invalid holder slot order.".into());
        }
        if !destinations(&walk.space).contains(&dest) {
            return Err("Cash must go to a surviving Guerrilla or cube in the space or Cash Available (R 4.5.2).".into());
        }
        let train = self.operations.train_mut().ok_or("Train is not open.")?;
        let TrainPhase::AssigningBaseCash(pending_mut) = &mut train.phase else {
            unreachable!()
        };
        pending_mut.holders[slot].destination = Some(dest);
        pending_mut.holders[slot].destination_obsolete = false;
        Ok(())
    }

    fn apply_train_base_commit(&mut self) -> Result<(), String> {
        let pending = {
            let train = self.operations.train().ok_or("Train is not open.")?;
            let TrainPhase::AssigningBaseCash(pending) = &train.phase else {
                return Err("No pending Base exchange to commit.".into());
            };
            pending.clone()
        };
        self.commit_train_base(pending)
    }

    fn commit_train_base(&mut self, pending: PendingTrainBase) -> Result<(), String> {
        let avail_bases = self.available_govt(Kind::Base);
        let space = self.space_named(&pending.space);
        if let Some(block) = base_exchange_block(space, avail_bases) {
            return Err(block.into());
        }
        let walk = pending.exchange(space).walk_all().map_err(|_| CUBES_GONE)?;
        if walk.asks().is_some() {
            return Err(
                "Assign a destination for every replaced Cash holder first (R 4.5.2).".into(),
            );
        }
        let space_name = space.name.clone();
        let cash_moves: Vec<ReturnedCash> = pending
            .holders
            .iter()
            .zip(walk.cash)
            .map(|(h, cash)| ReturnedCash {
                space: space_name.clone(),
                cash,
                owner: FACTION,
                kind: h.kind,
                destination: h.destination.clone().expect("assigned destination"),
            })
            .collect();

        // Commit atomically: update space, return 2 cubes to Available, spend 1 Available Base.
        let target = self
            .spaces
            .iter_mut()
            .find(|s| s.id == pending.space)
            .expect("Train Base space");
        *target = walk.space;
        target.put((FACTION, Kind::Base, State::Ordinary), 1, &[]);
        for ((_, kind, _), count) in pending.returns() {
            self.add_available(FACTION, kind, count);
        }
        self.available
            .iter_mut()
            .find(|g| g.faction == FACTION && g.kind == Kind::Base)
            .expect("Available Government Bases")
            .count -= 1;

        let train = self.operations.train_mut().ok_or("Train is not open.")?;
        train.follow_up = TrainFollowUp::Base(TrainBaseOutcome {
            space: pending.space,
            troops: pending.troops,
            police: pending.police,
            cash_moves,
        });
        train.phase = TrainPhase::FollowUpDone;
        Ok(())
    }

    /// Keeps a pending Base exchange with the cubes that it chose once Cash has moved in its space.
    pub(super) fn train_follows(&mut self, moved: &CashMoved) {
        let Some(train) = self.operations.train_mut() else {
            return;
        };
        let TrainPhase::AssigningBaseCash(pending) = &mut train.phase else {
            return;
        };
        if let Some(space) = (self.spaces.iter())
            .find(|space| space.id == moved.from.space && space.id == pending.space)
        {
            let returns = pending.returns();
            exchange_follows(&mut pending.holders, returns, space, moved);
        }
    }

    fn apply_train_civic_space(&mut self, space_id: &str) -> Result<(), String> {
        let step = self.execute_civic_action_step(space_id)?;
        let train = self.operations.train_mut().ok_or("Train is not open.")?;
        train.follow_up = TrainFollowUp::CivicAction(CivicActionOutcome {
            space: space_id.to_owned(),
            steps: vec![step],
        });
        train.phase = TrainPhase::CivicActionActive;
        Ok(())
    }

    fn apply_train_civic_step(&mut self) -> Result<(), String> {
        let space_id = {
            let train = self.operations.train().ok_or("Train is not open.")?;
            let TrainFollowUp::CivicAction(outcome) = &train.follow_up else {
                return Err("Civic Action is not active.".into());
            };
            outcome.space.clone()
        };
        let step = self.execute_civic_action_step(&space_id)?;
        let train = self.operations.train_mut().ok_or("Train is not open.")?;
        let TrainFollowUp::CivicAction(outcome) = &mut train.follow_up else {
            unreachable!()
        };
        outcome.steps.push(step);
        Ok(())
    }

    fn execute_civic_action_step(&mut self, space_id: &str) -> Result<CivicActionStep, String> {
        if self.resources[FACTION.index()] < CIVIC_COST {
            return Err("Civic Action costs 4 Resources per step (R 6.3.2).".into());
        }
        let space = self.space_named(space_id);
        if let Some(block) = civic_action_block(space) {
            return Err(block.into());
        }
        // "Even if Training was free" (R 3.2.1).
        self.operations.pay_added(CIVIC_COST, &mut self.resources);
        let target = self
            .spaces
            .iter_mut()
            .find(|s| s.id == space_id)
            .expect("Civic Action space");
        let support_from = target.support;
        if target.terror > 0 {
            target.terror -= 1;
            Ok(CivicActionStep {
                removed_terror: true,
                support_from,
                support_to: support_from,
            })
        } else {
            target.support += 1;
            Ok(CivicActionStep {
                removed_terror: false,
                support_from,
                support_to: target.support,
            })
        }
    }

    pub(super) fn train_base_cash_items(&self, after: &Game, action: &str) -> Vec<ResultItem> {
        if action != BASE_COMMIT {
            return vec![];
        }
        let Some(train) = after.operations.train() else {
            return vec![];
        };
        let TrainFollowUp::Base(outcome) = &train.follow_up else {
            return vec![];
        };
        outcome.cash_done()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::cash::fixture::hold;

    fn add_piece(
        game: &mut Game,
        space_id: &str,
        faction: Faction,
        kind: Kind,
        state: State,
        count: u8,
    ) {
        game.available
            .iter_mut()
            .find(|g| g.faction == faction && g.kind == kind)
            .expect("available fixture piece")
            .count -= count;
        let space = game.spaces.iter_mut().find(|s| s.id == space_id).unwrap();
        if let Some(group) = space
            .pieces
            .iter_mut()
            .find(|g| g.faction == faction && g.kind == kind && g.state == state)
        {
            group.count += count;
        } else {
            space.pieces.push(Group {
                faction,
                kind,
                state,
                count,
            });
        }
    }

    fn open_first_eligible_train(game: &mut Game) {
        game.apply("pass").unwrap();
        game.apply("directorio:pass").unwrap();
        game.apply(OPEN).unwrap();
    }

    #[test]
    fn province_with_government_base_places_up_to_four_available_cubes() {
        let mut game = Game::opening();
        add_piece(
            &mut game,
            "las-villas",
            Faction::Government,
            Kind::Base,
            State::Ordinary,
            1,
        );
        open_first_eligible_train(&mut game);

        game.apply("train:select:las-villas").unwrap();
        game.apply(PLACE_TROOPS_ADD).unwrap();
        game.apply(PLACE_TROOPS_ADD).unwrap();
        game.apply(PLACE_POLICE_ADD).unwrap();
        game.apply(PLACE_POLICE_ADD).unwrap();
        assert!(game.apply(PLACE_TROOPS_ADD).is_err());
        assert!(game.apply(PLACE_POLICE_ADD).is_err());
        game.apply(PLACE_CONFIRM).unwrap();

        let lv = game.space_named("las-villas");
        assert_eq!(govt_cubes(lv, Kind::Troops), 5);
        assert_eq!(govt_cubes(lv, Kind::Police), 2);
        assert_eq!(game.resources[FACTION.index()], 4);
    }

    #[test]
    fn base_stacking_limit_counts_non_casino_bases_only_and_availability_can_be_freed() {
        let mut game = Game::opening();
        add_piece(
            &mut game,
            "havana",
            Faction::Syndicate,
            Kind::Casino,
            State::Closed,
            1,
        );
        add_piece(
            &mut game,
            "havana",
            Faction::M26,
            Kind::Base,
            State::Ordinary,
            1,
        );
        add_piece(
            &mut game,
            "camaguey-city",
            Faction::M26,
            Kind::Base,
            State::Ordinary,
            1,
        );
        add_piece(
            &mut game,
            "camaguey-city",
            Faction::Directorio,
            Kind::Base,
            State::Ordinary,
            1,
        );
        open_first_eligible_train(&mut game);

        game.apply("train:select:camaguey-city").unwrap();
        game.apply(PLACE_CONFIRM).unwrap();
        let view = game.observe();
        let base_choice = view
            .choices
            .iter()
            .find(|c| c.action() == FOLLOWUP_BASE)
            .unwrap();
        assert!(!base_choice.supported);
        assert!(base_choice.explanation.contains("2 non-Casino Bases"));

        game.apply("train:select:havana").unwrap();
        game.apply(PLACE_CONFIRM).unwrap();
        let view = game.observe();
        assert!(
            view.choices
                .iter()
                .any(|c| c.action() == FOLLOWUP_BASE && c.supported)
        );
        game.apply(FOLLOWUP_BASE).unwrap();
        let view = game.observe();
        assert!(
            view.choices
                .iter()
                .any(|c| c.action() == "train:base:space:havana" && c.supported)
        );
        assert!(
            view.choices
                .iter()
                .all(|c| c.action() != "train:base:space:camaguey-city")
        );

        let mut game2 = Game::opening();
        add_piece(
            &mut game2,
            "las-villas",
            Faction::Government,
            Kind::Base,
            State::Ordinary,
            1,
        );
        add_piece(
            &mut game2,
            "havana",
            Faction::Government,
            Kind::Base,
            State::Ordinary,
            1,
        );
        open_first_eligible_train(&mut game2);
        game2.apply("train:select:camaguey-city").unwrap();
        game2.apply(PLACE_CONFIRM).unwrap();
        let view2 = game2.observe();
        let blocked = view2
            .choices
            .iter()
            .find(|c| c.action() == FOLLOWUP_BASE)
            .unwrap();
        assert!(!blocked.supported);
        assert!(
            blocked
                .explanation
                .contains("No Government Base is Available")
        );
        game2.apply("remove").unwrap();
        game2.apply("remove:havana:base:1").unwrap();
        game2.apply("done-removal").unwrap();
        let unblocked = game2.observe();
        assert!(
            unblocked
                .choices
                .iter()
                .any(|c| c.action() == FOLLOWUP_BASE && c.supported)
        );
    }

    #[test]
    fn reluctant_and_embargoed_alliance_rates_govern_cost_removal_wait_and_transfer_reserve() {
        for (alliance, rate) in [(UsAlliance::Reluctant, 3u8), (UsAlliance::Embargoed, 4u8)] {
            let mut game = Game::opening();
            game.alliance = alliance;
            game.resources[FACTION.index()] = rate - 1;
            open_first_eligible_train(&mut game);

            let view = game.observe();
            let lv = view
                .choices
                .iter()
                .find(|c| c.action() == "train:select:las-villas")
                .unwrap();
            assert!(!lv.supported);
            assert_eq!(lv.remedies, [TRANSFER_REMEDY]);
            let rem = view
                .choices
                .iter()
                .find(|c| c.action() == "remove")
                .unwrap();
            assert!(!rem.supported);

            game.apply("transfer").unwrap();
            game.apply("ask:3:2").unwrap();
            game.apply("authorize:2").unwrap();
            game.apply("remove").unwrap();
            game.apply("remove:havana:troops:1").unwrap();
            game.apply("done-removal").unwrap();
            game.apply("transfer").unwrap();
            let terms = game.observe().transfer_terms;
            let give_syn = terms
                .iter()
                .find(|t| t.giver == FACTION && t.recipient == Faction::Syndicate)
                .unwrap();
            assert_eq!(give_syn.reserved, rate);
            assert_eq!(give_syn.limit, 1);
            assert_eq!(give_syn.bound, Bound::TrainPayment { limited: false });
            game.apply("back").unwrap();

            let before = game.resources[FACTION.index()];
            game.apply("train:select:las-villas").unwrap();
            assert_eq!(game.resources[FACTION.index()], before - rate);
        }
    }

    #[test]
    fn base_exchange_handles_one_and_two_cash_holders_stacked_cash_cancel_and_refusals() {
        let mut game = Game::opening();
        hold(
            &mut game,
            "havana",
            (Faction::Government, Kind::Troops, State::Ordinary),
            2,
        );
        hold(
            &mut game,
            "havana",
            (Faction::Government, Kind::Troops, State::Ordinary),
            1,
        );
        open_first_eligible_train(&mut game);
        game.apply("train:select:havana").unwrap();
        game.apply(PLACE_CONFIRM).unwrap();
        game.apply(FOLLOWUP_BASE).unwrap();
        game.apply("train:base:space:havana").unwrap();

        let mixes = game.observe();
        let plain_2t = mixes
            .choices
            .iter()
            .find(|c| c.action() == "train:base:mix:2t")
            .unwrap();
        assert!(plain_2t.preview.is_some());
        assert!(plain_2t.preview.as_ref().unwrap().unavailable.is_empty());
        let cash_t1 = mixes
            .choices
            .iter()
            .find(|c| c.action() == "train:base:mix:2t:h:t1")
            .unwrap();
        // Cash-bearing mix only opens destination assignment; it does not commit yet.
        assert!(cash_t1.preview.is_none());
        assert!(
            mixes
                .choices
                .iter()
                .any(|c| c.action() == "train:base:mix:2t:h:t1-t2")
        );

        let snapshot = game.clone();
        game.apply("train:base:mix:2t:h:t1-t2").unwrap();
        assert!(game.apply("train:base:cash:0:government:base").is_err());
        assert!(
            game.apply("train:base:cash:0:syndicate:open-casino")
                .is_err()
        );
        assert!(game.apply(BASE_COMMIT).is_err());
        game.apply("train:base:cash:0:directorio:underground")
            .unwrap();
        game.apply(BASE_CANCEL).unwrap();
        assert_eq!(game.space_named("havana"), snapshot.space_named("havana"));
        assert_eq!(game.cash_available(), snapshot.cash_available());

        // Transferring Cash to a surviving Government cube (`government:police`), plus
        // refusing an obsolete destination if that target no longer exists.
        let mut game_govt = game.clone();
        game_govt.apply(FOLLOWUP_BASE).unwrap();
        game_govt.apply("train:base:space:havana").unwrap();
        game_govt.apply("train:base:mix:2t:h:t1").unwrap();
        game_govt
            .apply("train:base:cash:0:government:police")
            .unwrap();
        // Simulate obsolete destination (all Police removed before commit): refused without mutation.
        let mut obsolete = game_govt.clone();
        obsolete
            .spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap()
            .pieces
            .retain(|g| !(g.faction == Faction::Government && g.kind == Kind::Police));
        let before_obsolete = obsolete.space_named("havana").clone();
        assert!(obsolete.apply(BASE_COMMIT).is_err());
        assert_eq!(obsolete.space_named("havana"), &before_obsolete);
        // Valid Government cube destination commits and preserves Government ownership.
        game_govt.apply(BASE_COMMIT).unwrap();
        let havana_govt = game_govt.space_named("havana");
        assert!(havana_govt.cash.iter().any(|h| {
            h.faction == Faction::Government && h.kind == Kind::Police && h.cash == 2
        }));

        game.apply(FOLLOWUP_BASE).unwrap();
        game.apply("train:base:space:havana").unwrap();
        game.apply("train:base:mix:2t:h:t1-t2").unwrap();
        game.apply("train:base:cash:0:directorio:underground")
            .unwrap();
        game.apply("train:base:cash:1:directorio:underground:1")
            .unwrap();
        let preview_view = game.observe();
        let commit_choice = preview_view
            .choices
            .iter()
            .find(|c| c.action() == BASE_COMMIT)
            .unwrap();
        let preview = commit_choice.preview.as_ref().unwrap();
        assert!(
            preview
                .on_commit
                .iter()
                .any(|item| item.text.contains("Directorio owns it"))
        );
        game.apply(BASE_COMMIT).unwrap();

        let havana = game.space_named("havana");
        assert_eq!(govt_cubes(havana, Kind::Troops), 4);
        assert_eq!(govt_bases(havana), 1);
        assert_eq!(havana.cash.len(), 1);
        assert_eq!(havana.cash[0].faction, Faction::Directorio);
        assert_eq!(havana.cash[0].cash, 3);
        assert_eq!(game.cash_available(), 1);

        let mut game2 = Game::opening();
        hold(
            &mut game2,
            "santiago",
            (Faction::Government, Kind::Police, State::Ordinary),
            1,
        );
        open_first_eligible_train(&mut game2);
        game2.apply("train:select:santiago").unwrap();
        game2.apply(PLACE_CONFIRM).unwrap();
        game2.apply(FOLLOWUP_BASE).unwrap();
        game2.apply("train:base:space:santiago").unwrap();
        game2.apply("train:base:mix:1t1p:h:p1").unwrap();
        game2.apply("train:base:cash:0:available").unwrap();
        game2.apply(BASE_COMMIT).unwrap();
        assert_eq!(game2.space_named("santiago").cash.len(), 0);
        assert_eq!(game2.cash_available(), 4);
    }

    #[test]
    fn multi_terror_civic_action_removes_all_terror_before_shifting_and_rechecks_live_conditions() {
        let mut game = Game::opening();
        game.resources[FACTION.index()] = 20;
        let cam = game
            .spaces
            .iter_mut()
            .find(|s| s.id == "camaguey-city")
            .unwrap();
        cam.terror = 2;
        cam.support = 1;
        open_first_eligible_train(&mut game);
        game.apply("train:select:camaguey-city").unwrap();
        game.apply(PLACE_CONFIRM).unwrap();

        game.apply(FOLLOWUP_CIVIC).unwrap();
        game.apply("train:civic:space:camaguey-city").unwrap();
        assert_eq!(game.resources[FACTION.index()], 14);
        assert_eq!(game.space_named("camaguey-city").terror, 1);
        assert_eq!(game.space_named("camaguey-city").support, 1);
        game.apply(CIVIC_STEP).unwrap();
        assert_eq!(game.resources[FACTION.index()], 10);
        assert_eq!(game.space_named("camaguey-city").terror, 0);
        assert_eq!(game.space_named("camaguey-city").support, 1);
        game.apply(CIVIC_STEP).unwrap();
        assert_eq!(game.resources[FACTION.index()], 6);
        assert_eq!(game.space_named("camaguey-city").support, 2);
        let view = game.observe();
        let step = view
            .choices
            .iter()
            .find(|c| c.action() == CIVIC_STEP)
            .unwrap();
        assert!(!step.supported);
        assert!(game.apply(CIVIC_STEP).is_err());

        let mut game2 = Game::opening();
        game2.resources[FACTION.index()] = 20;
        let cam2 = game2
            .spaces
            .iter_mut()
            .find(|s| s.id == "camaguey-city")
            .unwrap();
        cam2.terror = 1;
        open_first_eligible_train(&mut game2);
        game2.apply("train:select:camaguey-city").unwrap();
        game2.apply(PLACE_CONFIRM).unwrap();
        game2.apply(FOLLOWUP_CIVIC).unwrap();
        game2.apply("train:civic:space:camaguey-city").unwrap();
        game2.apply("remove").unwrap();
        game2.apply("remove:camaguey-city:troops:1").unwrap();
        game2.apply("done-removal").unwrap();
        let view2 = game2.observe();
        let step2 = view2
            .choices
            .iter()
            .find(|c| c.action() == CIVIC_STEP)
            .unwrap();
        assert!(!step2.supported);
        assert!(step2.explanation.contains("Troops"));
    }

    fn submit_action(game: &mut Game, action: &str) {
        let view = game.observe();
        let id = format!("{}:{action}", view.revision);
        let owner = view
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(view.owner, |c| c.owner);
        game.submit(owner, view.revision, &id).unwrap();
    }

    fn prepared_with_havana_cash() -> Start {
        let mut start = Start::prepared(5);
        start
            .spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap()
            .cash
            .push(CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 1,
            });
        start
    }

    fn open_train_from(start: Start) -> Game {
        let mut game = start.game().unwrap();
        for action in ["pass", "directorio:pass", OPEN] {
            submit_action(&mut game, action);
        }
        game
    }

    struct SeatOffer {
        supported: bool,
        label: String,
        explanation: String,
        preview: Option<Preview>,
    }

    fn seat_offer_for_space(game: &Game, space: &str) -> SeatOffer {
        let view = game.observe();
        let seat = crate::faction_seats::View::of(
            &view,
            vec![],
            &[],
            Faction::Government,
            [crate::faction_seats::Player::Human; 4],
        );
        let offer = seat
            .choices
            .into_iter()
            .find(|c| c.id.ends_with(&format!(":{SELECT_PREFIX}{space}")))
            .unwrap_or_else(|| panic!("missing Government seat offer for {space}"));
        SeatOffer {
            supported: offer.supported,
            label: offer.label,
            explanation: offer.explanation,
            preview: offer.preview,
        }
    }

    #[test]
    fn no_effect_province_pay_next_explanation_waits_for_payment() {
        let mut game = open_train_from(prepared_with_havana_cash());

        let offer = seat_offer_for_space(&game, "la-habana");
        assert!(offer.supported);
        assert_eq!(offer.label, "Train in La Habana · pay next");
        assert!(offer.preview.is_none());
        assert!(
            offer
                .explanation
                .starts_with("Firm US Alliance: 2 Resources per space (6 → 4)."),
            "{}",
            offer.explanation
        );
        assert!(
            offer
                .explanation
                .contains("no Government Base and no legal follow-up"),
            "{}",
            offer.explanation
        );
        assert!(
            offer
                .explanation
                .contains("payment waits for the next step"),
            "{}",
            offer.explanation
        );
        assert!(
            offer.explanation.contains("no map effect"),
            "{}",
            offer.explanation
        );
        assert!(
            !offer.explanation.contains("selecting it pays"),
            "{}",
            offer.explanation
        );

        submit_action(&mut game, "train:select:la-habana");
        assert_eq!(game.observe().resources[FACTION.index()], 6);
        submit_action(&mut game, PLACE_CANCEL);
        assert_eq!(game.observe().resources[FACTION.index()], 6);
        assert_eq!(
            game.observe().train.unwrap().phase,
            TrainPhaseView::SelectingSpace
        );
    }

    #[test]
    fn no_effect_province_free_train_explanation_promises_no_payment() {
        let mut game = open_train_from(prepared_with_havana_cash());
        for action in [
            "train:select:la-habana",
            PLACE_CANCEL,
            "train:select:las-villas",
            "launder",
            OPEN,
        ] {
            submit_action(&mut game, action);
        }
        assert_eq!(game.observe().resources[FACTION.index()], 4);

        let offer = seat_offer_for_space(&game, "la-habana");
        assert!(offer.supported);
        assert_eq!(offer.label, "Train in La Habana · no effect");
        assert!(offer.preview.as_ref().unwrap().resources.is_empty());
        assert!(
            offer
                .explanation
                .starts_with("The Operation is free (R 3.1.2)."),
            "{}",
            offer.explanation
        );
        assert!(
            offer.explanation.contains("no map effect"),
            "{}",
            offer.explanation
        );
        assert!(
            !offer.explanation.contains("pays") && !offer.explanation.contains("US Alliance cost"),
            "{}",
            offer.explanation
        );

        submit_action(&mut game, "train:select:la-habana");
        assert_eq!(game.observe().resources[FACTION.index()], 4);
        let paid = &game.observe().train.unwrap().paid;
        assert_eq!(paid.len(), 1);
        assert_eq!((paid[0].space.as_str(), paid[0].paid), ("la-habana", 0));
    }

    #[test]
    fn no_effect_province_paid_and_underfunded_explanations_match_outcomes() {
        // Normal paid Train (ResolveNow, funded) across all three US Alliance rates.
        for (alliance, rate) in [
            (UsAlliance::Firm, 2u8),
            (UsAlliance::Reluctant, 3u8),
            (UsAlliance::Embargoed, 4u8),
        ] {
            let mut start = Start::prepared(5);
            start.alliance = alliance;
            let mut game = open_train_from(start);
            let offer = seat_offer_for_space(&game, "la-habana");
            assert!(offer.supported);
            assert_eq!(offer.label, "Train in La Habana · no effect");
            assert_eq!(
                offer.preview.as_ref().unwrap().resources,
                [ResourceChange {
                    faction: FACTION,
                    from: 6,
                    to: 6 - rate,
                }]
            );
            assert_eq!(
                offer.explanation,
                format!(
                    "{} US Alliance: {} per space (6 → {}). Province has no Government Base and no legal follow-up here; selecting it pays the US Alliance cost with no map effect (R 3.2.1).",
                    alliance.name(),
                    resources(rate),
                    6 - rate
                )
            );
            submit_action(&mut game, "train:select:la-habana");
            assert_eq!(game.observe().resources[FACTION.index()], 6 - rate);
            let paid = &game.observe().train.unwrap().paid;
            assert_eq!(paid.len(), 1);
            assert_eq!((paid[0].space.as_str(), paid[0].paid), ("la-habana", rate));
        }

        // Underfunded paid Train (ResolveNow without Cash, PayNext with Cash): no claim that selection pays.
        for with_cash in [false, true] {
            let mut start = if with_cash {
                prepared_with_havana_cash()
            } else {
                Start::prepared(5)
            };
            start.resources[FACTION.index()] = 1;
            let game = open_train_from(start);
            let offer = seat_offer_for_space(&game, "la-habana");
            assert!(!offer.supported);
            assert!(offer.preview.is_none());
            assert_eq!(
                offer.label,
                if with_cash {
                    "Train in La Habana · pay next"
                } else {
                    "Train in La Habana · no effect"
                }
            );
            assert!(
                offer
                    .explanation
                    .starts_with("Government has 1 Resource and cannot pay 2 Resources (Firm US Alliance, R 6.3.1)."),
                "{}",
                offer.explanation
            );
            assert!(
                offer.explanation.contains("no map effect"),
                "{}",
                offer.explanation
            );
            assert!(
                !offer.explanation.contains("selecting it pays"),
                "{}",
                offer.explanation
            );
        }

        // Controls: ChooseCubes, follow-up PayNext, and 0-Available-cube City stay unchanged.
        let game = open_train_from(prepared_with_havana_cash());
        assert_eq!(
            seat_offer_for_space(&game, "las-villas").explanation,
            "Firm US Alliance: 2 Resources per space (6 → 4). Province has no Government Base, so 0 cubes are placed here; qualifies for a follow-up (R 3.2.1)."
        );
        assert_eq!(
            seat_offer_for_space(&game, "camaguey-city").explanation,
            "Firm US Alliance: 2 Resources per space (6 → 4). May place up to 4 Available cubes (3 Troops, 8 Police Available)."
        );

        let mut no_cubes = Start::prepared(5);
        let havana = no_cubes
            .spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap();
        for (kind, extra) in [(Kind::Troops, 3), (Kind::Police, 8)] {
            havana
                .pieces
                .iter_mut()
                .find(|p| p.faction == FACTION && p.kind == kind)
                .unwrap()
                .count += extra;
        }
        let no_cubes_game = open_train_from(no_cubes);
        assert_eq!(
            seat_offer_for_space(&no_cubes_game, "camaguey-city").explanation,
            "Firm US Alliance: 2 Resources per space (6 → 4). No Government cubes are Available to place (R 1.4.1)."
        );
    }

    fn prepared_with_available_cubes(avail_t: u8, avail_p: u8) -> Start {
        let mut start = Start::prepared(5);
        // Start::prepared(5) leaves 3 Troops and 8 Police Available.
        let havana = start.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        for (kind, extra) in [(Kind::Troops, 3 - avail_t), (Kind::Police, 8 - avail_p)] {
            havana
                .pieces
                .iter_mut()
                .find(|p| p.faction == FACTION && p.kind == kind)
                .unwrap()
                .count += extra;
        }
        start
    }

    #[test]
    fn choose_cubes_explanation_uses_singular_and_plural_available_cube_and_troop_counts() {
        // Reporter's exact case (0 Troops, 1 Police Available) in Camagüey City.
        let mut game = open_train_from(prepared_with_available_cubes(0, 1));
        let offer = seat_offer_for_space(&game, "camaguey-city");
        assert!(offer.supported);
        assert_eq!(offer.label, "Train in Camagüey City · choose cubes");
        assert!(offer.preview.is_none());
        assert_eq!(
            offer.explanation,
            "Firm US Alliance: 2 Resources per space (6 → 4). May place up to 1 Available cube (0 Troops, 1 Police Available)."
        );
        // Mechanics stay unchanged: select defers payment, 1-cube cap stops further adds, confirm pays 2.
        submit_action(&mut game, "train:select:camaguey-city");
        assert_eq!(game.observe().resources[FACTION.index()], 6);
        submit_action(&mut game, PLACE_POLICE_ADD);
        let choices = game.observe().choices;
        assert!(!choices.iter().any(|c| c.action() == PLACE_POLICE_ADD));
        assert!(!choices.iter().any(|c| c.action() == PLACE_TROOPS_ADD));
        submit_action(&mut game, PLACE_CONFIRM);
        assert_eq!(game.observe().resources[FACTION.index()], 4);
        assert_eq!(
            game.observe().train.unwrap().paid,
            [TrainResolution {
                space: "camaguey-city".into(),
                paid: 2,
                troops: 0,
                police: 1,
            }]
        );

        // Singular and plural combinations across limits 1..=4 and Troop counts 1..=3
        // (0 Troops is covered above and below).
        for (avail_t, avail_p, expected_note) in [
            (
                1,
                0,
                "May place up to 1 Available cube (1 Troop, 0 Police Available).",
            ),
            (
                1,
                1,
                "May place up to 2 Available cubes (1 Troop, 1 Police Available).",
            ),
            (
                2,
                1,
                "May place up to 3 Available cubes (2 Troops, 1 Police Available).",
            ),
            (
                1,
                5,
                "May place up to 4 Available cubes (1 Troop, 5 Police Available).",
            ),
            (
                3,
                8,
                "May place up to 4 Available cubes (3 Troops, 8 Police Available).",
            ),
        ] {
            let game = open_train_from(prepared_with_available_cubes(avail_t, avail_p));
            let offer = seat_offer_for_space(&game, "camaguey-city");
            assert!(offer.supported);
            assert_eq!(offer.label, "Train in Camagüey City · choose cubes");
            assert!(offer.preview.is_none());
            assert_eq!(
                offer.explanation,
                format!("Firm US Alliance: 2 Resources per space (6 → 4). {expected_note}")
            );
        }

        // Control: 0 Available cubes keeps the R 1.4.1 wording unchanged.
        let none = open_train_from(prepared_with_available_cubes(0, 0));
        assert_eq!(
            seat_offer_for_space(&none, "camaguey-city").explanation,
            "Firm US Alliance: 2 Resources per space (6 → 4). No Government cubes are Available to place (R 1.4.1)."
        );
    }

    #[test]
    fn choose_cubes_singular_explanation_holds_in_base_province_free_and_underfunded_train() {
        for (avail_t, avail_p, expected_note) in [
            (
                0,
                1,
                "May place up to 1 Available cube (0 Troops, 1 Police Available).",
            ),
            (
                1,
                0,
                "May place up to 1 Available cube (1 Troop, 0 Police Available).",
            ),
        ] {
            // Province with a Government Base (Las Villas).
            let mut base_start = prepared_with_available_cubes(avail_t, avail_p);
            base_start
                .spaces
                .iter_mut()
                .find(|s| s.id == "las-villas")
                .unwrap()
                .pieces
                .push(Group {
                    faction: FACTION,
                    kind: Kind::Base,
                    state: State::Ordinary,
                    count: 1,
                });
            let base_game = open_train_from(base_start);
            let offer = seat_offer_for_space(&base_game, "las-villas");
            assert!(offer.supported);
            assert_eq!(offer.label, "Train in Las Villas · choose cubes");
            assert!(offer.preview.is_none());
            assert_eq!(
                offer.explanation,
                format!("Firm US Alliance: 2 Resources per space (6 → 4). {expected_note}")
            );

            // Funded paid Train across all three US Alliance rates.
            for (alliance, rate) in [
                (UsAlliance::Firm, 2u8),
                (UsAlliance::Reluctant, 3u8),
                (UsAlliance::Embargoed, 4u8),
            ] {
                let mut start = prepared_with_available_cubes(avail_t, avail_p);
                start.alliance = alliance;
                let game = open_train_from(start);
                let offer = seat_offer_for_space(&game, "camaguey-city");
                assert!(offer.supported);
                assert_eq!(
                    offer.explanation,
                    format!(
                        "{} US Alliance: {} per space (6 → {}). {expected_note}",
                        alliance.name(),
                        resources(rate),
                        6 - rate
                    )
                );
            }

            // Free Limited Train from Launder (Price::Free).
            let mut free_start = prepared_with_available_cubes(avail_t, avail_p);
            free_start
                .spaces
                .iter_mut()
                .find(|s| s.id == "havana")
                .unwrap()
                .cash
                .push(CashHolder {
                    faction: FACTION,
                    kind: Kind::Troops,
                    state: State::Ordinary,
                    cash: 1,
                });
            let mut free_game = open_train_from(free_start);
            for action in ["train:select:las-villas", "launder", OPEN] {
                submit_action(&mut free_game, action);
            }
            let offer = seat_offer_for_space(&free_game, "camaguey-city");
            assert!(offer.supported);
            assert_eq!(offer.label, "Train in Camagüey City · choose cubes");
            assert!(offer.preview.is_none());
            assert_eq!(
                offer.explanation,
                format!("The Operation is free (R 3.1.2). {expected_note}")
            );

            // Underfunded paid Train (!funded).
            let mut low_start = prepared_with_available_cubes(avail_t, avail_p);
            low_start.resources[FACTION.index()] = 1;
            let low_game = open_train_from(low_start);
            let offer = seat_offer_for_space(&low_game, "camaguey-city");
            assert!(!offer.supported);
            assert!(offer.preview.is_none());
            assert_eq!(
                offer.explanation,
                format!(
                    "Government has 1 Resource and cannot pay 2 Resources (Firm US Alliance, R 6.3.1). {expected_note}"
                )
            );
        }
    }

    #[test]
    fn apply_train_finish_guard_distinguishes_free_from_paid_train() {
        // Free Limited Train before selecting a space: both submit and direct apply_train
        // refuse without claiming a space must be paid for (R 2.3.5, 2.3.6, 3.1.2).
        let mut free_game = open_train_from(prepared_with_havana_cash());
        for action in ["train:select:las-villas", "launder", OPEN] {
            submit_action(&mut free_game, action);
        }
        let view = free_game.observe();
        let finish_id = format!("{}:{FINISH}", view.revision);
        assert_eq!(
            free_game
                .submit(FACTION, view.revision, &finish_id)
                .unwrap_err(),
            "Train in 1 space on the map before finishing (R 2.3.5). Finish to go on with Train. Remedies: Train in 1 space first."
        );
        let snapshot = free_game.clone();
        assert_eq!(
            free_game.apply_train(FINISH).unwrap_err(),
            "Train in 1 space on the map before finishing (R 2.3.5)."
        );
        assert_eq!(free_game.observe(), snapshot.observe());

        // Ordinary paid Train preserves its paid-space refusal.
        let mut paid_game = open_train_from(Start::prepared(5));
        assert_eq!(
            paid_game.apply_train(FINISH).unwrap_err(),
            "Pay for a Train space before finishing."
        );

        // Paid Limited Train preserves its paid-space refusal.
        let mut limited_start = Start::prepared(5);
        limited_start.resources[Faction::M26.index()] = 1;
        let mut paid_limited = limited_start.game().unwrap();
        for action in [
            "rally",
            "paid-rally:sierra-maestra:place:1",
            "paid-rally:finish",
            "directorio:pass",
            OPEN,
        ] {
            submit_action(&mut paid_limited, action);
        }
        assert!(paid_limited.operations.limited());
        assert!(!paid_limited.operations.free());
        assert_eq!(
            paid_limited.apply_train(FINISH).unwrap_err(),
            "Pay for a Train space before finishing."
        );
    }
}
