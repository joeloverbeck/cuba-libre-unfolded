//! Government's Assault (R 3.1, 3.2.4): its spaces, payments, removals and Finish. The
//! current card's Sequence of Play gives the box Finish records and the decision it
//! hands over (R 2.3.4–5), and every card offers it.
use super::activation::pick_allocation_ways;
use super::cash::{CashRemoval, CashRemovalStart, LetGoPolicy, RemovedPick};
use super::counts::{ENEMIES, ordered_target_plans};
use super::*;

pub(super) const OPEN: &str = "government:assault";
pub(crate) const FINISH: &str = "end-assault";
pub(crate) const CASH_PREFIX: &str = "assault:";
const BACK: &str = super::actions::BACK_TO_CHOICE;
/// The plan id of the one plan that removes nothing: `assault:<space>:none`.
const NOTHING: &str = "none";
/// The citation of the Limited Construct Back and partial-funding policies that spec
/// #521 extends to Limited Assault.
pub(super) const LIMITED_POLICY: &str = "local policy, #215, #521, #530";

/// Whether `action` answers a pending Assault Cash disposal or Seizure question.
pub(super) fn is_cash_action(action: &str) -> bool {
    cash::is_disposal_action(CASH_PREFIX, action)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PendingAssault {
    pub(super) space: String,
    pub(super) paid: u8,
    detail: AssaultDetail,
    pub(super) removal: CashRemoval,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Assault {
    /// What Government paid in each space it Assaulted and what was removed or closed
    /// there, in the order paid. A space may be selected once (R 3.1), so a paid
    /// space offers no plan. Where the player looks on the map is not recorded (#169).
    pub(super) paid: Vec<AssaultResolution>,
    /// An Assault space whose payment has committed while removed Cash holders' owners
    /// (and then Government for Seizure) answer where the Cash goes (R 3.2.4, 4.5.2).
    #[serde(deserialize_with = "Option::deserialize")]
    pub(super) pending: Option<PendingAssault>,
}

impl Assault {
    pub(super) fn committed(&self) -> bool {
        !self.paid.is_empty() || self.pending.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssaultResolution {
    /// The paid space's id.
    pub space: String,
    pub paid: u8,
    pub returned: u8,
    detail: AssaultDetail,
    /// Dispositions of any Cash held by removed Active Guerrillas in this space (R 3.2.4, 4.5.2).
    pub cash: Vec<CashDisposition>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AssaultDetail {
    space: String,
    removed: Vec<Group>,
    closed: u8,
}

impl AssaultResolution {
    pub(crate) fn space_name(&self) -> &str {
        &self.detail.space
    }

    /// The space and what it paid, such as "Havana · paid 2 Resources": the one wording
    /// of a paid space that its record and Finish Assault's explanation both begin with.
    fn paid_line(&self) -> String {
        format!("{} · paid {}", self.space_name(), resources(self.paid))
    }

    /// The record of this space: its name, what it paid and what was removed or
    /// closed, such as "Havana · paid 2 Resources · closed 1 Casino".
    pub fn summary(&self) -> String {
        format!("{} · {}", self.paid_line(), self.detail.record())
    }

    /// The space as a DONE item, in words where nothing was removed. What closed takes a line
    /// of its own, below what returned to Available.
    pub fn done(&self) -> ResultItem {
        let item = ResultItem::new(self.summary());
        let removed = self.detail.removed.iter();
        let removed = removed.map(|g| Shown::pieces(g.faction, g.kind, g.state, g.count));
        let mut lines = vec![];
        if !self.detail.removed.is_empty() {
            lines.push(PieceLine::new(self.space_name(), removed).say("returned"));
        }
        if self.detail.closed > 0 {
            lines.push(PieceLine::closed(self.space_name(), self.detail.closed));
        }
        match lines.first_mut() {
            Some(first) => first.words.push(format!("paid {}", self.paid)),
            None => return item,
        }
        item.drawn_as(lines)
    }

    /// Any Cash transferred or Seized by this Assault space, as drawn result items.
    pub fn cash_items(&self) -> Vec<ResultItem> {
        self.cash.iter().map(CashDisposition::done).collect()
    }

    /// The space as Finish Assault's explanation states it, with what was removed or
    /// closed and its rule, such as "Havana · paid 2 Resources. Closed 1 Casino in
    /// place (R 1.4.5)".
    fn finished(&self) -> String {
        format!("{}. {}", self.paid_line(), self.detail.effect(true))
    }
}

impl AssaultDetail {
    fn effect(&self, resolved: bool) -> String {
        let mut lines = self
            .removed
            .iter()
            .map(|group| {
                let name = match group.kind {
                    Kind::Guerrilla => plural(group.count, "Active Guerrilla", "Active Guerrillas"),
                    _ => plural(group.count, "Base", "Bases"),
                };
                let verb = if resolved { "Returned" } else { "Return" };
                format!(
                    "{verb} {} {} {name} to Available Forces",
                    group.count,
                    group.faction.name()
                )
            })
            .collect::<Vec<_>>();
        if self.closed > 0 {
            let casinos = plural(self.closed, "Casino", "Casinos");
            let verb = if resolved { "Closed" } else { "Close" };
            lines.push(format!(
                "{verb} {} {casinos} in place (R 1.4.5)",
                self.closed
            ));
        }
        if lines.is_empty() {
            return "No pieces affected".into();
        }
        lines.join(". ")
    }

    /// What a paid space's record says was removed or closed.
    fn record(&self) -> String {
        let returned = self
            .removed
            .iter()
            .map(|group| {
                let name = match group.kind {
                    Kind::Guerrilla => plural(group.count, "Guerrilla", "Guerrillas"),
                    _ => plural(group.count, "Base", "Bases"),
                };
                format!("{} {} {name}", group.count, group.faction.name())
            })
            .collect::<Vec<_>>();
        let mut parts = vec![];
        if !returned.is_empty() {
            parts.push(format!("returned {}", returned.join(", ")));
        }
        if self.closed > 0 {
            parts.push(format!(
                "closed {} {}",
                self.closed,
                plural(self.closed, "Casino", "Casinos")
            ));
        }
        if parts.is_empty() {
            return "removed nothing".into();
        }
        parts.join(", ")
    }
}

struct Target {
    faction: Faction,
    active: u8,
    underground: u8,
    bases: u8,
    closed: u8,
}

impl Target {
    fn in_space(space: &Space, faction: Faction) -> Self {
        let bases = if faction == Faction::Syndicate {
            count(space, faction, Kind::Casino, State::Open)
        } else {
            count(space, faction, Kind::Base, State::Ordinary)
        };
        Self {
            faction,
            active: count(space, faction, Kind::Guerrilla, State::Active),
            underground: count(space, faction, Kind::Guerrilla, State::Underground),
            bases,
            closed: count(space, faction, Kind::Casino, State::Closed),
        }
    }

    fn present(&self) -> bool {
        self.active + self.underground + self.bases + self.closed > 0
    }

    fn available(&self) -> u8 {
        self.active + if self.underground == 0 { self.bases } else { 0 }
    }

    fn protection(&self) -> String {
        let faction = self.faction.name();
        let mut text = format!(
            "{faction}: {} Active, {} Underground",
            self.active, self.underground
        );
        if self.bases > 0 {
            let name = if self.faction == Faction::Syndicate {
                plural(self.bases, "open Casino", "open Casinos")
            } else {
                plural(self.bases, "Base", "Bases")
            };
            text.push_str(&format!(", {} {name}", self.bases));
        }
        if self.underground > 0 {
            text.push_str(
                ". Assault cannot remove its Underground Guerrillas until they are Activated",
            );
            if self.bases > 0 {
                text.push_str(", and they protect their faction's Bases");
            }
        } else if self.bases > 0 && self.active > 0 {
            text.push_str(". Bases are affected after this faction's Guerrillas");
        }
        if self.closed > 0 {
            text.push_str(". Closed Casinos stay closed");
        }
        text.push('.');
        text
    }
}

struct Plan {
    action: String,
    label: String,
    pick: Option<String>,
    picks: Vec<Pick>,
    protection: String,
    detail: AssaultDetail,
}

impl Plan {
    /// Whether the plan removes or closes at least one piece.
    fn effect(&self) -> bool {
        !self.detail.removed.is_empty() || self.detail.closed > 0
    }

    fn cash_held(&self, space: &Space) -> u8 {
        self.picks.iter().map(|pick| pick.cash(space)).sum()
    }
}

/// What Government may do in `space` (#169, #633): every legal ordered subset of
/// targeted enemy factions where each targeted faction's reachable pieces are exhausted
/// to the maximum extent possible before any leftover cube capacity spills over to
/// another targeted faction (R 1.4.1, 3.1, 3.2.4; BGG #1237024, #3555816), then the one
/// plan that removes nothing. A plan targets only factions with a piece Assault can
/// affect there: naming another changes nothing and reads as if it would (the owner's
/// decision in #166's playtest). Each plan says why such a faction's pieces stay.
/// R 3.2.4 lets Government select any space, so the plan that removes nothing is offered
/// in every space; where no other plan exists it is the only one. Every way of removing
/// nothing pays the same cost and changes nothing else, so one plan stands for them all.
fn plans(space: &Space) -> Vec<Plan> {
    let targets: Vec<_> = ENEMIES
        .into_iter()
        .map(|faction| Target::in_space(space, faction))
        .filter(Target::present)
        .collect();
    let (reachable, sheltered): (Vec<_>, Vec<_>) =
        targets.iter().partition(|target| target.available() > 0);
    let sheltered: String = sheltered
        .iter()
        .map(|target| format!(" {}", target.protection()))
        .collect();
    let capacity = capacity(space).0;
    let reachable_counts: Vec<(Faction, u8)> = reachable
        .iter()
        .map(|target| (target.faction, target.available()))
        .collect();
    // R 1.4.1 and 3.1 require exhausting each targeted faction's reachable pieces
    // before leftover capacity spills over to another targeted faction (#633).
    let allocations = ordered_target_plans(&reachable_counts, capacity);
    let factions_of = |allocation: &[(Faction, u8)]| -> Vec<Faction> {
        allocation.iter().map(|&(faction, _)| faction).collect()
    };
    let mut plans: Vec<Plan> = allocations
        .iter()
        .flat_map(|allocation| {
            let subset = factions_of(allocation);
            let competing = allocations
                .iter()
                .filter(|other| factions_of(other) == subset)
                .count()
                > 1;
            let selected: Vec<&Target> = allocation
                .iter()
                .map(|&(faction, _)| {
                    *reachable
                        .iter()
                        .find(|target| target.faction == faction)
                        .expect("reachable target")
                })
                .collect();
            let counts: Vec<u8> = allocation.iter().map(|&(_, count)| count).collect();
            plan_variants(space, &selected, &counts, competing, &sheltered)
        })
        .filter(Plan::effect)
        .collect();
    let why = if targets.is_empty() {
        "No enemy pieces are there.".to_owned()
    } else if plans.is_empty() {
        targets
            .iter()
            .map(Target::protection)
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        format!(
            "This plan targets no faction with a piece Assault can affect here (R 3.1).{sheltered}"
        )
    };
    plans.push(Plan {
        action: format!("assault:{}:{NOTHING}", space.id),
        label: "Removes nothing".into(),
        pick: None,
        picks: vec![],
        protection: why,
        detail: AssaultDetail {
            space: space.name.clone(),
            removed: vec![],
            closed: 0,
        },
    });
    plans
}

fn plan_variants(
    space: &Space,
    targets: &[&Target],
    allocation: &[u8],
    competing: bool,
    sheltered: &str,
) -> Vec<Plan> {
    let mut removed = vec![];
    let mut guerrilla_alloc = vec![];
    let mut closed = 0;
    for (target, &affected) in targets.iter().zip(allocation) {
        let active = target.active.min(affected);
        if active > 0 {
            guerrilla_alloc.push((target.faction, active));
            removed.push(Group {
                faction: target.faction,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: active,
            });
        }
        let bases = affected - active;
        if target.faction == Faction::Syndicate {
            closed = bases;
        } else if bases > 0 {
            removed.push(Group {
                faction: target.faction,
                kind: Kind::Base,
                state: State::Ordinary,
                count: bases,
            });
        }
    }
    let target_names = targets.iter().map(|t| t.faction.name()).collect::<Vec<_>>();
    let mut id = target_names.join("+").to_ascii_lowercase();
    let mut label = format!("Target {}", target_names.join(" + "));
    if competing {
        let counts: Vec<_> = allocation.iter().map(u8::to_string).collect();
        id = format!("{id}:{}", counts.join("-"));
        label = format!("{label} · {}", counts.join(" / "));
    }
    let mut protection = targets
        .iter()
        .map(|t| t.protection())
        .collect::<Vec<_>>()
        .join(" ");
    protection.push_str(sheltered);
    let detail = AssaultDetail {
        space: space.name.clone(),
        removed,
        closed,
    };
    let ways = if guerrilla_alloc.is_empty() {
        vec![super::activation::PickedAllocation {
            suffix: String::new(),
            pick: None,
            picks: vec![],
        }]
    } else {
        pick_allocation_ways(space, State::Active, &guerrilla_alloc)
    };
    ways.into_iter()
        .map(|way| Plan {
            action: format!("assault:{}:{id}{}", space.id, way.suffix),
            label: label.clone(),
            pick: way.pick,
            picks: way.picks,
            protection: protection.clone(),
            detail: detail.clone(),
        })
        .collect()
}

fn capacity(space: &Space) -> (u8, String) {
    let troops = count(space, Faction::Government, Kind::Troops, State::Ordinary);
    let police = count(space, Faction::Government, Kind::Police, State::Ordinary);
    let (limit, arithmetic) = match space.terrain {
        Terrain::City => (
            troops + police,
            format!(
                "{troops} Troops + {police} Police = {} in a City",
                troops + police
            ),
        ),
        Terrain::EconomicCenter => (
            troops + police,
            format!(
                "{troops} Troops + {police} Police = {} in an Economic Center",
                troops + police
            ),
        ),
        Terrain::Mountain => (
            troops / 2,
            format!(
                "{troops} Troops ÷ 2 = {} in Mountain (round down). {police} Police do not count",
                troops / 2
            ),
        ),
        terrain => {
            let name = if terrain == Terrain::Forest {
                "Forest"
            } else {
                "Grassland"
            };
            (
                troops,
                format!("{troops} Troops = {troops} in {name}. {police} Police do not count"),
            )
        }
    };
    (limit, format!("{arithmetic} (R 3.2.4)."))
}

/// Why Assault would remove or close nothing in `space`, as one line of the space's
/// tag (#170), or `None` where some plan would affect a piece. In order: no enemy
/// piece to target; no cube that counts (R 3.2.4: Troops; Police only in a City or
/// EC; in Mountain 1 piece for every 2 Troops); no piece the cubes can reach (an
/// Underground Guerrilla survives and keeps its faction's Bases, "Bases last", and a
/// closed Casino stays closed, R 1.4.5). The words are shortened from the plan's
/// explanation to fit one line of the tag.
fn removes_nothing(space: &Space) -> Option<String> {
    let targets: Vec<_> = ENEMIES
        .into_iter()
        .map(|faction| Target::in_space(space, faction))
        .filter(Target::present)
        .collect();
    if targets.is_empty() {
        return Some("No enemy pieces (R 3.2.4)".into());
    }
    if capacity(space).0 == 0 {
        let troops = count(space, Faction::Government, Kind::Troops, State::Ordinary);
        let police = count(space, Faction::Government, Kind::Police, State::Ordinary);
        return Some(
            match space.terrain {
                Terrain::City | Terrain::EconomicCenter => "No Troops or Police (R 3.2.4)",
                Terrain::Mountain if troops == 1 => "1 Troop: Mountain needs 2",
                _ if police > 0 => "Police count only in Cities, ECs",
                _ => "No Troops (R 3.2.4)",
            }
            .into(),
        );
    }
    if targets.iter().any(|t| t.available() > 0) {
        return None;
    }
    Some(
        if targets.iter().any(|t| t.underground > 0 && t.bases > 0) {
            "No Active Guerrilla · Bases last"
        } else if targets.iter().all(|t| t.underground == 0) {
            "Casinos stay closed (R 1.4.5)"
        } else {
            "No Active Guerrilla (R 3.2.4)"
        }
        .into(),
    )
}

fn plural<'a>(count: u8, one: &'a str, many: &'a str) -> &'a str {
    if count == 1 { one } else { many }
}

/// The most characters a description takes in the tag's line. Without an emblem words
/// run wider than the reason lines (`art/atlas/STATUS.md`, "The open decision's line"),
/// so the limit is lower than theirs.
const OUTCOME_CHARS: usize = 31;

/// What the most effective Assault in `space` would do (R 3.2.4, 1.4.5), as the space
/// tag's line: the plan that affects the most pieces, or "up to" that many where several
/// do, as when more than one ordered targeting choice reaches that total. Where those
/// plans differ in what they affect, or the words would not fit the line, it gives the
/// number of pieces alone.
fn best_outcome(space: &Space) -> String {
    let outcome = |plan: &Plan| {
        let of = |kind| -> u8 {
            plan.detail
                .removed
                .iter()
                .filter(|group| group.kind == kind)
                .map(|group| group.count)
                .sum()
        };
        (of(Kind::Guerrilla), of(Kind::Base), plan.detail.closed)
    };
    let total = |(guerrillas, bases, casinos): (u8, u8, u8)| guerrillas + bases + casinos;
    // Deduplicate sibling Cash-holder picks (`:holders:...`) so picking bare vs holder of the
    // same targeting plan does not add "up to " to the space tag's best outcome.
    let mut seen_base: Vec<String> = vec![];
    let all: Vec<_> = plans(space)
        .iter()
        .filter(|plan| {
            let base = plan
                .action
                .split(":holders:")
                .next()
                .unwrap_or(&plan.action);
            if seen_base.iter().any(|seen| seen == base) {
                false
            } else {
                seen_base.push(base.to_owned());
                true
            }
        })
        .map(outcome)
        .collect();
    let most = all.iter().map(|one| total(*one)).max().unwrap_or_default();
    let best: Vec<_> = all.into_iter().filter(|one| total(*one) == most).collect();
    let up_to = if best.len() > 1 { "up to " } else { "" };
    let first = best[0];
    let guerrillas = format!("{} {}", first.0, plural(first.0, "Guerrilla", "Guerrillas"));
    let bases = format!("{} {}", first.1, plural(first.1, "Base", "Bases"));
    let described = match first {
        _ if best.iter().any(|other| *other != first) => None,
        (_, 0, 0) => Some(format!("Can remove {up_to}{guerrillas}")),
        (0, _, 0) => Some(format!("Can remove {up_to}{bases}")),
        (0, 0, n) => Some(format!(
            "Can close {up_to}{n} {}",
            plural(n, "Casino", "Casinos")
        )),
        (_, _, 0) => Some(format!("Can remove {up_to}{guerrillas}, {bases}")),
        _ => None,
    };
    described
        .filter(|line| line.chars().count() <= OUTCOME_CHARS)
        .unwrap_or_else(|| {
            format!(
                "Can affect {up_to}{most} {}",
                plural(most, "piece", "pieces")
            )
        })
}

fn payment_action(action: &str) -> Option<&str> {
    let (space, _) = action.strip_prefix("assault:")?.split_once(':')?;
    if matches!(space, "cash" | "seize") {
        return None;
    }
    Some(space)
}

impl Game {
    /// What each paid space paid and what was removed or closed there, in the order paid.
    pub(super) fn assault_paid(&self) -> Vec<AssaultResolution> {
        self.operations
            .latest(|steps| match steps {
                Steps::Assault(assault) => Some(assault.paid.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Why `space` is in its map state while the Assault is open (#170), from the
    /// plans offered there (`here`): what a paid space paid (R 3.1), what would open a
    /// space Government cannot pay for now, that nothing can pay for a space where a plan
    /// would act (unpayable), or why Assault would remove nothing there.
    /// A space where a supported plan affects a piece says what its best plan does.
    pub(super) fn assault_reason(&self, space: &Space, here: &[&Choice]) -> Option<String> {
        let assault = self.operations.assault()?;
        if let Some(paid) = assault.paid.iter().find(|paid| paid.space == space.id) {
            return Some(format!("Assaulted · paid {}", resources(paid.paid)));
        }
        if !assault.paid.is_empty() && self.operations.limited() {
            return Some("One space paid · Finish Assault".into());
        }
        let effective: Vec<_> = here
            .iter()
            .filter(|c| c.site.as_ref().is_some_and(|site| site.effect))
            .collect();
        if effective.iter().any(|c| c.supported) {
            return Some(best_outcome(space));
        }
        if let Some(blocked) = effective.iter().find(|c| !c.remedies.is_empty()) {
            return Some(remedy_line(&blocked.remedies));
        }
        if !effective.is_empty() {
            return Some(format!(
                "Government cannot pay {}",
                resources(self.coin_cost())
            ));
        }
        removes_nothing(space)
    }

    /// What the preview of paying for `action` states besides its computed changes, or
    /// `None` when `action` pays for no Assault plan: the capacity arithmetic, whom the
    /// plan can affect, and what it removes or closes. `self` is the match before the
    /// payment and `after` the copy it was applied to.
    pub(super) fn assault_preview(&self, after: &Game, action: &str) -> Option<AssaultPreview> {
        let space =
            payment_action(action).and_then(|id| self.spaces.iter().find(|s| s.id == id))?;
        let plan = plans(space)
            .into_iter()
            .find(|plan| plan.action == action)?;
        let _ = after.operations.assault()?;
        Some(AssaultPreview {
            arithmetic: capacity(space).1,
            affects: plan.protection,
            effect: format!("R 3.2.4: {}.", plan.detail.effect(false)),
        })
    }

    /// The facts an Assault payment's preview states besides [`Self::assault_preview`]:
    /// whether Government could then pay for another space, and when it could not,
    /// whether a Resource transfer could fund one (R 6.3.1).
    pub(super) fn assault_preview_notes(after: &Game) -> Vec<String> {
        let mut notes = vec![];
        let Some(assault) = after.operations.assault() else {
            return notes;
        };
        let balance = after.resources[Faction::Government.index()];
        let cost = after.coin_cost();
        let paid_count = assault.paid.len() + usize::from(assault.pending.is_some());
        if balance < cost && paid_count < after.spaces.len() {
            let rest = if after.balance_after_transfers(Faction::Government) >= cost {
                "another space would need a Resource transfer first"
            } else {
                "it could not pay for another space"
            };
            notes.push(format!(
                "Government would have {}: {rest} (R 6.3.1).",
                resources(balance)
            ));
        }
        notes
    }

    /// Whether Government's Assault is open: chosen and not yet finished.
    pub(super) fn assault_open(&self) -> bool {
        self.operations.assault().is_some()
    }

    pub(super) fn assault_cash_removal(&self) -> Option<&CashRemoval> {
        self.operations
            .assault()?
            .pending
            .as_ref()
            .map(|pending| &pending.removal)
    }

    pub(crate) fn resolving_assault_cash(&self) -> bool {
        self.assault_cash_removal().is_some()
    }

    /// Whether the open Assault still owes a paid space: a Limited Assault its one
    /// space (R 2.3.5), an ordinary Assault at least one, since executing nothing in any
    /// space is no Operation (R 2.3.4, 3.1, 4.1; #563).
    pub(super) fn assault_payment_owed(&self) -> bool {
        self.operations
            .assault()
            .is_some_and(|assault| assault.paid.is_empty() && assault.pending.is_none())
    }

    /// The local policy an open Assault's Back and removal wait cite.
    fn assault_policy(&self) -> &'static str {
        if self.operations.limited() {
            LIMITED_POLICY
        } else {
            ORDINARY_POLICY
        }
    }

    pub(super) fn assault_opening(&self) -> Choice {
        let alliance = self.alliance;
        let balance = self.resources[Faction::Government.index()];
        let cost = self.coin_cost();
        let cost_line = format!(
            "{} US Alliance: {} per space (R 6.3.1). Government has {}",
            alliance.name(),
            resources(cost),
            resources(balance)
        );
        let limited = self.sequence.next_is_limited();
        let affordability = match (limited, balance >= cost) {
            (false, true) => {
                ". Choose each space on the map; its popover shows the plans before paying."
            }
            (false, false) => " and needs a Resource transfer to pay for a space.",
            (true, true) => {
                ". Choose one space on the map (R 2.3.5); its popover shows the plans before paying."
            }
            (true, false) => " and needs a Resource transfer to pay for its one space (R 2.3.5).",
        };
        self.government_opening(
            Steps::Assault(Assault::default()),
            OPEN,
            ["R 3.2.4", "R 2.3.5, 3.2.4"],
            limited,
            format!("{cost_line}{affordability}"),
            LIMITED_POLICY,
        )
    }

    /// The open Assault's decisions. Once it is finished, the current card's Sequence of
    /// Play offers the next faction's responses.
    pub(super) fn assault_choices(&self) -> Vec<Choice> {
        if let Some(removal) = self.assault_cash_removal() {
            return removal.choices(
                self,
                CASH_PREFIX,
                "R 3.2.4, 4.5.2",
                CashQuestionAction::Assault,
            );
        }
        if let Some(choices) = self.transfer_choices() {
            return choices;
        }
        if self.removal.is_some() {
            return self.removal_menu();
        }
        let mut choices = self.assault_plans();
        choices.extend(self.assault_steps());
        choices
    }

    /// The plans of every space not yet paid, in the map's space order (#169). Each
    /// states its space and whether it removes or closes a piece. A plan is supported
    /// when Government can pay the space's cost; otherwise it gives that reason and,
    /// while the other factions could give Government enough to pay it, names the
    /// Resource transfer that would open it, as a Terror target does.
    fn assault_plans(&self) -> Vec<Choice> {
        let assault = self.operations.assault().expect("Assault is open");
        // A Limited Assault pays in just one space (R 2.3.5).
        if !assault.paid.is_empty() && self.operations.limited() {
            return vec![];
        }
        let balance = self.resources[Faction::Government.index()];
        let cost = self.coin_cost();
        let funded = balance >= cost;
        let transfer_helps = !funded && self.balance_after_transfers(Faction::Government) >= cost;
        self.spaces
            .iter()
            .filter(|space| assault.paid.iter().all(|paid| paid.space != space.id))
            .flat_map(|space| {
                let arithmetic = capacity(space).1;
                plans(space).into_iter().map(move |plan| {
                    let effect = plan.detail.effect(false);
                    let has_cash = plan.cash_held(space) > 0;
                    let cash_note = if has_cash { cash::SEIZE_CASH_NOTE } else { "" };
                    let explanation = if funded {
                        format!(
                            "{arithmetic} {} Government pays {} ({balance} → {}). {effect}.{cash_note}",
                            plan.protection,
                            resources(cost),
                            balance - cost
                        )
                    } else {
                        format!(
                            "Government has {} and cannot pay {} (R 6.3.1). {arithmetic} {} {effect}.{cash_note}",
                            resources(balance),
                            resources(cost),
                            plan.protection
                        )
                    };
                    let rule = if has_cash {
                        "R 3.1, 3.2.4, 4.5.2, 6.3.1"
                    } else {
                        "R 3.1, 3.2.4, 6.3.1"
                    };
                    let mut choice = self
                        .offer(&plan.action, plan.label.as_str(), funded, rule, explanation)
                        .picking(plan.pick.as_deref())
                        .at(&space.id, plan.effect())
                        .stopped_by_cost(!funded && !transfer_helps);
                    if transfer_helps {
                        choice.needs_transfer();
                    }
                    choice
                })
            })
            .collect()
    }

    /// The steps that select no space: the ending, a Resource transfer and voluntary removal.
    fn assault_steps(&self) -> Vec<Choice> {
        let assault = self.operations.assault().expect("Assault is open");
        let balance = self.resources[Faction::Government.index()];
        // A Limited Assault is an Operation in just one space, and an ordinary one has
        // executed no Operation until it has executed a space, so neither can finish
        // without a paid space (R 2.3.4–5, 3.1, 4.1; #530, #563).
        let limited = self.operations.limited();
        let owed = self.assault_payment_owed();
        let policy = self.assault_policy();
        let result = if owed && limited {
            "Pay for one space on the map before finishing Limited Assault (R 2.3.5).".to_owned()
        } else if owed {
            format!("Pay for a space on the map before finishing Assault ({NEEDS_A_SPACE_SOURCE}).")
        } else {
            let mut parts: Vec<String> = assault
                .paid
                .iter()
                .map(AssaultResolution::finished)
                .collect();
            parts.extend(self.government_activity_summary());
            format!(
                "{}. Government has {} left.",
                parts.join(". "),
                resources(balance),
            )
        };
        let finishing = self.finishing();
        let handoff = finishing.to_record();
        let mut finish = self
            .offer(
                FINISH,
                "Finish Assault",
                !owed,
                if owed && !limited {
                    NEEDS_A_SPACE_RULE
                } else {
                    finishing.box_taken.rule()
                },
                format!("{result} {handoff}"),
            )
            .refused_as(Refusal::PayFirst);
        let cost = self.coin_cost();
        let fundable = self.balance_after_transfers(Faction::Government) >= cost;
        if owed && (balance >= cost || fundable) {
            finish.remedies.push("Pay for one space".to_owned());
        }
        // Removing pieces commits the Assault, so before its first committed effect it
        // waits until Government can pay for the space it owes.
        let unpaid = owed && balance < cost;
        let mut remove = self.offer(
            "remove",
            "Remove own pieces",
            !unpaid,
            "R 1.4.1",
            if unpaid {
                Said::words(if limited {
                    format!(
                        "Limited Assault needs {} for its one space before Government removes pieces ({policy}).",
                        resources(cost)
                    )
                } else {
                    format!(
                        "Assault needs {} for a space before Government removes pieces ({policy}).",
                        resources(cost)
                    )
                })
            } else {
                Said::words("Choose Government pieces on the map to return to Available Forces.")
                    .cites()
                    .then("Assault uses the remaining cubes.")
            },
        )
        .refused_as(Refusal::Rules);
        if unpaid && fundable {
            remove.needs_transfer();
        }
        let mut steps = vec![finish];
        if let Some(transport) = self.transport_offer(limited, !owed) {
            steps.push(transport);
        }
        steps.extend(self.air_strike_offer());
        steps.extend(self.reprisal_offer());
        steps.push(self.offer(
            "transfer",
            "Resource transfer",
            true,
            TRANSFER_RULE,
            Said::words("Government may give Resources or ask another faction for Resources. The giver decides how much to transfer.").cites(),
        ));
        steps.push(remove);
        if self.operation_may_go_back() {
            steps.push(self.assault_back_choice());
        }
        steps
    }

    /// Leaving an Assault before its first committed effect (local policy, extended from
    /// Limited Construct, and to ordinary Assault by #563). Offered to Government also
    /// while its request awaits the giver, which it withdraws.
    pub(super) fn assault_back_choice(&self) -> Choice {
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
            format!("Leave before the first Operation effect.{withdrawal} {TRANSFERS_STAND} Government may choose {options} ({policy})."),
        );
        choice.owner = Faction::Government;
        choice
    }

    pub(crate) fn assault_payment_space(action: &str) -> Option<&str> {
        payment_action(action)
    }

    pub(super) fn apply_assault(&mut self, action: &str) -> Result<(), String> {
        if self.resolving_assault_cash() {
            return self.apply_assault_cash(action);
        }
        match action {
            OPEN => {
                self.begin_operation(Steps::Assault(Assault::default()));
            }
            FINISH => {
                self.finish_operation();
            }
            // Back is offered only before the first Operation effect, so no space was
            // paid and no piece was removed; it withdraws a pending request, and
            // transfers already made stay (R 1.5.1; local policy, #530).
            BACK => self.leave_operation(),
            _ if self.transfer.is_some()
                || self.removal.is_some()
                || matches!(action, "transfer" | "remove") =>
            {
                return self.execute(action);
            }
            _ => self.resolve_assault(action)?,
        }
        Ok(())
    }

    fn resolve_assault(&mut self, action: &str) -> Result<(), String> {
        let id = payment_action(action).ok_or("Unsupported Assault decision.")?;
        let index = self
            .spaces
            .iter()
            .position(|space| space.id == id)
            .ok_or("Unknown Assault space.")?;
        let plan = plans(&self.spaces[index])
            .into_iter()
            .find(|plan| plan.action == action)
            .ok_or("Unknown Assault targets.")?;
        let paid = self.alliance.coin_cost();
        self.operations.pay(paid, &mut self.resources);
        let removed_picks: Vec<RemovedPick> =
            plan.picks.iter().map(RemovedPick::from_pick).collect();
        match CashRemoval::start(&self.spaces[index], LetGoPolicy::Seize, removed_picks) {
            CashRemovalStart::NoCash => {
                self.finish_assault_space(index, paid, plan.detail, &plan.picks, None)?;
            }
            CashRemovalStart::Immediate(removal) => {
                self.finish_assault_space(index, paid, plan.detail, &plan.picks, Some(&removal))?;
            }
            CashRemovalStart::Pending(removal) => {
                let assault = self.operations.assault_mut().expect("Assault is open");
                assault.pending = Some(PendingAssault {
                    space: id.to_owned(),
                    paid,
                    detail: plan.detail,
                    removal,
                });
            }
        }
        Ok(())
    }

    fn apply_assault_cash(&mut self, action: &str) -> Result<(), String> {
        let mut pending = self
            .operations
            .assault()
            .and_then(|assault| assault.pending.clone())
            .ok_or("No Assault Cash question is open.")?;
        let index = self
            .spaces
            .iter()
            .position(|space| space.id == pending.space)
            .ok_or("Unknown Assault space.")?;
        pending
            .removal
            .apply(&self.spaces[index], CASH_PREFIX, action)?;
        if pending.removal.is_ready() {
            let picks: Vec<Pick> = pending
                .removal
                .picks
                .iter()
                .map(RemovedPick::as_pick)
                .collect();
            self.finish_assault_space(
                index,
                pending.paid,
                pending.detail,
                &picks,
                Some(&pending.removal),
            )?;
        } else {
            self.operations.assault_mut().unwrap().pending = Some(pending);
        }
        Ok(())
    }

    fn finish_assault_space(
        &mut self,
        index: usize,
        paid: u8,
        detail: AssaultDetail,
        picks: &[Pick],
        removal: Option<&CashRemoval>,
    ) -> Result<(), String> {
        let space_id = self.spaces[index].id.clone();
        let cash = match removal {
            Some(removal) => removal.commit(&mut self.spaces[index]),
            None => {
                for pick in picks {
                    self.spaces[index]
                        .take(pick)
                        .ok_or("Expected Assault Guerrilla is missing.")?;
                }
                vec![]
            }
        };
        for returned in &detail.removed {
            if returned.kind != Kind::Guerrilla {
                rally::adjust(
                    &mut self.spaces[index].pieces,
                    returned.faction,
                    returned.kind,
                    returned.state,
                    -i16::from(returned.count),
                )?;
            }
            let avail_state = match returned.kind {
                Kind::Guerrilla => State::Underground,
                _ => State::Ordinary,
            };
            rally::adjust(
                &mut self.available,
                returned.faction,
                returned.kind,
                avail_state,
                i16::from(returned.count),
            )?;
        }
        if detail.closed > 0 {
            self.spaces[index]
                .close_casinos(detail.closed)
                .expect("A checked Assault Casino target");
        }
        self.spaces[index].pieces.retain(|p| p.count > 0);
        let assault = self.operations.assault_mut().expect("Assault is open");
        assault.pending = None;
        assault.paid.push(AssaultResolution {
            space: space_id,
            paid,
            returned: detail.removed.iter().map(|group| group.count).sum(),
            detail,
            cash,
        });
        Ok(())
    }

    /// `ON COMMIT` Cash items when an Assault space finishes (used by `results.rs`).
    pub(super) fn assault_cash_commit_items(&self, after: &Game) -> Vec<ResultItem> {
        let before_len = self.assault_paid().len();
        let after_paid = after.assault_paid();
        if after_paid.len() <= before_len {
            return vec![];
        }
        after_paid[before_len..]
            .iter()
            .flat_map(AssaultResolution::cash_items)
            .collect()
    }
}

/// A next decision's options as what its faction may do: "Pass or choose a Limited
/// Operation".
fn may(options: &[String]) -> String {
    options
        .iter()
        .map(|option| match option.as_str() {
            "Pass" => option.clone(),
            _ if option.starts_with(['A', 'E', 'I', 'O', 'U']) => format!("choose an {option}"),
            _ => format!("choose a {option}"),
        })
        .collect::<Vec<_>>()
        .join(" or ")
}

fn count(space: &Space, faction: Faction, kind: Kind, state: State) -> u8 {
    space
        .pieces
        .iter()
        .find(|p| p.faction == faction && p.kind == kind && p.state == state)
        .map_or(0, |p| p.count)
}

impl Game {
    /// What an Assault step's preview states besides its computed changes, on any card:
    /// a payment's shortfall, the box its Finish records and the 2nd Eligible decision
    /// it hands over (R 2.3.4–5), and a removal before Assault (R 1.4.1). `None` for
    /// another step.
    pub(super) fn assault_notes(&self, after: &Game, action: &str) -> Option<Vec<String>> {
        if Self::assault_payment_space(action).is_some() {
            return Some(Self::assault_preview_notes(after));
        }
        if action == FINISH {
            let done = after.finished_by(Faction::Government);
            let records = done.box_taken.records();
            return Some(vec![match done.next {
                Some(next) => format!(
                    "{records}. {} may {} as {} (R 2.3.4–5).",
                    next.faction.name(),
                    may(&next.options),
                    next.role
                ),
                None => format!("{records} ({}).", done.box_taken.rule()),
            }]);
        }
        (self.assault_open() && action.starts_with("remove:"))
            .then(|| vec!["R 1.4.1: after Done, Assault uses the remaining cubes.".into()])
    }

    /// The rule notes under Finish Assault's ON COMMIT list: what is left, then the
    /// decision it hands over (R 2.3.4). Finish follows a paid space (#563).
    pub(super) fn assault_rule_notes(&self, preview: &Preview) -> Vec<String> {
        let mut notes = vec![format!(
            "Government has {} left.",
            resources(self.resources[Faction::Government.index()])
        )];
        if let Some(next) = &preview.next {
            notes.push(format!(
                "{} then has {} as {} (R 2.3.4).",
                next.faction.name(),
                next.options.join(" or "),
                next.role
            ));
        }
        notes
    }
}

#[cfg(test)]
mod reason_tests {
    use super::*;

    /// The most characters a space tag's line has held. Every wording measured at most
    /// 232 of the line's 248 reference pixels in Lato Regular at 17 (`art/atlas/STATUS.md`,
    /// "The open decision's line"); this keeps a longer wording from slipping in unmeasured.
    const REASON_CHARS: usize = 33;

    fn space(terrain: Terrain, pieces: &[(Faction, Kind, State, u8)]) -> Space {
        Space {
            id: "probe".into(),
            name: "Probe".into(),
            terrain,
            population: 1,
            economy: 0,
            support: 0,
            cash: vec![],
            pieces: pieces
                .iter()
                .map(|&(faction, kind, state, count)| Group {
                    faction,
                    kind,
                    state,
                    count,
                })
                .collect(),
            terror: 0,
            sabotage: false,
        }
    }

    const TROOPS: (Faction, Kind, State) = (Faction::Government, Kind::Troops, State::Ordinary);
    const POLICE: (Faction, Kind, State) = (Faction::Government, Kind::Police, State::Ordinary);

    fn with(group: (Faction, Kind, State), count: u8) -> (Faction, Kind, State, u8) {
        (group.0, group.1, group.2, count)
    }

    /// R 1.4.1, 3.1, 3.2.4 worked by hand: Grassland, 2 Troops = capacity 2. 26July has 3
    /// Active Guerrillas and Directorio 2. Targeting either faction exhausts all 2 capacity,
    /// so no multi-faction spillover plan exists (never a 1-1 split or 0-count duplicate).
    /// Syndicate's Underground Guerrilla shelters it and its Casino, so no plan targets it
    /// and every plan says why its pieces stay.
    #[test]
    fn plans_exhaust_each_targeted_faction_before_spillover() {
        let active = |faction, count| (faction, Kind::Guerrilla, State::Active, count);
        let probe = space(
            Terrain::Grassland,
            &[
                with(TROOPS, 2),
                active(Faction::M26, 3),
                active(Faction::Directorio, 2),
                (Faction::Syndicate, Kind::Guerrilla, State::Underground, 1),
                (Faction::Syndicate, Kind::Casino, State::Open, 1),
            ],
        );
        let offered = plans(&probe);
        assert_eq!(
            offered
                .iter()
                .map(|p| p.action.as_str())
                .collect::<Vec<_>>(),
            [
                "assault:probe:26july",
                "assault:probe:directorio",
                "assault:probe:none",
            ]
        );
        for plan in &offered {
            assert!(
                plan.protection.ends_with(
                    "Syndicate: 0 Active, 1 Underground, 1 open Casino. Assault cannot remove its Underground Guerrillas until they are Activated, and they protect their faction's Bases."
                ),
                "{}",
                plan.protection
            );
            assert_eq!(plan.effect(), plan.action != "assault:probe:none");
            assert_eq!(plan.detail.closed, 0);
        }
    }

    /// Living Rules §§1.4.1, 1.4.5, 3.1, 3.2.4 and BGG #3555816 / #1237024 worked by hand:
    /// ordered exhaust-one-faction-first targeting across 2-faction mutual spillover,
    /// exact/excess capacity deduplication, asymmetric spillover, reachable Bases and open
    /// Casinos, and 3-faction spillover (single and competing).
    #[test]
    fn plans_enforce_exhaust_one_faction_first_across_spillover_bases_and_three_factions() {
        let active = |faction, count| (faction, Kind::Guerrilla, State::Active, count);
        let base = |faction, count| (faction, Kind::Base, State::Ordinary, count);
        let casino = |count| (Faction::Syndicate, Kind::Casino, State::Open, count);

        // BGG #3555816: 4 Troops vs 3 M26 + 3 Directorio -> 3, 3, 3-1, 1-3, none; never 2-2.
        let bgg = space(
            Terrain::Grassland,
            &[
                with(TROOPS, 4),
                active(Faction::M26, 3),
                active(Faction::Directorio, 3),
            ],
        );
        let bgg_plans = plans(&bgg);
        assert_eq!(
            bgg_plans
                .iter()
                .map(|p| (p.action.as_str(), p.label.as_str()))
                .collect::<Vec<_>>(),
            [
                ("assault:probe:26july", "Target 26July"),
                ("assault:probe:directorio", "Target Directorio"),
                (
                    "assault:probe:26july+directorio:3-1",
                    "Target 26July + Directorio · 3 / 1"
                ),
                (
                    "assault:probe:26july+directorio:1-3",
                    "Target 26July + Directorio · 1 / 3"
                ),
                ("assault:probe:none", "Removes nothing"),
            ]
        );

        // Exact capacity (cap == sum) and excess capacity (cap > sum): 4 or 6 Troops vs
        // 2 M26 + 2 Directorio -> single deduplicated pair removing 2 + 2.
        for troops in [4, 6] {
            let sufficient = space(
                Terrain::Grassland,
                &[
                    with(TROOPS, troops),
                    active(Faction::M26, 2),
                    active(Faction::Directorio, 2),
                ],
            );
            let sufficient_plans = plans(&sufficient);
            assert_eq!(
                sufficient_plans
                    .iter()
                    .map(|p| p.action.as_str())
                    .collect::<Vec<_>>(),
                [
                    "assault:probe:26july",
                    "assault:probe:directorio",
                    "assault:probe:26july+directorio",
                    "assault:probe:none",
                ]
            );
            assert_eq!(
                sufficient_plans[2].detail.removed,
                vec![
                    Group {
                        faction: Faction::M26,
                        kind: Kind::Guerrilla,
                        state: State::Active,
                        count: 2,
                    },
                    Group {
                        faction: Faction::Directorio,
                        kind: Kind::Guerrilla,
                        state: State::Active,
                        count: 2,
                    },
                ]
            );
        }

        // Asymmetric spillover: 3 Troops vs 1 M26 + 3 Directorio -> only M26->DR spills over,
        // so the single 2-faction allocation (1 M26 + 2 DR) needs no count suffix.
        let asymmetric = space(
            Terrain::Grassland,
            &[
                with(TROOPS, 3),
                active(Faction::M26, 1),
                active(Faction::Directorio, 3),
            ],
        );
        let asym_plans = plans(&asymmetric);
        assert_eq!(
            asym_plans
                .iter()
                .map(|p| (p.action.as_str(), p.label.as_str()))
                .collect::<Vec<_>>(),
            [
                ("assault:probe:26july", "Target 26July"),
                ("assault:probe:directorio", "Target Directorio"),
                (
                    "assault:probe:26july+directorio",
                    "Target 26July + Directorio"
                ),
                ("assault:probe:none", "Removes nothing"),
            ]
        );
        assert_eq!(
            asym_plans[2].detail.removed,
            vec![
                Group {
                    faction: Faction::M26,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 1,
                },
                Group {
                    faction: Faction::Directorio,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 2,
                },
            ]
        );

        // Reachable Base spillover: 3 Troops vs M26 (1 Active + 1 Base, 0 Underground -> 2)
        // and Directorio (2 Active). Targeting M26 first removes BOTH M26's Active Guerrilla
        // and its Base before spilling 1 to Directorio; targeting Directorio first removes 2
        // Directorio and 1 M26 Active Guerrilla (leaving M26's Base intact).
        let base_spill = space(
            Terrain::Grassland,
            &[
                with(TROOPS, 3),
                active(Faction::M26, 1),
                base(Faction::M26, 1),
                active(Faction::Directorio, 2),
            ],
        );
        let base_plans = plans(&base_spill);
        assert_eq!(
            base_plans
                .iter()
                .map(|p| p.action.as_str())
                .collect::<Vec<_>>(),
            [
                "assault:probe:26july",
                "assault:probe:directorio",
                "assault:probe:26july+directorio:2-1",
                "assault:probe:26july+directorio:1-2",
                "assault:probe:none",
            ]
        );
        assert_eq!(
            base_plans[2].detail.removed,
            vec![
                Group {
                    faction: Faction::M26,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 1,
                },
                Group {
                    faction: Faction::M26,
                    kind: Kind::Base,
                    state: State::Ordinary,
                    count: 1,
                },
                Group {
                    faction: Faction::Directorio,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 1,
                },
            ]
        );
        assert_eq!(
            base_plans[3].detail.removed,
            vec![
                Group {
                    faction: Faction::M26,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 1,
                },
                Group {
                    faction: Faction::Directorio,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 2,
                },
            ]
        );

        // Reachable open Casino spillover: 3 Troops vs Directorio (2 Active) and Syndicate
        // (1 Active + 1 open Casino, 0 Underground -> 2). Targeting Syndicate first removes its
        // Active Guerrilla and closes its open Casino before spilling 1 to Directorio.
        let casino_spill = space(
            Terrain::City,
            &[
                with(TROOPS, 3),
                active(Faction::Directorio, 2),
                active(Faction::Syndicate, 1),
                casino(1),
            ],
        );
        let casino_plans = plans(&casino_spill);
        assert_eq!(
            casino_plans
                .iter()
                .map(|p| (p.action.as_str(), p.detail.closed))
                .collect::<Vec<_>>(),
            [
                ("assault:probe:directorio", 0),
                ("assault:probe:syndicate", 1),
                ("assault:probe:directorio+syndicate:2-1", 0),
                ("assault:probe:directorio+syndicate:1-2", 1),
                ("assault:probe:none", 0),
            ]
        );

        // Mixed active + underground + Base / open Casino with spillover: the Underground
        // Guerrilla shelters that faction's Base or open Casino ("Bases last"), capping its
        // reachable pool at its Active Guerrillas so spillover leaves the sheltered Base/Casino
        // untouched.
        let sheltered_base = space(
            Terrain::Grassland,
            &[
                with(TROOPS, 3),
                active(Faction::M26, 1),
                (Faction::M26, Kind::Guerrilla, State::Underground, 1),
                base(Faction::M26, 1),
                active(Faction::Directorio, 2),
            ],
        );
        let sheltered_base_plans = plans(&sheltered_base);
        assert_eq!(
            sheltered_base_plans
                .iter()
                .map(|p| p.action.as_str())
                .collect::<Vec<_>>(),
            [
                "assault:probe:26july",
                "assault:probe:directorio",
                "assault:probe:26july+directorio",
                "assault:probe:none",
            ]
        );
        assert_eq!(
            sheltered_base_plans[2].detail.removed,
            vec![
                Group {
                    faction: Faction::M26,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 1,
                },
                Group {
                    faction: Faction::Directorio,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 2,
                },
            ]
        );
        let sheltered_casino = space(
            Terrain::City,
            &[
                with(TROOPS, 3),
                active(Faction::Directorio, 2),
                active(Faction::Syndicate, 1),
                (Faction::Syndicate, Kind::Guerrilla, State::Underground, 1),
                casino(1),
            ],
        );
        let sheltered_casino_plans = plans(&sheltered_casino);
        assert_eq!(
            sheltered_casino_plans
                .iter()
                .map(|p| (p.action.as_str(), p.detail.closed))
                .collect::<Vec<_>>(),
            [
                ("assault:probe:directorio", 0),
                ("assault:probe:syndicate", 0),
                ("assault:probe:directorio+syndicate", 0),
                ("assault:probe:none", 0),
            ]
        );

        // Three reachable enemy factions, single 3-faction spillover: 5 Troops vs 2 M26 + 2 DR
        // + 3 Syndicate -> 2/2/1 is the only 3-faction plan (no count suffix); 2-1-2 and 1-2-2
        // are absent.
        let three_single = space(
            Terrain::Grassland,
            &[
                with(TROOPS, 5),
                active(Faction::M26, 2),
                active(Faction::Directorio, 2),
                active(Faction::Syndicate, 3),
            ],
        );
        let three_single_plans = plans(&three_single);
        assert_eq!(
            three_single_plans
                .iter()
                .map(|p| p.action.as_str())
                .collect::<Vec<_>>(),
            [
                "assault:probe:26july",
                "assault:probe:directorio",
                "assault:probe:syndicate",
                "assault:probe:26july+directorio",
                "assault:probe:26july+syndicate",
                "assault:probe:directorio+syndicate",
                "assault:probe:26july+directorio+syndicate",
                "assault:probe:none",
            ]
        );
        assert_eq!(
            three_single_plans[6].detail.removed,
            vec![
                Group {
                    faction: Faction::M26,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 2,
                },
                Group {
                    faction: Faction::Directorio,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 2,
                },
                Group {
                    faction: Faction::Syndicate,
                    kind: Kind::Guerrilla,
                    state: State::Active,
                    count: 1,
                },
            ]
        );

        // Three reachable enemy factions, competing 3-faction spillovers: 6 Troops vs 2 M26 +
        // 3 DR + 3 Syndicate -> 2-3-1 and 2-1-3 are disambiguated with count suffixes.
        let three_competing = space(
            Terrain::Grassland,
            &[
                with(TROOPS, 6),
                active(Faction::M26, 2),
                active(Faction::Directorio, 3),
                active(Faction::Syndicate, 3),
            ],
        );
        assert_eq!(
            plans(&three_competing)
                .into_iter()
                .map(|p| (p.action, p.label))
                .collect::<Vec<_>>(),
            vec![
                ("assault:probe:26july".into(), "Target 26July".into()),
                (
                    "assault:probe:directorio".into(),
                    "Target Directorio".into()
                ),
                ("assault:probe:syndicate".into(), "Target Syndicate".into()),
                (
                    "assault:probe:26july+directorio".into(),
                    "Target 26July + Directorio".into()
                ),
                (
                    "assault:probe:26july+syndicate".into(),
                    "Target 26July + Syndicate".into()
                ),
                (
                    "assault:probe:directorio+syndicate".into(),
                    "Target Directorio + Syndicate".into()
                ),
                (
                    "assault:probe:26july+directorio+syndicate:2-3-1".into(),
                    "Target 26July + Directorio + Syndicate · 2 / 3 / 1".into()
                ),
                (
                    "assault:probe:26july+directorio+syndicate:2-1-3".into(),
                    "Target 26July + Directorio + Syndicate · 2 / 1 / 3".into()
                ),
                ("assault:probe:none".into(), "Removes nothing".into()),
            ]
        );
    }

    /// What the best Assault would do, worked by hand from R 3.2.4 (1 piece per Troop in
    /// Grassland, plus 1 per Police in a City; a faction's Bases only once it has no
    /// Guerrillas there; a Casino closes, R 1.4.5).
    #[test]
    fn a_selectable_space_says_what_its_best_assault_would_do() {
        let active = |faction, count| (faction, Kind::Guerrilla, State::Active, count);
        let base = |faction, count| (faction, Kind::Base, State::Ordinary, count);
        let casino = |count| (Faction::Syndicate, Kind::Casino, State::Open, count);
        for (terrain, pieces, expected) in [
            // Capacity 3, 2 Active: both.
            (
                Terrain::City,
                vec![with(TROOPS, 2), with(POLICE, 1), active(Faction::M26, 2)],
                "Can remove 2 Guerrillas",
            ),
            // Capacity 1: one of the two.
            (
                Terrain::Grassland,
                vec![with(TROOPS, 1), active(Faction::M26, 2)],
                "Can remove 1 Guerrilla",
            ),
            // No Guerrillas: the Base.
            (
                Terrain::Grassland,
                vec![with(TROOPS, 4), base(Faction::M26, 1)],
                "Can remove 1 Base",
            ),
            // Guerrillas first, then the Base: 2 + 1 of capacity 3.
            (
                Terrain::Grassland,
                vec![
                    with(TROOPS, 3),
                    active(Faction::M26, 2),
                    base(Faction::M26, 1),
                ],
                "Can remove 2 Guerrillas, 1 Base",
            ),
            (
                Terrain::City,
                vec![with(TROOPS, 6), casino(1)],
                "Can close 1 Casino",
            ),
            // Two factions and room for both: Guerrillas of either, 4 in all.
            (
                Terrain::Grassland,
                vec![
                    with(TROOPS, 4),
                    active(Faction::M26, 3),
                    active(Faction::Directorio, 1),
                ],
                "Can remove 4 Guerrillas",
            ),
            // Capacity 2 among 5 of two factions: whichever are chosen, 2 Guerrillas.
            (
                Terrain::Grassland,
                vec![
                    with(TROOPS, 2),
                    active(Faction::M26, 3),
                    active(Faction::Directorio, 2),
                ],
                "Can remove up to 2 Guerrillas",
            ),
            // Capacity 1: a Guerrilla, or the Casino.
            (
                Terrain::Grassland,
                vec![with(TROOPS, 1), active(Faction::M26, 1), casino(1)],
                "Can affect up to 1 piece",
            ),
            // Room for a Guerrilla and the Casino: two kinds, one plan.
            (
                Terrain::Grassland,
                vec![with(TROOPS, 2), active(Faction::M26, 1), casino(1)],
                "Can affect 2 pieces",
            ),
            // Directorio's Underground Guerrillas are out of reach and not counted.
            (
                Terrain::City,
                vec![
                    with(TROOPS, 6),
                    with(POLICE, 4),
                    (Faction::Directorio, Kind::Guerrilla, State::Underground, 2),
                    casino(1),
                ],
                "Can close 1 Casino",
            ),
        ] {
            let line = best_outcome(&space(terrain, &pieces));
            assert_eq!(line, expected, "{pieces:?}");
            assert!(line.chars().count() <= OUTCOME_CHARS, "{line}");
        }
        // The longest words the pieces allow are replaced by the number.
        let crowded = space(
            Terrain::Grassland,
            &[
                with(TROOPS, 20),
                active(Faction::M26, 15),
                active(Faction::Directorio, 12),
                base(Faction::M26, 2),
                base(Faction::Directorio, 2),
            ],
        );
        assert_eq!(best_outcome(&crowded), "Can affect up to 20 pieces");
        let ten = space(
            Terrain::Grassland,
            &[
                with(TROOPS, 20),
                active(Faction::M26, 10),
                base(Faction::M26, 2),
            ],
        );
        assert_eq!(best_outcome(&ten), "Can affect 12 pieces");
    }

    /// Each kind of reason R 3.2.4 gives for an Assault that removes nothing, worked
    /// by hand from the rule on a position built for it.
    #[test]
    fn assault_says_why_it_would_remove_nothing_for_each_kind_of_reason() {
        let m26 = |state, count| (Faction::M26, Kind::Guerrilla, state, count);
        let base = (Faction::M26, Kind::Base, State::Ordinary, 1);
        let closed = (Faction::Syndicate, Kind::Casino, State::Closed, 1);
        for (terrain, pieces, expected) in [
            // No enemy piece: nothing to target, whatever the cubes.
            (
                Terrain::City,
                vec![with(TROOPS, 3)],
                Some("No enemy pieces (R 3.2.4)"),
            ),
            // A City or EC counts Troops and Police; with neither, 0.
            (
                Terrain::EconomicCenter,
                vec![m26(State::Active, 1)],
                Some("No Troops or Police (R 3.2.4)"),
            ),
            // A Forest counts Troops only: 0 Troops, and its Police do not count.
            (
                Terrain::Forest,
                vec![with(POLICE, 2), m26(State::Active, 1)],
                Some("Police count only in Cities, ECs"),
            ),
            (
                Terrain::Grassland,
                vec![m26(State::Active, 1)],
                Some("No Troops (R 3.2.4)"),
            ),
            // Mountain: 1 Troop ÷ 2 = 0.
            (
                Terrain::Mountain,
                vec![with(TROOPS, 1), m26(State::Active, 1)],
                Some("1 Troop: Mountain needs 2"),
            ),
            // Capacity 2, but the only Guerrilla is Underground.
            (
                Terrain::Forest,
                vec![with(TROOPS, 2), m26(State::Underground, 1)],
                Some("No Active Guerrilla (R 3.2.4)"),
            ),
            // Capacity 2; the Underground Guerrilla keeps its Base ("Bases last").
            (
                Terrain::Forest,
                vec![with(TROOPS, 2), m26(State::Underground, 1), base],
                Some("No Active Guerrilla · Bases last"),
            ),
            // Capacity 1; a closed Casino stays closed (R 1.4.5).
            (
                Terrain::City,
                vec![with(POLICE, 1), closed],
                Some("Casinos stay closed (R 1.4.5)"),
            ),
            // Mountain: 2 Troops ÷ 2 = 1, and an Active Guerrilla: a plan removes it.
            (
                Terrain::Mountain,
                vec![with(TROOPS, 2), m26(State::Active, 1)],
                None,
            ),
            // With no Guerrilla left, the Base is removed.
            (Terrain::Forest, vec![with(TROOPS, 1), base], None),
        ] {
            let probe = space(terrain, &pieces);
            assert_eq!(
                removes_nothing(&probe).as_deref(),
                expected,
                "{terrain:?} {pieces:?}"
            );
            // The reason and the plans agree: a reason exactly where no plan affects a piece.
            assert_eq!(
                expected.is_some(),
                plans(&probe).iter().all(|plan| !plan.effect()),
                "{terrain:?} {pieces:?}"
            );
            if let Some(line) = expected {
                assert!(line.chars().count() <= REASON_CHARS, "{line}");
            }
        }
    }
}

#[cfg(test)]
mod record_tests {
    use super::*;

    fn paid(removed: Vec<Group>, closed: u8) -> AssaultResolution {
        AssaultResolution {
            space: "havana".into(),
            paid: 2,
            returned: removed.iter().map(|group| group.count).sum(),
            detail: AssaultDetail {
                space: "Havana".into(),
                removed,
                closed,
            },
            cash: vec![],
        }
    }

    /// A paid space's record, in the panel's summary and in Finish Assault's
    /// explanation: one wording for the space and its payment, then each sentence's
    /// own words for what it removed or closed (R 3.2.4, 1.4.5).
    #[test]
    fn a_paid_space_is_worded_once_for_the_summary_and_the_finish() {
        let casino = paid(vec![], 1);
        assert_eq!(
            casino.summary(),
            "Havana · paid 2 Resources · closed 1 Casino"
        );
        assert_eq!(
            casino.finished(),
            "Havana · paid 2 Resources. Closed 1 Casino in place (R 1.4.5)"
        );
        let guerrillas = paid(
            vec![Group {
                faction: Faction::Directorio,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: 2,
            }],
            0,
        );
        assert_eq!(
            guerrillas.summary(),
            "Havana · paid 2 Resources · returned 2 Directorio Guerrillas"
        );
        assert_eq!(
            guerrillas.finished(),
            "Havana · paid 2 Resources. Returned 2 Directorio Active Guerrillas to Available Forces"
        );
        let nothing = paid(vec![], 0);
        assert_eq!(
            nothing.summary(),
            "Havana · paid 2 Resources · removed nothing"
        );
        assert_eq!(
            nothing.finished(),
            "Havana · paid 2 Resources. No pieces affected"
        );
    }
}

/// The handoff after Finish Assault comes from the current card's Sequence of Play
/// (#443). Each opens and finishes Assault through the offered,
/// checked card-17 choices (#524).
#[cfg(test)]
mod handoff_tests {
    use super::*;

    fn choose(game: &mut Game, action: &str) {
        let view = game.observe();
        game.submit(
            view.owner,
            view.revision,
            &format!("{}:{action}", view.revision),
        )
        .unwrap_or_else(|e| panic!("{action}: {e}"));
    }

    fn card_17_after(actions: &[&str]) -> Game {
        let mut game = Game::opening_with_seed(2);
        for action in actions {
            choose(&mut game, action);
        }
        choose(&mut game, OPEN);
        game
    }

    fn explanation(game: &Game, action: &str) -> String {
        let choices = if action == OPEN {
            vec![game.assault_opening()]
        } else {
            game.assault_choices()
        };
        choices
            .into_iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} is offered"))
            .explanation
    }

    fn finish(game: &mut Game) {
        choose(game, FINISH);
    }

    /// 26July and Directorio Pass, so Government is 1st Eligible and Syndicate 2nd
    /// (R 2.3.2–2.3.4). Finish records Operation Only and gives Syndicate card 17's own
    /// 2nd Eligible menu: its Pass and the Limited Operation row. Finish waits for a paid space (#563): a quiet Havana space.
    #[test]
    fn a_1st_eligible_assault_on_card_17_hands_over_through_card_17_s_menu() {
        let mut game = card_17_after(&["pass", "directorio:pass"]);
        choose(&mut game, "assault:havana:none");
        assert!(
            explanation(&game, FINISH)
                .contains("Finish to record Operation Only and give Syndicate Pass or Limited Operation as 2nd Eligible (R 2.3.4).")
        );
        finish(&mut game);
        assert_eq!(
            game.sequence.action_of(Faction::Government),
            Some(CardActionKind::OperationOnly(Operation::Assault))
        );
        let next = game.next().expect("Syndicate decides next");
        assert_eq!(
            (next.faction, next.role.as_str(), next.options),
            (
                Faction::Syndicate,
                "2nd Eligible",
                vec!["Pass".to_owned(), "Limited Operation".to_owned()]
            )
        );
        assert_eq!(game.owner(), Faction::Syndicate);
        assert_eq!(
            game.choices()
                .iter()
                .map(|c| (c.action().to_owned(), c.supported))
                .collect::<Vec<_>>(),
            // Syndicate's Limited Rally (#556) and Limited Construct (#525) are playable on
            // card 17; its March and Terror are refused there because Syndicate starts with no
            // Guerrillas on the map.
            [
                ("syndicate:pass".to_owned(), true),
                ("syndicate:limited-rally".to_owned(), true),
                ("syndicate:march".to_owned(), false),
                ("syndicate:terror".to_owned(), false),
                ("syndicate:limited-operation".to_owned(), true),
            ]
        );
        assert_eq!(
            game.observe().operation,
            "Government finished Assault: Syndicate is 2nd Eligible on card 17"
        );
    }

    /// 26July's Terror in Oriente is Operation Only and Directorio Passes, so Government
    /// is 2nd Eligible: its Assault is a Limited Operation (R 2.3.4–5) in exactly one
    /// paid space, and Finish settles the card with nobody to hand over to (R 2.3.7).
    #[test]
    fn a_2nd_eligible_assault_records_a_limited_operation_and_settles_the_card() {
        let mut game = card_17_after(&[
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:oriente:opposition",
            "terror:finish",
            "directorio:pass",
        ]);
        let opening = explanation(&game, OPEN);
        assert!(!opening.contains("Syndicate"), "{opening}");
        assert!(
            opening.ends_with("Finishing it settles the card (R 2.3.7)."),
            "{opening}"
        );
        let finish_text = explanation(&game, FINISH);
        assert!(
            finish_text.ends_with(
                "Finish to record Limited Operation; the card then settles (R 2.3.4–5, 2.3.7)."
            ),
            "{finish_text}"
        );
        // Finish waits for the one space (#443 review E2): pay it, after which no other
        // space is offered and Finish is playable.
        let supported = |game: &Game, action: &str| {
            game.assault_choices()
                .iter()
                .any(|c| c.action() == action && c.supported)
        };
        assert!(!supported(&game, FINISH));
        let plan = game
            .assault_choices()
            .into_iter()
            .find(|c| c.supported && c.space().is_some())
            .expect("a payable plan")
            .action()
            .to_owned();
        choose(&mut game, &plan);
        assert_eq!(game.operations.assault().unwrap().paid.len(), 1);
        assert!(
            game.assault_choices().iter().all(|c| c.space().is_none()),
            "a Limited Assault offers no second space"
        );
        assert!(supported(&game, FINISH));
        finish(&mut game);
        assert_eq!(
            game.sequence.action_of(Faction::Government),
            Some(CardActionKind::LimitedOperation(Operation::Assault))
        );
        assert_eq!(game.next(), None);
        assert!(game.card_settled());
        assert!(!game.observe().operation.contains("Syndicate"));
    }

    /// Rule fixture (R 1.4.1, 3.1, 3.2.4; BGG #3555816): through the checked `Game::submit`
    /// boundary on an open card-17 Assault, illegal mid-faction splits and zero-count
    /// multi-faction duplicates are absent from offered choices and refused without mutating
    /// match state, while legal exhaust-one-faction-first spillover plans commit cleanly.
    #[test]
    fn checked_assault_refuses_mid_faction_splits_and_commits_exhaust_first_spillover() {
        let mut game = card_17_after(&["pass", "directorio:pass"]);
        // Prepare ec-las-villas-camaguey (EC: Troops + Police = 4 capacity):
        // 1 Troop + 3 Police vs 3 Active 26July + 3 Active Directorio.
        // Also prepare Las Villas (Grassland: Troops = 2 capacity):
        // 2 Troops vs 3 Active 26July + 2 Active Directorio.
        let put =
            |game: &mut Game, space_id: &str, faction: Faction, kind: Kind, state: State, n: u8| {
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
                .expect("available pieces for fixture");
                let space = game
                    .spaces
                    .iter_mut()
                    .find(|s| s.id == space_id)
                    .expect("fixture space");
                rally::adjust(&mut space.pieces, faction, kind, state, i16::from(n))
                    .expect("place fixture pieces");
            };
        put(
            &mut game,
            "ec-las-villas-camaguey",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            1,
        );
        put(
            &mut game,
            "ec-las-villas-camaguey",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            3,
        );
        put(
            &mut game,
            "ec-las-villas-camaguey",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            3,
        );
        put(
            &mut game,
            "ec-las-villas-camaguey",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Active,
            3,
        );
        put(
            &mut game,
            "las-villas",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        put(
            &mut game,
            "las-villas",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            3,
        );
        put(
            &mut game,
            "las-villas",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Active,
            2,
        );
        // Camagüey City starts with 1 Troop + 2 Police = 3 capacity; add 2 Police for 5
        // capacity and place 3 enemy factions (2 M26 + 2 Directorio + 3 Syndicate) to test
        // 3-faction spillover offer and refusals.
        put(
            &mut game,
            "camaguey-city",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            2,
        );
        put(
            &mut game,
            "camaguey-city",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            2,
        );
        put(
            &mut game,
            "camaguey-city",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Active,
            2,
        );
        put(
            &mut game,
            "camaguey-city",
            Faction::Syndicate,
            Kind::Guerrilla,
            State::Active,
            3,
        );

        let before = game.clone();
        let view = game.observe();
        let ec_actions: Vec<&str> = view
            .choices
            .iter()
            .filter(|c| c.space() == Some("ec-las-villas-camaguey"))
            .map(|c| c.action())
            .collect();
        assert_eq!(
            ec_actions,
            [
                "assault:ec-las-villas-camaguey:26july",
                "assault:ec-las-villas-camaguey:directorio",
                "assault:ec-las-villas-camaguey:26july+directorio:3-1",
                "assault:ec-las-villas-camaguey:26july+directorio:1-3",
                "assault:ec-las-villas-camaguey:none",
            ]
        );
        let spill_preview = view
            .choices
            .iter()
            .find(|c| c.action() == "assault:ec-las-villas-camaguey:26july+directorio:3-1")
            .expect("3-1 spillover choice")
            .preview
            .as_ref()
            .expect("3-1 spillover preview")
            .assault
            .as_ref()
            .expect("3-1 assault preview");
        assert!(
            spill_preview
                .arithmetic
                .contains("1 Troops + 3 Police = 4 in an Economic Center"),
            "{}",
            spill_preview.arithmetic
        );
        assert_eq!(
            spill_preview.effect,
            "R 3.2.4: Return 3 26July Active Guerrillas to Available Forces. Return 1 Directorio Active Guerrilla to Available Forces."
        );
        let lv_actions: Vec<&str> = view
            .choices
            .iter()
            .filter(|c| c.space() == Some("las-villas"))
            .map(|c| c.action())
            .collect();
        assert_eq!(
            lv_actions,
            [
                "assault:las-villas:26july",
                "assault:las-villas:directorio",
                "assault:las-villas:none",
            ]
        );
        let cam_actions: Vec<&str> = view
            .choices
            .iter()
            .filter(|c| c.space() == Some("camaguey-city"))
            .map(|c| c.action())
            .collect();
        assert_eq!(
            cam_actions,
            [
                "assault:camaguey-city:26july",
                "assault:camaguey-city:directorio",
                "assault:camaguey-city:syndicate",
                "assault:camaguey-city:26july+directorio",
                "assault:camaguey-city:26july+syndicate",
                "assault:camaguey-city:directorio+syndicate",
                "assault:camaguey-city:26july+directorio+syndicate",
                "assault:camaguey-city:none",
            ]
        );

        // Illegal mid-faction splits (2- and 3-faction) and zero-count duplicates are refused
        // without mutation.
        for illegal in [
            "assault:ec-las-villas-camaguey:26july+directorio:2-2",
            "assault:ec-las-villas-camaguey:26july+directorio:0-3",
            "assault:las-villas:26july+directorio:1-1",
            "assault:las-villas:26july+directorio:0-2",
            "assault:las-villas:26july+directorio:2-0",
            "assault:camaguey-city:26july+directorio+syndicate:2-1-2",
            "assault:camaguey-city:26july+directorio+syndicate:1-2-2",
        ] {
            let err = game.submit(
                view.owner,
                view.revision,
                &format!("{}:{illegal}", view.revision),
            );
            assert!(err.is_err(), "{illegal} must be refused");
            assert_eq!(game, before, "{illegal} must not mutate match state");
        }

        // Legal exhaust-one-faction-first spillover commits cleanly.
        let resources_before = game.resources[Faction::Government.index()];
        choose(
            &mut game,
            "assault:ec-las-villas-camaguey:26july+directorio:3-1",
        );
        let ec = game
            .spaces
            .iter()
            .find(|s| s.id == "ec-las-villas-camaguey")
            .expect("ec-las-villas-camaguey");
        assert_eq!(count(ec, Faction::M26, Kind::Guerrilla, State::Active), 0);
        assert_eq!(
            count(ec, Faction::Directorio, Kind::Guerrilla, State::Active),
            2
        );
        assert_eq!(
            game.resources[Faction::Government.index()],
            resources_before - game.coin_cost()
        );
    }
}
