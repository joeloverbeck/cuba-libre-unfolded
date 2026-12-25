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
use super::construct::{CASH_MOVES, cash_destinations, cash_words};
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
pub(super) const FOLLOWUP_BASE: &str = "train:followup:base";
pub(super) const FOLLOWUP_CIVIC: &str = "train:followup:civic-action";
pub(super) const BASE_SPACE_PREFIX: &str = "train:base:space:";
pub(super) const BASE_MIX_PREFIX: &str = "train:base:mix:";
pub(super) const BASE_CASH_PREFIX: &str = "train:base:cash:";
pub(super) const BASE_COMMIT: &str = "train:base:commit";
pub(super) const BASE_CANCEL: &str = "train:base:cancel";
pub(super) const CIVIC_SPACE_PREFIX: &str = "train:civic:space:";
pub(super) const CIVIC_STEP: &str = "train:civic:step";
pub(super) const CIVIC_CANCEL: &str = "train:civic:cancel";

const FACTION: Faction = Faction::Government;
const RULE: &str = "R 3.2.1";
const CIVIC_COST: u8 = 4;
const MAX_CUBES: u8 = 4;
const MAX_NON_CASINO_BASES: u8 = 2;
pub(super) const LIMITED_POLICY: &str = "local policy, #215, #521, #530";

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
            format!(
                "{space_name} · paid {} · placed no cubes",
                resources(self.paid)
            )
        } else {
            format!(
                "{space_name} · paid {} · placed {placed}",
                resources(self.paid)
            )
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingCubeCash {
    pub kind: Kind,
    /// 1-based ordinal among Government cubes of `kind` holding Cash in the space.
    pub holder: u8,
    pub cash: u8,
    #[serde(deserialize_with = "Option::deserialize")]
    pub destination: Option<CashDestination>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingTrainBase {
    pub space: String,
    pub troops: u8,
    pub police: u8,
    pub holders: Vec<PendingCubeCash>,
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
    pub(super) side_effect_committed: bool,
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
}

impl Train {
    pub(super) fn committed(&self) -> bool {
        !self.paid.is_empty() || self.side_effect_committed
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
            } => (
                TrainPhaseView::PlacingCubes,
                Some(TrainPlacing {
                    space: space.clone(),
                    troops: *troops,
                    police: *police,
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

fn govt_cube_holder_indices(space: &Space, kind: Kind) -> Vec<usize> {
    space
        .cash
        .iter()
        .enumerate()
        .filter(|(_, held)| {
            held.faction == FACTION && held.kind == kind && held.state == State::Ordinary
        })
        .map(|(idx, _)| idx)
        .collect()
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

fn cube_holder_words(kind: Kind, ord: u8, total_holders: usize) -> String {
    let name = if kind == Kind::Troops {
        "Troop"
    } else {
        "Police cube"
    };
    if total_holders <= 1 && ord == 1 {
        format!("the {name} holding Cash")
    } else {
        format!("the {} {name} holding Cash", ordinal(ord))
    }
}

fn push_same_kind_mix_options(
    space: &Space,
    kind: Kind,
    count: u8,
    holders: &[usize],
    out: &mut Vec<BaseMixOption>,
) {
    if count < 2 {
        return;
    }
    let (slug, troops, police, pair, single, short_pair, short_single) = match kind {
        Kind::Troops => ("2t", 2, 0, "2 Troops", "1 Troop", "2 Troops", "1 Troop"),
        _ => (
            "2p",
            0,
            2,
            "2 Police cubes",
            "1 Police cube",
            "2 Police",
            "1 Police",
        ),
    };
    let free = count.saturating_sub(holders.len() as u8);
    if free >= 2 {
        out.push(BaseMixOption {
            action: format!("{BASE_MIX_PREFIX}{slug}"),
            label: if holders.is_empty() {
                format!("Replace {short_pair} for Base")
            } else {
                format!("Replace {short_pair} (no Cash) for Base")
            },
            detail: if holders.is_empty() {
                format!("Replace {pair} with 1 Government Base.")
            } else {
                format!("Replace {pair} (holding no Cash) with 1 Government Base.")
            },
            troops,
            police,
            holders: vec![],
        });
    }
    if free >= 1 {
        for idx in 1..=(holders.len() as u8) {
            let cash = space.cash[holders[usize::from(idx - 1)]].cash;
            out.push(BaseMixOption {
                action: format!("{BASE_MIX_PREFIX}{slug}:h:{}", holder_tag(kind, idx)),
                label: format!("{short_single} + {}", short_holder_label(kind, idx, cash)),
                detail: format!(
                    "Replace {single} and {} ({}) with 1 Government Base.",
                    cube_holder_words(kind, idx, holders.len()),
                    cash_words(cash)
                ),
                troops,
                police,
                holders: vec![(kind, idx)],
            });
        }
    }
    for i in 1..=(holders.len() as u8) {
        let cash_i = space.cash[holders[usize::from(i - 1)]].cash;
        for j in (i + 1)..=(holders.len() as u8) {
            let cash_j = space.cash[holders[usize::from(j - 1)]].cash;
            out.push(BaseMixOption {
                action: format!(
                    "{BASE_MIX_PREFIX}{slug}:h:{}-{}",
                    holder_tag(kind, i),
                    holder_tag(kind, j)
                ),
                label: format!(
                    "{} + {}",
                    short_holder_label(kind, i, cash_i),
                    short_holder_label(kind, j, cash_j)
                ),
                detail: format!(
                    "Replace {} ({}) and {} ({}) with 1 Government Base.",
                    cube_holder_words(kind, i, holders.len()),
                    cash_words(cash_i),
                    cube_holder_words(kind, j, holders.len()),
                    cash_words(cash_j)
                ),
                troops,
                police,
                holders: vec![(kind, i), (kind, j)],
            });
        }
    }
}

fn base_mix_options(space: &Space) -> Vec<BaseMixOption> {
    let troops = govt_cubes(space, Kind::Troops);
    let police = govt_cubes(space, Kind::Police);
    let t_holders = govt_cube_holder_indices(space, Kind::Troops);
    let p_holders = govt_cube_holder_indices(space, Kind::Police);
    let t_free = troops.saturating_sub(t_holders.len() as u8);
    let p_free = police.saturating_sub(p_holders.len() as u8);
    let mut out = vec![];

    push_same_kind_mix_options(space, Kind::Troops, troops, &t_holders, &mut out);

    // 1 Troop + 1 Police
    if troops >= 1 && police >= 1 {
        if t_free >= 1 && p_free >= 1 {
            out.push(BaseMixOption {
                action: format!("{BASE_MIX_PREFIX}1t1p"),
                label: if t_holders.is_empty() && p_holders.is_empty() {
                    "Replace 1 Troop, 1 Police for Base".into()
                } else {
                    "Replace 1 Troop, 1 Police (no Cash)".into()
                },
                detail: if t_holders.is_empty() && p_holders.is_empty() {
                    "Replace 1 Troop and 1 Police cube with 1 Government Base.".into()
                } else {
                    "Replace 1 Troop and 1 Police cube (holding no Cash) with 1 Government Base."
                        .into()
                },
                troops: 1,
                police: 1,
                holders: vec![],
            });
        }
        if p_free >= 1 {
            for i in 1..=(t_holders.len() as u8) {
                let cash = space.cash[t_holders[usize::from(i - 1)]].cash;
                out.push(BaseMixOption {
                    action: format!("{BASE_MIX_PREFIX}1t1p:h:{}", holder_tag(Kind::Troops, i)),
                    label: format!("{} + 1 Police", short_holder_label(Kind::Troops, i, cash)),
                    detail: format!(
                        "Replace {} ({}) and 1 Police cube with 1 Government Base.",
                        cube_holder_words(Kind::Troops, i, t_holders.len()),
                        cash_words(cash)
                    ),
                    troops: 1,
                    police: 1,
                    holders: vec![(Kind::Troops, i)],
                });
            }
        }
        if t_free >= 1 {
            for j in 1..=(p_holders.len() as u8) {
                let cash = space.cash[p_holders[usize::from(j - 1)]].cash;
                out.push(BaseMixOption {
                    action: format!("{BASE_MIX_PREFIX}1t1p:h:{}", holder_tag(Kind::Police, j)),
                    label: format!("1 Troop + {}", short_holder_label(Kind::Police, j, cash)),
                    detail: format!(
                        "Replace 1 Troop and {} ({}) with 1 Government Base.",
                        cube_holder_words(Kind::Police, j, p_holders.len()),
                        cash_words(cash)
                    ),
                    troops: 1,
                    police: 1,
                    holders: vec![(Kind::Police, j)],
                });
            }
        }
        for i in 1..=(t_holders.len() as u8) {
            let cash_i = space.cash[t_holders[usize::from(i - 1)]].cash;
            for j in 1..=(p_holders.len() as u8) {
                let cash_j = space.cash[p_holders[usize::from(j - 1)]].cash;
                out.push(BaseMixOption {
                    action: format!(
                        "{BASE_MIX_PREFIX}1t1p:h:{}-{}",
                        holder_tag(Kind::Troops, i),
                        holder_tag(Kind::Police, j)
                    ),
                    label: format!(
                        "{} + {}",
                        short_holder_label(Kind::Troops, i, cash_i),
                        short_holder_label(Kind::Police, j, cash_j)
                    ),
                    detail: format!(
                        "Replace {} ({}) and {} ({}) with 1 Government Base.",
                        cube_holder_words(Kind::Troops, i, t_holders.len()),
                        cash_words(cash_i),
                        cube_holder_words(Kind::Police, j, p_holders.len()),
                        cash_words(cash_j)
                    ),
                    troops: 1,
                    police: 1,
                    holders: vec![(Kind::Troops, i), (Kind::Police, j)],
                });
            }
        }
    }

    push_same_kind_mix_options(space, Kind::Police, police, &p_holders, &mut out);

    out
}

/// Computes `space` after removing the pending Base exchange's cubes and selected Cash
/// holders, adding the Government Base, and applying any destinations already assigned to
/// holders `0..up_to`.
fn space_after_pending_base(
    space: &Space,
    pending: &PendingTrainBase,
    up_to: usize,
) -> Result<(Space, Vec<usize>), String> {
    let mut after = space.clone();
    let mut remove_indices = vec![];
    for h in &pending.holders {
        let list = govt_cube_holder_indices(space, h.kind);
        let idx = *list
            .get(usize::from(h.holder.saturating_sub(1)))
            .ok_or_else(|| "Selected Cash holder is no longer present (R 4.5.2).".to_owned())?;
        if remove_indices.contains(&idx) {
            return Err("Duplicate Cash holder in Base exchange (R 4.5.2).".to_owned());
        }
        remove_indices.push(idx);
    }
    let mut sorted = remove_indices.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    for idx in sorted {
        after.cash.remove(idx);
    }
    for (kind, count) in [
        (Kind::Troops, pending.troops),
        (Kind::Police, pending.police),
    ] {
        if count == 0 {
            continue;
        }
        let group = after
            .pieces
            .iter_mut()
            .find(|g| g.faction == FACTION && g.kind == kind && g.state == State::Ordinary)
            .ok_or_else(|| {
                "Not enough Government cubes in space for Base exchange (R 3.2.1).".to_owned()
            })?;
        if group.count < count {
            return Err(
                "Not enough Government cubes in space for Base exchange (R 3.2.1).".to_owned(),
            );
        }
        group.count -= count;
    }
    after.pieces.retain(|g| g.count > 0);
    if let Some(base) = after
        .pieces
        .iter_mut()
        .find(|g| g.faction == FACTION && g.kind == Kind::Base && g.state == State::Ordinary)
    {
        base.count += 1;
    } else {
        after.pieces.push(Group {
            faction: FACTION,
            kind: Kind::Base,
            state: State::Ordinary,
            count: 1,
        });
    }
    for h in pending.holders.iter().take(up_to) {
        if let Some(dest @ CashDestination::Holder(to)) = &h.destination {
            if !cash_destinations(&after).contains(dest) {
                return Err(
                    "Chosen Cash destination is no longer present in the space (R 4.5.2)."
                        .to_owned(),
                );
            }
            after.give_cash(to, h.cash);
        }
    }
    Ok((after, remove_indices))
}

impl Game {
    pub(super) fn coin_cost(&self) -> u8 {
        self.alliance.coin_cost()
    }

    pub(super) fn train_open(&self) -> bool {
        self.train.is_some()
    }

    pub(super) fn train_view(&self) -> Option<TrainView> {
        self.train.as_ref().map(Train::view)
    }

    pub(super) fn train_limited(&self) -> bool {
        self.train_open()
            && matches!(
                self.sequence.operation_without_activity(Operation::Train),
                CardActionKind::LimitedOperation(_)
            )
    }

    pub(super) fn train_committed(&self) -> bool {
        self.train.as_ref().is_some_and(Train::committed)
    }

    pub(super) fn train_may_go_back(&self) -> bool {
        self.train.as_ref().is_some_and(|op| !op.committed())
    }

    pub(super) fn train_back_choice(&self) -> Choice {
        let (rule, policy) = if self.train_limited() {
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
        left.train = None;
        left.transfer = None;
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

    pub(super) fn train_select_commits_immediately(&self, action: &str) -> bool {
        let Some(space_id) = action.strip_prefix(SELECT_PREFIX) else {
            return false;
        };
        let Some(space) = self.spaces.iter().find(|s| s.id == space_id) else {
            return false;
        };
        !(can_place_cubes_in(space)
            && (self.available_govt(Kind::Troops) > 0 || self.available_govt(Kind::Police) > 0))
    }

    pub(super) fn base_mix_commits_immediately(action: &str) -> bool {
        action.starts_with(BASE_MIX_PREFIX) && !action.contains(":h:")
    }

    pub(super) fn train_notes(&self, after: &Game, action: &str) -> Option<Vec<String>> {
        if action == PLACE_CONFIRM || self.train_select_commits_immediately(action) {
            let cost = after.coin_cost();
            let balance = after.resources[FACTION.index()];
            let mut notes = vec![format!(
                "R 3.2.1, 6.3.1: {} US Alliance costs {} per space.",
                after.alliance.name(),
                resources(cost)
            )];
            if after.train_limited() {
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
            let recorded = after
                .sequence
                .action_of(FACTION)
                .expect("Finish records Government's Train")
                .sequence_box();
            let term = recorded.name();
            return Some(match after.next() {
                Some(next) => vec![format!(
                    "Records {term}. {} becomes {} (R 2.3.4–5).",
                    next.faction.name(),
                    next.role
                )],
                None => vec![format!(
                    "Records {term} and settles card {} (R 2.3.7).",
                    after.current_card
                )],
            });
        }
        if self.train_open() && action.starts_with("remove:") {
            return Some(vec![
                "R 1.4.1: after Done, Train uses the remaining forces and Available pieces.".into(),
            ]);
        }
        None
    }

    pub(super) fn train_payment_owed(&self) -> bool {
        self.train.as_ref().is_some_and(|op| op.paid.is_empty())
    }

    pub(super) fn mark_train_side_effect(&mut self) {
        if let Some(train) = &mut self.train {
            train.side_effect_committed = true;
        }
    }

    fn train_policy(&self) -> &'static str {
        if self.train_limited() {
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

    fn train_as_finished(&self) -> Game {
        let mut after = self.clone();
        after.train = None;
        after.transfer = None;
        if !after.record_with_special_activity(Operation::Train) {
            let kind = after.sequence.operation_without_activity(Operation::Train);
            after.sequence.record(FACTION, kind);
        }
        after
    }

    pub(super) fn train_opening(&self, limited: bool) -> Choice {
        let alliance = self.alliance;
        let balance = self.resources[FACTION.index()];
        let cost = alliance.coin_cost();
        let cost_line = format!(
            "{} US Alliance: {} per space (R 6.3.1). Government has {}",
            alliance.name(),
            resources(cost),
            resources(balance)
        );
        let recorded = self
            .sequence
            .operation_without_activity(Operation::Train)
            .sequence_box();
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
        let policy = match recorded {
            SequenceBox::LimitedOperation => format!(
                "Until its first Operation effect, a paid space or a removal, Government may go back to the action choice; a Resource transfer stays and does not commit it (R 1.5.1; {LIMITED_POLICY})."
            ),
            other => format!(
                "Finish needs at least one paid space ({NEEDS_A_SPACE}). Until its first Operation effect, a paid space or a removal, Government may go back to the action choice; a Resource transfer stays and does not commit it (R 1.5.1; {ORDINARY_POLICY}).{}",
                if other == SequenceBox::OperationWithSpecialActivity {
                    " Without a Special Activity, it is recorded in the Operation + Special Activity box (local policy)."
                } else {
                    ""
                }
            ),
        };
        let label = if limited {
            "Train · Limited Operation"
        } else {
            "Train · Operation"
        };
        let then = match self.train_as_finished().next() {
            Some(next) => format!(
                "{} then decides as {} (R 2.3.4).",
                next.faction.name(),
                next.role
            ),
            None => "Finishing it settles the card (R 2.3.7).".into(),
        };
        self.offer(
            OPEN,
            label,
            true,
            if limited { "R 2.3.5, 3.2.1" } else { RULE },
            format!("{cost_line}{affordability} {policy} {then}"),
        )
    }

    fn train_space_is_effective(&self, space: &Space) -> bool {
        let can_place = can_place_cubes_in(space)
            && (self.available_govt(Kind::Troops) > 0 || self.available_govt(Kind::Police) > 0);
        let can_base = base_exchange_block(space, self.available_govt(Kind::Base)).is_none();
        let can_civic = civic_action_block(space).is_none();
        can_place || can_base || can_civic
    }

    pub(super) fn train_choices(&self) -> Vec<Choice> {
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }
        if self.removal.is_some() {
            return self.removal_menu();
        }
        let train = self.train.as_ref().expect("Train is open");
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
            } => self.train_placing_choices(space, *troops, *police),
            TrainPhase::ChoosingBaseSpace => self.train_base_space_choices(train),
            TrainPhase::ChoosingBaseCubes { space } => self.train_base_cube_choices(space),
            TrainPhase::AssigningBaseCash(pending) => self.train_base_cash_choices(pending),
            TrainPhase::ChoosingCivicSpace => self.train_civic_space_choices(train),
            TrainPhase::CivicActionActive => self.train_civic_active_choices(train),
            TrainPhase::FollowUpDone => self.train_panel_steps(train),
        }
    }

    fn train_space_choices(&self, train: &Train) -> Vec<Choice> {
        if train.follow_up_used() || (!train.paid.is_empty() && self.train_limited()) {
            return vec![];
        }
        let balance = self.resources[FACTION.index()];
        let cost = self.coin_cost();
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
                let effective = self.train_space_is_effective(space);
                let places = can_place_cubes_in(space) && (avail_t > 0 || avail_p > 0);
                let label = if places {
                    format!("Train in {} · choose cubes", space.name)
                } else if effective {
                    format!("Train in {} · place 0 cubes", space.name)
                } else {
                    format!("Train in {} · no effect", space.name)
                };
                let place_note = if places {
                    format!(
                        "May place up to {} Available cubes ({avail_t} Troops, {avail_p} Police Available).",
                        (avail_t + avail_p).min(MAX_CUBES)
                    )
                } else if can_place_cubes_in(space) {
                    "No Government cubes are Available to place (R 1.4.1).".into()
                } else if effective {
                    "Province has no Government Base, so 0 cubes are placed here; qualifies for a follow-up (R 3.2.1).".into()
                } else {
                    "Province has no Government Base and no legal follow-up here; selecting it pays the US Alliance cost with no map effect (R 3.2.1).".into()
                };
                let explanation = if funded {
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
                        label,
                        funded,
                        "R 3.1, 3.2.1, 6.3.1",
                        explanation,
                    )
                    .at(&space.id, effective)
                    .stopped_by_cost(!funded && !transfer_helps);
                if !funded && transfer_helps {
                    choice.needs_transfer();
                }
                choice
            })
            .collect()
    }

    fn train_placing_choices(&self, space_id: &str, troops: u8, police: u8) -> Vec<Choice> {
        let space = self.space_named(space_id);
        let avail_t = self.available_govt(Kind::Troops);
        let avail_p = self.available_govt(Kind::Police);
        let cost = self.coin_cost();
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
                format!("Pay {cost} · Place {short_mix}"),
                balance >= cost,
                "R 3.1, 3.2.1, 6.3.1",
                format!(
                    "Pay {} ({balance} → {}) and place {mix} in {}.",
                    resources(cost),
                    balance.saturating_sub(cost),
                    space.name
                ),
            )
            .refused_as(Refusal::Rules),
        );
        choices.push(self.offer(
            PLACE_CANCEL,
            "Cancel space selection",
            true,
            RULE,
            format!("Return to Train without paying for {}.", space.name),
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
        if let Some((slot, holder)) = pending
            .holders
            .iter()
            .enumerate()
            .find(|(_, h)| h.destination.is_none())
        {
            if let Ok((after, _)) = space_after_pending_base(space, pending, slot) {
                let source_kind = if holder.kind == Kind::Troops {
                    "Troop"
                } else {
                    "Police cube"
                };
                for dest in cash_destinations(&after) {
                    let (label, explanation) = match &dest {
                        CashDestination::Available => (
                            format!("Return {} to Available", cash_words(holder.cash)),
                            format!(
                                "Return {} from the replaced Government {source_kind} in {} to Cash Available. {CASH_MOVES}",
                                cash_words(holder.cash),
                                space.name
                            ),
                        ),
                        CashDestination::Holder(to) => (
                            to.compact_row_label(),
                            format!(
                                "Transfer {} from the replaced Government {source_kind} in {} {}{} ({} owns it). {CASH_MOVES}",
                                cash_words(holder.cash),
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
            }
        } else {
            choices.push(self.offer(
                BASE_COMMIT,
                format!(
                    "Place Base ({})",
                    short_cube_mix_words(pending.troops, pending.police)
                ),
                true,
                "R 1.4.2, 3.2.1, 4.5.2",
                format!(
                    "Replace {} with 1 Available Government Base in {} and move the replaced Cash atomically.",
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
        let limited = self.train_limited();
        let owed = train.paid.is_empty();
        let policy = self.train_policy();
        let cost = self.coin_cost();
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
        let after = self.train_as_finished();
        let recorded = after
            .sequence
            .action_of(FACTION)
            .expect("Finish records Government's Train")
            .sequence_box();
        let record = recorded.record_words();
        let rule = recorded.rule();
        let handoff = match after.next() {
            Some(next) => format!(
                "Finish to record {record} and give {} {} as {} ({rule}).",
                next.faction.name(),
                next.options.join(" or "),
                next.role
            ),
            None => format!("Finish to record {record}; the card then settles ({rule}, 2.3.7)."),
        };
        let result = if owed && limited {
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
                    rule
                },
                format!("{result} {handoff}"),
            )
            .refused_as(Refusal::PayFirst);
        if owed && (balance >= cost || fundable) {
            finish.remedies.push("Pay for one space".to_owned());
        }
        steps.push(finish);

        // Transport Special Activity (R 4.1, 4.2.1; before, during, or after Train)
        steps.extend(self.transport_offer(limited, !train.paid.is_empty()));
        // Air Strike never accompanies Train: listed disabled (R 4.1.1, 4.2.2)
        steps.extend(self.air_strike_offer());
        // Reprisal never accompanies Train: listed disabled (R 4.1.1, 4.2.3)
        steps.extend(self.reprisal_offer());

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
        steps.push(remove);

        // Back to action choice before first committed effect
        if self.train_may_go_back() {
            steps.push(self.train_back_choice());
        }

        steps
    }

    pub(super) fn train_reason(&self, space: &Space, here: &[&Choice]) -> Option<String> {
        let train = self.train.as_ref()?;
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
            return Some(format!("Trained · paid {}", resources(paid.paid)));
        }
        if space.terrain == Terrain::EconomicCenter {
            return Some("Economic center · excluded".into());
        }
        if !train.paid.is_empty() && self.train_limited() {
            return Some("Limited Train: 1 space".into());
        }
        if train.follow_up_used() {
            return Some("Follow-up used · Finish Train".into());
        }
        let choice = here.first()?;
        if choice.supported {
            if can_place_cubes_in(space)
                && (self.available_govt(Kind::Troops) > 0 || self.available_govt(Kind::Police) > 0)
            {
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

    pub(super) fn apply_train(&mut self, action: &str, next_revision: u64) -> Result<(), String> {
        if action == OPEN {
            self.train = Some(Train::default());
            return Ok(());
        }
        if action == BACK && self.removal.is_none() {
            if self.train_committed() {
                return Err("Train has already committed an effect.".into());
            }
            self.train = None;
            self.transfer = None;
            self.clear_government_activity();
            return Ok(());
        }
        if self.transfer.is_some()
            || self.removal.is_some()
            || matches!(action, "transfer" | "remove")
        {
            return self.execute(action, next_revision);
        }
        if action == FINISH {
            let train = self.train.as_ref().ok_or("Train is not open.")?;
            if train.paid.is_empty() {
                return Err("Pay for a Train space before finishing.".into());
            }
            if !self.record_with_special_activity(Operation::Train) {
                let kind = self.sequence.operation_without_activity(Operation::Train);
                self.sequence.record(FACTION, kind);
            }
            self.train = None;
            self.transfer = None;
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
                let train = self.train.as_mut().ok_or("Train is not open.")?;
                train.phase = TrainPhase::SelectingSpace;
                Ok(())
            }
            FOLLOWUP_BASE => {
                let train = self.train.as_mut().ok_or("Train is not open.")?;
                train.phase = TrainPhase::ChoosingBaseSpace;
                Ok(())
            }
            FOLLOWUP_CIVIC => {
                let train = self.train.as_mut().ok_or("Train is not open.")?;
                train.phase = TrainPhase::ChoosingCivicSpace;
                Ok(())
            }
            BASE_CANCEL | CIVIC_CANCEL => {
                let train = self.train.as_mut().ok_or("Train is not open.")?;
                train.phase = TrainPhase::SelectingSpace;
                Ok(())
            }
            BASE_COMMIT => self.apply_train_base_commit(),
            CIVIC_STEP => self.apply_train_civic_step(),
            _ if let Some(space_id) = action.strip_prefix(BASE_SPACE_PREFIX) => {
                let train = self.train.as_mut().ok_or("Train is not open.")?;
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

    fn apply_train_select(&mut self, space_id: &str) -> Result<(), String> {
        let cost = self.coin_cost();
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
        let places = can_place_cubes_in(space)
            && (self.available_govt(Kind::Troops) > 0 || self.available_govt(Kind::Police) > 0);
        if places {
            let train = self.train.as_mut().ok_or("Train is not open.")?;
            train.phase = TrainPhase::PlacingCubes {
                space: space_id.to_owned(),
                troops: 0,
                police: 0,
            };
        } else {
            self.resources[FACTION.index()] -= cost;
            let train = self.train.as_mut().ok_or("Train is not open.")?;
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
        let train = self.train.as_mut().ok_or("Train is not open.")?;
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
        let cost = self.coin_cost();
        if self.resources[FACTION.index()] < cost {
            return Err(format!("Needs {} for Train (R 6.3.1).", resources(cost)));
        }
        let (space_id, troops, police) = {
            let train = self.train.as_ref().ok_or("Train is not open.")?;
            let TrainPhase::PlacingCubes {
                space,
                troops,
                police,
            } = &train.phase
            else {
                return Err("Not choosing cubes to place.".into());
            };
            (space.clone(), *troops, *police)
        };
        if troops + police > MAX_CUBES
            || troops > self.available_govt(Kind::Troops)
            || police > self.available_govt(Kind::Police)
        {
            return Err(
                "Requested cubes exceed Available Forces or 4-cube limit (R 1.4.1, 3.2.1).".into(),
            );
        }
        self.resources[FACTION.index()] -= cost;
        self.place_govt_cubes(&space_id, Kind::Troops, troops);
        self.place_govt_cubes(&space_id, Kind::Police, police);
        let train = self.train.as_mut().ok_or("Train is not open.")?;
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
            let train = self.train.as_ref().ok_or("Train is not open.")?;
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
                .map(|&(kind, ord)| {
                    let indices = govt_cube_holder_indices(space, kind);
                    let idx = indices[usize::from(ord - 1)];
                    PendingCubeCash {
                        kind,
                        holder: ord,
                        cash: space.cash[idx].cash,
                        destination: None,
                    }
                })
                .collect();
            let train = self.train.as_mut().ok_or("Train is not open.")?;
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
            let train = self.train.as_ref().ok_or("Train is not open.")?;
            let TrainPhase::AssigningBaseCash(pending) = &train.phase else {
                return Err("No Base exchange Cash assignment is pending.".into());
            };
            pending.clone()
        };
        if slot >= pending.holders.len()
            || pending.holders[slot].destination.is_some()
            || pending.holders[..slot]
                .iter()
                .any(|h| h.destination.is_none())
        {
            return Err("Invalid holder slot order.".into());
        }
        let dest = CashDestination::parse(&pending.space, slug).ok_or(
            "Bases and Casinos cannot hold Cash; choose a surviving Guerrilla or cube in the space or Available (R 4.5.2).",
        )?;
        let space = self.space_named(&pending.space);
        let (after, _) = space_after_pending_base(space, &pending, slot)?;
        if !cash_destinations(&after).contains(&dest) {
            return Err("Cash must go to a surviving Guerrilla or cube in the space or Cash Available (R 4.5.2).".into());
        }
        let train = self.train.as_mut().ok_or("Train is not open.")?;
        let TrainPhase::AssigningBaseCash(pending_mut) = &mut train.phase else {
            unreachable!()
        };
        pending_mut.holders[slot].destination = Some(dest);
        Ok(())
    }

    fn apply_train_base_commit(&mut self) -> Result<(), String> {
        let pending = {
            let train = self.train.as_ref().ok_or("Train is not open.")?;
            let TrainPhase::AssigningBaseCash(pending) = &train.phase else {
                return Err("No pending Base exchange to commit.".into());
            };
            if pending.holders.iter().any(|h| h.destination.is_none()) {
                return Err(
                    "Assign a destination for every replaced Cash holder first (R 4.5.2).".into(),
                );
            }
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
        let (after_space, _) = space_after_pending_base(space, &pending, pending.holders.len())?;
        let space_name = space.name.clone();
        let cash_moves: Vec<ReturnedCash> = pending
            .holders
            .iter()
            .map(|h| ReturnedCash {
                space: space_name.clone(),
                cash: h.cash,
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
        *target = after_space;
        for (kind, count) in [
            (Kind::Troops, pending.troops),
            (Kind::Police, pending.police),
        ] {
            if count > 0 {
                self.available
                    .iter_mut()
                    .find(|g| g.faction == FACTION && g.kind == kind)
                    .expect("Available Government cubes")
                    .count += count;
            }
        }
        self.available
            .iter_mut()
            .find(|g| g.faction == FACTION && g.kind == Kind::Base)
            .expect("Available Government Bases")
            .count -= 1;

        let train = self.train.as_mut().ok_or("Train is not open.")?;
        train.follow_up = TrainFollowUp::Base(TrainBaseOutcome {
            space: pending.space,
            troops: pending.troops,
            police: pending.police,
            cash_moves,
        });
        train.phase = TrainPhase::FollowUpDone;
        Ok(())
    }

    fn apply_train_civic_space(&mut self, space_id: &str) -> Result<(), String> {
        let step = self.execute_civic_action_step(space_id)?;
        let train = self.train.as_mut().ok_or("Train is not open.")?;
        train.follow_up = TrainFollowUp::CivicAction(CivicActionOutcome {
            space: space_id.to_owned(),
            steps: vec![step],
        });
        train.phase = TrainPhase::CivicActionActive;
        Ok(())
    }

    fn apply_train_civic_step(&mut self) -> Result<(), String> {
        let space_id = {
            let train = self.train.as_ref().ok_or("Train is not open.")?;
            let TrainFollowUp::CivicAction(outcome) = &train.follow_up else {
                return Err("Civic Action is not active.".into());
            };
            outcome.space.clone()
        };
        let step = self.execute_civic_action_step(&space_id)?;
        let train = self.train.as_mut().ok_or("Train is not open.")?;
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
        self.resources[FACTION.index()] -= CIVIC_COST;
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
        let Some(train) = &after.train else {
            return vec![];
        };
        let TrainFollowUp::Base(outcome) = &train.follow_up else {
            return vec![];
        };
        outcome
            .cash_moves
            .iter()
            .map(|moved| match &moved.destination {
                CashDestination::Available => ResultItem::new(format!(
                    "{}: {} goes back to Available",
                    moved.space,
                    cash_words(moved.cash)
                )),
                CashDestination::Holder(p) => ResultItem::new(format!(
                    "{}: {} goes {}, {} owns it",
                    moved.space,
                    cash_words(moved.cash),
                    p.under(),
                    p.faction.name()
                )),
            })
            .collect()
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
}
