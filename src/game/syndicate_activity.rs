//! The Special Activity of Syndicate's open Operation (R 4.1, 4.5). Rally on card 17 and
//! Construct on cards 17 and 20 each carry one [`SyndicateActivity`], so an Operation
//! takes one type at most. This file answers for either Operation what its activity needs
//! to know: whether it is still open, whether it has paid for a space, and what a Special
//! Activity committed before the first paid space leaves owed (local policy, #346, #556, #558,
//! #559).
use super::*;
use bribe::BribeState;
use construct::ProfitState;
use muscle::MuscleState;
use paid_rally::PaidRally;

/// What Syndicate's Operation does with its one Special Activity (R 4.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyndicateActivity {
    Unused,
    Profit(ProfitState),
    Muscle(MuscleState),
    Bribe(BribeState),
}

/// Why a Limited Operation offers no Special Activity (R 2.3.5).
pub(super) const NO_LIMITED_ACTIVITY: &str = "A Limited Operation takes no Special Activity.";

impl Game {
    /// Syndicate's paid Rally that a Special Activity may accompany (#556), open or
    /// finished.
    pub(super) fn activity_rally(&self) -> Option<&PaidRally> {
        self.paid_rally
            .as_ref()
            .filter(|rally| rally.activity.is_some())
    }

    /// The Special Activity state of the Operation that may take one: Rally or Construct.
    pub(super) fn syndicate_activity(&self) -> Option<&SyndicateActivity> {
        if let Some(rally) = self.activity_rally() {
            return rally.activity.as_ref();
        }
        self.construct.as_ref()?.activity.as_ref()
    }

    /// Sets the Special Activity state of the Operation that carries it.
    pub(super) fn set_syndicate_activity(&mut self, state: SyndicateActivity) {
        *self
            .syndicate_activity_mut()
            .expect("An Operation that may take a Special Activity") = state;
    }

    pub(super) fn syndicate_activity_mut(&mut self) -> Option<&mut SyndicateActivity> {
        if self.activity_rally().is_some() {
            return self.paid_rally.as_mut()?.activity.as_mut();
        }
        self.construct.as_mut()?.activity.as_mut()
    }

    /// Whether the open Operation may still take a Special Activity.
    pub(super) fn syndicate_activity_unused(&self) -> bool {
        self.activity_operation_open()
            && self.syndicate_activity() == Some(&SyndicateActivity::Unused)
    }

    /// The Special Activity Syndicate's Operation has committed, open or finished.
    pub(super) fn syndicate_activity_committed(&self) -> Option<SpecialActivity> {
        match self.syndicate_activity()? {
            SyndicateActivity::Profit(ProfitState::Committed(_)) => Some(SpecialActivity::Profit),
            SyndicateActivity::Muscle(MuscleState::Committed(_)) => Some(SpecialActivity::Muscle),
            SyndicateActivity::Bribe(BribeState::Committed(_)) => Some(SpecialActivity::Bribe),
            SyndicateActivity::Unused
            | SyndicateActivity::Profit(_)
            | SyndicateActivity::Muscle(_)
            | SyndicateActivity::Bribe(_) => None,
        }
    }

    /// Records that the Special Activity's commit is an effect of its Operation, which
    /// closes Back.
    pub(super) fn mark_activity_side_effect(&mut self) {
        match &mut self.paid_rally {
            Some(rally) if rally.activity.is_some() => rally.committed_side_effect = true,
            _ => self.mark_construct_side_effect(),
        }
    }

    /// Whether the Operation that carries the Special Activity is still open.
    pub(super) fn activity_operation_open(&self) -> bool {
        self.activity_rally()
            .map_or_else(|| self.construct_is_open(), PaidRally::payment_open)
    }

    /// The Operation that carries the Special Activity.
    pub(super) fn activity_operation(&self) -> Operation {
        if self.activity_rally().is_some() {
            Operation::Rally
        } else {
            Operation::Construct
        }
    }

    /// What the Operation that carries the Special Activity pays for one space.
    pub(super) fn activity_cost(&self) -> u8 {
        if self.activity_rally().is_some() {
            paid_rally::COST
        } else {
            CONSTRUCT_COST
        }
    }

    /// Whether the Operation that carries the Special Activity has paid for no space yet.
    pub(super) fn activity_before_payment(&self) -> bool {
        self.activity_rally().map_or_else(
            || self.construct_paid().is_empty(),
            |rally| rally.resolutions.is_empty(),
        )
    }

    /// Whether the Operation that carries the Special Activity can pay for a space now.
    pub(super) fn activity_space_payable(&self) -> bool {
        self.activity_rally().map_or_else(
            || self.can_afford_construct_payment(self.construct_balance()),
            |rally| self.rally_space_payable(rally),
        )
    }

    /// The committed Special Activity that still waits for its Operation's first paid
    /// space (R 4.1).
    pub(super) fn activity_owing_space(&self) -> Option<SpecialActivity> {
        self.syndicate_activity_committed()
            .filter(|_| self.activity_operation_open() && self.activity_before_payment())
    }

    /// The rule note of a Special Activity committed before its Operation's first payment.
    pub(super) fn activity_owed_note(&self) -> String {
        format!(
            "{} must then pay for a space before Finish (R 4.1).",
            self.activity_operation().name()
        )
    }

    /// Why a Special Activity that leads to `after` cannot commit before its Operation has
    /// paid for a space, or `None` when it can: `after` must leave a space to pay for.
    pub(super) fn early_activity_refusal(
        &self,
        after: &Game,
        activity: SpecialActivity,
    ) -> Option<String> {
        (self.activity_before_payment() && !after.activity_space_payable())
            .then(|| self.early_activity_policy(activity))
    }

    /// The local policy that refuses `activity` before its Operation can pay for a space.
    pub(super) fn early_activity_policy(&self, activity: SpecialActivity) -> String {
        let operation = self.activity_operation();
        let name = activity.name();
        let operation_name = operation.name();
        format!(
            "{name} needs {operation_name} in at least one space (R 4.1), and no space could be paid after it. Before {operation_name}'s first payment, {name} commits only while {} remain for it ({}).",
            owed_space(operation),
            policy_source(activity, operation)
        )
    }
}

/// The local policy that a committed `activity` puts its open `operation` under until the
/// first paid space.
pub(super) fn owed_policy(activity: SpecialActivity, operation: Operation) -> String {
    format!(
        "{} is committed, so {} must still pay for a space: keep {} ({}).",
        activity.name(),
        operation.name(),
        owed_space(operation),
        policy_source(activity, operation)
    )
}

/// What the owed space needs: somewhere to pay, and its cost.
fn owed_space(operation: Operation) -> &'static str {
    if operation == Operation::Rally {
        "a space it can Rally in and 1 Resource"
    } else {
        "a legal space and 5 Resources"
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
