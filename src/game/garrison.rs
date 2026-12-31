//! Government's Garrison Operation (R 3.1, 3.2.2, 3.2.4, 2.3.5, 1.4.1–3, 1.7, 6.3.1).
//!
//! Procedure:
//! 1. Pay the US Alliance rate once total (`2` Firm, `3` Reluctant, `4` Embargoed; not per
//!    space) and move any number of Government cubes (Troops and/or Police, including `0`)
//!    from any spaces to any Cities or Economic Centers (no adjacency). For a Limited
//!    Garrison (R 2.3.5), all moving cubes must end on a single destination space.
//! 2. Then, in each Economic Center (whether or not a cube just moved there, and even in a
//!    Limited Garrison; R 3.2.2, 2013 Errata p. 1, BGG #1039558), Activate 1 Guerrilla for
//!    each cube there, using ordered exhaust-one-faction-first targeting (R 3.1, 1.4.1,
//!    1.4.3; BGG #1237024, #3555816).
//! 3. Then, if desired, Assault (R 3.2.4) in up to 1 Economic Center at no added cost
//!    (`Troops + Police` capacity, ordered exhaust-one-faction-first targeting). For a
//!    Limited Garrison, any Assault must be in the single destination EC; moving to a City
//!    or moving `0` cubes leaves no destination EC and offers no Assault (local policy,
//!    #551).
use super::activation::{Activation, pick_allocation_ways};
use super::cash::{CashRemoval, CashRemovalStart, LetGoPolicy, RemovedPick};
use super::counts::{ENEMIES, ordered_target_plans};
use super::train::{cube_mix_words, short_cube_mix_words};
use super::*;

pub(super) const OPEN: &str = "government:garrison";
pub(super) const ORIGIN_PREFIX: &str = "garrison:origin:";
pub(super) const DESTINATION_PREFIX: &str = "garrison:destination:";
pub(super) const QUANTITY_PREFIX: &str = "garrison:quantity:";
pub(super) const PLAN_MOVE: &str = "garrison:plan-move";
pub(super) const CANCEL_MOVE: &str = "garrison:cancel-move";
pub(crate) const UNDO_PREFIX: &str = "garrison:undo:";
pub(crate) const COMMIT_MOVES: &str = "garrison:commit-moves";
pub(super) const ACTIVATE_PREFIX: &str = "garrison:activate:";
pub(super) const ASSAULT_PREFIX: &str = "garrison:assault:";
pub(crate) const FINISH: &str = "garrison:finish";
const BACK: &str = super::actions::BACK_TO_CHOICE;

const FACTION: Faction = Faction::Government;
const RULE: &str = "R 3.2.2";
pub(super) const LIMITED_POLICY: &str = "local policy, #215, #521, #530, #551";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GarrisonMove {
    pub origin: String,
    pub destination: String,
    pub troops: u8,
    pub police: u8,
    /// Cash held by each Cash-holding Troop in this group, sorted descending.
    pub troops_cash: Vec<u8>,
    /// Cash held by each Cash-holding Police cube in this group, sorted descending.
    pub police_cash: Vec<u8>,
}

fn cube_mix_with_cash_words(
    troops: u8,
    troops_cash: &[u8],
    police: u8,
    police_cash: &[u8],
) -> String {
    let t_cash: u8 = troops_cash.iter().sum();
    let p_cash: u8 = police_cash.iter().sum();
    if t_cash == 0 && p_cash == 0 {
        return cube_mix_words(troops, police);
    }
    let troops_part = (troops > 0).then(|| {
        let base = cube_mix_words(troops, 0);
        if t_cash > 0 {
            format!("{base} + {t_cash} Cash")
        } else {
            base
        }
    });
    let police_part = (police > 0).then(|| {
        let base = cube_mix_words(0, police);
        if p_cash > 0 {
            format!("{base} + {p_cash} Cash")
        } else {
            base
        }
    });
    match (troops_part, police_part) {
        (Some(t), Some(p)) => format!("{t} and {p}"),
        (Some(t), None) => t,
        (None, Some(p)) => p,
        (None, None) => cube_mix_words(0, 0),
    }
}

fn short_cube_mix_with_cash_words(
    troops: u8,
    troops_cash: &[u8],
    police: u8,
    police_cash: &[u8],
) -> String {
    let total_cash: u8 = troops_cash.iter().sum::<u8>() + police_cash.iter().sum::<u8>();
    let base = short_cube_mix_words(troops, police);
    if total_cash == 0 {
        base
    } else {
        format!("{base} + {total_cash} Cash")
    }
}

impl GarrisonMove {
    fn bare(&self, kind: Kind) -> u8 {
        match kind {
            Kind::Troops => self.troops - self.troops_cash.len() as u8,
            Kind::Police => self.police - self.police_cash.len() as u8,
            _ => 0,
        }
    }

    fn cash_for(&self, kind: Kind) -> &[u8] {
        match kind {
            Kind::Troops => &self.troops_cash,
            Kind::Police => &self.police_cash,
            _ => &[],
        }
    }

    pub fn troops_cash_total(&self) -> u8 {
        self.troops_cash.iter().sum()
    }

    pub fn police_cash_total(&self) -> u8 {
        self.police_cash.iter().sum()
    }

    pub fn summary(&self, origin_name: &str, destination_name: &str) -> String {
        format!(
            "{origin_name} → {destination_name} · {}",
            cube_mix_with_cash_words(
                self.troops,
                &self.troops_cash,
                self.police,
                &self.police_cash
            )
        )
    }

    /// The move as a DONE item: "Havana → Camagüey City · 1 Troop".
    pub fn done(&self, origin_name: &str, destination_name: &str) -> ResultItem {
        ResultItem::new(self.summary(origin_name, destination_name))
            .drawn(self.line(origin_name, destination_name))
    }

    fn line(&self, origin_name: &str, destination_name: &str) -> PieceLine {
        let pieces = [
            Shown::cubes(Kind::Troops, self.troops),
            Shown::cash(self.troops_cash_total()),
            Shown::cubes(Kind::Police, self.police),
            Shown::cash(self.police_cash_total()),
        ];
        PieceLine::new(destination_name, pieces).from(origin_name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GarrisonActivation {
    pub space: String,
    /// Activated Underground Guerrillas per faction, in canonical enemy order.
    pub activated: Vec<(Faction, u8)>,
}

impl GarrisonActivation {
    pub fn summary(&self, space_name: &str) -> String {
        if self.activated.is_empty() {
            format!("{space_name} · Activation · ignored all factions")
        } else {
            format!(
                "{space_name} · Activated {}",
                faction_guerrilla_list(&self.activated, "Guerrilla", "Guerrillas")
            )
        }
    }

    /// The Activation as a DONE item, in words where it Activated none.
    pub fn done(&self, space_name: &str) -> ResultItem {
        activation_item(self.summary(space_name), space_name, &self.activated)
    }
}

/// `text`, which says whom an Activation of Garrison's or Sweep's Activated in `space`.
pub(super) fn activation_item(
    text: String,
    space: &str,
    activated: &[(Faction, u8)],
) -> ResultItem {
    let item = ResultItem::new(text);
    if activated.is_empty() {
        return item;
    }
    item.drawn(PieceLine::new(space, active(activated)).say("Activated"))
}

/// Active Guerrillas of several factions.
fn active(guerrillas: &[(Faction, u8)]) -> impl Iterator<Item = Shown> {
    guerrillas
        .iter()
        .map(|&(f, count)| Shown::pieces(f, Kind::Guerrilla, State::Active, count))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GarrisonAssaultOutcome {
    pub space: String,
    /// Removed Active Guerrillas per faction, in canonical enemy order.
    pub removed: Vec<(Faction, u8)>,
    /// Dispositions of any Cash held by removed Active Guerrillas (R 3.2.2, 3.2.4, 4.5.2).
    pub cash: Vec<CashDisposition>,
}

impl GarrisonAssaultOutcome {
    pub fn summary(&self, space_name: &str) -> String {
        format!(
            "{space_name} · free Assault · removed {}",
            faction_guerrilla_list(&self.removed, "Active Guerrilla", "Active Guerrillas")
        )
    }

    /// The free Assault as a DONE item.
    pub fn done(&self, space_name: &str) -> ResultItem {
        let line = PieceLine::new(space_name, active(&self.removed));
        ResultItem::new(self.summary(space_name)).drawn(line.say("removed").say("free Assault"))
    }

    /// Any Cash transferred or Seized by this free Assault, as drawn result items.
    pub fn cash_items(&self) -> Vec<ResultItem> {
        self.cash.iter().map(CashDisposition::done).collect()
    }
}

struct GarrisonAssaultPlan {
    allocation: Vec<(Faction, u8)>,
    spec: String,
    label: String,
    pick: Option<String>,
    picks: Vec<Pick>,
}

fn garrison_assault_plans(space: &Space, cubes: u8) -> Vec<GarrisonAssaultPlan> {
    let active = guerrillas_by_faction(space, State::Active);
    ordered_target_plans(&active, cubes)
        .into_iter()
        .flat_map(|allocation| {
            let base_spec = format_target_spec(&allocation);
            pick_allocation_ways(space, State::Active, &allocation)
                .into_iter()
                .map(move |way| GarrisonAssaultPlan {
                    spec: format!("{base_spec}{}", way.suffix),
                    label: target_plan_label("Free Assault ·", &allocation),
                    pick: way.pick,
                    picks: way.picks,
                    allocation: allocation.clone(),
                })
        })
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum GarrisonPhase {
    #[default]
    PlanningOrigin,
    PlanningDestination {
        origin: String,
    },
    PlanningQuantity {
        origin: String,
        destination: String,
        troops: u8,
        police: u8,
        troops_cash: Vec<u8>,
        police_cash: Vec<u8>,
    },
    Activating {
        pending_ecs: Vec<String>,
    },
    OptionalAssault,
    ResolvingAssault {
        space: String,
        removed: Vec<(Faction, u8)>,
        removal: CashRemoval,
    },
    AssaultDone,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Garrison {
    pub(super) phase: GarrisonPhase,
    /// Uncommitted planned moves while `paid.is_none()`, or committed moves after payment.
    pub(super) moves: Vec<GarrisonMove>,
    /// Flat US Alliance payment once committed (`None` during Phase 1 planning).
    #[serde(deserialize_with = "Option::deserialize")]
    pub(super) paid: Option<u8>,
    /// Single movement destination when cubes moved (governs Limited Garrison Assault).
    #[serde(deserialize_with = "Option::deserialize")]
    pub(super) limited_destination: Option<String>,
    pub(super) activations: Vec<GarrisonActivation>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub(super) assault_outcome: Option<GarrisonAssaultOutcome>,
}

impl Garrison {
    pub(super) fn committed(&self) -> bool {
        self.paid.is_some()
    }

    pub(super) fn view(&self) -> GarrisonView {
        let (phase, origin, planning) = match &self.phase {
            GarrisonPhase::PlanningOrigin => (GarrisonPhaseView::PlanningOrigin, None, None),
            GarrisonPhase::PlanningDestination { origin } => (
                GarrisonPhaseView::PlanningDestination,
                Some(origin.clone()),
                None,
            ),
            GarrisonPhase::PlanningQuantity {
                origin,
                destination,
                troops,
                police,
                troops_cash,
                police_cash,
            } => (
                GarrisonPhaseView::PlanningQuantity,
                Some(origin.clone()),
                Some(GarrisonPlanning {
                    origin: origin.clone(),
                    destination: destination.clone(),
                    troops: *troops,
                    police: *police,
                    troops_cash: troops_cash.clone(),
                    police_cash: police_cash.clone(),
                }),
            ),
            GarrisonPhase::Activating { .. } => (GarrisonPhaseView::Activating, None, None),
            GarrisonPhase::OptionalAssault => (GarrisonPhaseView::OptionalAssault, None, None),
            GarrisonPhase::ResolvingAssault { .. } => {
                (GarrisonPhaseView::ResolvingAssault, None, None)
            }
            GarrisonPhase::AssaultDone => (GarrisonPhaseView::AssaultDone, None, None),
        };
        let pending_ecs = match &self.phase {
            GarrisonPhase::Activating { pending_ecs } => pending_ecs.clone(),
            _ => vec![],
        };
        GarrisonView {
            phase,
            moves: self.moves.clone(),
            paid: self.paid,
            limited_destination: self.limited_destination.clone(),
            origin,
            planning,
            pending_ecs,
            activations: self.activations.clone(),
            assault_outcome: self.assault_outcome.clone(),
        }
    }

    fn assigned(&self, origin: &str) -> (u8, u8) {
        self.moves
            .iter()
            .filter(|m| m.origin == origin)
            .fold((0u8, 0u8), |(t, p), m| (t + m.troops, p + m.police))
    }

    fn remaining_cubes(&self, space: &Space) -> (u8, u8) {
        let present_t = count(space, FACTION, Kind::Troops, State::Ordinary);
        let present_p = count(space, FACTION, Kind::Police, State::Ordinary);
        let (used_t, used_p) = self.assigned(&space.id);
        (
            present_t.saturating_sub(used_t),
            present_p.saturating_sub(used_p),
        )
    }

    fn unassigned_bare(&self, space: &Space, kind: Kind) -> u8 {
        let planned_bare: u8 = self
            .moves
            .iter()
            .filter(|m| m.origin == space.id)
            .map(|m| m.bare(kind))
            .sum();
        cash::unassigned_bare(space, (FACTION, kind, State::Ordinary), planned_bare)
    }

    fn unassigned_cash(&self, space: &Space, kind: Kind) -> Vec<u8> {
        let planned = self
            .moves
            .iter()
            .filter(|m| m.origin == space.id)
            .flat_map(|m| m.cash_for(kind).iter().copied());
        cash::unassigned_cash(space, (FACTION, kind, State::Ordinary), planned)
    }

    fn origin_cash_note(&self, origin: &Space) -> String {
        let parts: Vec<String> = [Kind::Troops, Kind::Police]
            .into_iter()
            .filter_map(|kind| cash::held_cubes_words(kind, &self.unassigned_cash(origin, kind)))
            .collect();
        if parts.is_empty() {
            String::new()
        } else {
            format!(
                "; includes {} (Cash moves with its cube, R 4.5.2)",
                parts.join(" and ")
            )
        }
    }

    fn clear_plan_in(&mut self, space: &str) {
        self.moves.retain(|m| m.origin != space);
        if matches!(&self.phase, GarrisonPhase::PlanningQuantity { origin, .. } if origin == space)
        {
            self.phase = GarrisonPhase::PlanningOrigin;
        }
    }

    fn destination_allowed(&self, origin: &Space, destination: &Space, limited: bool) -> bool {
        destination.id != origin.id
            && matches!(destination.terrain, Terrain::City | Terrain::EconomicCenter)
            && (!limited
                || self
                    .moves
                    .first()
                    .is_none_or(|m| m.destination == destination.id))
            && !self
                .moves
                .iter()
                .any(|m| m.origin == origin.id && m.destination == destination.id)
    }
}

/// Public observation view of an open Garrison Operation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GarrisonView {
    pub phase: GarrisonPhaseView,
    pub moves: Vec<GarrisonMove>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limited_destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planning: Option<GarrisonPlanning>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pending_ecs: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub activations: Vec<GarrisonActivation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assault_outcome: Option<GarrisonAssaultOutcome>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum GarrisonPhaseView {
    PlanningOrigin,
    PlanningDestination,
    PlanningQuantity,
    Activating,
    OptionalAssault,
    ResolvingAssault,
    AssaultDone,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GarrisonPlanning {
    pub origin: String,
    pub destination: String,
    pub troops: u8,
    pub police: u8,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub troops_cash: Vec<u8>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub police_cash: Vec<u8>,
}

pub(crate) fn faction_guerrilla_list(
    counts: &[(Faction, u8)],
    singular: &str,
    plural: &str,
) -> String {
    counts
        .iter()
        .map(|(faction, n)| {
            let unit = if *n == 1 { singular } else { plural };
            format!("{n} {} {unit}", faction.name())
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn faction_key(faction: Faction) -> &'static str {
    match faction {
        Faction::M26 => "m26",
        Faction::Directorio => "directorio",
        Faction::Syndicate => "syndicate",
        Faction::Government => "government",
    }
}

pub(super) fn format_target_spec(allocation: &[(Faction, u8)]) -> String {
    allocation
        .iter()
        .map(|(f, n)| format!("{}={n}", faction_key(*f)))
        .collect::<Vec<_>>()
        .join("+")
}

pub(super) fn count(space: &Space, faction: Faction, kind: Kind, state: State) -> u8 {
    space
        .pieces
        .iter()
        .filter(|g| g.faction == faction && g.kind == kind && g.state == state)
        .map(|g| g.count)
        .sum()
}

pub(super) fn govt_cubes(space: &Space) -> u8 {
    count(space, FACTION, Kind::Troops, State::Ordinary)
        + count(space, FACTION, Kind::Police, State::Ordinary)
}

pub(super) fn guerrillas_by_faction(space: &Space, state: State) -> Vec<(Faction, u8)> {
    ENEMIES
        .into_iter()
        .filter_map(|faction| {
            let n = count(space, faction, Kind::Guerrilla, state);
            (n > 0).then_some((faction, n))
        })
        .collect()
}

pub(super) fn target_plan_label(verb: &str, allocation: &[(Faction, u8)]) -> String {
    let parts: Vec<String> = allocation
        .iter()
        .map(|(f, n)| format!("{n} {}", f.name()))
        .collect();
    format!("{verb} {}", parts.join(" + "))
}

impl Game {
    pub(super) fn garrison_open(&self) -> bool {
        self.operations.garrison().is_some()
    }

    pub(super) fn garrison_view(&self) -> Option<GarrisonView> {
        self.operations.garrison().map(Garrison::view)
    }

    pub(super) fn garrison_payment_owed(&self) -> bool {
        self.operations
            .garrison()
            .is_some_and(|op| op.paid.is_none())
    }

    pub(super) fn update_garrison_after_removal(&mut self) {
        let Some(mut garrison) = self.operations.garrison().cloned() else {
            return;
        };
        if garrison.paid.is_none() {
            // Prepayment voluntary removal clears any uncommitted plan.
            garrison.moves.clear();
            garrison.phase = GarrisonPhase::PlanningOrigin;
        } else if matches!(garrison.phase, GarrisonPhase::Activating { .. }) {
            garrison.phase = self.garrison_after_activations(&garrison.activations);
        }
        self.operations.set_steps(Steps::Garrison(garrison));
    }

    pub(super) fn garrison_clear_unpaid_plan_in(&mut self, space_id: &str) {
        let Some(mut garrison) = self.operations.garrison().cloned() else {
            return;
        };
        if garrison.paid.is_some() {
            return;
        }
        garrison.clear_plan_in(space_id);
        self.operations.set_steps(Steps::Garrison(garrison));
    }

    /// Keeps an open unpaid Garrison plan consistent when Cash moves onto or off a Government
    /// cube: drops uncommitted planned moves or a quantity selection leaving that space so
    /// Government re-plans with the new Cash holders.
    pub(in crate::game) fn garrison_follows(&mut self, moved: &cash::CashMoved) {
        if moved.touches(|f, k| f == FACTION && matches!(k, Kind::Troops | Kind::Police)) {
            self.garrison_clear_unpaid_plan_in(&moved.from.space);
        }
    }

    /// Garrison's phase once `resolved` Economic Centers have had their Activation (R 3.2.2):
    /// the Activation of each other one that holds Government cubes and Underground
    /// Guerrillas now, and then the free Assault.
    fn garrison_after_activations(&self, resolved: &[GarrisonActivation]) -> GarrisonPhase {
        let pending_ecs: Vec<String> = self
            .spaces
            .iter()
            .filter(|space| {
                space.terrain == Terrain::EconomicCenter
                    && resolved.iter().all(|done| done.space != space.id)
                    && govt_cubes(space) > 0
                    && !guerrillas_by_faction(space, State::Underground).is_empty()
            })
            .map(|space| space.id.clone())
            .collect();
        if pending_ecs.is_empty() {
            GarrisonPhase::OptionalAssault
        } else {
            GarrisonPhase::Activating { pending_ecs }
        }
    }

    /// Before payment, Transport clears the move plans that its Troops made stale. After it, a
    /// Special Activity opens the Activation of every Economic Center that has not had one,
    /// until the free Assault is taken (R 3.2.2, 4.1).
    pub(super) fn update_garrison_after_activity(&mut self, moved_troops: bool) {
        let Some(mut garrison) = self.operations.garrison().cloned() else {
            return;
        };
        if garrison.paid.is_none() {
            if moved_troops {
                garrison.moves.clear();
                garrison.phase = GarrisonPhase::PlanningOrigin;
            }
        } else if !matches!(
            garrison.phase,
            GarrisonPhase::AssaultDone | GarrisonPhase::ResolvingAssault { .. }
        ) {
            garrison.phase = self.garrison_after_activations(&garrison.activations);
        }
        self.operations.set_steps(Steps::Garrison(garrison));
    }

    fn garrison_policy(&self) -> &'static str {
        if self.operations.limited() {
            LIMITED_POLICY
        } else {
            ORDINARY_POLICY
        }
    }

    pub(super) fn garrison_opening(&self, limited: bool) -> Choice {
        let alliance = self.alliance;
        let balance = self.resources[FACTION.index()];
        let cost = alliance.coin_cost();
        let cost_line = format!(
            "{} US Alliance: {} total (R 6.3.1). Government has {}",
            alliance.name(),
            resources(cost),
            resources(balance)
        );
        let details = match (limited, balance >= cost) {
            (false, true) => {
                ". Move any number of Troops or Police from any spaces to any Cities or Economic Centers (including 0 cubes), Activate 1 Guerrilla per cube in every Economic Center, then optionally Assault in 1 Economic Center at no added cost."
            }
            (false, false) => " and needs a Resource transfer to pay for Garrison.",
            (true, true) => {
                ". Move cubes from any spaces into one single destination City or Economic Center (or 0 cubes), Activate 1 Guerrilla per cube in every Economic Center, then optionally Assault in the destination Economic Center at no added cost (R 2.3.5)."
            }
            (true, false) => {
                " and needs a Resource transfer to pay for Limited Garrison (R 2.3.5)."
            }
        };
        self.government_opening(
            Steps::Garrison(Garrison::default()),
            OPEN,
            [RULE, "R 2.3.5, 3.2.2"],
            limited,
            format!("{cost_line}{details}"),
            LIMITED_POLICY,
        )
    }

    pub(super) fn garrison_back_choice(&self) -> Choice {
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
        let options = Self::back_options(&left, FACTION);
        let mut choice = self.offer(
            BACK,
            "Back to the action choice",
            true,
            rule,
            format!(
                "Leave before the first Operation effect.{withdrawal} {TRANSFERS_STAND} Government may choose {options} ({policy})."
            ),
        );
        choice.owner = FACTION;
        choice
    }

    pub(super) fn garrison_assault_eligible_ecs(&self, garrison: &Garrison) -> Vec<String> {
        if self.operations.limited() {
            match &garrison.limited_destination {
                Some(dest) if self.space_named(dest).terrain == Terrain::EconomicCenter => {
                    vec![dest.clone()]
                }
                _ => vec![],
            }
        } else {
            self.spaces
                .iter()
                .filter(|s| s.terrain == Terrain::EconomicCenter)
                .map(|s| s.id.clone())
                .collect()
        }
    }

    pub(super) fn garrison_assault_cash_removal(&self) -> Option<&CashRemoval> {
        match &self.operations.garrison()?.phase {
            GarrisonPhase::ResolvingAssault { removal, .. } => Some(removal),
            _ => None,
        }
    }

    pub(crate) fn resolving_garrison_assault_cash(&self) -> bool {
        self.garrison_assault_cash_removal().is_some()
    }

    pub(super) fn garrison_choices(&self) -> Vec<Choice> {
        if let Some(removal) = self.garrison_assault_cash_removal() {
            return removal.choices(
                self,
                ASSAULT_PREFIX,
                "R 3.2.2, 3.2.4, 4.5.2",
                CashQuestionAction::GarrisonAssault,
            );
        }
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }
        if self.removal.is_some() {
            return self.removal_menu();
        }
        let garrison = self.operations.garrison().expect("Garrison is open");
        let limited = self.operations.limited();
        let cost = self.coin_cost();
        let balance = self.resources[FACTION.index()];
        let fundable = self.balance_after_transfers(FACTION) >= cost;
        let policy = self.garrison_policy();
        let mut choices = vec![];

        match &garrison.phase {
            GarrisonPhase::PlanningOrigin => {
                for origin in &self.spaces {
                    let (rem_t, rem_p) = garrison.remaining_cubes(origin);
                    if rem_t + rem_p > 0
                        && self
                            .spaces
                            .iter()
                            .any(|dest| garrison.destination_allowed(origin, dest, limited))
                    {
                        let cash_note = garrison.origin_cash_note(origin);
                        choices.push(
                            self.offer(
                                &format!("{ORIGIN_PREFIX}{}", origin.id),
                                format!("Move cubes from {}", origin.name),
                                true,
                                RULE,
                                format!(
                                    "Choose a City or Economic Center destination for cubes from {} ({} left to assign{cash_note}).",
                                    origin.name,
                                    cube_mix_words(rem_t, rem_p)
                                ),
                            )
                            .at(&origin.id, true),
                        );
                    }
                }
                let funded = balance >= cost;
                let commit_label = if garrison.moves.is_empty() {
                    format!("Move no cubes · pay {}", resources(cost))
                } else {
                    format!("Move cubes · pay {}", resources(cost))
                };
                let commit_explanation = if !funded {
                    format!(
                        "Garrison costs {} total ({} US Alliance, R 6.3.1), and Government has {}. Request Resources or go back.",
                        resources(cost),
                        self.alliance.name(),
                        resources(balance)
                    )
                } else if garrison.moves.is_empty() {
                    if limited {
                        format!(
                            "Pay {} total and move no cubes. Activates 1 Guerrilla per cube in every Economic Center; moving no cubes leaves no destination EC for Limited Garrison Assault (local policy, #551).",
                            resources(cost)
                        )
                    } else {
                        format!(
                            "Pay {} total and move no cubes. Then Activate 1 Guerrilla per cube in every Economic Center and optionally Assault in 1 Economic Center (R 3.2.2).",
                            resources(cost)
                        )
                    }
                } else {
                    format!(
                        "Pay {} total, move all planned cube groups simultaneously, and proceed to all-EC Activation (R 3.2.2).",
                        resources(cost)
                    )
                };
                let mut commit = self
                    .offer(
                        COMMIT_MOVES,
                        commit_label,
                        funded,
                        if limited { "R 2.3.5, 3.2.2" } else { RULE },
                        commit_explanation,
                    )
                    .refused_as(Refusal::Rules);
                if !funded && fundable {
                    commit.needs_transfer();
                }
                choices.push(commit);

                for (index, group) in garrison.moves.iter().enumerate() {
                    let from = &self.space_named(&group.origin).name;
                    let to = &self.space_named(&group.destination).name;
                    choices.push(self.offer(
                        &format!("{UNDO_PREFIX}{index}"),
                        format!("Remove plan · {}", group.summary(from, to)),
                        true,
                        RULE,
                        "Release this planned cube move before payment.",
                    ));
                }
            }
            GarrisonPhase::PlanningDestination { origin } => {
                let origin_space = self.space_named(origin);
                for dest in &self.spaces {
                    if garrison.destination_allowed(origin_space, dest, limited) {
                        choices.push(
                            self.offer(
                                &format!("{DESTINATION_PREFIX}{}", dest.id),
                                format!("Garrison to {}", dest.name),
                                true,
                                if limited { "R 2.3.5, 3.2.2" } else { RULE },
                                format!(
                                    "Choose how many Troops and Police move from {} to {}.",
                                    origin_space.name, dest.name
                                ),
                            )
                            .at(&dest.id, true),
                        );
                    }
                }
                choices.push(self.offer(
                    CANCEL_MOVE,
                    "Cancel move selection",
                    true,
                    RULE,
                    "Return to choosing an origin space. Planned moves stay selected.",
                ));
            }
            GarrisonPhase::PlanningQuantity {
                origin,
                destination,
                troops,
                police,
                troops_cash,
                police_cash,
            } => {
                let origin_space = self.space_named(origin);
                let dest_space = self.space_named(destination);
                let mut offer_bucket = |slug: &str,
                                        singular: &str,
                                        plural: &str,
                                        available: u8,
                                        selected: u8,
                                        cash_amount: Option<u8>,
                                        has_holders: bool| {
                    let (action_stem, rule, pick, desc) = match cash_amount {
                        None => (
                            format!("{QUANTITY_PREFIX}{slug}"),
                            RULE,
                            has_holders.then(|| "no Cash".to_owned()),
                            if has_holders {
                                format!("{plural} holding no Cash")
                            } else {
                                plural.to_owned()
                            },
                        ),
                        Some(c) => (
                            format!("{QUANTITY_PREFIX}{slug}:cash:{c}"),
                            "R 3.2.2, 4.5.2",
                            Some(format!("holding {c} Cash")),
                            format!("{plural} holding {c} Cash"),
                        ),
                    };
                    let tail = if cash_amount.is_some() {
                        " Cash moves with its cube (R 4.5.2)."
                    } else {
                        ""
                    };
                    for (op, sign, next) in [
                        ("add", "+", (selected < available).then_some(selected + 1)),
                        ("remove", "-", selected.checked_sub(1)),
                    ] {
                        let Some(next) = next else { continue };
                        choices.push(
                            self.offer(
                                &format!("{action_stem}:{op}"),
                                format!("{sign}1 {singular} ({selected} → {next})"),
                                true,
                                rule,
                                format!(
                                    "{desc} from {} to {}: {next} of {available}.{tail}",
                                    origin_space.name, dest_space.name
                                ),
                            )
                            .picking(pick.as_deref())
                            .at(destination, true),
                        );
                    }
                };
                for (kind, slug, singular, plural, selected_total, selected_cash) in [
                    (
                        Kind::Troops,
                        "troops",
                        "Troop",
                        "Troops",
                        *troops,
                        troops_cash.as_slice(),
                    ),
                    (
                        Kind::Police,
                        "police",
                        "Police",
                        "Police",
                        *police,
                        police_cash.as_slice(),
                    ),
                ] {
                    let bare = garrison.unassigned_bare(origin_space, kind);
                    let holders = garrison.unassigned_cash(origin_space, kind);
                    let has_holders = !holders.is_empty();
                    let selected_bare = selected_total - selected_cash.len() as u8;
                    if bare > 0 {
                        offer_bucket(
                            slug,
                            singular,
                            plural,
                            bare,
                            selected_bare,
                            None,
                            has_holders,
                        );
                    }
                    let mut distinct = holders.clone();
                    distinct.dedup();
                    for held_cash in distinct {
                        let available_c = holders.iter().filter(|&&h| h == held_cash).count() as u8;
                        let selected_c =
                            selected_cash.iter().filter(|&&h| h == held_cash).count() as u8;
                        offer_bucket(
                            slug,
                            singular,
                            plural,
                            available_c,
                            selected_c,
                            Some(held_cash),
                            true,
                        );
                    }
                }
                let selected_total = troops + police;
                if selected_total > 0 {
                    let has_cash = !troops_cash.is_empty() || !police_cash.is_empty();
                    let cash_note = if has_cash {
                        " Carried Cash moves with its cubes (R 4.5.2)."
                    } else {
                        ""
                    };
                    choices.push(
                        self.offer(
                            PLAN_MOVE,
                            format!(
                                "Plan move · {}",
                                short_cube_mix_with_cash_words(
                                    *troops,
                                    troops_cash,
                                    *police,
                                    police_cash
                                )
                            ),
                            true,
                            if has_cash { "R 3.2.2, 4.5.2" } else { RULE },
                            format!(
                                "Add {} ({} → {}) to the Garrison move plan. Cubes move when Government commits and pays.{cash_note}",
                                cube_mix_with_cash_words(*troops, troops_cash, *police, police_cash),
                                origin_space.name,
                                dest_space.name
                            ),
                        )
                        .at(destination, true),
                    );
                }
                choices.push(self.offer(
                    CANCEL_MOVE,
                    "Cancel move selection",
                    true,
                    RULE,
                    "Return to choosing an origin space. Planned moves stay selected.",
                ));
            }
            GarrisonPhase::Activating { pending_ecs } => {
                for ec_id in pending_ecs {
                    let space = self.space_named(ec_id);
                    let cubes = govt_cubes(space);
                    for activation in Activation::all(space, cubes) {
                        let Activation {
                            allocation,
                            spec,
                            label,
                            pick,
                            ..
                        } = &activation;
                        let desc = faction_guerrilla_list(
                            allocation,
                            "Underground Guerrilla",
                            "Underground Guerrillas",
                        );
                        choices.push(
                            self.offer(
                                &format!("{ACTIVATE_PREFIX}{ec_id}:{spec}"),
                                label.as_str(),
                                true,
                                "R 3.2.2, 3.1, 1.4.1",
                                format!(
                                    "In {} ({cubes} {}): Activate {desc} to Active (R 3.2.2, 3.1, 1.4.1).",
                                    space.name,
                                    if cubes == 1 { "cube" } else { "cubes" }
                                ),
                            )
                            .picking(pick.as_deref())
                            .at(ec_id, true),
                        );
                    }
                    choices.push(
                        self.offer(
                            &format!("{ACTIVATE_PREFIX}{ec_id}:none"),
                            "Ignore all factions · Activate none",
                            true,
                            "R 3.1, 3.2.2",
                            format!(
                                "Ignore all enemy factions in {} and Activate no Guerrillas there (R 3.1).",
                                space.name
                            ),
                        )
                        .at(ec_id, false),
                    );
                }
            }
            GarrisonPhase::OptionalAssault => {
                let eligible_ecs = self.garrison_assault_eligible_ecs(garrison);
                for ec_id in &eligible_ecs {
                    let space = self.space_named(ec_id);
                    let cubes = govt_cubes(space);
                    let plans = garrison_assault_plans(space, cubes);
                    if plans.is_empty() {
                        let active = guerrillas_by_faction(space, State::Active);
                        let underground = guerrillas_by_faction(space, State::Underground);
                        let why = if active.is_empty() && underground.is_empty() {
                            "No enemy pieces are in this Economic Center (R 3.2.4)."
                        } else if cubes == 0 {
                            "No Troops or Police are in this Economic Center (R 3.2.4)."
                        } else {
                            "Only Underground Guerrillas are here; Assault removes Active Guerrillas only (R 3.2.4)."
                        };
                        choices.push(
                            self.offer(
                                &format!("{ASSAULT_PREFIX}{ec_id}:none"),
                                "Assault removes nothing",
                                false,
                                "R 3.2.2, 3.2.4",
                                format!("{why} Use Finish Garrison to end without Assaulting."),
                            )
                            .at(ec_id, false),
                        );
                    } else {
                        for plan in plans {
                            let desc = faction_guerrilla_list(
                                &plan.allocation,
                                "Active Guerrilla",
                                "Active Guerrillas",
                            );
                            let has_cash = plan.picks.iter().any(|p| p.cash(space) > 0);
                            let cash_note = if has_cash { cash::SEIZE_CASH_NOTE } else { "" };
                            let rule = if has_cash {
                                "R 3.2.2, 3.2.4, 4.5.2, 3.1, 1.4.1"
                            } else {
                                "R 3.2.2, 3.2.4, 3.1, 1.4.1"
                            };
                            choices.push(
                                self.offer(
                                    &format!("{ASSAULT_PREFIX}{ec_id}:{}", plan.spec),
                                    plan.label,
                                    true,
                                    rule,
                                    format!(
                                        "Free Assault in {} ({cubes} {} = {cubes} removals, 0 Resources): remove {desc} to Available Forces.{cash_note}",
                                        space.name,
                                        if cubes == 1 { "cube" } else { "cubes" }
                                    ),
                                )
                                .picking(plan.pick.as_deref())
                                .at(ec_id, true),
                            );
                        }
                    }
                }
                choices.push(self.garrison_finish_choice(garrison, false));
            }
            GarrisonPhase::ResolvingAssault { .. } => unreachable!("returned early above"),
            GarrisonPhase::AssaultDone => {
                choices.push(self.garrison_finish_choice(garrison, true));
            }
        }

        // Transport Special Activity (R 4.1, 4.2.1; before, during, or after Garrison)
        choices.extend(self.transport_offer(limited, garrison.paid.is_some()));
        // Air Strike Special Activity (R 4.1, 4.2.2; before, during, or after Garrison)
        choices.extend(self.air_strike_offer());
        // Reprisal Special Activity (R 4.1, 4.2.3; before, during, or after Garrison)
        choices.extend(self.reprisal_offer());

        // Resource transfer (R 1.5.1)
        choices.push(self.offer(
            "transfer",
            "Resource transfer",
            true,
            TRANSFER_RULE,
            Said::words("Government may give Resources or ask another faction for Resources. The giver decides how much to transfer.").cites(),
        ));

        // Remove own pieces (R 1.4.1)
        let unpaid_short = garrison.paid.is_none() && balance < cost;
        let mut remove = self.offer(
            "remove",
            "Remove own pieces",
            !unpaid_short,
            "R 1.4.1",
            if unpaid_short {
                Said::words(if limited {
                    format!(
                        "Limited Garrison needs {} before Government removes pieces ({policy}).",
                        resources(cost)
                    )
                } else {
                    format!(
                        "Garrison needs {} before Government removes pieces ({policy}).",
                        resources(cost)
                    )
                })
            } else {
                Said::words("Choose Government pieces on the map to return to Available Forces.")
                    .cites()
                    .then("Garrison uses the remaining forces.")
            },
        )
        .refused_as(Refusal::Rules);
        if unpaid_short && fundable {
            remove.needs_transfer();
        }
        choices.push(remove);

        if self.operation_may_go_back() {
            choices.push(self.garrison_back_choice());
        }

        choices
    }

    fn garrison_finish_choice(&self, garrison: &Garrison, assault_done: bool) -> Choice {
        let limited = self.operations.limited();
        let balance = self.resources[FACTION.index()];
        let handoff = self.finishing().records(self.current_card);
        let mut summary = vec![];
        if let Some(paid) = garrison.paid {
            if garrison.moves.is_empty() {
                summary.push(format!("Paid {} · moved no cubes", resources(paid)));
            } else {
                summary.push(format!(
                    "Paid {} · moved {} {}",
                    resources(paid),
                    garrison.moves.len(),
                    if garrison.moves.len() == 1 {
                        "group"
                    } else {
                        "groups"
                    }
                ));
            }
        }
        for act in &garrison.activations {
            summary.push(act.summary(&self.space_named(&act.space).name));
        }
        if let Some(outcome) = &garrison.assault_outcome {
            summary.push(outcome.summary(&self.space_named(&outcome.space).name));
        } else if !assault_done {
            if limited && self.garrison_assault_eligible_ecs(garrison).is_empty() {
                summary.push("No destination EC for Limited Garrison Assault".into());
            } else {
                summary.push("Decline optional Assault".into());
            }
        }
        summary.extend(self.government_activity_summary());
        self.offer(
            FINISH,
            "Finish Garrison",
            true,
            if limited { "R 2.3.5, 3.2.2" } else { RULE },
            format!(
                "{}. Government has {} left. {handoff}",
                summary.join(". "),
                resources(balance)
            ),
        )
    }

    pub(super) fn garrison_reason(&self, space: &Space, here: &[&Choice]) -> Option<String> {
        let garrison = self.operations.garrison()?;
        match &garrison.phase {
            GarrisonPhase::PlanningOrigin => {
                if here.iter().any(|c| c.supported) {
                    let (t, p) = garrison.remaining_cubes(space);
                    return Some(format!("Origin · {}", short_cube_mix_words(t, p)));
                }
                if govt_cubes(space) == 0 {
                    return Some("No Government cubes".into());
                }
                let (t, p) = garrison.remaining_cubes(space);
                if t + p == 0 {
                    return Some("All cubes already planned".into());
                }
                if garrison.moves.iter().any(|m| m.destination == space.id) {
                    return Some("Planned destination space".into());
                }
                Some("Move to destination planned".into())
            }
            GarrisonPhase::PlanningDestination { origin } => {
                if here.iter().any(|c| c.supported) {
                    return Some("Garrison destination".into());
                }
                if space.id == *origin {
                    return Some("Origin space".into());
                }
                if !matches!(space.terrain, Terrain::City | Terrain::EconomicCenter) {
                    return Some("Provinces excluded (R 3.2.2)".into());
                }
                if self.operations.limited() && !garrison.moves.is_empty() {
                    return Some("Limited Garrison: 1 destination".into());
                }
                Some("Already planned from origin".into())
            }
            GarrisonPhase::PlanningQuantity { destination, .. } => {
                if space.id == *destination {
                    Some("Choose cubes to move here".into())
                } else {
                    Some("Choose at destination".into())
                }
            }
            GarrisonPhase::Activating { pending_ecs } => {
                if pending_ecs.iter().any(|id| id == &space.id) {
                    let cubes = govt_cubes(space);
                    return Some(format!(
                        "Activate up to {cubes} {}",
                        if cubes == 1 {
                            "Guerrilla"
                        } else {
                            "Guerrillas"
                        }
                    ));
                }
                if garrison.activations.iter().any(|a| a.space == space.id) {
                    return Some("Activation resolved".into());
                }
                if space.terrain == Terrain::EconomicCenter {
                    return Some("No Activation needed".into());
                }
                Some("Economic Centers only".into())
            }
            GarrisonPhase::OptionalAssault => {
                if here.iter().any(|c| c.supported) {
                    return Some("Free Assault · 0 Resources".into());
                }
                if here.iter().any(|c| !c.supported) {
                    if govt_cubes(space) == 0 {
                        return Some("No Troops or Police (R 3.2.4)".into());
                    }
                    if guerrillas_by_faction(space, State::Active).is_empty() {
                        if guerrillas_by_faction(space, State::Underground).is_empty() {
                            return Some("No enemy pieces (R 3.2.4)".into());
                        }
                        return Some("No Active Guerrilla (R 3.2.4)".into());
                    }
                }
                if space.terrain == Terrain::EconomicCenter && self.operations.limited() {
                    return Some("Limited: destination EC only".into());
                }
                Some("Economic Centers only (R 3.2.2)".into())
            }
            GarrisonPhase::ResolvingAssault { .. } => None,
            GarrisonPhase::AssaultDone => Some("Assault resolved · Finish Garrison".into()),
        }
    }

    pub(super) fn garrison_notes(&self, after: &Game, action: &str) -> Option<Vec<String>> {
        if action == COMMIT_MOVES {
            let cost = after.coin_cost();
            let mut notes = vec![format!(
                "R 3.2.2, 6.3.1: {} US Alliance costs {} total for Garrison.",
                after.alliance.name(),
                resources(cost)
            )];
            if let Some(g) = after.operations.garrison() {
                if let GarrisonPhase::Activating { pending_ecs } = &g.phase {
                    let names: Vec<&str> = pending_ecs
                        .iter()
                        .map(|id| after.space_named(id).name.as_str())
                        .collect();
                    notes.push(format!(
                        "Proceeds to all-EC Activation in {} (R 3.2.2).",
                        names.join(", ")
                    ));
                } else if after.operations.limited()
                    && after.garrison_assault_eligible_ecs(g).is_empty()
                {
                    notes.push(
                        "No EC needs Activation, and Limited Garrison has no destination EC for Assault."
                            .into(),
                    );
                } else {
                    notes.push(
                        "No EC needs Activation; proceeds to optional free Assault in 1 EC (R 3.2.2)."
                            .into(),
                    );
                }
            }
            return Some(notes);
        }
        if action.starts_with(ACTIVATE_PREFIX) {
            return Some(vec![
                "R 3.2.2, 3.1, 1.4.1: Activates up to 1 Guerrilla per cube in each EC, exhausting each targeted faction before spillover."
                    .into(),
            ]);
        }
        if action.starts_with(ASSAULT_PREFIX) && !cash::is_disposal_action(ASSAULT_PREFIX, action) {
            return Some(vec![
                "R 3.2.2, 3.2.4: optional free Assault in 1 EC (Troops + Police count 1-for-1, 0 Resources)."
                    .into(),
            ]);
        }
        if action == FINISH {
            return Some(vec![after.finished_by(FACTION).records(self.current_card)]);
        }
        if self.garrison_open() && action.starts_with("remove:") {
            return Some(vec![
                "R 1.4.1: after Done, Garrison uses the remaining forces.".into(),
            ]);
        }
        None
    }

    pub(super) fn garrison_commit_items(&self, action: &str) -> Vec<ResultItem> {
        if action != COMMIT_MOVES {
            return vec![];
        }
        let Some(garrison) = self.operations.garrison() else {
            return vec![];
        };
        if garrison.moves.is_empty() {
            return vec![ResultItem::new("Move no cubes (R 3.2.2)")];
        }
        garrison
            .moves
            .iter()
            .map(|m| {
                let from = &self.space_named(&m.origin).name;
                let to = &self.space_named(&m.destination).name;
                ResultItem::new(format!("Move {}", m.summary(from, to))).drawn(m.line(from, to))
            })
            .collect()
    }

    pub(super) fn apply_garrison(&mut self, action: &str) -> Result<(), String> {
        if self.resolving_garrison_assault_cash() {
            return self.apply_garrison_assault_cash(action);
        }
        if action == OPEN {
            self.begin_operation(Steps::Garrison(Garrison::default()));
            return Ok(());
        }
        if action == BACK && self.removal.is_none() {
            if !self.operation_may_go_back() {
                return Err("Cannot go back after Garrison has committed an effect.".into());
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
            let garrison = self.operations.garrison().ok_or("Garrison is not open.")?;
            if !matches!(
                garrison.phase,
                GarrisonPhase::OptionalAssault | GarrisonPhase::AssaultDone
            ) {
                return Err("Finish Garrison is not available in this phase.".into());
            }
            self.finish_operation();
            return Ok(());
        }
        if let Some(origin) = action.strip_prefix(ORIGIN_PREFIX) {
            let limited = self.operations.limited();
            let space = self.space_named(origin);
            let garrison = self.operations.garrison().ok_or("Garrison is not open.")?;
            if garrison.phase != GarrisonPhase::PlanningOrigin {
                return Err("Not choosing a Garrison origin.".into());
            }
            let (rem_t, rem_p) = garrison.remaining_cubes(space);
            if rem_t + rem_p == 0 {
                return Err("No Government cubes left to move from this space.".into());
            }
            if !self
                .spaces
                .iter()
                .any(|dest| garrison.destination_allowed(space, dest, limited))
            {
                return Err("No legal Garrison destination from this space.".into());
            }
            let garrison = self.operations.garrison_mut().unwrap();
            garrison.phase = GarrisonPhase::PlanningDestination {
                origin: origin.to_owned(),
            };
            return Ok(());
        }
        if let Some(dest) = action.strip_prefix(DESTINATION_PREFIX) {
            let limited = self.operations.limited();
            let garrison = self.operations.garrison().ok_or("Garrison is not open.")?;
            let GarrisonPhase::PlanningDestination { origin } = &garrison.phase else {
                return Err("Not choosing a Garrison destination.".into());
            };
            let origin_id = origin.clone();
            let origin_space = self.space_named(&origin_id);
            let dest_space = self.space_named(dest);
            if !garrison.destination_allowed(origin_space, dest_space, limited) {
                return Err("That space is not a legal Garrison destination.".into());
            }
            let garrison = self.operations.garrison_mut().unwrap();
            garrison.phase = GarrisonPhase::PlanningQuantity {
                origin: origin_id,
                destination: dest.to_owned(),
                troops: 0,
                police: 0,
                troops_cash: vec![],
                police_cash: vec![],
            };
            return Ok(());
        }
        if let Some(rest) = action.strip_prefix(QUANTITY_PREFIX) {
            return self.apply_garrison_quantity(rest);
        }
        match action {
            PLAN_MOVE => {
                let garrison = self
                    .operations
                    .garrison_mut()
                    .ok_or("Garrison is not open.")?;
                let GarrisonPhase::PlanningQuantity {
                    origin,
                    destination,
                    troops,
                    police,
                    troops_cash,
                    police_cash,
                } = &garrison.phase
                else {
                    return Err("Not choosing Garrison cube quantities.".into());
                };
                if *troops + *police == 0 {
                    return Err("Choose at least 1 cube to plan a Garrison move.".into());
                }
                let mv = GarrisonMove {
                    origin: origin.clone(),
                    destination: destination.clone(),
                    troops: *troops,
                    police: *police,
                    troops_cash: troops_cash.clone(),
                    police_cash: police_cash.clone(),
                };
                garrison.moves.push(mv);
                garrison.phase = GarrisonPhase::PlanningOrigin;
                return Ok(());
            }
            CANCEL_MOVE => {
                let garrison = self
                    .operations
                    .garrison_mut()
                    .ok_or("Garrison is not open.")?;
                if !matches!(
                    garrison.phase,
                    GarrisonPhase::PlanningDestination { .. }
                        | GarrisonPhase::PlanningQuantity { .. }
                ) {
                    return Err("No move selection to cancel.".into());
                }
                garrison.phase = GarrisonPhase::PlanningOrigin;
                return Ok(());
            }
            COMMIT_MOVES => return self.commit_garrison_moves(),
            _ => {}
        }
        if let Some(idx) = action.strip_prefix(UNDO_PREFIX) {
            let garrison = self
                .operations
                .garrison_mut()
                .ok_or("Garrison is not open.")?;
            if garrison.phase != GarrisonPhase::PlanningOrigin {
                return Err("Cannot undo a move outside movement planning.".into());
            }
            let index: usize = idx.parse().map_err(|_| "Invalid Garrison move index.")?;
            if index >= garrison.moves.len() {
                return Err("Garrison move index out of range.".into());
            }
            garrison.moves.remove(index);
            return Ok(());
        }
        if let Some(rest) = action.strip_prefix(ACTIVATE_PREFIX) {
            return self.apply_garrison_activate(rest);
        }
        if let Some(rest) = action.strip_prefix(ASSAULT_PREFIX) {
            return self.apply_garrison_assault(rest);
        }
        Err("Unknown Garrison choice.".into())
    }

    fn apply_garrison_quantity(&mut self, rest: &str) -> Result<(), String> {
        let garrison = self.operations.garrison().ok_or("Garrison is not open.")?;
        let GarrisonPhase::PlanningQuantity {
            origin,
            destination,
            troops,
            police,
            troops_cash,
            police_cash,
        } = &garrison.phase
        else {
            return Err("Not choosing Garrison cube quantities.".into());
        };
        let (kind, tail) = rest
            .split_once(':')
            .and_then(|(k, tail)| match k {
                "troops" => Some((Kind::Troops, tail)),
                "police" => Some((Kind::Police, tail)),
                _ => None,
            })
            .ok_or("Unknown Garrison quantity choice.")?;
        let origin_space = self.space_named(origin);
        let bare = garrison.unassigned_bare(origin_space, kind);
        let holders = garrison.unassigned_cash(origin_space, kind);
        let (mut t, mut p, mut tc, mut pc) =
            (*troops, *police, troops_cash.clone(), police_cash.clone());
        let (total_sel, cash_sel) = if kind == Kind::Troops {
            (&mut t, &mut tc)
        } else {
            (&mut p, &mut pc)
        };
        cash::step_cube_quantity(tail, bare, &holders, total_sel, cash_sel)?;
        let origin = origin.clone();
        let destination = destination.clone();
        self.operations.garrison_mut().unwrap().phase = GarrisonPhase::PlanningQuantity {
            origin,
            destination,
            troops: t,
            police: p,
            troops_cash: tc,
            police_cash: pc,
        };
        Ok(())
    }

    fn commit_garrison_moves(&mut self) -> Result<(), String> {
        let cost = self.coin_cost();
        if self.resources[FACTION.index()] < cost {
            return Err(format!(
                "Garrison costs {} total ({} US Alliance, R 6.3.1).",
                resources(cost),
                self.alliance.name()
            ));
        }
        let limited = self.operations.limited();
        let garrison = self.operations.garrison().ok_or("Garrison is not open.")?;
        if garrison.phase != GarrisonPhase::PlanningOrigin {
            return Err("Finish or cancel the in-progress move before committing.".into());
        }
        let moves = garrison.moves.clone();
        if limited
            && let Some(first) = moves.first()
            && moves.iter().any(|m| m.destination != first.destination)
        {
            return Err("Limited Garrison moves must share a single destination (R 2.3.5).".into());
        }
        // Simultaneous movement: take all departing cubes and their Cash from every origin
        // before placing arrivals in destinations so circular moves and convergence preserve
        // every cube's own Cash stack (R 3.2.2, 4.5.2).
        struct Departed {
            destination: String,
            troops: u8,
            troops_cash: Vec<u8>,
            police: u8,
            police_cash: Vec<u8>,
        }
        let mut spaces = self.spaces.clone();
        let mut taken = Vec::with_capacity(moves.len());
        for mv in &moves {
            let origin = spaces
                .iter_mut()
                .find(|s| s.id == mv.origin)
                .ok_or("Unknown Garrison origin.")?;
            let troops_cash = if mv.troops > 0 {
                cash::take_with_cash(
                    origin,
                    (FACTION, Kind::Troops, State::Ordinary),
                    mv.troops,
                    &mv.troops_cash,
                )?
            } else {
                vec![]
            };
            let police_cash = if mv.police > 0 {
                cash::take_with_cash(
                    origin,
                    (FACTION, Kind::Police, State::Ordinary),
                    mv.police,
                    &mv.police_cash,
                )?
            } else {
                vec![]
            };
            taken.push(Departed {
                destination: mv.destination.clone(),
                troops: mv.troops,
                troops_cash,
                police: mv.police,
                police_cash,
            });
        }
        for group in taken {
            let dest = spaces
                .iter_mut()
                .find(|s| s.id == group.destination)
                .ok_or("Unknown Garrison destination.")?;
            dest.put(
                (FACTION, Kind::Troops, State::Ordinary),
                group.troops,
                &group.troops_cash,
            );
            dest.put(
                (FACTION, Kind::Police, State::Ordinary),
                group.police,
                &group.police_cash,
            );
        }
        self.spaces = spaces;
        self.operations.pay(cost, &mut self.resources);
        let phase = self.garrison_after_activations(&[]);
        let limited_destination = if limited {
            moves.first().map(|m| m.destination.clone())
        } else {
            None
        };
        let garrison = self.operations.garrison_mut().unwrap();
        garrison.paid = Some(cost);
        garrison.limited_destination = limited_destination;
        garrison.phase = phase;
        Ok(())
    }

    fn apply_garrison_activate(&mut self, rest: &str) -> Result<(), String> {
        let (ec_id, spec) = rest
            .split_once(':')
            .ok_or("Invalid Garrison Activation action.")?;
        let garrison = self.operations.garrison().ok_or("Garrison is not open.")?;
        let GarrisonPhase::Activating { pending_ecs } = &garrison.phase else {
            return Err("Garrison is not in the Activation step.".into());
        };
        if !pending_ecs.iter().any(|id| id == ec_id) {
            return Err("That Economic Center is not awaiting Activation.".into());
        }
        let capacity = govt_cubes(self.space_named(ec_id));
        let activated = self.activate(ec_id, capacity, spec)?;
        let garrison = self.operations.garrison_mut().unwrap();
        garrison.activations.push(GarrisonActivation {
            space: ec_id.to_owned(),
            activated,
        });
        if let GarrisonPhase::Activating {
            ref mut pending_ecs,
        } = garrison.phase
        {
            pending_ecs.retain(|id| id != ec_id);
            if pending_ecs.is_empty() {
                garrison.phase = GarrisonPhase::OptionalAssault;
            }
        }
        Ok(())
    }

    fn apply_garrison_assault(&mut self, rest: &str) -> Result<(), String> {
        let (ec_id, spec) = rest
            .split_once(':')
            .ok_or("Invalid Garrison Assault action.")?;
        let garrison = self.operations.garrison().ok_or("Garrison is not open.")?;
        if garrison.phase != GarrisonPhase::OptionalAssault {
            return Err("Garrison is not in the optional Assault step.".into());
        }
        let eligible = self.garrison_assault_eligible_ecs(garrison);
        if !eligible.iter().any(|id| id == ec_id) {
            return Err("Assault is not permitted in that space.".into());
        }
        let index = self
            .spaces
            .iter()
            .position(|s| s.id == ec_id)
            .ok_or("Unknown Economic Center.")?;
        let cubes = govt_cubes(&self.spaces[index]);
        let plan = garrison_assault_plans(&self.spaces[index], cubes)
            .into_iter()
            .find(|p| p.spec == spec)
            .ok_or("That Assault target allocation is not legal under R 3.1 / 1.4.1 / 3.2.4.")?;
        let removed_picks: Vec<RemovedPick> =
            plan.picks.iter().map(RemovedPick::from_pick).collect();
        match CashRemoval::start(&self.spaces[index], LetGoPolicy::Seize, removed_picks) {
            CashRemovalStart::NoCash => {
                self.finish_garrison_assault(index, plan.allocation, &plan.picks, None)?;
            }
            CashRemovalStart::Immediate(removal) => {
                self.finish_garrison_assault(index, plan.allocation, &plan.picks, Some(&removal))?;
            }
            CashRemovalStart::Pending(removal) => {
                let garrison = self.operations.garrison_mut().unwrap();
                garrison.phase = GarrisonPhase::ResolvingAssault {
                    space: ec_id.to_owned(),
                    removed: plan.allocation,
                    removal,
                };
            }
        }
        Ok(())
    }

    fn apply_garrison_assault_cash(&mut self, action: &str) -> Result<(), String> {
        let Some(GarrisonPhase::ResolvingAssault {
            space,
            removed,
            mut removal,
        }) = self.operations.garrison().map(|g| g.phase.clone())
        else {
            return Err("No Garrison Assault Cash question is open.".into());
        };
        let index = self
            .spaces
            .iter()
            .position(|s| s.id == space)
            .ok_or("Unknown Economic Center.")?;
        removal.apply(&self.spaces[index], ASSAULT_PREFIX, action)?;
        if removal.is_ready() {
            let picks: Vec<Pick> = removal.picks.iter().map(RemovedPick::as_pick).collect();
            self.finish_garrison_assault(index, removed, &picks, Some(&removal))?;
        } else {
            self.operations.garrison_mut().unwrap().phase = GarrisonPhase::ResolvingAssault {
                space,
                removed,
                removal,
            };
        }
        Ok(())
    }

    fn finish_garrison_assault(
        &mut self,
        index: usize,
        removed: Vec<(Faction, u8)>,
        picks: &[Pick],
        removal: Option<&CashRemoval>,
    ) -> Result<(), String> {
        let ec_id = self.spaces[index].id.clone();
        let cash = match removal {
            Some(removal) => removal.commit(&mut self.spaces[index]),
            None => {
                for pick in picks {
                    self.spaces[index]
                        .take(pick)
                        .ok_or("Expected Garrison Assault Guerrilla is missing.")?;
                }
                vec![]
            }
        };
        self.spaces[index].pieces.retain(|g| g.count > 0);
        for &(faction, amount) in &removed {
            rally::adjust(
                &mut self.available,
                faction,
                Kind::Guerrilla,
                State::Underground,
                i16::from(amount),
            )?;
        }
        let garrison = self.operations.garrison_mut().unwrap();
        garrison.assault_outcome = Some(GarrisonAssaultOutcome {
            space: ec_id,
            removed,
            cash,
        });
        garrison.phase = GarrisonPhase::AssaultDone;
        Ok(())
    }

    /// `ON COMMIT` Cash items when Garrison's free Assault finishes (used by `results.rs`).
    pub(super) fn garrison_assault_cash_commit_items(&self, after: &Game) -> Vec<ResultItem> {
        let before_done = self
            .operations
            .garrison()
            .and_then(|g| g.assault_outcome.as_ref())
            .is_some();
        if before_done {
            return vec![];
        }
        after
            .operations
            .garrison()
            .and_then(|g| g.assault_outcome.as_ref())
            .map(GarrisonAssaultOutcome::cash_items)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::cash::fixture::hold;

    const TROOPS_ADD: &str = "garrison:quantity:troops:add";
    const POLICE_ADD: &str = "garrison:quantity:police:add";

    fn submit(game: &mut Game, action: &str) {
        let view = game.observe();
        let choice = view
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| {
                let ids: Vec<_> = view.choices.iter().map(|c| c.action()).collect();
                panic!("missing choice `{action}` in {ids:?}");
            });
        assert!(
            choice.supported,
            "choice `{action}` not supported: {}",
            choice.explanation
        );
        game.submit(choice.owner, view.revision, &choice.id)
            .unwrap_or_else(|e| panic!("submitting `{action}` failed: {e}"));
    }

    fn reach_first_eligible_govt() -> Game {
        let mut game = Game::opening_with_seed(5);
        submit(&mut game, "pass");
        submit(&mut game, "directorio:pass");
        game
    }

    fn reach_limited_govt() -> Game {
        let mut game = Game::opening_with_seed(5);
        submit(&mut game, "march");
        submit(&mut game, "march:origin:oriente");
        submit(&mut game, "march:destination:ec-oriente-sierra");
        submit(&mut game, "march:group:1:0");
        submit(&mut game, "march:finish");
        submit(&mut game, "directorio:pass");
        game
    }

    fn put_piece(
        game: &mut Game,
        space_id: &str,
        faction: Faction,
        kind: Kind,
        state: State,
        n: u8,
    ) {
        let avail_state = if kind == Kind::Guerrilla {
            State::Underground
        } else {
            State::Ordinary
        };
        rally::adjust(
            &mut game.available,
            faction,
            kind,
            avail_state,
            -i16::from(n),
        )
        .unwrap();
        let space = game.spaces.iter_mut().find(|s| s.id == space_id).unwrap();
        rally::adjust(&mut space.pieces, faction, kind, state, i16::from(n)).unwrap();
    }

    #[test]
    fn ordered_target_plans_enforces_exhaust_one_faction_first() {
        // BGG #3555816 (Oerjan, Aug 8, 2025): 4 cubes vs 3 M26 + 3 DR -> 3+1, 1+3, 3, 3; NEVER 2+2!
        let plans = ordered_target_plans(&[(Faction::M26, 3), (Faction::Directorio, 3)], 4);
        assert_eq!(
            plans,
            vec![
                vec![(Faction::M26, 3)],
                vec![(Faction::Directorio, 3)],
                vec![(Faction::M26, 3), (Faction::Directorio, 1)],
                vec![(Faction::M26, 1), (Faction::Directorio, 3)],
            ]
        );
        // 2 cubes vs 3 M26 + 3 DR -> only 2 M26 or 2 DR; NEVER 1+1!
        let short = ordered_target_plans(&[(Faction::M26, 3), (Faction::Directorio, 3)], 2);
        assert_eq!(
            short,
            vec![vec![(Faction::M26, 2)], vec![(Faction::Directorio, 2)]]
        );
        // 4 cubes vs 2 M26 + 2 DR -> deduplicates [M26, DR] and [DR, M26] into one 2+2 plan.
        let exact = ordered_target_plans(&[(Faction::M26, 2), (Faction::Directorio, 2)], 4);
        assert_eq!(
            exact,
            vec![
                vec![(Faction::M26, 2)],
                vec![(Faction::Directorio, 2)],
                vec![(Faction::M26, 2), (Faction::Directorio, 2)],
            ]
        );
    }

    #[test]
    fn limited_garrison_activates_all_ecs_but_assaults_only_destination() {
        // Rule fixture (R 3.2.2, E p. 1, BGG #1039558): cubes already in EC A with M26U;
        // Limited Garrison moves cubes into EC B (which also has M26U). Activation runs in
        // BOTH EC A and EC B, while free Assault is offered ONLY in destination EC B.
        let mut game = reach_limited_govt();
        put_piece(
            &mut game,
            "ec-pinar-la-habana",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            2,
        );
        put_piece(
            &mut game,
            "ec-pinar-la-habana",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            1,
        );

        submit(&mut game, OPEN);
        submit(&mut game, "garrison:origin:havana");
        submit(&mut game, "garrison:destination:ec-oriente-sierra");
        submit(&mut game, TROOPS_ADD);
        submit(&mut game, PLAN_MOVE);
        submit(&mut game, COMMIT_MOVES);

        // Both ECs require Activation.
        let act_view = game.observe();
        let pending = &act_view.garrison.as_ref().unwrap().pending_ecs;
        assert_eq!(
            pending,
            &vec![
                "ec-pinar-la-habana".to_owned(),
                "ec-oriente-sierra".to_owned()
            ]
        );
        submit(&mut game, "garrison:activate:ec-pinar-la-habana:m26=1");
        submit(&mut game, "garrison:activate:ec-oriente-sierra:m26=1");

        // Optional Assault is restricted strictly to destination EC (ec-oriente-sierra);
        // ec-pinar-la-habana (which has 2 Police + 1 Active M26) is NOT offered and refused.
        let assault_view = game.observe();
        let assault_actions: Vec<&str> = assault_view
            .choices
            .iter()
            .filter(|c| c.action().starts_with(ASSAULT_PREFIX))
            .map(|c| c.action())
            .collect();
        assert_eq!(
            assault_actions,
            vec!["garrison:assault:ec-oriente-sierra:m26=1"]
        );
        let bad = format!(
            "{}:garrison:assault:ec-pinar-la-habana:m26=1",
            assault_view.revision
        );
        assert!(
            game.submit(Faction::Government, assault_view.revision, &bad)
                .is_err()
        );

        submit(&mut game, "garrison:assault:ec-oriente-sierra:m26=1");
        submit(&mut game, FINISH);
        assert_eq!(
            count(
                game.space_named("ec-pinar-la-habana"),
                Faction::M26,
                Kind::Guerrilla,
                State::Active
            ),
            1
        );
        assert_eq!(
            count(
                game.space_named("ec-oriente-sierra"),
                Faction::M26,
                Kind::Guerrilla,
                State::Active
            ),
            0
        );
    }

    #[test]
    fn limited_garrison_city_or_zero_moves_activates_ecs_and_forbids_assault() {
        // Case A: Limited Garrison to a City -> all-EC Activation still runs, no Assault offered.
        let mut city_game = reach_limited_govt();
        put_piece(
            &mut city_game,
            "ec-oriente-sierra",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            1,
        );
        submit(&mut city_game, OPEN);
        submit(&mut city_game, "garrison:origin:las-villas");
        submit(&mut city_game, "garrison:destination:camaguey-city");
        submit(&mut city_game, TROOPS_ADD);
        submit(&mut city_game, PLAN_MOVE);
        submit(&mut city_game, COMMIT_MOVES);
        submit(&mut city_game, "garrison:activate:ec-oriente-sierra:m26=1");
        let after_act = city_game.observe();
        assert!(
            !after_act
                .choices
                .iter()
                .any(|c| c.action().starts_with(ASSAULT_PREFIX))
        );
        submit(&mut city_game, FINISH);

        // Case B: 0-cube Limited Garrison (local policy #551) -> all-EC Activation still runs,
        // no Assault offered.
        let mut zero_game = reach_limited_govt();
        put_piece(
            &mut zero_game,
            "ec-oriente-sierra",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            1,
        );
        submit(&mut zero_game, OPEN);
        submit(&mut zero_game, COMMIT_MOVES);
        submit(&mut zero_game, "garrison:activate:ec-oriente-sierra:m26=1");
        let after_zero = zero_game.observe();
        assert!(
            !after_zero
                .choices
                .iter()
                .any(|c| c.action().starts_with(ASSAULT_PREFIX))
        );
        submit(&mut zero_game, FINISH);
    }

    #[test]
    fn ordinary_garrison_zero_cubes_activates_and_assaults_any_ec() {
        let mut game = reach_first_eligible_govt();
        put_piece(
            &mut game,
            "ec-las-villas-camaguey",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            2,
        );
        put_piece(
            &mut game,
            "ec-las-villas-camaguey",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        submit(&mut game, OPEN);
        submit(&mut game, COMMIT_MOVES);
        assert_eq!(game.resources[FACTION.index()], 4);
        submit(
            &mut game,
            "garrison:activate:ec-las-villas-camaguey:directorio=1",
        );
        submit(
            &mut game,
            "garrison:assault:ec-las-villas-camaguey:directorio=1",
        );
        assert_eq!(game.resources[FACTION.index()], 4);
        submit(&mut game, FINISH);
        assert_eq!(
            count(
                game.space_named("ec-las-villas-camaguey"),
                Faction::Directorio,
                Kind::Guerrilla,
                State::Active
            ),
            0
        );
    }

    #[test]
    fn exhaust_one_faction_first_activation_and_assault_and_already_active_not_wasted() {
        let mut game = reach_first_eligible_govt();
        // 4 cubes vs 3 M26U + 3 DRU + 2 already-Active M26 in ec-pinar-la-habana.
        put_piece(
            &mut game,
            "ec-pinar-la-habana",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        put_piece(
            &mut game,
            "ec-pinar-la-habana",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            2,
        );
        put_piece(
            &mut game,
            "ec-pinar-la-habana",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            3,
        );
        put_piece(
            &mut game,
            "ec-pinar-la-habana",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            2,
        );
        put_piece(
            &mut game,
            "ec-pinar-la-habana",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Underground,
            3,
        );

        submit(&mut game, OPEN);
        submit(&mut game, COMMIT_MOVES);

        let view = game.observe();
        let act_choices: Vec<&str> = view
            .choices
            .iter()
            .filter(|c| c.action().starts_with(ACTIVATE_PREFIX))
            .map(|c| c.action())
            .collect();
        // Already-Active M26 do not consume cube capacity; 2+2 split is forbidden!
        assert_eq!(
            act_choices,
            vec![
                "garrison:activate:ec-pinar-la-habana:m26=3",
                "garrison:activate:ec-pinar-la-habana:directorio=3",
                "garrison:activate:ec-pinar-la-habana:m26=3+directorio=1",
                "garrison:activate:ec-pinar-la-habana:m26=1+directorio=3",
                "garrison:activate:ec-pinar-la-habana:none",
            ]
        );
        let illegal_split = format!(
            "{}:garrison:activate:ec-pinar-la-habana:m26=2+directorio=2",
            view.revision
        );
        assert!(game.submit(FACTION, view.revision, &illegal_split).is_err());

        // Activate 1 M26 + 3 DR -> now 3 Active M26 + 3 Active DR with 4 cubes (2T + 2P)!
        submit(
            &mut game,
            "garrison:activate:ec-pinar-la-habana:m26=1+directorio=3",
        );

        let assault_view = game.observe();
        let assault_choices: Vec<&str> = assault_view
            .choices
            .iter()
            .filter(|c| {
                c.action()
                    .starts_with("garrison:assault:ec-pinar-la-habana:")
            })
            .map(|c| c.action())
            .collect();
        assert_eq!(
            assault_choices,
            vec![
                "garrison:assault:ec-pinar-la-habana:m26=3",
                "garrison:assault:ec-pinar-la-habana:directorio=3",
                "garrison:assault:ec-pinar-la-habana:m26=3+directorio=1",
                "garrison:assault:ec-pinar-la-habana:m26=1+directorio=3",
            ]
        );
        let illegal_assault = format!(
            "{}:garrison:assault:ec-pinar-la-habana:m26=2+directorio=2",
            assault_view.revision
        );
        assert!(
            game.submit(FACTION, assault_view.revision, &illegal_assault)
                .is_err()
        );

        submit(
            &mut game,
            "garrison:assault:ec-pinar-la-habana:m26=3+directorio=1",
        );
        assert_eq!(
            count(
                game.space_named("ec-pinar-la-habana"),
                Faction::M26,
                Kind::Guerrilla,
                State::Active
            ),
            0
        );
        assert_eq!(
            count(
                game.space_named("ec-pinar-la-habana"),
                Faction::Directorio,
                Kind::Guerrilla,
                State::Active
            ),
            2
        );
    }

    #[test]
    fn origin_is_ec_movement_and_reluctant_embargoed_alliance_rates() {
        let mut game = reach_first_eligible_govt();
        put_piece(
            &mut game,
            "ec-pinar-la-habana",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            2,
        );
        game.alliance = UsAlliance::Reluctant; // 3 Resources total
        game.resources[FACTION.index()] = 2; // short by 1 -> prepayment removal waits

        submit(&mut game, OPEN);
        let view = game.observe();
        let remove = view
            .choices
            .iter()
            .find(|c| c.action() == "remove")
            .unwrap();
        assert!(!remove.supported);
        assert!(remove.remedies.iter().any(|r| r == TRANSFER_REMEDY));

        // Fund Government to 3 (Reluctant rate), then commit a voluntary removal -> reserves 3.
        game.resources[FACTION.index()] = 3;
        submit(&mut game, "remove");
        submit(&mut game, "remove:las-villas:troops:1");
        submit(&mut game, "done-removal");
        let after_rem = game.observe();
        assert!(!after_rem.choices.iter().any(|c| c.action() == BACK));
        submit(&mut game, "transfer");
        let terms = game.observe().transfer_terms;
        let give_syn = terms
            .iter()
            .find(|t| t.giver == FACTION && t.recipient == Faction::Syndicate)
            .unwrap();
        assert_eq!(give_syn.limit, 0);
        assert_eq!(give_syn.bound, Bound::GarrisonPayment { limited: false });
        submit(&mut game, "back");

        // Move 1 Police from ec-pinar-la-habana to ec-oriente-sierra and 1 Police to santiago.
        submit(&mut game, "garrison:origin:ec-pinar-la-habana");
        submit(&mut game, "garrison:destination:ec-oriente-sierra");
        submit(&mut game, POLICE_ADD);
        submit(&mut game, PLAN_MOVE);
        submit(&mut game, "garrison:origin:ec-pinar-la-habana");
        submit(&mut game, "garrison:destination:santiago");
        submit(&mut game, POLICE_ADD);
        submit(&mut game, PLAN_MOVE);
        submit(&mut game, COMMIT_MOVES);
        assert_eq!(game.resources[FACTION.index()], 0);
        assert_eq!(govt_cubes(game.space_named("ec-pinar-la-habana")), 0);
        assert_eq!(govt_cubes(game.space_named("ec-oriente-sierra")), 1);
        assert_eq!(
            count(
                game.space_named("santiago"),
                FACTION,
                Kind::Police,
                State::Ordinary
            ),
            2
        );

        // Embargoed rate (4 Resources total): removal wait below 4 and reserve of 4 after removal.
        let mut emb = reach_first_eligible_govt();
        emb.alliance = UsAlliance::Embargoed;
        emb.resources[FACTION.index()] = 3; // short by 1 -> prepayment removal waits
        submit(&mut emb, OPEN);
        let emb_short = emb.observe();
        let emb_remove = emb_short
            .choices
            .iter()
            .find(|c| c.action() == "remove")
            .unwrap();
        assert!(!emb_remove.supported);
        assert!(emb_remove.remedies.iter().any(|r| r == TRANSFER_REMEDY));

        emb.resources[FACTION.index()] = 4;
        submit(&mut emb, "remove");
        submit(&mut emb, "remove:las-villas:troops:1");
        submit(&mut emb, "done-removal");
        assert!(!emb.observe().choices.iter().any(|c| c.action() == BACK));
        submit(&mut emb, "transfer");
        let emb_give = emb
            .observe()
            .transfer_terms
            .into_iter()
            .find(|t| t.giver == FACTION && t.recipient == Faction::Syndicate)
            .unwrap();
        assert_eq!(emb_give.reserved, 4);
        assert_eq!(emb_give.limit, 0);
        assert_eq!(emb_give.bound, Bound::GarrisonPayment { limited: false });
        submit(&mut emb, "back");

        submit(&mut emb, COMMIT_MOVES);
        assert_eq!(emb.resources[FACTION.index()], 0);
    }

    #[test]
    fn cash_holder_moves_with_garrison_while_assault_seizure_guard_holds() {
        // Moving Government cube holding Cash carries its Cash to the destination (#803).
        let mut game = reach_first_eligible_govt();
        hold(
            &mut game,
            "havana",
            (FACTION, Kind::Troops, State::Ordinary),
            1,
        );
        submit(&mut game, OPEN);
        submit(&mut game, "garrison:origin:havana");
        submit(&mut game, "garrison:destination:ec-pinar-la-habana");
        submit(&mut game, "garrison:quantity:troops:cash:1:add");
        submit(&mut game, PLAN_MOVE);
        submit(&mut game, COMMIT_MOVES);
        assert_eq!(game.space_named("havana").cash_of(FACTION), 0);
        assert_eq!(game.space_named("ec-pinar-la-habana").cash_of(FACTION), 1);

        // Assaulting an Active Guerrilla holding Cash asks its owner when a real choice exists
        // and supports Seizure (#804); with only 1 Troop alone, AC 6 auto-seizes without asking.
        let mut assault_game = reach_first_eligible_govt();
        put_piece(
            &mut assault_game,
            "ec-pinar-la-habana",
            FACTION,
            Kind::Troops,
            State::Ordinary,
            1,
        );
        put_piece(
            &mut assault_game,
            "ec-pinar-la-habana",
            FACTION,
            Kind::Police,
            State::Ordinary,
            1,
        );
        put_piece(
            &mut assault_game,
            "ec-pinar-la-habana",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        hold(
            &mut assault_game,
            "ec-pinar-la-habana",
            (Faction::M26, Kind::Guerrilla, State::Active),
            1,
        );
        submit(&mut assault_game, OPEN);
        submit(&mut assault_game, COMMIT_MOVES);
        submit(
            &mut assault_game,
            "garrison:assault:ec-pinar-la-habana:m26=1",
        );
        assert_eq!(assault_game.owner(), Faction::M26);
        let rev = assault_game.observe().revision;
        assault_game
            .submit(
                Faction::M26,
                rev,
                &format!("{rev}:garrison:assault:cash:remove"),
            )
            .unwrap();
        assert_eq!(assault_game.owner(), FACTION);
        submit(
            &mut assault_game,
            "garrison:assault:seize:government:police",
        );
        assert_eq!(
            assault_game
                .space_named("ec-pinar-la-habana")
                .cash_of(FACTION),
            1
        );
        assert_eq!(assault_game.cash_violation(), None);
    }

    #[test]
    fn post_payment_partial_removal_reduces_activation_and_assault_capacity() {
        let mut game = reach_first_eligible_govt();
        put_piece(
            &mut game,
            "ec-oriente-sierra",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        put_piece(
            &mut game,
            "ec-oriente-sierra",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            2,
        );
        submit(&mut game, OPEN);
        submit(&mut game, COMMIT_MOVES);
        // Before partial removal, 2 cubes offer activating 2 M26 Underground Guerrillas.
        assert!(
            game.observe()
                .choices
                .iter()
                .any(|c| c.action() == "garrison:activate:ec-oriente-sierra:m26=2" && c.supported)
        );
        // Remove 1 of the 2 Troops: Activation capacity immediately drops from 2 to 1.
        submit(&mut game, "remove");
        submit(&mut game, "remove:ec-oriente-sierra:troops:1");
        submit(&mut game, "done-removal");
        let after_rem = game.observe();
        assert!(
            !after_rem
                .choices
                .iter()
                .any(|c| c.action() == "garrison:activate:ec-oriente-sierra:m26=2")
        );
        assert!(
            after_rem
                .choices
                .iter()
                .any(|c| c.action() == "garrison:activate:ec-oriente-sierra:m26=1" && c.supported)
        );
        // Add a second Active M26 Guerrilla after Activation to verify Assault capacity is also 1.
        submit(&mut game, "garrison:activate:ec-oriente-sierra:m26=1");
        put_piece(
            &mut game,
            "ec-oriente-sierra",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        let assault_view = game.observe();
        assert!(
            !assault_view
                .choices
                .iter()
                .any(|c| c.action() == "garrison:assault:ec-oriente-sierra:m26=2")
        );
        assert!(
            assault_view
                .choices
                .iter()
                .any(|c| c.action() == "garrison:assault:ec-oriente-sierra:m26=1" && c.supported)
        );
    }
}
