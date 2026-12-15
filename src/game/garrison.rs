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
use super::train::{cube_mix_words, short_cube_mix_words};
use super::*;

pub(super) const OPEN: &str = "government:garrison";
pub(super) const ORIGIN_PREFIX: &str = "garrison:origin:";
pub(super) const DESTINATION_PREFIX: &str = "garrison:destination:";
pub(super) const TROOPS_ADD: &str = "garrison:quantity:troops:add";
pub(super) const TROOPS_REMOVE: &str = "garrison:quantity:troops:remove";
pub(super) const POLICE_ADD: &str = "garrison:quantity:police:add";
pub(super) const POLICE_REMOVE: &str = "garrison:quantity:police:remove";
pub(super) const PLAN_MOVE: &str = "garrison:plan-move";
pub(super) const CANCEL_MOVE: &str = "garrison:cancel-move";
pub(super) const UNDO_PREFIX: &str = "garrison:undo:";
pub(super) const COMMIT_MOVES: &str = "garrison:commit-moves";
pub(super) const ACTIVATE_PREFIX: &str = "garrison:activate:";
pub(super) const ASSAULT_PREFIX: &str = "garrison:assault:";
pub(super) const FINISH: &str = "garrison:finish";
const BACK: &str = "back-to-choice";

const FACTION: Faction = Faction::Government;
const RULE: &str = "R 3.2.2";
const ENEMIES: [Faction; 3] = [Faction::M26, Faction::Directorio, Faction::Syndicate];
pub(super) const LIMITED_POLICY: &str = "local policy, #215, #521, #530, #551";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GarrisonMove {
    pub origin: String,
    pub destination: String,
    pub troops: u8,
    pub police: u8,
}

impl GarrisonMove {
    pub fn summary(&self, origin_name: &str, destination_name: &str) -> String {
        format!(
            "{origin_name} → {destination_name} · {}",
            cube_mix_words(self.troops, self.police)
        )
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
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GarrisonAssaultOutcome {
    pub space: String,
    /// Removed Active Guerrillas per faction, in canonical enemy order.
    pub removed: Vec<(Faction, u8)>,
}

impl GarrisonAssaultOutcome {
    pub fn summary(&self, space_name: &str) -> String {
        format!(
            "{space_name} · free Assault · removed {}",
            faction_guerrilla_list(&self.removed, "Active Guerrilla", "Active Guerrillas")
        )
    }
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
    },
    Activating {
        pending_ecs: Vec<String>,
    },
    OptionalAssault,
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
    pub(super) side_effect_committed: bool,
}

impl Garrison {
    pub(super) fn committed(&self) -> bool {
        self.paid.is_some() || self.side_effect_committed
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
            } => (
                GarrisonPhaseView::PlanningQuantity,
                Some(origin.clone()),
                Some(GarrisonPlanning {
                    origin: origin.clone(),
                    destination: destination.clone(),
                    troops: *troops,
                    police: *police,
                }),
            ),
            GarrisonPhase::Activating { .. } => (GarrisonPhaseView::Activating, None, None),
            GarrisonPhase::OptionalAssault => (GarrisonPhaseView::OptionalAssault, None, None),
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
    AssaultDone,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GarrisonPlanning {
    pub origin: String,
    pub destination: String,
    pub troops: u8,
    pub police: u8,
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

fn faction_key(faction: Faction) -> &'static str {
    match faction {
        Faction::M26 => "m26",
        Faction::Directorio => "directorio",
        Faction::Syndicate => "syndicate",
        Faction::Government => "government",
    }
}

fn format_target_spec(allocation: &[(Faction, u8)]) -> String {
    allocation
        .iter()
        .map(|(f, n)| format!("{}={n}", faction_key(*f)))
        .collect::<Vec<_>>()
        .join("+")
}

/// Every legal multi-faction outcome under Living Rules §§3.1 & 1.4.1 (BGG #1237024,
/// #3555816): Government chooses an ordered subset of enemy factions present with
/// eligible pieces, and affects each targeted faction to the maximum extent possible
/// before any leftover cube capacity spills to the next targeted faction.
///
/// Deduplicates identical resulting allocations in canonical `ENEMIES` order (`M26`,
/// `Directorio`, `Syndicate`) so equivalent orderings appear as one choice.
pub(crate) fn ordered_target_plans(
    present: &[(Faction, u8)],
    capacity: u8,
) -> Vec<Vec<(Faction, u8)>> {
    if capacity == 0 || present.is_empty() {
        return vec![];
    }
    let mut results: Vec<Vec<(Faction, u8)>> = vec![];
    let n = present.len();
    let mut used = vec![false; n];
    let mut current: Vec<(Faction, u8)> = vec![];

    fn backtrack(
        present: &[(Faction, u8)],
        used: &mut [bool],
        current: &mut Vec<(Faction, u8)>,
        rem: u8,
        results: &mut Vec<Vec<(Faction, u8)>>,
    ) {
        if !current.is_empty() {
            let mut canonical = current.clone();
            canonical
                .sort_by_key(|(f, _)| ENEMIES.iter().position(|e| e == f).expect("enemy faction"));
            if !results.contains(&canonical) {
                results.push(canonical);
            }
        }
        if rem == 0 {
            return;
        }
        for i in 0..present.len() {
            if used[i] {
                continue;
            }
            let (faction, avail) = present[i];
            if avail == 0 {
                continue;
            }
            let take = rem.min(avail);
            used[i] = true;
            current.push((faction, take));
            backtrack(present, used, current, rem - take, results);
            current.pop();
            used[i] = false;
        }
    }

    backtrack(present, &mut used, &mut current, capacity, &mut results);
    results.sort_by(|a, b| {
        a.len().cmp(&b.len()).then_with(|| {
            let key = |list: &[(Faction, u8)]| -> Vec<(usize, std::cmp::Reverse<u8>)> {
                list.iter()
                    .map(|(f, c)| {
                        (
                            ENEMIES.iter().position(|e| e == f).unwrap(),
                            std::cmp::Reverse(*c),
                        )
                    })
                    .collect()
            };
            key(a).cmp(&key(b))
        })
    });
    results
}

fn count(space: &Space, faction: Faction, kind: Kind, state: State) -> u8 {
    space
        .pieces
        .iter()
        .filter(|g| g.faction == faction && g.kind == kind && g.state == state)
        .map(|g| g.count)
        .sum()
}

fn govt_cubes(space: &Space) -> u8 {
    count(space, FACTION, Kind::Troops, State::Ordinary)
        + count(space, FACTION, Kind::Police, State::Ordinary)
}

fn guerrillas_by_faction(space: &Space, state: State) -> Vec<(Faction, u8)> {
    ENEMIES
        .into_iter()
        .filter_map(|faction| {
            let n = count(space, faction, Kind::Guerrilla, state);
            (n > 0).then_some((faction, n))
        })
        .collect()
}

fn target_plan_label(verb: &str, allocation: &[(Faction, u8)]) -> String {
    let parts: Vec<String> = allocation
        .iter()
        .map(|(f, n)| format!("{n} {}", f.name()))
        .collect();
    format!("{verb} {}", parts.join(" + "))
}

impl Game {
    pub(super) fn garrison_open(&self) -> bool {
        self.garrison.is_some()
    }

    pub(super) fn garrison_view(&self) -> Option<GarrisonView> {
        self.garrison.as_ref().map(Garrison::view)
    }

    pub(super) fn garrison_limited(&self) -> bool {
        self.garrison_open()
            && matches!(
                self.sequence
                    .operation_without_activity(Operation::Garrison),
                CardActionKind::LimitedOperation(_)
            )
    }

    pub(super) fn garrison_committed(&self) -> bool {
        self.garrison.as_ref().is_some_and(Garrison::committed)
    }

    pub(super) fn garrison_may_go_back(&self) -> bool {
        self.garrison.as_ref().is_some_and(|op| !op.committed())
    }

    pub(super) fn garrison_payment_owed(&self) -> bool {
        self.garrison.as_ref().is_some_and(|op| op.paid.is_none())
    }

    pub(super) fn update_garrison_after_removal(&mut self) {
        let Some(mut garrison) = self.garrison.take() else {
            return;
        };
        if garrison.paid.is_none() {
            // Prepayment voluntary removal commits Garrison and clears any uncommitted plan.
            garrison.moves.clear();
            garrison.phase = GarrisonPhase::PlanningOrigin;
            garrison.side_effect_committed = true;
        } else if let GarrisonPhase::Activating {
            ref mut pending_ecs,
        } = garrison.phase
        {
            pending_ecs.retain(|ec_id| {
                let space = self.space_named(ec_id);
                govt_cubes(space) > 0
                    && !guerrillas_by_faction(space, State::Underground).is_empty()
            });
            if pending_ecs.is_empty() {
                garrison.phase = GarrisonPhase::OptionalAssault;
            }
        }
        self.garrison = Some(garrison);
    }

    fn garrison_policy(&self) -> &'static str {
        if self.garrison_limited() {
            LIMITED_POLICY
        } else {
            ORDINARY_POLICY
        }
    }

    fn garrison_as_finished(&self) -> Game {
        let mut after = self.clone();
        after.garrison = None;
        after.transfer = None;
        let kind = after
            .sequence
            .operation_without_activity(Operation::Garrison);
        after.sequence.record(FACTION, kind);
        after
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
        let recorded = self
            .sequence
            .operation_without_activity(Operation::Garrison)
            .sequence_box();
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
        let policy = match recorded {
            SequenceBox::LimitedOperation => format!(
                "Until payment or a voluntary removal, Government may go back to the action choice; a Resource transfer stays and does not commit it (R 1.5.1; {LIMITED_POLICY})."
            ),
            other => format!(
                "Until payment or a voluntary removal, Government may go back to the action choice; a Resource transfer stays and does not commit it (R 1.5.1; {ORDINARY_POLICY}).{}",
                if other == SequenceBox::OperationWithSpecialActivity {
                    " Without a Special Activity, it is recorded in the Operation + Special Activity box (local policy)."
                } else {
                    ""
                }
            ),
        };
        let label = if limited {
            "Garrison · Limited Operation"
        } else {
            "Garrison · Operation"
        };
        let then = match self.garrison_as_finished().next() {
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
            if limited { "R 2.3.5, 3.2.2" } else { RULE },
            format!("{cost_line}{details} {policy} {then}"),
        )
    }

    pub(super) fn garrison_back_choice(&self) -> Choice {
        let (rule, policy) = if self.garrison_limited() {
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
        left.garrison = None;
        left.transfer = None;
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
        if self.garrison_limited() {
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

    pub(super) fn garrison_choices(&self) -> Vec<Choice> {
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }
        if self.removal.is_some() {
            return self.removal_menu();
        }
        let garrison = self.garrison.as_ref().expect("Garrison is open");
        let limited = self.garrison_limited();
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
                        choices.push(
                            self.offer(
                                &format!("{ORIGIN_PREFIX}{}", origin.id),
                                format!("Move cubes from {}", origin.name),
                                true,
                                RULE,
                                format!(
                                    "Choose a City or Economic Center destination for cubes from {} ({} left to assign).",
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
                let mut commit = self.offer(
                    COMMIT_MOVES,
                    commit_label,
                    funded,
                    if limited { "R 2.3.5, 3.2.2" } else { RULE },
                    commit_explanation,
                );
                if !funded && fundable {
                    commit.remedies.push(TRANSFER_REMEDY.to_owned());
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
            } => {
                let origin_space = self.space_named(origin);
                let dest_space = self.space_named(destination);
                let (rem_t, rem_p) = garrison.remaining_cubes(origin_space);
                if *troops < rem_t {
                    choices.push(self.offer(
                        TROOPS_ADD,
                        format!("+1 Troop ({troops} → {})", troops + 1),
                        true,
                        RULE,
                        format!(
                            "Troops from {} to {}: {} of {rem_t}.",
                            origin_space.name,
                            dest_space.name,
                            troops + 1
                        ),
                    ));
                }
                if *troops > 0 {
                    choices.push(self.offer(
                        TROOPS_REMOVE,
                        format!("-1 Troop ({troops} → {})", troops - 1),
                        true,
                        RULE,
                        format!(
                            "Troops from {} to {}: {} of {rem_t}.",
                            origin_space.name,
                            dest_space.name,
                            troops - 1
                        ),
                    ));
                }
                if *police < rem_p {
                    choices.push(self.offer(
                        POLICE_ADD,
                        format!("+1 Police ({police} → {})", police + 1),
                        true,
                        RULE,
                        format!(
                            "Police from {} to {}: {} of {rem_p}.",
                            origin_space.name,
                            dest_space.name,
                            police + 1
                        ),
                    ));
                }
                if *police > 0 {
                    choices.push(self.offer(
                        POLICE_REMOVE,
                        format!("-1 Police ({police} → {})", police - 1),
                        true,
                        RULE,
                        format!(
                            "Police from {} to {}: {} of {rem_p}.",
                            origin_space.name,
                            dest_space.name,
                            police - 1
                        ),
                    ));
                }
                let selected_total = troops + police;
                if selected_total > 0 {
                    choices.push(self.offer(
                        PLAN_MOVE,
                        format!("Plan move · {}", short_cube_mix_words(*troops, *police)),
                        true,
                        RULE,
                        format!(
                            "Add {} ({} → {}) to the Garrison move plan. Cubes move when Government commits and pays.",
                            cube_mix_words(*troops, *police),
                            origin_space.name,
                            dest_space.name
                        ),
                    ));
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
                    let underground = guerrillas_by_faction(space, State::Underground);
                    for allocation in ordered_target_plans(&underground, cubes) {
                        let spec = format_target_spec(&allocation);
                        let label = target_plan_label("Activate", &allocation);
                        let desc = faction_guerrilla_list(
                            &allocation,
                            "Underground Guerrilla",
                            "Underground Guerrillas",
                        );
                        choices.push(
                            self.offer(
                                &format!("{ACTIVATE_PREFIX}{ec_id}:{spec}"),
                                label,
                                true,
                                "R 3.2.2, 3.1, 1.4.1",
                                format!(
                                    "In {} ({cubes} {}): Activate {desc} to Active (R 3.2.2, 3.1, 1.4.1).",
                                    space.name,
                                    if cubes == 1 { "cube" } else { "cubes" }
                                ),
                            )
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
                    let active = guerrillas_by_faction(space, State::Active);
                    let plans = ordered_target_plans(&active, cubes);
                    if plans.is_empty() {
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
                        for allocation in plans {
                            let spec = format_target_spec(&allocation);
                            let label = target_plan_label("Free Assault ·", &allocation);
                            let desc = faction_guerrilla_list(
                                &allocation,
                                "Active Guerrilla",
                                "Active Guerrillas",
                            );
                            choices.push(
                                self.offer(
                                    &format!("{ASSAULT_PREFIX}{ec_id}:{spec}"),
                                    label,
                                    true,
                                    "R 3.2.2, 3.2.4, 3.1, 1.4.1",
                                    format!(
                                        "Free Assault in {} ({cubes} {} = {cubes} removals, 0 Resources): remove {desc} to Available Forces.",
                                        space.name,
                                        if cubes == 1 { "cube" } else { "cubes" }
                                    ),
                                )
                                .at(ec_id, true),
                            );
                        }
                    }
                }
                choices.push(self.garrison_finish_choice(garrison, false));
            }
            GarrisonPhase::AssaultDone => {
                choices.push(self.garrison_finish_choice(garrison, true));
            }
        }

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
        );
        if unpaid_short && fundable {
            remove.remedies.push(TRANSFER_REMEDY.to_owned());
        }
        choices.push(remove);

        if self.garrison_may_go_back() {
            choices.push(self.garrison_back_choice());
        }

        choices
    }

    fn garrison_finish_choice(&self, garrison: &Garrison, assault_done: bool) -> Choice {
        let limited = self.garrison_limited();
        let balance = self.resources[FACTION.index()];
        let finished = self.garrison_as_finished();
        let recorded = finished
            .sequence
            .action_of(FACTION)
            .expect("Finish records Government's Garrison")
            .sequence_box();
        let handoff = match finished.next() {
            Some(next) => format!(
                "Records {}. {} then decides as {} (R 2.3.4).",
                recorded.name(),
                next.faction.name(),
                next.role
            ),
            None => format!("Records {} and settles card 17 (R 2.3.7).", recorded.name()),
        };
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
        let garrison = self.garrison.as_ref()?;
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
                if self.garrison_limited() && !garrison.moves.is_empty() {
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
                if space.terrain == Terrain::EconomicCenter && self.garrison_limited() {
                    return Some("Limited Garrison: destination EC only".into());
                }
                Some("Economic Centers only (R 3.2.2)".into())
            }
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
            if let Some(g) = &after.garrison {
                if let GarrisonPhase::Activating { pending_ecs } = &g.phase {
                    let names: Vec<&str> = pending_ecs
                        .iter()
                        .map(|id| after.space_named(id).name.as_str())
                        .collect();
                    notes.push(format!(
                        "Proceeds to all-EC Activation in {} (R 3.2.2).",
                        names.join(", ")
                    ));
                } else if after.garrison_limited()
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
        if action.starts_with(ASSAULT_PREFIX) {
            return Some(vec![
                "R 3.2.2, 3.2.4: optional free Assault in 1 EC (Troops + Police count 1-for-1, 0 Resources)."
                    .into(),
            ]);
        }
        if action == FINISH {
            let recorded = after
                .sequence
                .action_of(FACTION)
                .expect("Finish records Government's Garrison")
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
        let Some(garrison) = &self.garrison else {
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
                ResultItem::new(format!("Move {}", m.summary(from, to)))
            })
            .collect()
    }

    pub(super) fn apply_garrison(
        &mut self,
        action: &str,
        next_revision: u64,
    ) -> Result<(), String> {
        if action == OPEN {
            self.garrison = Some(Garrison::default());
            return Ok(());
        }
        if action == BACK && self.removal.is_none() {
            if !self.garrison_may_go_back() {
                return Err("Cannot go back after Garrison has committed an effect.".into());
            }
            self.garrison = None;
            self.transfer = None;
            return Ok(());
        }
        if self.transfer.is_some()
            || self.removal.is_some()
            || matches!(action, "transfer" | "remove")
        {
            return self.execute(action, next_revision);
        }
        if action == FINISH {
            let garrison = self.garrison.as_ref().ok_or("Garrison is not open.")?;
            if !matches!(
                garrison.phase,
                GarrisonPhase::OptionalAssault | GarrisonPhase::AssaultDone
            ) {
                return Err("Finish Garrison is not available in this phase.".into());
            }
            let kind = self
                .sequence
                .operation_without_activity(Operation::Garrison);
            self.sequence.record(FACTION, kind);
            self.garrison = None;
            self.transfer = None;
            return Ok(());
        }
        if let Some(origin) = action.strip_prefix(ORIGIN_PREFIX) {
            let limited = self.garrison_limited();
            let space = self.space_named(origin);
            let garrison = self.garrison.as_ref().ok_or("Garrison is not open.")?;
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
            let garrison = self.garrison.as_mut().unwrap();
            garrison.phase = GarrisonPhase::PlanningDestination {
                origin: origin.to_owned(),
            };
            return Ok(());
        }
        if let Some(dest) = action.strip_prefix(DESTINATION_PREFIX) {
            let limited = self.garrison_limited();
            let garrison = self.garrison.as_ref().ok_or("Garrison is not open.")?;
            let GarrisonPhase::PlanningDestination { origin } = &garrison.phase else {
                return Err("Not choosing a Garrison destination.".into());
            };
            let origin_id = origin.clone();
            let origin_space = self.space_named(&origin_id);
            let dest_space = self.space_named(dest);
            if !garrison.destination_allowed(origin_space, dest_space, limited) {
                return Err("That space is not a legal Garrison destination.".into());
            }
            let garrison = self.garrison.as_mut().unwrap();
            garrison.phase = GarrisonPhase::PlanningQuantity {
                origin: origin_id,
                destination: dest.to_owned(),
                troops: 0,
                police: 0,
            };
            return Ok(());
        }
        match action {
            TROOPS_ADD | TROOPS_REMOVE | POLICE_ADD | POLICE_REMOVE => {
                let garrison = self.garrison.as_ref().ok_or("Garrison is not open.")?;
                let GarrisonPhase::PlanningQuantity {
                    origin,
                    destination,
                    troops,
                    police,
                } = &garrison.phase
                else {
                    return Err("Not choosing Garrison cube quantities.".into());
                };
                let (rem_t, rem_p) = garrison.remaining_cubes(self.space_named(origin));
                let (mut t, mut p) = (*troops, *police);
                match action {
                    TROOPS_ADD if t < rem_t => t += 1,
                    TROOPS_REMOVE if t > 0 => t -= 1,
                    POLICE_ADD if p < rem_p => p += 1,
                    POLICE_REMOVE if p > 0 => p -= 1,
                    _ => return Err("Cube quantity is out of range.".into()),
                }
                let origin = origin.clone();
                let destination = destination.clone();
                self.garrison.as_mut().unwrap().phase = GarrisonPhase::PlanningQuantity {
                    origin,
                    destination,
                    troops: t,
                    police: p,
                };
                return Ok(());
            }
            PLAN_MOVE => {
                let garrison = self.garrison.as_mut().ok_or("Garrison is not open.")?;
                let GarrisonPhase::PlanningQuantity {
                    origin,
                    destination,
                    troops,
                    police,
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
                };
                garrison.moves.push(mv);
                garrison.phase = GarrisonPhase::PlanningOrigin;
                return Ok(());
            }
            CANCEL_MOVE => {
                let garrison = self.garrison.as_mut().ok_or("Garrison is not open.")?;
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
            let garrison = self.garrison.as_mut().ok_or("Garrison is not open.")?;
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

    fn commit_garrison_moves(&mut self) -> Result<(), String> {
        let cost = self.coin_cost();
        if self.resources[FACTION.index()] < cost {
            return Err(format!(
                "Garrison costs {} total ({} US Alliance, R 6.3.1).",
                resources(cost),
                self.alliance.name()
            ));
        }
        let limited = self.garrison_limited();
        let garrison = self.garrison.as_ref().ok_or("Garrison is not open.")?;
        if garrison.phase != GarrisonPhase::PlanningOrigin {
            return Err("Finish or cancel the in-progress move before committing.".into());
        }
        // Defensive guard (#551): refuse rather than silently dropping Cash on moving cubes.
        for mv in &garrison.moves {
            let origin = self.space_named(&mv.origin);
            if origin.cash.iter().any(|h| h.faction == FACTION) {
                return Err(
                    "Moving Government cubes that hold Cash is not supported in this build (R 4.5.2; #551)."
                        .into(),
                );
            }
        }
        let moves = garrison.moves.clone();
        if limited
            && let Some(first) = moves.first()
            && moves.iter().any(|m| m.destination != first.destination)
        {
            return Err("Limited Garrison moves must share a single destination (R 2.3.5).".into());
        }
        // Simultaneous movement: subtract from all origins before adding to destinations.
        for mv in &moves {
            let origin = self
                .spaces
                .iter_mut()
                .find(|s| s.id == mv.origin)
                .ok_or("Unknown Garrison origin.")?;
            if mv.troops > 0 {
                rally::adjust(
                    &mut origin.pieces,
                    FACTION,
                    Kind::Troops,
                    State::Ordinary,
                    -i16::from(mv.troops),
                )?;
            }
            if mv.police > 0 {
                rally::adjust(
                    &mut origin.pieces,
                    FACTION,
                    Kind::Police,
                    State::Ordinary,
                    -i16::from(mv.police),
                )?;
            }
            origin.pieces.retain(|g| g.count > 0);
        }
        for mv in &moves {
            let dest = self
                .spaces
                .iter_mut()
                .find(|s| s.id == mv.destination)
                .ok_or("Unknown Garrison destination.")?;
            if mv.troops > 0 {
                rally::adjust(
                    &mut dest.pieces,
                    FACTION,
                    Kind::Troops,
                    State::Ordinary,
                    i16::from(mv.troops),
                )?;
            }
            if mv.police > 0 {
                rally::adjust(
                    &mut dest.pieces,
                    FACTION,
                    Kind::Police,
                    State::Ordinary,
                    i16::from(mv.police),
                )?;
            }
        }
        self.resources[FACTION.index()] -= cost;
        let pending_ecs: Vec<String> = self
            .spaces
            .iter()
            .filter(|s| {
                s.terrain == Terrain::EconomicCenter
                    && govt_cubes(s) > 0
                    && !guerrillas_by_faction(s, State::Underground).is_empty()
            })
            .map(|s| s.id.clone())
            .collect();
        let limited_destination = if limited {
            moves.first().map(|m| m.destination.clone())
        } else {
            None
        };
        let garrison = self.garrison.as_mut().unwrap();
        garrison.paid = Some(cost);
        garrison.limited_destination = limited_destination;
        garrison.phase = if pending_ecs.is_empty() {
            GarrisonPhase::OptionalAssault
        } else {
            GarrisonPhase::Activating { pending_ecs }
        };
        Ok(())
    }

    fn apply_garrison_activate(&mut self, rest: &str) -> Result<(), String> {
        let (ec_id, spec) = rest
            .split_once(':')
            .ok_or("Invalid Garrison Activation action.")?;
        let garrison = self.garrison.as_ref().ok_or("Garrison is not open.")?;
        let GarrisonPhase::Activating { pending_ecs } = &garrison.phase else {
            return Err("Garrison is not in the Activation step.".into());
        };
        if !pending_ecs.iter().any(|id| id == ec_id) {
            return Err("That Economic Center is not awaiting Activation.".into());
        }
        let space = self.space_named(ec_id);
        let cubes = govt_cubes(space);
        let underground = guerrillas_by_faction(space, State::Underground);
        let chosen = if spec == "none" {
            vec![]
        } else {
            ordered_target_plans(&underground, cubes)
                .into_iter()
                .find(|alloc| format_target_spec(alloc) == spec)
                .ok_or("That Activation target allocation is not legal under R 3.1 / 1.4.1.")?
        };
        if !chosen.is_empty() {
            let space = self
                .spaces
                .iter_mut()
                .find(|s| s.id == ec_id)
                .expect("pending EC exists");
            for &(faction, amount) in &chosen {
                rally::adjust(
                    &mut space.pieces,
                    faction,
                    Kind::Guerrilla,
                    State::Underground,
                    -i16::from(amount),
                )?;
                rally::adjust(
                    &mut space.pieces,
                    faction,
                    Kind::Guerrilla,
                    State::Active,
                    i16::from(amount),
                )?;
            }
            space.pieces.retain(|g| g.count > 0);
        }
        let garrison = self.garrison.as_mut().unwrap();
        garrison.activations.push(GarrisonActivation {
            space: ec_id.to_owned(),
            activated: chosen,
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
        let garrison = self.garrison.as_ref().ok_or("Garrison is not open.")?;
        if garrison.phase != GarrisonPhase::OptionalAssault {
            return Err("Garrison is not in the optional Assault step.".into());
        }
        let eligible = self.garrison_assault_eligible_ecs(garrison);
        if !eligible.iter().any(|id| id == ec_id) {
            return Err("Assault is not permitted in that space.".into());
        }
        let space = self.space_named(ec_id);
        let cubes = govt_cubes(space);
        let active = guerrillas_by_faction(space, State::Active);
        let chosen = ordered_target_plans(&active, cubes)
            .into_iter()
            .find(|alloc| format_target_spec(alloc) == spec)
            .ok_or("That Assault target allocation is not legal under R 3.1 / 1.4.1 / 3.2.4.")?;
        // Defensive guard (#551): refuse rather than silently losing Cash Seizure.
        for &(faction, _) in &chosen {
            if space.cash.iter().any(|h| {
                h.faction == faction && h.kind == Kind::Guerrilla && h.state == State::Active
            }) {
                return Err(
                    "Assaulting a Guerrilla that holds Cash (Seizure) is not supported in this build (R 3.2.4, 4.5.2; #551)."
                        .into(),
                );
            }
        }
        {
            let space = self
                .spaces
                .iter_mut()
                .find(|s| s.id == ec_id)
                .expect("eligible EC exists");
            for &(faction, amount) in &chosen {
                rally::adjust(
                    &mut space.pieces,
                    faction,
                    Kind::Guerrilla,
                    State::Active,
                    -i16::from(amount),
                )?;
            }
            space.pieces.retain(|g| g.count > 0);
        }
        for &(faction, amount) in &chosen {
            rally::adjust(
                &mut self.available,
                faction,
                Kind::Guerrilla,
                State::Underground,
                i16::from(amount),
            )?;
        }
        let garrison = self.garrison.as_mut().unwrap();
        garrison.assault_outcome = Some(GarrisonAssaultOutcome {
            space: ec_id.to_owned(),
            removed: chosen,
        });
        garrison.phase = GarrisonPhase::AssaultDone;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::cash::fixture::hold;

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
    fn full_garrison_zero_cubes_activates_and_assaults_any_ec() {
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
    fn cash_holder_guard_refuses_without_mutation() {
        // Moving Government cube holding Cash is refused cleanly without mutating state.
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
        submit(&mut game, TROOPS_ADD);
        submit(&mut game, PLAN_MOVE);
        let before = game.clone();
        let rev = game.observe().revision;
        assert!(
            game.submit(FACTION, rev, &format!("{rev}:{COMMIT_MOVES}"))
                .is_err()
        );
        assert_eq!(game, before);

        // Assaulting an Active Guerrilla holding Cash is refused cleanly without mutating state.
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
        let before_assault = assault_game.clone();
        let rev = assault_game.observe().revision;
        assert!(
            assault_game
                .submit(
                    FACTION,
                    rev,
                    &format!("{rev}:garrison:assault:ec-pinar-la-habana:m26=1")
                )
                .is_err()
        );
        assert_eq!(assault_game, before_assault);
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
