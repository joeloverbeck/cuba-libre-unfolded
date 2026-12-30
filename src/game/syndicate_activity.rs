//! The Special Activity of Syndicate's open Operation (R 4.1, 4.5). Rally, March, Terror
//! and Construct each carry one [`SyndicateActivity`], so an Operation takes one type at most.
//! This file answers for any of them what its activity needs to know: whether it is still open,
//! whether it has executed a space or move, and what a Special Activity committed before the
//! first executed space or move leaves owed (local policy, #346, #556, #558, #559, #798).
use super::*;
use bribe::BribeState;
use construct::ProfitState;
use muscle::MuscleState;

/// What Syndicate's Operation does with its one Special Activity (R 4.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyndicateActivity {
    Unused,
    Profit(ProfitState),
    Muscle(MuscleState),
    Bribe(BribeState),
}

impl SyndicateActivity {
    pub(super) fn committed(&self) -> Option<SpecialActivity> {
        match self {
            Self::Profit(ProfitState::Committed(_)) => Some(SpecialActivity::Profit),
            Self::Muscle(MuscleState::Committed(_)) => Some(SpecialActivity::Muscle),
            Self::Bribe(BribeState::Committed(_)) => Some(SpecialActivity::Bribe),
            Self::Unused | Self::Profit(_) | Self::Muscle(_) | Self::Bribe(_) => None,
        }
    }
}

/// Why a Limited Operation offers no Special Activity (R 2.3.5).
pub(super) const NO_LIMITED_ACTIVITY: &str = "A Limited Operation takes no Special Activity.";

impl Game {
    /// Syndicate's Operation that a Special Activity may accompany, open or finished: its
    /// Rally (#556), March, Terror (#798) or Construct.
    fn activity_carrier(&self) -> Option<&OperationInProgress> {
        self.operations
            .newest_first()
            .find(|operation| operation.syndicate_activity().is_some())
    }

    /// The Special Activity state of the Operation that may take one.
    pub(super) fn syndicate_activity(&self) -> Option<&SyndicateActivity> {
        self.activity_carrier()?.syndicate_activity()
    }

    /// Sets the Special Activity state of the open Operation that carries it.
    pub(super) fn set_syndicate_activity(&mut self, state: SyndicateActivity) {
        *self
            .operations
            .syndicate_activity_mut()
            .expect("An Operation that may take a Special Activity") = state;
    }

    /// Whether the open Operation may still take a Special Activity.
    pub(super) fn syndicate_activity_unused(&self) -> bool {
        self.activity_operation_open()
            && self.syndicate_activity() == Some(&SyndicateActivity::Unused)
    }

    /// Whether the open Operation may still take `activity` (R 4.1, 4.5.1, 4.5.3, 4.5.4).
    /// Profit and Muscle accompany Rally, March or Construct; Bribe accompanies any Operation.
    pub(super) fn syndicate_may_use(&self, activity: SpecialActivity) -> bool {
        self.syndicate_activity_unused()
            && match self.activity_operation() {
                Operation::Terror => activity == SpecialActivity::Bribe,
                _ => matches!(
                    activity,
                    SpecialActivity::Profit | SpecialActivity::Muscle | SpecialActivity::Bribe
                ),
            }
    }

    /// The Special Activity Syndicate's Operation has committed, open or finished.
    pub(super) fn syndicate_activity_committed(&self) -> Option<SpecialActivity> {
        self.syndicate_activity()?.committed()
    }

    /// Whether the Operation that carries the Special Activity is still open.
    pub(super) fn activity_operation_open(&self) -> bool {
        self.operations.current().is_some_and(|operation| {
            operation.syndicate_activity().is_some() && !operation.launder_pending()
        })
    }

    /// The Operation that carries the Special Activity.
    pub(super) fn activity_operation(&self) -> Operation {
        self.activity_carrier()
            .map_or(Operation::Construct, OperationInProgress::operation)
    }

    /// What the Operation that carries the Special Activity pays for one space.
    pub(super) fn activity_cost(&self) -> u8 {
        match self.activity_operation() {
            Operation::Rally => paid_rally::COST,
            Operation::March => self
                .march_minimum_cost(Faction::Syndicate, None)
                .unwrap_or(1),
            Operation::Terror => self.syndicate_terror_early_bribe_cost(),
            _ => CONSTRUCT_COST,
        }
    }

    /// Whether the Operation that carries the Special Activity has resolved no space or move yet.
    pub(super) fn activity_before_payment(&self) -> bool {
        self.activity_carrier()
            .is_none_or(|operation| match operation.steps() {
                Steps::Rally(rally) => rally.resolutions.is_empty(),
                Steps::March(march) => !march.has_moved(),
                Steps::Terror(terror) => terror.resolved().is_empty(),
                _ => operation.paid() == 0,
            })
    }

    /// Whether the Operation that carries the Special Activity can resolve a space or move now.
    pub(super) fn activity_space_payable(&self) -> bool {
        match self.operations.current().map(OperationInProgress::steps) {
            Some(Steps::Rally(rally)) => self.rally_space_payable(rally),
            Some(Steps::March(march)) => self
                .march_minimum_cost(march.faction(), None)
                .is_some_and(|cost| cost <= self.resources[march.faction().index()]),
            Some(Steps::Terror(terror)) => self
                .terror_minimum(terror.faction(), None)
                .is_some_and(|cost| cost <= self.resources[terror.faction().index()]),
            _ => self.can_afford_construct_payment(self.construct_balance()),
        }
    }

    /// The committed Special Activity that still waits for its Operation's first executed
    /// space or move (R 4.1).
    pub(super) fn activity_owing_space(&self) -> Option<SpecialActivity> {
        self.syndicate_activity_committed()
            .filter(|_| self.activity_operation_open() && self.activity_before_payment())
    }

    /// The rule note of a Special Activity committed before its Operation's first space or move.
    pub(super) fn activity_owed_note(&self) -> String {
        match self.activity_operation() {
            Operation::March => {
                "March must then move at least one group before Finish (R 4.1).".into()
            }
            Operation::Terror => "Terror must then resolve a space before Finish (R 4.1).".into(),
            operation => format!(
                "{} must then pay for a space before Finish (R 4.1).",
                operation.name()
            ),
        }
    }

    /// Choices of an open Syndicate Special Activity mode (Profit, Muscle or Bribe), if any.
    pub(super) fn open_syndicate_activity_choices(&self) -> Option<Vec<Choice>> {
        if self.profit_mode() {
            Some(self.profit_choices())
        } else if self.muscle_mode() {
            Some(self.muscle_choices())
        } else if self.bribe_mode() {
            Some(self.bribe_choices())
        } else {
            None
        }
    }

    /// A copy of this position where Syndicate holds every Resource other factions could
    /// transfer to it right now.
    pub(super) fn syndicate_funded(&self) -> Self {
        let mut funded = self.clone();
        funded.resources[Faction::Syndicate.index()] =
            self.balance_after_transfers(Faction::Syndicate);
        funded
    }

    /// Why a Special Activity that leads to `after` cannot commit before its Operation has
    /// executed a space or move, or `None` when it can: `after` must leave one to execute.
    pub(super) fn early_activity_refusal(
        &self,
        after: &Game,
        activity: SpecialActivity,
    ) -> Option<Said> {
        (self.activity_before_payment() && !after.activity_space_payable()).then(|| {
            let cash_blocks = self.activity_operation() == Operation::March
                && after
                    .without_cash(|_| true)
                    .is_some_and(|game| game.activity_space_payable());
            Said::words(self.early_activity_policy(activity)).then_any(
                Gist::CashBlocks,
                cash_blocks.then(|| {
                    "A Guerrilla that could March holds Cash, and this build does not March with Cash yet."
                        .to_owned()
                }),
            )
        })
    }

    /// The local policy that refuses `activity` before its Operation can execute a space or move.
    pub(super) fn early_activity_policy(&self, activity: SpecialActivity) -> String {
        let operation = self.activity_operation();
        let name = activity.name();
        let operation_name = operation.name();
        let (none_left, before_first, verb) = match operation {
            Operation::March => ("no move could be made", "first move", "remains"),
            Operation::Terror => ("no Terror space could resolve", "first space", "remains"),
            _ => ("no space could be paid", "first payment", "remain"),
        };
        format!(
            "{name} needs {operation_name} in at least one space (R 4.1), and {none_left} after it. Before {operation_name}'s {before_first}, {name} commits only while {} {verb} for it ({}).",
            owed_space(operation),
            policy_source(activity, operation)
        )
    }
}

/// The local policy that a committed `activity` puts its open `operation` under until its
/// first executed space or move.
pub(super) fn owed_policy(activity: SpecialActivity, operation: Operation) -> String {
    let requirement = match operation {
        Operation::March => "must still move a group",
        Operation::Terror => "must still resolve a space",
        _ => "must still pay for a space",
    };
    format!(
        "{} is committed, so {} {requirement}: keep {} ({}).",
        activity.name(),
        operation.name(),
        owed_space(operation),
        policy_source(activity, operation)
    )
}

/// What the owed space needs: somewhere to execute, and its cost.
fn owed_space(operation: Operation) -> &'static str {
    match operation {
        Operation::Rally => "a space it can Rally in and 1 Resource",
        Operation::March => "an affordable March move",
        Operation::Terror => "an affordable Terror space",
        _ => "a legal space and 5 Resources",
    }
}

fn policy_source(activity: SpecialActivity, operation: Operation) -> &'static str {
    match (activity, operation) {
        (SpecialActivity::Bribe, _) => "local policy, #559",
        (SpecialActivity::Muscle, _) => "local policy, #558",
        (SpecialActivity::Profit, Operation::Rally) => "local policy, #556",
        (SpecialActivity::Profit, _) => "local policy",
        (other, _) => unreachable!("{} leaves no space owed", other.name()),
    }
}
