//! Government's Sweep Operation (R 3.1, 3.2.3, 2.3.5, 1.3.2–4, 1.4.1–3, 1.7, 6.3.1).
//!
//! Procedure:
//! 1. Select any Cities or Provinces as destinations (Economic Centers excluded; each space
//!    at most once; Limited Sweep caps at 1 destination space, R 2.3.5). Pay the US Alliance
//!    rate (`2` Firm, `3` Reluctant, `4` Embargoed; R 6.3.1) **per selected destination**.
//! 2. First, move any desired adjacent Troops (never Police; including from adjacent Cities,
//!    Provinces, or Economic Centers, and allowing Troops to leave one selected destination for
//!    another adjacent selected destination) into selected destinations simultaneously so no
//!    Troop moves twice. Eligible Troops may stay in place (`0` Troops moved).
//! 3. Then, in each selected destination, Activate up to `1` Guerrilla per cube (`Troops +
//!    Police`, moved or already present) outside Forest, or `1` Guerrilla per `2` cubes
//!    rounded down in Forest, using ordered exhaust-one-faction-first targeting (R 3.1, 1.4.1,
//!    1.4.3; BGG #1237024, #3555816).
use super::activation::Activation;
use super::garrison::{count, faction_guerrilla_list, govt_cubes, guerrillas_by_faction};
use super::march;
use super::*;

pub(super) const OPEN: &str = "government:sweep";
pub(crate) const DEST_ADD_PREFIX: &str = "sweep:dest:add:";
pub(super) const DEST_REMOVE_PREFIX: &str = "sweep:dest:remove:";
pub(super) const MOVE_FOR_PREFIX: &str = "sweep:move:";
pub(super) const ORIGIN_PREFIX: &str = "sweep:origin:";
pub(super) const QUANTITY_PREFIX: &str = "sweep:quantity:troops:";
pub(super) const PLAN_MOVE: &str = "sweep:plan-move";
pub(super) const CANCEL_MOVE: &str = "sweep:cancel-move";
pub(crate) const UNDO_PREFIX: &str = "sweep:undo:";
pub(crate) const COMMIT: &str = "sweep:commit";
pub(super) const ACTIVATE_PREFIX: &str = "sweep:activate:";
pub(crate) const FINISH: &str = "sweep:finish";
pub(crate) const BACK: &str = super::actions::BACK_TO_CHOICE;

const FACTION: Faction = Faction::Government;
const RULE: &str = "R 3.2.3";
pub(super) const LIMITED_POLICY: &str = "local policy, #215, #521, #530, #552";

pub(crate) fn troops_words(count: u8) -> String {
    if count == 1 {
        "1 Troop".into()
    } else {
        format!("{count} Troops")
    }
}

fn troops_with_cash_words(count: u8, cash: &[u8]) -> String {
    let total_cash: u8 = cash.iter().sum();
    if total_cash == 0 {
        troops_words(count)
    } else {
        format!("{} + {total_cash} Cash", troops_words(count))
    }
}

fn capacity_for(terrain: Terrain, cubes: u8) -> u8 {
    if terrain == Terrain::Forest {
        cubes / 2
    } else {
        cubes
    }
}

pub(super) fn activation_capacity(space: &Space) -> u8 {
    capacity_for(space.terrain, govt_cubes(space))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SweepMove {
    pub origin: String,
    pub destination: String,
    pub troops: u8,
    /// Cash held by each Cash-holding Troop in this group, sorted descending.
    pub troops_cash: Vec<u8>,
}

impl SweepMove {
    fn bare_troops(&self) -> u8 {
        self.troops - self.troops_cash.len() as u8
    }

    pub(crate) fn troops_cash_total(&self) -> u8 {
        self.troops_cash.iter().sum()
    }

    pub fn summary(&self, origin_name: &str, destination_name: &str) -> String {
        format!(
            "{origin_name} → {destination_name} · {}",
            troops_with_cash_words(self.troops, &self.troops_cash)
        )
    }

    /// The move as a DONE item: "Havana → Camagüey City · 1 Troop".
    pub fn done(&self, origin_name: &str, destination_name: &str) -> ResultItem {
        ResultItem::new(self.summary(origin_name, destination_name))
            .drawn(self.line(origin_name, destination_name))
    }

    fn line(&self, origin_name: &str, destination_name: &str) -> PieceLine {
        let mut pieces = vec![Shown::cubes(Kind::Troops, self.troops)];
        let cash = self.troops_cash_total();
        if cash > 0 {
            pieces.push(Shown::cash(cash));
        }
        PieceLine::new(destination_name, pieces).from(origin_name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SweepActivation {
    pub space: String,
    /// Activated Underground Guerrillas per faction, in canonical enemy order.
    pub activated: Vec<(Faction, u8)>,
}

impl SweepActivation {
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
        garrison::activation_item(self.summary(space_name), space_name, &self.activated)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum SweepPhase {
    #[default]
    Planning,
    PlanningOrigin {
        destination: String,
    },
    PlanningQuantity {
        origin: String,
        destination: String,
        troops: u8,
        troops_cash: Vec<u8>,
    },
    Activating {
        pending_spaces: Vec<String>,
    },
    Done,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Sweep {
    pub(super) phase: SweepPhase,
    /// Selected City/Province destination space IDs (in selection order, unique).
    pub(super) destinations: Vec<String>,
    /// Uncommitted planned Troop moves while `paid.is_none()`, or committed moves after payment.
    pub(super) moves: Vec<SweepMove>,
    /// Total US Alliance payment once committed (`None` during Phase 1 planning).
    #[serde(deserialize_with = "Option::deserialize")]
    pub(super) paid: Option<u8>,
    pub(super) activations: Vec<SweepActivation>,
}

impl Sweep {
    pub(super) fn committed(&self) -> bool {
        self.paid.is_some()
    }

    pub(super) fn view(&self) -> SweepView {
        let (phase, destination, planning) = match &self.phase {
            SweepPhase::Planning => (SweepPhaseView::Planning, None, None),
            SweepPhase::PlanningOrigin { destination } => (
                SweepPhaseView::PlanningOrigin,
                Some(destination.clone()),
                None,
            ),
            SweepPhase::PlanningQuantity {
                origin,
                destination,
                troops,
                troops_cash,
            } => (
                SweepPhaseView::PlanningQuantity,
                Some(destination.clone()),
                Some(SweepPlanning {
                    origin: origin.clone(),
                    destination: destination.clone(),
                    troops: *troops,
                    troops_cash: troops_cash.clone(),
                }),
            ),
            SweepPhase::Activating { .. } => (SweepPhaseView::Activating, None, None),
            SweepPhase::Done => (SweepPhaseView::Done, None, None),
        };
        let pending_spaces = match &self.phase {
            SweepPhase::Activating { pending_spaces } => pending_spaces.clone(),
            _ => vec![],
        };
        SweepView {
            phase,
            destinations: self.destinations.clone(),
            moves: self.moves.clone(),
            paid: self.paid,
            destination,
            planning,
            pending_spaces,
            activations: self.activations.clone(),
        }
    }

    fn has_destination(&self, space_id: &str) -> bool {
        self.destinations.iter().any(|id| id == space_id)
    }

    fn assigned_from(&self, origin: &str) -> u8 {
        self.moves
            .iter()
            .filter(|m| m.origin == origin)
            .map(|m| m.troops)
            .sum()
    }

    fn remaining_troops(&self, space: &Space) -> u8 {
        count(space, FACTION, Kind::Troops, State::Ordinary)
            .saturating_sub(self.assigned_from(&space.id))
    }

    fn unassigned_bare_troops(&self, space: &Space) -> u8 {
        let piece = (FACTION, Kind::Troops, State::Ordinary);
        let assigned_bare: u8 = self
            .moves
            .iter()
            .filter(|m| m.origin == space.id)
            .map(SweepMove::bare_troops)
            .sum();
        space.free(piece).saturating_sub(assigned_bare)
    }

    fn unassigned_troops_cash(&self, space: &Space) -> Vec<u8> {
        let piece = (FACTION, Kind::Troops, State::Ordinary);
        let mut holders = space.holders_of(piece);
        for mv in self.moves.iter().filter(|m| m.origin == space.id) {
            for &amount in &mv.troops_cash {
                let pos = holders
                    .iter()
                    .position(|&held| held == amount)
                    .expect("planned Troop Cash holder is present");
                holders.remove(pos);
            }
        }
        holders.sort_unstable_by(|a, b| b.cmp(a));
        holders
    }

    fn origin_cash_note(&self, origin: &Space) -> String {
        match cash::held_cubes_words(Kind::Troops, &self.unassigned_troops_cash(origin)) {
            Some(held) => format!("; includes {held} (Cash moves with its Troop, R 4.5.2)"),
            None => String::new(),
        }
    }

    fn clear_plan_in(&mut self, space: &str) {
        self.moves.retain(|m| m.origin != space);
        if matches!(&self.phase, SweepPhase::PlanningQuantity { origin, .. } if origin == space) {
            self.phase = SweepPhase::Planning;
        }
    }

    fn origin_allowed_for(&self, origin: &Space, destination: &str) -> bool {
        march::adjacent(&origin.id, destination)
            && self.remaining_troops(origin) > 0
            && !self
                .moves
                .iter()
                .any(|m| m.origin == origin.id && m.destination == destination)
    }

    fn any_origin_for(&self, spaces: &[Space], destination: &str) -> bool {
        spaces
            .iter()
            .any(|origin| self.origin_allowed_for(origin, destination))
    }

    fn destination_has_effect(&self, spaces: &[Space], dest: &Space) -> bool {
        let has_adj_troops = spaces
            .iter()
            .any(|o| march::adjacent(&o.id, &dest.id) && self.remaining_troops(o) > 0);
        let net_cubes =
            self.remaining_troops(dest) + count(dest, FACTION, Kind::Police, State::Ordinary);
        let net_cap = capacity_for(dest.terrain, net_cubes);
        has_adj_troops
            || (net_cap > 0 && !guerrillas_by_faction(dest, State::Underground).is_empty())
    }
}

/// Public observation view of an open Sweep Operation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SweepView {
    pub phase: SweepPhaseView,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub destinations: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub moves: Vec<SweepMove>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planning: Option<SweepPlanning>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pending_spaces: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub activations: Vec<SweepActivation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SweepPhaseView {
    Planning,
    PlanningOrigin,
    PlanningQuantity,
    Activating,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SweepPlanning {
    pub origin: String,
    pub destination: String,
    pub troops: u8,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub troops_cash: Vec<u8>,
}

impl Game {
    pub(super) fn sweep_open(&self) -> bool {
        self.operations.sweep().is_some()
    }

    pub(super) fn sweep_view(&self) -> Option<SweepView> {
        self.operations.sweep().map(Sweep::view)
    }

    pub(super) fn sweep_payment_owed(&self) -> bool {
        self.operations.sweep().is_some_and(|op| op.paid.is_none())
    }

    pub(super) fn update_sweep_after_removal(&mut self) {
        let Some(mut sweep) = self.operations.sweep().cloned() else {
            return;
        };
        if sweep.paid.is_none() {
            // Prepayment voluntary removal clears any uncommitted plan.
            sweep.destinations.clear();
            sweep.moves.clear();
            sweep.phase = SweepPhase::Planning;
        } else if let SweepPhase::Activating {
            ref mut pending_spaces,
        } = sweep.phase
        {
            pending_spaces.retain(|space_id| {
                let space = self.space_named(space_id);
                activation_capacity(space) > 0
                    && !guerrillas_by_faction(space, State::Underground).is_empty()
            });
            if pending_spaces.is_empty() {
                sweep.phase = SweepPhase::Done;
            }
        }
        self.operations.set_steps(Steps::Sweep(sweep));
    }

    /// Keeps an open unpaid Sweep plan consistent when Cash moves onto or off Government Troops:
    /// drops uncommitted planned Troop moves or a quantity selection leaving that space while
    /// preserving selected Sweep destinations.
    pub(in crate::game) fn sweep_follows(&mut self, moved: &cash::CashMoved) {
        let Some(mut sweep) = self.operations.sweep().cloned() else {
            return;
        };
        if sweep.paid.is_some() {
            return;
        }
        let is_troop = |f: Faction, k: Kind| f == FACTION && k == Kind::Troops;
        let touches_from = is_troop(moved.from.faction, moved.from.kind);
        let touches_to = matches!(
            &moved.to,
            CashDestination::Holder(to) if is_troop(to.faction, to.kind)
        );
        if touches_from || touches_to {
            sweep.clear_plan_in(&moved.from.space);
            self.operations.set_steps(Steps::Sweep(sweep));
        }
    }

    pub(super) fn update_sweep_after_activity(&mut self, moved_troops: bool) {
        let Some(mut sweep) = self.operations.sweep().cloned() else {
            return;
        };
        if sweep.paid.is_none() {
            // Transport clears the stale uncommitted Troop move plans, keeping selected Sweep
            // destinations; Air Strike moves no cube and keeps them.
            if moved_troops {
                sweep.moves.clear();
                sweep.phase = SweepPhase::Planning;
            }
        } else {
            // Recompute unresolved selected destinations from both `Activating` and `Done`
            // (supporting Oerjan BGG #1849404/#1624751 and #2239116 mid-Sweep Transport).
            let pending_spaces: Vec<String> = sweep
                .destinations
                .iter()
                .filter(|dest| {
                    !sweep.activations.iter().any(|a| a.space == **dest) && {
                        let space = self.space_named(dest);
                        activation_capacity(space) > 0
                            && !guerrillas_by_faction(space, State::Underground).is_empty()
                    }
                })
                .cloned()
                .collect();
            sweep.phase = if pending_spaces.is_empty() {
                SweepPhase::Done
            } else {
                SweepPhase::Activating { pending_spaces }
            };
        }
        self.operations.set_steps(Steps::Sweep(sweep));
    }

    fn sweep_policy(&self) -> &'static str {
        if self.operations.limited() {
            LIMITED_POLICY
        } else {
            ORDINARY_POLICY
        }
    }

    pub(super) fn sweep_opening(&self, limited: bool) -> Choice {
        let alliance = self.alliance;
        let balance = self.resources[FACTION.index()];
        let cost = alliance.coin_cost();
        let cost_line = format!(
            "{} US Alliance: {} per space (R 6.3.1). Government has {}",
            alliance.name(),
            resources(cost),
            resources(balance)
        );
        let details = match (limited, balance >= cost) {
            (false, true) => {
                ". Select Cities or Provinces, move any desired adjacent Troops into them (Police stay and count), then Activate 1 Guerrilla per cube outside Forest or 1 per 2 cubes rounded down in Forest."
            }
            (false, false) => " and needs a Resource transfer to pay for a Sweep space.",
            (true, true) => {
                ". Select 1 City or Province, move any desired adjacent Troops into it from one or more adjacent spaces (Police stay and count), then Activate Guerrillas there (R 2.3.5)."
            }
            (true, false) => " and needs a Resource transfer to pay for Limited Sweep (R 2.3.5).",
        };
        self.government_opening(
            Steps::Sweep(Sweep::default()),
            OPEN,
            [RULE, "R 2.3.5, 3.2.3"],
            limited,
            format!("{cost_line}{details}"),
            LIMITED_POLICY,
        )
    }

    pub(super) fn sweep_back_choice(&self) -> Choice {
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

    pub(super) fn sweep_choices(&self) -> Vec<Choice> {
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }
        if self.removal.is_some() {
            return self.removal_menu();
        }
        let sweep = self.operations.sweep().expect("Sweep is open");
        let limited = self.operations.limited();
        let cost = self.coin_cost();
        let balance = self.resources[FACTION.index()];
        let fundable_one = self.balance_after_transfers(FACTION) >= cost;
        let policy = self.sweep_policy();
        let mut choices = vec![];

        match &sweep.phase {
            SweepPhase::Planning => {
                for space in &self.spaces {
                    if space.terrain == Terrain::EconomicCenter {
                        continue;
                    }
                    if sweep.has_destination(&space.id) {
                        if sweep.any_origin_for(&self.spaces, &space.id) {
                            choices.push(
                                self.offer(
                                    &format!("{MOVE_FOR_PREFIX}{}", space.id),
                                    format!("Move adjacent Troops into {}", space.name),
                                    true,
                                    if limited { "R 2.3.5, 3.2.3" } else { RULE },
                                    format!(
                                        "Choose an adjacent space on the map to move Troops into {} before Activation (Police stay in place, R 3.2.3).",
                                        space.name
                                    ),
                                )
                                .at(&space.id, true),
                            );
                        }
                        let planned_here = sweep
                            .moves
                            .iter()
                            .filter(|m| m.destination == space.id)
                            .count();
                        let clear_note = if planned_here > 0 {
                            format!(
                                " Also removes {} planned Troop {} into {}.",
                                planned_here,
                                if planned_here == 1 { "move" } else { "moves" },
                                space.name
                            )
                        } else {
                            String::new()
                        };
                        choices.push(
                            self.offer(
                                &format!("{DEST_REMOVE_PREFIX}{}", space.id),
                                format!("Remove {} from Sweep", space.name),
                                true,
                                RULE,
                                format!(
                                    "Deselect {} as a Sweep destination before payment.{clear_note}",
                                    space.name
                                ),
                            )
                            .at(&space.id, true),
                        );
                    } else if !limited || sweep.destinations.is_empty() {
                        let has_effect = sweep.destination_has_effect(&self.spaces, space);
                        let terrain_note = if space.terrain == Terrain::Forest {
                            "Forest: Activates 1 Guerrilla per 2 cubes rounded down."
                        } else {
                            "Activates 1 Guerrilla per cube (Troops + Police)."
                        };
                        let effect_note = if has_effect {
                            String::new()
                        } else {
                            " No adjacent Troops and no immediate Activation here; still selectable as a paid Sweep space (R 3.1; #563)."
                                .into()
                        };
                        choices.push(
                            self.offer(
                                &format!("{DEST_ADD_PREFIX}{}", space.id),
                                format!("Select {} for Sweep", space.name),
                                true,
                                if limited { "R 2.3.5, 3.2.3" } else { RULE },
                                format!(
                                    "Add {} as a Sweep destination ({} at {} US Alliance, R 6.3.1). {terrain_note}{effect_note}",
                                    space.name,
                                    resources(cost),
                                    self.alliance.name()
                                ),
                            )
                            .at(&space.id, has_effect),
                        );
                    }
                }

                let dest_count = sweep.destinations.len();
                let total_cost = u8::try_from(dest_count)
                    .unwrap_or(u8::MAX)
                    .saturating_mul(cost);
                let has_dest = dest_count > 0;
                let funded = has_dest && balance >= total_cost;
                let commit_label = if has_dest {
                    format!("Commit Sweep · pay {}", resources(total_cost))
                } else {
                    "Commit Sweep".into()
                };
                let commit_explanation = if !has_dest {
                    format!(
                        "Select at least 1 City or Province on the map before committing Sweep ({} per space at {} US Alliance; R 3.2.3, 3.1; {policy}).",
                        resources(cost),
                        self.alliance.name()
                    )
                } else if !funded {
                    let can_transfer = self.balance_after_transfers(FACTION) >= total_cost;
                    let can_remove = dest_count > 1 && balance >= cost;
                    let can_back = self.operation_may_go_back();
                    let mut options = Vec::new();
                    if can_transfer {
                        options.push("request Resources");
                    }
                    if can_remove {
                        options.push("remove a destination");
                    }
                    if can_back {
                        options.push("go back");
                    }
                    let guidance = match options.as_slice() {
                        [] => String::new(),
                        [only] => {
                            let mut chars = only.chars();
                            let first = chars.next().unwrap().to_uppercase();
                            format!(" {first}{}.", chars.as_str())
                        }
                        [first_opt, second] => {
                            let mut chars = first_opt.chars();
                            let first = chars.next().unwrap().to_uppercase();
                            format!(" {first}{} or {second}.", chars.as_str())
                        }
                        [first_opt, middle @ .., last] => {
                            let mut chars = first_opt.chars();
                            let first = chars.next().unwrap().to_uppercase();
                            format!(
                                " {first}{}, {}, or {last}.",
                                chars.as_str(),
                                middle.join(", ")
                            )
                        }
                    };
                    format!(
                        "Sweeping {} {} costs {} ({} per space at {} US Alliance, R 6.3.1), and Government has {}.{}",
                        dest_count,
                        if dest_count == 1 { "space" } else { "spaces" },
                        resources(total_cost),
                        resources(cost),
                        self.alliance.name(),
                        resources(balance),
                        guidance,
                    )
                } else {
                    let dest_names: Vec<&str> = sweep
                        .destinations
                        .iter()
                        .map(|id| self.space_named(id).name.as_str())
                        .collect();
                    let move_note = if sweep.moves.is_empty() {
                        "move no Troops (existing Troops and Police count)".into()
                    } else {
                        format!(
                            "move {} planned Troop {} simultaneously",
                            sweep.moves.len(),
                            if sweep.moves.len() == 1 {
                                "group"
                            } else {
                                "groups"
                            }
                        )
                    };
                    format!(
                        "Pay {} for {} ({dest_names}), {move_note}, update Control, and resolve Activation (R 3.2.3).",
                        resources(total_cost),
                        if dest_count == 1 {
                            "1 space"
                        } else {
                            "selected spaces"
                        },
                        dest_names = dest_names.join(", "),
                    )
                };
                let mut commit = self
                    .offer(
                        COMMIT,
                        commit_label,
                        funded,
                        if limited { "R 2.3.5, 3.2.3" } else { RULE },
                        commit_explanation,
                    )
                    .refused_as(if has_dest {
                        Refusal::Rules
                    } else {
                        Refusal::EarlierStep
                    });
                if !has_dest && (balance >= cost || fundable_one) {
                    commit = commit.after_step("Select a Sweep destination");
                } else if has_dest && !funded {
                    if self.balance_after_transfers(FACTION) >= total_cost {
                        commit.needs_transfer();
                    }
                    if dest_count > 1 && balance >= cost {
                        commit = commit.after_step("Remove a Sweep destination");
                    }
                }
                choices.push(commit);

                for (index, group) in sweep.moves.iter().enumerate() {
                    let from = &self.space_named(&group.origin).name;
                    let to = &self.space_named(&group.destination).name;
                    choices.push(self.offer(
                        &format!("{UNDO_PREFIX}{index}"),
                        format!("Remove plan · {}", group.summary(from, to)),
                        true,
                        RULE,
                        "Release this planned Troop move before payment.",
                    ));
                }
            }
            SweepPhase::PlanningOrigin { destination } => {
                let dest_space = self.space_named(destination);
                for origin in &self.spaces {
                    if sweep.origin_allowed_for(origin, destination) {
                        let rem = sweep.remaining_troops(origin);
                        let cash_note = sweep.origin_cash_note(origin);
                        choices.push(
                            self.offer(
                                &format!("{ORIGIN_PREFIX}{}", origin.id),
                                format!("Move Troops from {}", origin.name),
                                true,
                                if limited { "R 2.3.5, 3.2.3" } else { RULE },
                                format!(
                                    "Choose how many Troops move from {} into {} ({} left to assign{cash_note}; Police stay in place, R 3.2.3).",
                                    origin.name,
                                    dest_space.name,
                                    troops_words(rem)
                                ),
                            )
                            .at(&origin.id, true),
                        );
                    }
                }
                choices.push(self.offer(
                    CANCEL_MOVE,
                    "Cancel move selection",
                    true,
                    RULE,
                    "Return to Sweep destination planning. Selected destinations and planned moves stay selected.",
                ));
            }
            SweepPhase::PlanningQuantity {
                origin,
                destination,
                troops,
                troops_cash,
            } => {
                let origin_space = self.space_named(origin);
                let dest_space = self.space_named(destination);
                let bare = sweep.unassigned_bare_troops(origin_space);
                let holders = sweep.unassigned_troops_cash(origin_space);
                let has_holders = !holders.is_empty();
                let selected_bare = *troops - troops_cash.len() as u8;
                if bare > 0 {
                    let pick = has_holders.then_some("no Cash");
                    let note = if has_holders { " holding no Cash" } else { "" };
                    if selected_bare < bare {
                        let next = selected_bare + 1;
                        choices.push(
                            self.offer(
                                &format!("{QUANTITY_PREFIX}add"),
                                format!("+1 Troop ({selected_bare} → {next})"),
                                true,
                                RULE,
                                format!(
                                    "Troops{note} from {} to {}: {next} of {bare}.",
                                    origin_space.name, dest_space.name
                                ),
                            )
                            .picking(pick)
                            .at(destination, true),
                        );
                    }
                    if selected_bare > 0 {
                        let next = selected_bare - 1;
                        choices.push(
                            self.offer(
                                &format!("{QUANTITY_PREFIX}remove"),
                                format!("-1 Troop ({selected_bare} → {next})"),
                                true,
                                RULE,
                                format!(
                                    "Troops{note} from {} to {}: {next} of {bare}.",
                                    origin_space.name, dest_space.name
                                ),
                            )
                            .picking(pick)
                            .at(destination, true),
                        );
                    }
                }
                let mut distinct = holders.clone();
                distinct.dedup();
                for held_cash in distinct {
                    let available_c = holders.iter().filter(|&&h| h == held_cash).count() as u8;
                    let selected_c = troops_cash.iter().filter(|&&h| h == held_cash).count() as u8;
                    let pick = format!("holding {held_cash} Cash");
                    if selected_c < available_c {
                        let next = selected_c + 1;
                        choices.push(
                            self.offer(
                                &format!("{QUANTITY_PREFIX}cash:{held_cash}:add"),
                                format!("+1 Troop ({selected_c} → {next})"),
                                true,
                                "R 3.2.3, 4.5.2",
                                format!(
                                    "Troops holding {held_cash} Cash from {} to {}: {next} of {available_c}. Cash moves with its Troop (R 4.5.2).",
                                    origin_space.name, dest_space.name
                                ),
                            )
                            .picking(Some(&pick))
                            .at(destination, true),
                        );
                    }
                    if selected_c > 0 {
                        let next = selected_c - 1;
                        choices.push(
                            self.offer(
                                &format!("{QUANTITY_PREFIX}cash:{held_cash}:remove"),
                                format!("-1 Troop ({selected_c} → {next})"),
                                true,
                                "R 3.2.3, 4.5.2",
                                format!(
                                    "Troops holding {held_cash} Cash from {} to {}: {next} of {available_c}. Cash moves with its Troop (R 4.5.2).",
                                    origin_space.name, dest_space.name
                                ),
                            )
                            .picking(Some(&pick))
                            .at(destination, true),
                        );
                    }
                }
                if *troops > 0 {
                    let has_cash = !troops_cash.is_empty();
                    let cash_note = if has_cash {
                        " Carried Cash moves with its Troops (R 4.5.2)."
                    } else {
                        ""
                    };
                    let moved = troops_with_cash_words(*troops, troops_cash);
                    choices.push(
                        self.offer(
                            PLAN_MOVE,
                            format!("Plan move · {moved}"),
                            true,
                            if has_cash { "R 3.2.3, 4.5.2" } else { RULE },
                            format!(
                                "Add {moved} ({} → {}) to the Sweep move plan. Troops move simultaneously when Government commits and pays.{cash_note}",
                                origin_space.name, dest_space.name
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
                    "Return to Sweep destination planning. Selected destinations and planned moves stay selected.",
                ));
            }
            SweepPhase::Activating { pending_spaces } => {
                for space_id in pending_spaces {
                    let space = self.space_named(space_id);
                    let cubes = govt_cubes(space);
                    let cap = activation_capacity(space);
                    let rate_note = if space.terrain == Terrain::Forest {
                        format!(
                            "{cubes} {} in Forest = {cap} {}",
                            if cubes == 1 { "cube" } else { "cubes" },
                            if cap == 1 {
                                "Activation"
                            } else {
                                "Activations"
                            }
                        )
                    } else {
                        format!("{cubes} {}", if cubes == 1 { "cube" } else { "cubes" })
                    };
                    for activation in Activation::all(space, cap) {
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
                                &format!("{ACTIVATE_PREFIX}{space_id}:{spec}"),
                                label.as_str(),
                                true,
                                "R 3.2.3, 3.1, 1.4.1",
                                format!(
                                    "In {} ({rate_note}): Activate {desc} to Active (R 3.2.3, 3.1, 1.4.1).",
                                    space.name
                                ),
                            )
                            .picking(pick.as_deref())
                            .at(space_id, true),
                        );
                    }
                    choices.push(
                        self.offer(
                            &format!("{ACTIVATE_PREFIX}{space_id}:none"),
                            "Ignore all factions · Activate none",
                            true,
                            "R 3.1, 3.2.3",
                            format!(
                                "Ignore all enemy factions in {} and Activate no Guerrillas there (R 3.1).",
                                space.name
                            ),
                        )
                        .at(space_id, false),
                    );
                }
            }
            SweepPhase::Done => {
                choices.push(self.sweep_finish_choice(sweep));
            }
        }

        // Transport Special Activity (R 4.1, 4.2.1; before, during, or after Sweep)
        choices.extend(self.transport_offer(limited, sweep.paid.is_some()));
        // Air Strike Special Activity (R 4.1, 4.2.2; before, during, or after Sweep)
        choices.extend(self.air_strike_offer());
        // Reprisal Special Activity (R 4.1, 4.2.3; before, during, or after Sweep)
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
        let unpaid_short = sweep.paid.is_none() && balance < cost;
        let mut remove = self
            .offer(
                "remove",
                "Remove own pieces",
                !unpaid_short,
                "R 1.4.1",
                if unpaid_short {
                    Said::words(if limited {
                        format!(
                            "Limited Sweep needs {} before Government removes pieces ({policy}).",
                            resources(cost)
                        )
                    } else {
                        format!(
                            "Sweep needs {} before Government removes pieces ({policy}).",
                            resources(cost)
                        )
                    })
                } else {
                    Said::words(
                        "Choose Government pieces on the map to return to Available Forces.",
                    )
                    .cites()
                    .then("Sweep uses the remaining forces.")
                },
            )
            .refused_as(Refusal::Rules);
        if unpaid_short && fundable_one {
            remove.needs_transfer();
        }
        choices.push(remove);

        if self.operation_may_go_back() {
            choices.push(self.sweep_back_choice());
        }

        choices
    }

    fn sweep_finish_choice(&self, sweep: &Sweep) -> Choice {
        let limited = self.operations.limited();
        let balance = self.resources[FACTION.index()];
        let handoff = self.finishing().records(self.current_card);
        let mut summary = vec![];
        if let Some(paid) = sweep.paid {
            let dest_names: Vec<&str> = sweep
                .destinations
                .iter()
                .map(|id| self.space_named(id).name.as_str())
                .collect();
            if sweep.moves.is_empty() {
                summary.push(format!(
                    "Paid {} for {} · moved no Troops",
                    resources(paid),
                    dest_names.join(", ")
                ));
            } else {
                summary.push(format!(
                    "Paid {} for {} · moved {} {}",
                    resources(paid),
                    dest_names.join(", "),
                    sweep.moves.len(),
                    if sweep.moves.len() == 1 {
                        "group"
                    } else {
                        "groups"
                    }
                ));
            }
        }
        for act in &sweep.activations {
            summary.push(act.summary(&self.space_named(&act.space).name));
        }
        summary.extend(self.government_activity_summary());
        self.offer(
            FINISH,
            "Finish Sweep",
            true,
            if limited { "R 2.3.5, 3.2.3" } else { RULE },
            format!(
                "{}. Government has {} left. {handoff}",
                summary.join(". "),
                resources(balance)
            ),
        )
    }

    pub(super) fn sweep_reason(&self, space: &Space, here: &[&Choice]) -> Option<String> {
        let sweep = self.operations.sweep()?;
        match &sweep.phase {
            SweepPhase::Planning => {
                if space.terrain == Terrain::EconomicCenter {
                    return Some("ECs excluded (R 3.2.3)".into());
                }
                if sweep.has_destination(&space.id) {
                    if sweep.any_origin_for(&self.spaces, &space.id) {
                        return Some("Selected · move Troops".into());
                    }
                    return Some("Selected Sweep destination".into());
                }
                if self.operations.limited() && !sweep.destinations.is_empty() {
                    return Some("Limited Sweep: 1 destination".into());
                }
                if here
                    .iter()
                    .any(|c| c.supported && c.site.as_ref().is_some_and(|s| s.effect))
                {
                    let cost = self.coin_cost();
                    return Some(format!("Sweep destination · {}", resources(cost)));
                }
                Some("No adjacent Troops or Activation".into())
            }
            SweepPhase::PlanningOrigin { destination } => {
                if here.iter().any(|c| c.supported) {
                    let rem = sweep.remaining_troops(space);
                    return Some(format!("Origin · {}", troops_words(rem)));
                }
                if space.id == *destination {
                    return Some("Selected destination".into());
                }
                if !march::adjacent(&space.id, destination) {
                    return Some("Not adjacent (R 3.2.3)".into());
                }
                if count(space, FACTION, Kind::Troops, State::Ordinary) == 0 {
                    return Some("No Government Troops".into());
                }
                if sweep.remaining_troops(space) == 0 {
                    return Some("All Troops already planned".into());
                }
                Some("Already planned to destination".into())
            }
            SweepPhase::PlanningQuantity { destination, .. } => {
                if space.id == *destination {
                    Some("Choose Troops to move here".into())
                } else {
                    Some("Choose at destination".into())
                }
            }
            SweepPhase::Activating { pending_spaces } => {
                if pending_spaces.iter().any(|id| id == &space.id) {
                    let cap = activation_capacity(space);
                    return Some(format!(
                        "Activate up to {cap} {}",
                        if cap == 1 { "Guerrilla" } else { "Guerrillas" }
                    ));
                }
                if sweep.activations.iter().any(|a| a.space == space.id) {
                    return Some("Activation resolved".into());
                }
                if sweep.has_destination(&space.id) {
                    return Some("No Activation needed".into());
                }
                Some("Not selected for Sweep".into())
            }
            SweepPhase::Done => Some("Sweep complete · Finish Sweep".into()),
        }
    }

    pub(super) fn sweep_notes(&self, after: &Game, action: &str) -> Option<Vec<String>> {
        if action == COMMIT {
            let cost = after.coin_cost();
            let dest_count = after.operations.sweep().map_or(0, |s| s.destinations.len());
            let total = u8::try_from(dest_count)
                .unwrap_or(u8::MAX)
                .saturating_mul(cost);
            let mut notes = vec![format!(
                "R 3.2.3, 6.3.1: {} US Alliance costs {} per space ({} total).",
                after.alliance.name(),
                resources(cost),
                resources(total)
            )];
            if let Some(s) = after.operations.sweep() {
                if let SweepPhase::Activating { pending_spaces } = &s.phase {
                    let names: Vec<&str> = pending_spaces
                        .iter()
                        .map(|id| after.space_named(id).name.as_str())
                        .collect();
                    notes.push(format!(
                        "Proceeds to Activation in {} (R 3.2.3).",
                        names.join(", ")
                    ));
                } else {
                    notes.push(
                        "No selected space needs Activation; ready to Finish Sweep (R 3.2.3)."
                            .into(),
                    );
                }
            }
            return Some(notes);
        }
        if action.starts_with(ACTIVATE_PREFIX) {
            return Some(vec![
                "R 3.2.3, 3.1, 1.4.1: Activates up to 1 Guerrilla per cube outside Forest (1 per 2 cubes rounded down in Forest), exhausting each targeted faction before spillover."
                    .into(),
            ]);
        }
        if action == FINISH {
            return Some(vec![after.finished_by(FACTION).records(self.current_card)]);
        }
        if self.sweep_open() && action.starts_with("remove:") {
            return Some(vec![
                "R 1.4.1: after Done, Sweep uses the remaining forces.".into(),
            ]);
        }
        None
    }

    pub(super) fn sweep_commit_items(&self, action: &str) -> Vec<ResultItem> {
        if action != COMMIT {
            return vec![];
        }
        let Some(sweep) = self.operations.sweep() else {
            return vec![];
        };
        let dest_names: Vec<&str> = sweep
            .destinations
            .iter()
            .map(|id| self.space_named(id).name.as_str())
            .collect();
        let mut items = vec![ResultItem::new(format!("Sweep {}", dest_names.join(", ")))];
        if sweep.moves.is_empty() {
            items.push(ResultItem::new("Move no Troops (R 3.2.3)"));
        } else {
            for m in &sweep.moves {
                let from = &self.space_named(&m.origin).name;
                let to = &self.space_named(&m.destination).name;
                let item = ResultItem::new(format!("Move {}", m.summary(from, to)));
                items.push(item.drawn(m.line(from, to)));
            }
        }
        items
    }

    pub(super) fn apply_sweep(&mut self, action: &str) -> Result<(), String> {
        if action == OPEN {
            self.begin_operation(Steps::Sweep(Sweep::default()));
            return Ok(());
        }
        if action == BACK && self.removal.is_none() {
            if !self.operation_may_go_back() {
                return Err("Cannot go back after Sweep has committed an effect.".into());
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
            let sweep = self.operations.sweep().ok_or("Sweep is not open.")?;
            if sweep.phase != SweepPhase::Done {
                return Err(
                    "Finish Sweep is not available while Activation or payment remains.".into(),
                );
            }
            self.finish_operation();
            return Ok(());
        }
        if let Some(dest) = action.strip_prefix(DEST_ADD_PREFIX) {
            let limited = self.operations.limited();
            let space = self
                .spaces
                .iter()
                .find(|s| s.id == dest)
                .ok_or("Unknown Sweep destination.")?;
            if space.terrain == Terrain::EconomicCenter {
                return Err("Economic Centers cannot be selected for Sweep (R 3.2.3).".into());
            }
            let sweep = self.operations.sweep_mut().ok_or("Sweep is not open.")?;
            if sweep.phase != SweepPhase::Planning {
                return Err("Not selecting Sweep destinations.".into());
            }
            if sweep.has_destination(dest) {
                return Err("That space is already selected for Sweep (R 3.1).".into());
            }
            if limited && !sweep.destinations.is_empty() {
                return Err("Limited Sweep selects at most 1 destination space (R 2.3.5).".into());
            }
            sweep.destinations.push(dest.to_owned());
            return Ok(());
        }
        if let Some(dest) = action.strip_prefix(DEST_REMOVE_PREFIX) {
            let sweep = self.operations.sweep_mut().ok_or("Sweep is not open.")?;
            if sweep.phase != SweepPhase::Planning {
                return Err("Not selecting Sweep destinations.".into());
            }
            if !sweep.has_destination(dest) {
                return Err("That space is not selected for Sweep.".into());
            }
            sweep.destinations.retain(|id| id != dest);
            sweep.moves.retain(|m| m.destination != dest);
            return Ok(());
        }
        if let Some(dest) = action.strip_prefix(MOVE_FOR_PREFIX) {
            let sweep = self.operations.sweep().ok_or("Sweep is not open.")?;
            if sweep.phase != SweepPhase::Planning {
                return Err("Not in Sweep destination planning.".into());
            }
            if !sweep.has_destination(dest) {
                return Err("Select that space for Sweep before moving Troops into it.".into());
            }
            if !sweep.any_origin_for(&self.spaces, dest) {
                return Err("No adjacent space has unassigned Troops to move there.".into());
            }
            self.operations.sweep_mut().unwrap().phase = SweepPhase::PlanningOrigin {
                destination: dest.to_owned(),
            };
            return Ok(());
        }
        if let Some(origin) = action.strip_prefix(ORIGIN_PREFIX) {
            let origin_space = self
                .spaces
                .iter()
                .find(|s| s.id == origin)
                .ok_or("Unknown Sweep origin.")?;
            let sweep = self.operations.sweep().ok_or("Sweep is not open.")?;
            let SweepPhase::PlanningOrigin { destination } = &sweep.phase else {
                return Err("Not choosing a Sweep origin.".into());
            };
            if !sweep.origin_allowed_for(origin_space, destination) {
                return Err("That space is not a legal adjacent Sweep Troop origin.".into());
            }
            let dest_id = destination.clone();
            self.operations.sweep_mut().unwrap().phase = SweepPhase::PlanningQuantity {
                origin: origin.to_owned(),
                destination: dest_id,
                troops: 0,
                troops_cash: vec![],
            };
            return Ok(());
        }
        if let Some(tail) = action.strip_prefix(QUANTITY_PREFIX) {
            return self.apply_sweep_quantity(tail);
        }
        match action {
            PLAN_MOVE => {
                let sweep = self.operations.sweep_mut().ok_or("Sweep is not open.")?;
                let SweepPhase::PlanningQuantity {
                    origin,
                    destination,
                    troops,
                    troops_cash,
                } = &sweep.phase
                else {
                    return Err("Not choosing Sweep Troop quantity.".into());
                };
                if *troops == 0 {
                    return Err("Choose at least 1 Troop to plan a Sweep move.".into());
                }
                let mv = SweepMove {
                    origin: origin.clone(),
                    destination: destination.clone(),
                    troops: *troops,
                    troops_cash: troops_cash.clone(),
                };
                sweep.moves.push(mv);
                sweep.phase = SweepPhase::Planning;
                return Ok(());
            }
            CANCEL_MOVE => {
                let sweep = self.operations.sweep_mut().ok_or("Sweep is not open.")?;
                if !matches!(
                    sweep.phase,
                    SweepPhase::PlanningOrigin { .. } | SweepPhase::PlanningQuantity { .. }
                ) {
                    return Err("No move selection to cancel.".into());
                }
                sweep.phase = SweepPhase::Planning;
                return Ok(());
            }
            COMMIT => return self.commit_sweep(),
            _ => {}
        }
        if let Some(idx) = action.strip_prefix(UNDO_PREFIX) {
            let sweep = self.operations.sweep_mut().ok_or("Sweep is not open.")?;
            if sweep.phase != SweepPhase::Planning {
                return Err("Cannot undo a move outside destination planning.".into());
            }
            let index: usize = idx.parse().map_err(|_| "Invalid Sweep move index.")?;
            if index >= sweep.moves.len() {
                return Err("Sweep move index out of range.".into());
            }
            sweep.moves.remove(index);
            return Ok(());
        }
        if let Some(rest) = action.strip_prefix(ACTIVATE_PREFIX) {
            return self.apply_sweep_activate(rest);
        }
        Err("Unknown Sweep choice.".into())
    }

    fn apply_sweep_quantity(&mut self, tail: &str) -> Result<(), String> {
        let sweep = self.operations.sweep().ok_or("Sweep is not open.")?;
        let SweepPhase::PlanningQuantity {
            origin,
            destination,
            troops,
            troops_cash,
        } = &sweep.phase
        else {
            return Err("Not choosing Sweep Troop quantity.".into());
        };
        let (cash_amount, add) = match tail {
            "add" => (None, true),
            "remove" => (None, false),
            other => {
                let rest = other
                    .strip_prefix("cash:")
                    .ok_or("Unknown Sweep quantity choice.")?;
                let (amt_str, op) = rest
                    .split_once(':')
                    .ok_or("Unknown Sweep quantity choice.")?;
                let amt: u8 = amt_str.parse().map_err(|_| "Invalid Cash amount.")?;
                if amt == 0 || amt > CASH_MARKERS {
                    return Err("Invalid Cash amount.".into());
                }
                let add = match op {
                    "add" => true,
                    "remove" => false,
                    _ => return Err("Unknown Sweep quantity choice.".into()),
                };
                (Some(amt), add)
            }
        };
        let origin_space = self.space_named(origin);
        let mut t = *troops;
        let mut t_cash = troops_cash.clone();
        match cash_amount {
            None => {
                let bare = sweep.unassigned_bare_troops(origin_space);
                let selected_bare = t - t_cash.len() as u8;
                if add && selected_bare < bare {
                    t += 1;
                } else if !add && selected_bare > 0 {
                    t -= 1;
                } else {
                    return Err("Troop quantity is out of range.".into());
                }
            }
            Some(amount) => {
                let holders = sweep.unassigned_troops_cash(origin_space);
                let available = holders.iter().filter(|&&h| h == amount).count();
                let selected = t_cash.iter().filter(|&&h| h == amount).count();
                if add && selected < available {
                    t += 1;
                    t_cash.push(amount);
                    t_cash.sort_unstable_by(|a, b| b.cmp(a));
                } else if !add && selected > 0 {
                    let pos = t_cash.iter().position(|&h| h == amount).unwrap();
                    t_cash.remove(pos);
                    t -= 1;
                } else {
                    return Err("Cash-holding Troop quantity is out of range.".into());
                }
            }
        }
        let origin = origin.clone();
        let destination = destination.clone();
        self.operations.sweep_mut().unwrap().phase = SweepPhase::PlanningQuantity {
            origin,
            destination,
            troops: t,
            troops_cash: t_cash,
        };
        Ok(())
    }

    fn commit_sweep(&mut self) -> Result<(), String> {
        let limited = self.operations.limited();
        let sweep = self.operations.sweep().ok_or("Sweep is not open.")?;
        if sweep.phase != SweepPhase::Planning {
            return Err("Finish or cancel the in-progress move before committing.".into());
        }
        if sweep.destinations.is_empty() {
            return Err(
                "Select at least 1 City or Province before committing Sweep (R 3.2.3, 3.1).".into(),
            );
        }
        if limited && sweep.destinations.len() > 1 {
            return Err("Limited Sweep selects at most 1 destination space (R 2.3.5).".into());
        }
        let cost = self.coin_cost();
        let total_cost = u8::try_from(sweep.destinations.len())
            .unwrap_or(u8::MAX)
            .saturating_mul(cost);
        if self.resources[FACTION.index()] < total_cost {
            return Err(format!(
                "Sweep costs {} ({} per space at {} US Alliance, R 6.3.1).",
                resources(total_cost),
                resources(cost),
                self.alliance.name()
            ));
        }
        let destinations = sweep.destinations.clone();
        let moves = sweep.moves.clone();
        let piece = (FACTION, Kind::Troops, State::Ordinary);
        let mut spaces = self.spaces.clone();
        // Simultaneous movement: take Troops and their Cash from all origins before placing them
        // at destinations so no Troop moves twice and Troops leaving one selected destination
        // count only at arrival (R 3.2.3, 4.5.2).
        let mut carried: Vec<Vec<u8>> = Vec::with_capacity(moves.len());
        for mv in &moves {
            let origin = spaces
                .iter_mut()
                .find(|s| s.id == mv.origin)
                .ok_or("Unknown Sweep origin.")?;
            carried.push(cash::take_with_cash(
                origin,
                piece,
                mv.troops,
                &mv.troops_cash,
            )?);
        }
        for (mv, cash) in moves.iter().zip(carried) {
            let dest = spaces
                .iter_mut()
                .find(|s| s.id == mv.destination)
                .ok_or("Unknown Sweep destination.")?;
            dest.put(piece, mv.troops, &cash);
        }
        self.spaces = spaces;
        self.operations.pay(total_cost, &mut self.resources);
        let pending_spaces: Vec<String> = destinations
            .iter()
            .filter(|id| {
                let space = self.space_named(id);
                activation_capacity(space) > 0
                    && !guerrillas_by_faction(space, State::Underground).is_empty()
            })
            .cloned()
            .collect();
        let sweep = self.operations.sweep_mut().unwrap();
        sweep.paid = Some(total_cost);
        sweep.phase = if pending_spaces.is_empty() {
            SweepPhase::Done
        } else {
            SweepPhase::Activating { pending_spaces }
        };
        Ok(())
    }

    fn apply_sweep_activate(&mut self, rest: &str) -> Result<(), String> {
        let (space_id, spec) = rest
            .split_once(':')
            .ok_or("Invalid Sweep Activation action.")?;
        let sweep = self.operations.sweep().ok_or("Sweep is not open.")?;
        let SweepPhase::Activating { pending_spaces } = &sweep.phase else {
            return Err("Sweep is not in the Activation step.".into());
        };
        if !pending_spaces.iter().any(|id| id == space_id) {
            return Err("That space is not awaiting Sweep Activation.".into());
        }
        let capacity = activation_capacity(self.space_named(space_id));
        let activated = self.activate(space_id, capacity, spec)?;
        let sweep = self.operations.sweep_mut().unwrap();
        sweep.activations.push(SweepActivation {
            space: space_id.to_owned(),
            activated,
        });
        if let SweepPhase::Activating {
            ref mut pending_spaces,
        } = sweep.phase
        {
            pending_spaces.retain(|id| id != space_id);
            if pending_spaces.is_empty() {
                sweep.phase = SweepPhase::Done;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reach_1st_eligible_government() -> Game {
        let mut game = Game::opening_with_seed(5);
        game.apply("pass").unwrap();
        game.apply("directorio:pass").unwrap();
        game
    }

    fn reach_2nd_eligible_limited_government() -> Game {
        let mut game = Game::opening_with_seed(5);
        for action in [
            "march",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:finish",
            "directorio:pass",
        ] {
            game.apply(action).unwrap();
        }
        game
    }

    fn set_piece(
        game: &mut Game,
        space_id: &str,
        faction: Faction,
        kind: Kind,
        state: State,
        n: u8,
    ) {
        let space = game
            .spaces
            .iter_mut()
            .find(|s| s.id == space_id)
            .expect("space exists");
        let before: u8 = space
            .pieces
            .iter()
            .filter(|g| g.faction == faction && g.kind == kind && g.state == state)
            .map(|g| g.count)
            .sum();
        space
            .pieces
            .retain(|g| !(g.faction == faction && g.kind == kind && g.state == state));
        if n > 0 {
            space.pieces.push(Group {
                faction,
                kind,
                state,
                count: n,
            });
        }
        let avail_state = match kind {
            Kind::Guerrilla => State::Underground,
            Kind::Casino => State::Open,
            _ => State::Ordinary,
        };
        let delta = i16::from(before) - i16::from(n);
        if delta != 0 {
            rally::adjust(&mut game.available, faction, kind, avail_state, delta).unwrap();
        }
    }

    #[test]
    fn destinations_exclude_ecs_reject_duplicates_cap_limited_and_allow_zero_effect_space() {
        let mut full = reach_1st_eligible_government();
        full.apply("government:sweep").unwrap();

        // ECs are excluded as Sweep destinations (R 3.2.3).
        assert!(full.apply("sweep:dest:add:ec-pinar-la-habana").is_err());
        assert!(full.apply("sweep:dest:add:ec-las-villas-camaguey").is_err());
        assert!(full.apply("sweep:dest:add:ec-oriente-sierra").is_err());

        // Zero-effect space (Pinar del Río: 0 adjacent Troops, 0 cubes) is quiet (effect = false)
        // yet legally selectable and committable (#563, R 3.1).
        let view = full.observe();
        let pinar = view
            .choices
            .iter()
            .find(|c| c.action() == "sweep:dest:add:pinar-del-rio")
            .expect("Pinar del Río offered");
        assert!(pinar.supported);
        assert_eq!(pinar.site.as_ref().map(|s| s.effect), Some(false));
        let havana = view
            .choices
            .iter()
            .find(|c| c.action() == "sweep:dest:add:havana")
            .expect("Havana offered");
        assert_eq!(havana.site.as_ref().map(|s| s.effect), Some(true));

        // Duplicate destination selection is refused (R 3.1).
        full.apply("sweep:dest:add:pinar-del-rio").unwrap();
        assert!(full.apply("sweep:dest:add:pinar-del-rio").is_err());

        // Committing zero-effect space pays 2 Resources and skips straight to Done.
        full.apply("sweep:commit").unwrap();
        assert_eq!(full.resources[Faction::Government.index()], 4);
        assert_eq!(full.observe().sweep.unwrap().phase, SweepPhaseView::Done);
        full.apply("sweep:finish").unwrap();

        // Limited Sweep caps at 1 destination space (R 2.3.5).
        let mut limited = reach_2nd_eligible_limited_government();
        limited.apply("government:sweep").unwrap();
        limited.apply("sweep:dest:add:camaguey-province").unwrap();
        assert!(limited.apply("sweep:dest:add:havana").is_err());
        assert!(
            !limited
                .observe()
                .choices
                .iter()
                .any(|c| c.action().starts_with("sweep:dest:add:"))
        );
    }

    #[test]
    fn ec_origin_origin_split_no_double_move_and_police_never_move() {
        // Rule fixture (R 3.2.3):
        // - Troops in EC Las Villas–Camagüey move into adjacent Camagüey Province.
        // - Police in Camagüey City (2P, 0T) CANNOT move into adjacent Camagüey Province.
        // - Las Villas (3T) splits 1T -> Matanzas and 2T -> Camagüey Province.
        // - Havana (6T) -> La Habana (2T), while La Habana starts with 0T -> La Habana cannot
        //   forward those 2T onward to Matanzas in the same Sweep (no double-move).
        let mut game = reach_1st_eligible_government();
        game.resources[Faction::Government.index()] = 10;
        set_piece(
            &mut game,
            "ec-las-villas-camaguey",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        set_piece(
            &mut game,
            "camaguey-city",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            0,
        );
        // Camagüey City still has 2 Police.
        assert_eq!(
            count(
                game.space_named("camaguey-city"),
                Faction::Government,
                Kind::Police,
                State::Ordinary
            ),
            2
        );

        game.apply("government:sweep").unwrap();
        game.apply("sweep:dest:add:camaguey-province").unwrap();
        game.apply("sweep:dest:add:matanzas").unwrap();
        game.apply("sweep:dest:add:la-habana").unwrap();

        // Police-only Camagüey City is refused as a Troop origin for Camagüey Province.
        game.apply("sweep:move:camaguey-province").unwrap();
        assert!(game.apply("sweep:origin:camaguey-city").is_err());
        // EC Las Villas–Camagüey IS a legal adjacent Troop origin for Camagüey Province.
        game.apply("sweep:origin:ec-las-villas-camaguey").unwrap();
        game.apply("sweep:quantity:troops:add").unwrap();
        game.apply("sweep:plan-move").unwrap();

        // Las Villas splits: 2T -> Camagüey Province, 1T -> Matanzas.
        game.apply("sweep:move:camaguey-province").unwrap();
        game.apply("sweep:origin:las-villas").unwrap();
        game.apply("sweep:quantity:troops:add").unwrap();
        game.apply("sweep:quantity:troops:add").unwrap();
        game.apply("sweep:plan-move").unwrap();

        game.apply("sweep:move:matanzas").unwrap();
        // La Habana has 0 pre-move Troops, so even after Havana -> La Habana it cannot chain.
        assert!(game.apply("sweep:origin:la-habana").is_err());
        game.apply("sweep:origin:las-villas").unwrap();
        assert!(game.apply("sweep:quantity:troops:add").is_ok());
        // Only 1 Troop remains in Las Villas (2 already planned for Camagüey Province).
        assert!(game.apply("sweep:quantity:troops:add").is_err());
        game.apply("sweep:plan-move").unwrap();

        // Havana -> La Habana (2T).
        game.apply("sweep:move:la-habana").unwrap();
        game.apply("sweep:origin:havana").unwrap();
        game.apply("sweep:quantity:troops:add").unwrap();
        game.apply("sweep:quantity:troops:add").unwrap();
        game.apply("sweep:plan-move").unwrap();

        // Still no chaining from La Habana to Matanzas.
        assert!(game.apply("sweep:move:matanzas").is_err());

        // Commit pays 3 * 2 = 6 Resources (10 -> 4).
        game.apply("sweep:commit").unwrap();
        assert_eq!(game.resources[Faction::Government.index()], 4);
        assert_eq!(
            count(
                game.space_named("ec-las-villas-camaguey"),
                Faction::Government,
                Kind::Troops,
                State::Ordinary
            ),
            1
        );
        assert_eq!(
            count(
                game.space_named("camaguey-province"),
                Faction::Government,
                Kind::Troops,
                State::Ordinary
            ),
            3
        );
        assert_eq!(
            count(
                game.space_named("matanzas"),
                Faction::Government,
                Kind::Troops,
                State::Ordinary
            ),
            1
        );
        assert_eq!(
            count(
                game.space_named("las-villas"),
                Faction::Government,
                Kind::Troops,
                State::Ordinary
            ),
            0
        );
        assert_eq!(
            count(
                game.space_named("la-habana"),
                Faction::Government,
                Kind::Troops,
                State::Ordinary
            ),
            2
        );
        // Control updated immediately: La Habana (2T > 1C -> Government), Camagüey Province (3T > 1U -> Government),
        // Matanzas (1T > 0 -> Government), Las Villas (0 -> None).
        assert_eq!(
            game.space_named("la-habana").control(),
            Some(Faction::Government)
        );
        assert_eq!(
            game.space_named("camaguey-province").control(),
            Some(Faction::Government)
        );
        assert_eq!(
            game.space_named("matanzas").control(),
            Some(Faction::Government)
        );
        assert_eq!(game.space_named("las-villas").control(), None);
        // Camagüey Province is Forest with 3 cubes -> floor(3/2) = 1 Activation for DR 1U.
        game.apply("sweep:activate:camaguey-province:directorio=1")
            .unwrap();
        assert_eq!(
            count(
                game.space_named("camaguey-province"),
                Faction::Directorio,
                Kind::Guerrilla,
                State::Active
            ),
            1
        );
        game.apply("sweep:finish").unwrap();
    }

    #[test]
    fn forest_odd_cube_rounding_and_police_only_activation() {
        // Test Forest rounding: 1 cube -> 0 (auto-skipped), 2 cubes -> 1, 3 cubes -> 1, 4 cubes -> 2.
        for (cubes, expected_cap) in [(1u8, 0u8), (2, 1), (3, 1), (4, 2)] {
            let mut game = reach_1st_eligible_government();
            // Place `cubes` Police (0 Troops) in Forest Camagüey Province with 3 DR Underground.
            set_piece(
                &mut game,
                "camaguey-province",
                Faction::Government,
                Kind::Troops,
                State::Ordinary,
                0,
            );
            set_piece(
                &mut game,
                "camaguey-province",
                Faction::Government,
                Kind::Police,
                State::Ordinary,
                cubes,
            );
            set_piece(
                &mut game,
                "camaguey-province",
                Faction::Directorio,
                Kind::Guerrilla,
                State::Underground,
                3,
            );
            game.apply("government:sweep").unwrap();
            game.apply("sweep:dest:add:camaguey-province").unwrap();
            game.apply("sweep:commit").unwrap();
            let view = game.observe();
            if expected_cap == 0 {
                assert_eq!(
                    view.sweep.as_ref().unwrap().phase,
                    SweepPhaseView::Done,
                    "Forest with 1 Police cube must round down to 0 and auto-skip"
                );
            } else {
                assert_eq!(
                    view.sweep.as_ref().unwrap().phase,
                    SweepPhaseView::Activating
                );
                let expected_action =
                    format!("sweep:activate:camaguey-province:directorio={expected_cap}");
                assert!(
                    view.choices.iter().any(|c| c.action() == expected_action),
                    "Forest with {cubes} Police cubes must offer {expected_action}; got {:?}",
                    view.choices.iter().map(|c| c.action()).collect::<Vec<_>>()
                );
                // Cannot exceed floor(cubes / 2).
                let over = format!(
                    "sweep:activate:camaguey-province:directorio={}",
                    expected_cap + 1
                );
                assert!(game.apply(&over).is_err());
                game.apply(&expected_action).unwrap();
                assert_eq!(
                    count(
                        game.space_named("camaguey-province"),
                        Faction::Directorio,
                        Kind::Guerrilla,
                        State::Active
                    ),
                    expected_cap
                );
                assert_eq!(
                    count(
                        game.space_named("camaguey-province"),
                        Faction::Directorio,
                        Kind::Guerrilla,
                        State::Underground
                    ),
                    3 - expected_cap
                );
            }
            game.apply("sweep:finish").unwrap();
        }
    }

    #[test]
    fn exhaust_one_faction_first_activation_non_forest_forest_already_active_and_ignore_all() {
        // Non-Forest (Havana): 4 cubes vs 3 M26U + 3 DRU + 2 M26A (already Active).
        // Legal: m26=3+directorio=1, m26=1+directorio=3, m26=3, directorio=3, none.
        // Illegal: m26=2+directorio=2 (mid-faction split), m26=2 (already Active does not absorb cap).
        let mut game = reach_1st_eligible_government();
        set_piece(
            &mut game,
            "havana",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        set_piece(
            &mut game,
            "havana",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            2,
        );
        set_piece(
            &mut game,
            "havana",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            3,
        );
        set_piece(
            &mut game,
            "havana",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            2,
        );
        set_piece(
            &mut game,
            "havana",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Underground,
            3,
        );

        // Forest (Camagüey Province): 5 cubes -> floor(5/2) = 2 capacity vs 2 M26U + 2 DRU.
        // Legal: m26=2, directorio=2, none. Illegal: m26=1+directorio=1.
        set_piece(
            &mut game,
            "camaguey-province",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            3,
        );
        set_piece(
            &mut game,
            "camaguey-province",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            2,
        );
        set_piece(
            &mut game,
            "camaguey-province",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            2,
        );
        set_piece(
            &mut game,
            "camaguey-province",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Underground,
            2,
        );

        game.apply("government:sweep").unwrap();
        game.apply("sweep:dest:add:havana").unwrap();
        game.apply("sweep:dest:add:camaguey-province").unwrap();
        game.apply("sweep:commit").unwrap();

        // Mid-faction splits rejected in both spaces.
        assert!(
            game.apply("sweep:activate:havana:m26=2+directorio=2")
                .is_err()
        );
        assert!(game.apply("sweep:activate:havana:m26=2").is_err());
        assert!(
            game.apply("sweep:activate:camaguey-province:m26=1+directorio=1")
                .is_err()
        );
        // Premature Finish refused while pending Activation remains.
        assert!(game.apply("sweep:finish").is_err());

        // Resolve in arbitrary order: Forest Camagüey Province first (ignore all), then Havana (3 M26 + 1 DR).
        game.apply("sweep:activate:camaguey-province:none").unwrap();
        assert_eq!(
            count(
                game.space_named("camaguey-province"),
                Faction::M26,
                Kind::Guerrilla,
                State::Active
            ),
            0
        );
        assert!(game.apply("sweep:finish").is_err());

        game.apply("sweep:activate:havana:m26=3+directorio=1")
            .unwrap();
        assert_eq!(
            count(
                game.space_named("havana"),
                Faction::M26,
                Kind::Guerrilla,
                State::Active
            ),
            5 // 2 already Active + 3 newly Activated
        );
        assert_eq!(
            count(
                game.space_named("havana"),
                Faction::Directorio,
                Kind::Guerrilla,
                State::Active
            ),
            1
        );
        assert_eq!(
            count(
                game.space_named("havana"),
                Faction::Directorio,
                Kind::Guerrilla,
                State::Underground
            ),
            2
        );
        game.apply("sweep:finish").unwrap();
    }

    #[test]
    fn reluctant_and_embargoed_alliance_rates_govern_cost_removal_wait_and_transfer_reserve() {
        for (alliance, expected_cost) in
            [(UsAlliance::Reluctant, 3u8), (UsAlliance::Embargoed, 4u8)]
        {
            // 1. Prepayment removal waits when balance < coin_cost, with transfer remedy.
            let mut short = reach_1st_eligible_government();
            short.alliance = alliance;
            short.resources[Faction::Government.index()] = expected_cost - 1;
            short.apply("government:sweep").unwrap();
            let view = short.observe();
            let remove = view
                .choices
                .iter()
                .find(|c| c.action() == "remove")
                .unwrap();
            assert!(!remove.supported);
            assert!(remove.remedies.iter().any(|r| r == TRANSFER_REMEDY));

            // 2. At balance == expected_cost + 1: prepayment removal succeeds, clears uncommitted
            //    destinations/moves, closes Back, and reserves `expected_cost` in outgoing transfers.
            let mut funded = reach_1st_eligible_government();
            funded.alliance = alliance;
            funded.resources[Faction::Government.index()] = expected_cost + 1;
            funded.apply("government:sweep").unwrap();
            funded.apply("sweep:dest:add:havana").unwrap();
            funded.apply("sweep:dest:add:la-habana").unwrap();
            funded.apply("sweep:move:la-habana").unwrap();
            funded.apply("sweep:origin:havana").unwrap();
            funded.apply("sweep:quantity:troops:add").unwrap();
            funded.apply("sweep:plan-move").unwrap();
            assert_eq!(funded.observe().sweep.unwrap().destinations.len(), 2);

            funded.apply("remove").unwrap();
            funded.apply("remove:las-villas:troops:1").unwrap();
            funded.apply("done-removal").unwrap();
            let after_rem = funded.observe();
            assert!(after_rem.sweep.as_ref().unwrap().destinations.is_empty());
            assert!(after_rem.sweep.as_ref().unwrap().moves.is_empty());
            assert!(
                !after_rem
                    .choices
                    .iter()
                    .any(|c| c.action() == "back-to-choice")
            );

            // Outgoing transfer keeps `expected_cost` reserved (at most 1 can be given away).
            funded.apply("transfer").unwrap();
            assert!(funded.apply("give:1:2").is_err());
            funded.apply("give:1:1").unwrap();
            assert_eq!(funded.resources[Faction::Government.index()], expected_cost);

            // Paying 1 space deducts `expected_cost` -> 0.
            funded.apply("sweep:dest:add:havana").unwrap();
            funded.apply("sweep:commit").unwrap();
            assert_eq!(funded.resources[Faction::Government.index()], 0);
            funded.apply("sweep:activate:havana:directorio=2").unwrap();
            funded.apply("sweep:finish").unwrap();
        }
    }

    #[test]
    fn cash_under_troops_moves_with_sweep_while_police_cash_stays_untouched() {
        // 1. Government Cash on Troops at origin moves with that Troop into the destination.
        let mut troop_cash = reach_1st_eligible_government();
        troop_cash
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
        troop_cash.apply("government:sweep").unwrap();
        troop_cash.apply("sweep:dest:add:la-habana").unwrap();
        troop_cash.apply("sweep:move:la-habana").unwrap();
        troop_cash.apply("sweep:origin:havana").unwrap();
        troop_cash
            .apply("sweep:quantity:troops:cash:1:add")
            .unwrap();
        troop_cash.apply("sweep:plan-move").unwrap();
        troop_cash.apply("sweep:commit").unwrap();
        troop_cash.apply("sweep:finish").unwrap();
        assert_eq!(troop_cash.resources[Faction::Government.index()], 4);
        assert!(troop_cash.space_named("havana").cash.is_empty());
        assert_eq!(
            troop_cash.space_named("la-habana").cash,
            vec![CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 1,
            }]
        );

        // 2. Government Cash on Police at origin stays untouched when Troops Sweep out.
        let mut police_cash = reach_1st_eligible_government();
        police_cash
            .spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap()
            .cash
            .push(CashHolder {
                faction: Faction::Government,
                kind: Kind::Police,
                state: State::Ordinary,
                cash: 1,
            });
        police_cash.apply("government:sweep").unwrap();
        police_cash.apply("sweep:dest:add:la-habana").unwrap();
        police_cash.apply("sweep:move:la-habana").unwrap();
        police_cash.apply("sweep:origin:havana").unwrap();
        police_cash.apply("sweep:quantity:troops:add").unwrap();
        police_cash.apply("sweep:plan-move").unwrap();
        police_cash.apply("sweep:commit").unwrap();
        police_cash.apply("sweep:finish").unwrap();
        assert_eq!(
            police_cash.space_named("havana").cash,
            vec![CashHolder {
                faction: Faction::Government,
                kind: Kind::Police,
                state: State::Ordinary,
                cash: 1,
            }]
        );
    }
}
