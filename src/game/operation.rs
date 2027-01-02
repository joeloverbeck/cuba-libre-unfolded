//! The Operations of the current card, and the one in progress (R 2.3.4–6, 3): whose it is,
//! which one, whether it is Limited or free, what it has paid, and how far its own steps and
//! its Special Activity have gone.
//!
//! Who decides, what may be chosen and what is still open are read from here, whichever
//! faction and Operation it is. A new Operation adds a [`Steps`], and the compiler names the
//! places that must answer for every Operation.
use super::*;
use air_strike::AirStrike;
use infiltrate::Infiltrate;
use launder::{CashRequests, Launder, LaunderedCash};
use reprisal::Reprisal;
use subvert::Subvert;
use transport::Transport;

/// What currently governs the Operation in progress: an open Launder taking over its choices,
/// or the Operation's own steps (including a Launder's free Limited Operation while it runs).
pub(super) enum CurrentOperation<'a> {
    Launder {
        operation: &'a OperationInProgress,
        launder: &'a Launder,
    },
    Steps(&'a OperationInProgress),
}

/// The card's Operations in the order opened, until the card turns. The last one that has not
/// finished is in progress; one below it waits. A finished one stays for what the card still
/// says of it, such as its ended panel.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Operations(Vec<OperationInProgress>);

/// One Operation of one faction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OperationInProgress {
    /// A Limited Operation takes one space or destination and no Special Activity (R 2.3.5).
    limited: bool,
    /// A free Operation costs no Resources (R 3.1.2).
    free: bool,
    /// The Resources it has paid (R 3.1), not those that its Special Activity cost.
    paid: u8,
    finished: bool,
    /// Whether a removal has had an effect in it, or a Special Activity other than Kidnap,
    /// Ambush and Assassinate, which its steps show. A Resource transfer has none (R 1.5.1;
    /// #530, #531).
    side_effect: bool,
    /// Its own steps, which say the Operation and its faction.
    steps: Steps,
    /// The Special Activity beside its steps, from its opening (R 4.1).
    #[serde(deserialize_with = "Option::deserialize")]
    activity: Option<Activity>,
    /// How far it had gone when its Special Activity committed: Government's Transport, Air
    /// Strike or Reprisal (#656), 26July's Infiltrate (#791) or Kidnap, or Directorio's
    /// Subvert or Assassinate (#813). Or when its Launder had its first effect (#806): an
    /// Operation takes one or the other (R 2.3.6).
    #[serde(deserialize_with = "Option::deserialize")]
    activity_after: Option<OperationProgress>,
    /// Its Launder, from its opening (R 2.3.6).
    #[serde(deserialize_with = "Option::deserialize")]
    launder: Option<Launder>,
    /// The factions last asked for Cash to Launder with (#808).
    #[serde(deserialize_with = "Option::deserialize")]
    cash_requests: Option<CashRequests>,
}

/// How far an Operation has gone, in its own terms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Steps {
    Terror(Terror),
    Attack(Attack),
    March(March),
    Rally(PaidRally),
    /// The free Rally that *Alberto Bayo*'s unshaded text grants (R 5.5).
    EventRally(Rally),
    Train(train::Train),
    Garrison(garrison::Garrison),
    Sweep(sweep::Sweep),
    Assault(assault::Assault),
    Construct(construct::Construct),
}

/// A Special Activity that opens and commits beside its Operation's steps. The others are part
/// of those steps: Kidnap, Ambush, Assassinate, Profit, Muscle and Bribe.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Activity {
    Infiltrate(Infiltrate),
    Subvert(Subvert),
    Transport(Transport),
    AirStrike(AirStrike),
    Reprisal(Reprisal),
}

impl Steps {
    /// Which Operation of R 3 they are.
    pub(super) fn operation(&self) -> Operation {
        match self {
            Steps::Terror(_) => Operation::Terror,
            Steps::Attack(_) => Operation::Attack,
            Steps::March(_) => Operation::March,
            Steps::Rally(_) | Steps::EventRally(_) => Operation::Rally,
            Steps::Train(_) => Operation::Train,
            Steps::Garrison(_) => Operation::Garrison,
            Steps::Sweep(_) => Operation::Sweep,
            Steps::Assault(_) => Operation::Assault,
            Steps::Construct(_) => Operation::Construct,
        }
    }

    /// Whether these steps have had an effect of their own.
    fn committed(&self) -> bool {
        match self {
            Steps::Terror(terror) => terror.committed(),
            Steps::Attack(attack) => !attack.spaces().is_empty(),
            Steps::March(march) => march.committed(),
            Steps::Rally(rally) => rally.committed(),
            // Choosing the Event is not taken back (`event:unshaded`).
            Steps::EventRally(_) => true,
            Steps::Train(train) => train.committed(),
            Steps::Garrison(garrison) => garrison.committed(),
            Steps::Sweep(sweep) => sweep.committed(),
            Steps::Assault(assault) => assault.committed(),
            Steps::Construct(construct) => construct.committed(),
        }
    }
}

impl OperationInProgress {
    pub(super) fn faction(&self) -> Faction {
        match &self.steps {
            Steps::Terror(terror) => terror.faction(),
            Steps::Attack(attack) => attack.faction(),
            Steps::March(march) => march.faction,
            Steps::Rally(rally) => rally.faction,
            Steps::EventRally(rally) => rally.beneficiary,
            Steps::Train(_) | Steps::Garrison(_) | Steps::Sweep(_) | Steps::Assault(_) => {
                Faction::Government
            }
            Steps::Construct(_) => Faction::Syndicate,
        }
    }

    pub(super) fn operation(&self) -> Operation {
        self.steps.operation()
    }

    pub(super) fn limited(&self) -> bool {
        self.limited
    }

    pub(super) fn free(&self) -> bool {
        self.free
    }

    /// Whether it is the free Limited Operation of a Launder (R 2.3.6). An Event grants the
    /// other free ones.
    pub(super) fn laundered(&self) -> bool {
        self.free && !matches!(self.steps, Steps::EventRally(_))
    }

    /// Its own Launder, open or done.
    pub(super) fn launder(&self) -> Option<&Launder> {
        self.launder.as_ref()
    }

    /// Records that the free Operation of its Launder has had its first effect, with the marker
    /// that left and how far this Operation had gone by then.
    pub(super) fn spend_launder(&mut self, cash: LaunderedCash, progress: OperationProgress) {
        self.launder = Some(Launder::Spent(cash));
        self.activity_after = Some(progress);
    }

    pub(super) fn cash_requests(&self) -> Option<&CashRequests> {
        self.cash_requests.as_ref()
    }

    pub(super) fn paid(&self) -> u8 {
        self.paid
    }

    pub(super) fn steps(&self) -> &Steps {
        &self.steps
    }

    pub(super) fn activity(&self) -> Option<&Activity> {
        self.activity.as_ref()
    }

    pub(super) fn activity_after(&self) -> Option<OperationProgress> {
        self.activity_after
    }

    /// The Cash of the pieces of `piece` that its planned moves take from `space`.
    pub(super) fn planned_cash(
        &mut self,
        space: &str,
        piece: cash::Piece,
    ) -> impl Iterator<Item = &mut Vec<u8>> {
        let (faction, kind, state) = piece;
        let (garrison, sweep, march) = match &mut self.steps {
            Steps::Garrison(garrison) if faction == Faction::Government => (
                garrison.moves.as_mut_slice(),
                Default::default(),
                Default::default(),
            ),
            // Only Troops move in a Sweep (R 3.2.3).
            Steps::Sweep(sweep) if kind == Kind::Troops => (
                Default::default(),
                sweep.moves.as_mut_slice(),
                Default::default(),
            ),
            Steps::March(march) if march.faction == faction && kind == Kind::Guerrilla => (
                Default::default(),
                Default::default(),
                march.planned_groups_mut(),
            ),
            _ => Default::default(),
        };
        let garrison = garrison
            .iter_mut()
            .filter(move |group| group.origin == space);
        let sweep = sweep.iter_mut().filter(move |group| group.origin == space);
        let march = march.iter_mut().filter(move |group| group.origin == space);
        let face = usize::from(state == State::Active);
        let carried = garrison.map(move |group| match kind {
            Kind::Police => &mut group.police_cash,
            _ => &mut group.troops_cash,
        });
        carried
            .chain(sweep.map(|group| &mut group.troops_cash))
            .chain(march.map(move |group| &mut group.cash[face]))
    }

    /// Withdraws its planned moves out of these `spaces`.
    pub(super) fn clear_plans_in(&mut self, spaces: &[String]) {
        for space in spaces {
            match &mut self.steps {
                Steps::Garrison(garrison) if !garrison.moved => garrison.clear_plan_in(space),
                Steps::Sweep(sweep) if !sweep.moved => sweep.clear_plan_in(space),
                Steps::March(march) => march.clear_plan_in(space),
                _ => {}
            }
        }
    }

    /// Keeps waiting steps consistent after a Launder's free Operation changed `before` into
    /// `after`.
    pub(super) fn reconcile_waiting(
        &mut self,
        free_op: Operation,
        before: &[Space],
        after: &[Space],
    ) {
        if let Steps::March(march) = &mut self.steps {
            march.reconcile_spaces(free_op, before, after);
        }
    }

    /// Whether it has had a first effect. Its faction may go back to the action choice until
    /// then (local policy, #58, #215, #563).
    pub(super) fn committed(&self) -> bool {
        self.side_effect || self.steps.committed()
    }

    pub(super) fn side_effect(&self) -> bool {
        self.side_effect
    }

    pub(super) fn is_finished(&self) -> bool {
        self.finished
    }

    /// The Special Activity committed in it (R 4.1). The match has an arm for each Operation,
    /// so a new one must say which Special Activities it can take (#756).
    pub(super) fn special_activity(&self) -> Option<SpecialActivity> {
        match &self.steps {
            Steps::Terror(terror) => terror.special_activity(),
            Steps::Attack(attack) => attack.ambushed().then_some(SpecialActivity::Ambush),
            Steps::Rally(PaidRally {
                activity: Some(activity),
                ..
            })
            | Steps::March(March {
                activity: Some(activity),
                ..
            })
            | Steps::Construct(construct::Construct {
                activity: Some(activity),
                ..
            }) => activity.committed(),
            // The Event grants the Rally alone.
            Steps::Construct(_) | Steps::EventRally(_) => None,
            Steps::March(_)
            | Steps::Rally(_)
            | Steps::Train(_)
            | Steps::Garrison(_)
            | Steps::Sweep(_)
            | Steps::Assault(_) => self.activity.as_ref().and_then(Activity::committed),
        }
    }

    /// The state of the Special Activity that Syndicate's Rally, March, Terror or Construct
    /// may take.
    pub(super) fn syndicate_activity(&self) -> Option<&SyndicateActivity> {
        match &self.steps {
            Steps::Rally(rally) => rally.activity.as_ref(),
            Steps::March(march) => march.activity.as_ref(),
            Steps::Terror(terror) => terror.syndicate_activity(),
            Steps::Construct(construct) => construct.activity.as_ref(),
            _ => None,
        }
    }
}

impl Activity {
    fn committed(&self) -> Option<SpecialActivity> {
        match self {
            Self::Infiltrate(Infiltrate::Used(_)) => Some(SpecialActivity::Infiltrate),
            Self::Subvert(Subvert::Used(_)) => Some(SpecialActivity::Subvert),
            Self::Transport(Transport::Used(_)) => Some(SpecialActivity::Transport),
            Self::AirStrike(AirStrike::Used(_)) => Some(SpecialActivity::AirStrike),
            Self::Reprisal(Reprisal::Used(_)) => Some(SpecialActivity::Reprisal),
            _ => None,
        }
    }
}

impl Operations {
    /// Opens an Operation that costs Resources.
    pub(super) fn open(&mut self, limited: bool, steps: Steps) {
        self.start(limited, false, steps);
    }

    /// Opens a free Operation (R 3.1.2).
    pub(super) fn open_free(&mut self, limited: bool, steps: Steps) {
        self.start(limited, true, steps);
    }

    /// The Operation in progress waits while the new one runs. Only an additional free Limited
    /// Operation by the same faction interrupts one, and it leads to no third (R 2.3.6).
    fn start(&mut self, limited: bool, free: bool, steps: Steps) {
        let operation = OperationInProgress {
            limited,
            free,
            paid: 0,
            finished: false,
            side_effect: false,
            steps,
            activity: None,
            activity_after: None,
            launder: None,
            cash_requests: None,
        };
        debug_assert!(
            self.waiting().is_none()
                && self
                    .current()
                    .is_none_or(|open| open.faction() == operation.faction()),
            "{:?} cannot open {:?} now",
            operation.faction(),
            operation.operation()
        );
        self.0.push(operation);
    }

    fn unfinished(&self) -> impl DoubleEndedIterator<Item = &OperationInProgress> {
        self.0.iter().filter(|operation| !operation.finished)
    }

    /// The index of the Operation in progress, if any.
    pub(super) fn current_index(&self) -> Option<usize> {
        self.0.iter().rposition(|operation| !operation.finished)
    }

    /// Whether the Operation at `index` is still present, is a Launder's free Operation, and has
    /// committed an effect (including finishing with that effect, as March does).
    pub(super) fn is_committed_laundered_at(&self, index: usize) -> bool {
        self.0
            .get(index)
            .is_some_and(|op| op.laundered() && op.committed())
    }

    /// The Operation in progress.
    pub(super) fn current(&self) -> Option<&OperationInProgress> {
        self.unfinished().next_back()
    }

    /// The single rules-side decision of whether an open Launder or the Operation's own steps
    /// currently govern the Operation in progress (`CODING_STANDARDS.md`, "One authority"; #917).
    pub(super) fn governing(&self) -> Option<CurrentOperation<'_>> {
        let operation = self.current()?;
        match operation.launder().filter(|launder| launder.choosing()) {
            Some(launder) => Some(CurrentOperation::Launder { operation, launder }),
            None => Some(CurrentOperation::Steps(operation)),
        }
    }

    pub(super) fn current_mut(&mut self) -> Option<&mut OperationInProgress> {
        self.0
            .iter_mut()
            .rev()
            .find(|operation| !operation.finished)
    }

    /// The Operation that waits while the one in progress runs to its end.
    pub(super) fn waiting(&self) -> Option<&OperationInProgress> {
        self.unfinished().rev().nth(1)
    }

    /// The Operation that waits, changed.
    pub(super) fn waiting_mut(&mut self) -> Option<&mut OperationInProgress> {
        let unfinished = self.0.iter_mut().rev();
        unfinished.filter(|operation| !operation.finished).nth(1)
    }

    /// The card's Operations: the one in progress first, then the others from the last opened,
    /// the free one of a Launder after the one that it interrupted.
    pub(super) fn newest_first(&self) -> impl Iterator<Item = &OperationInProgress> {
        let current = self.0.iter().rposition(|operation| !operation.finished);
        let mut others: Vec<usize> = (0..self.0.len()).rev().collect();
        for later in 1..others.len() {
            if self.0[others[later - 1]].laundered() {
                others.swap(later - 1, later);
            }
        }
        let others = others.into_iter().filter(move |at| Some(*at) != current);
        current.into_iter().chain(others).map(|at| &self.0[at])
    }

    /// The free Operation that the Launder of `operation` played, if it has had one.
    pub(super) fn laundered_by(
        &self,
        operation: &OperationInProgress,
    ) -> Option<&OperationInProgress> {
        let at = self.0.iter().position(|one| std::ptr::eq(one, operation))?;
        self.0.get(at + 1).filter(|next| next.laundered())
    }

    /// What `read` finds in the steps of the first of [`Self::newest_first`] that has it.
    pub(super) fn latest<'a, T>(&'a self, read: impl Fn(&'a Steps) -> Option<T>) -> Option<T> {
        self.newest_first()
            .find_map(|operation| read(&operation.steps))
    }

    pub(super) fn finished(&self) -> impl Iterator<Item = &OperationInProgress> {
        self.0.iter().filter(|operation| operation.finished)
    }

    /// Whether the Operation in progress is a Limited one.
    pub(super) fn limited(&self) -> bool {
        self.current().is_some_and(OperationInProgress::limited)
    }

    /// Whether the Operation in progress has had a first effect.
    pub(super) fn committed(&self) -> bool {
        self.current().is_some_and(OperationInProgress::committed)
    }

    /// Replaces the steps of the Operation in progress.
    pub(super) fn set_steps(&mut self, steps: Steps) {
        self.current_mut()
            .expect("an Operation is in progress")
            .steps = steps;
    }

    pub(super) fn set_activity(&mut self, activity: Activity) {
        self.current_mut()
            .expect("an Operation is in progress")
            .activity = Some(activity);
    }

    /// Closes the open Special Activity, which has done nothing.
    pub(super) fn clear_activity(&mut self) {
        self.current_mut()
            .expect("an Operation is in progress")
            .activity = None;
    }

    pub(super) fn set_activity_after(&mut self, progress: OperationProgress) {
        self.current_mut()
            .expect("an Operation is in progress")
            .activity_after = Some(progress);
    }

    /// Records that the Special Activity of the Rally, March or Terror in progress has
    /// committed after the steps so far.
    pub(super) fn place_activity_after_its_steps(&mut self) {
        let operation = self.current().expect("an Operation is in progress");
        let paid = operation.steps_taken();
        self.set_activity_after(OperationProgress {
            paid,
            ..OperationProgress::default()
        });
    }

    pub(super) fn syndicate_activity_mut(&mut self) -> Option<&mut SyndicateActivity> {
        match &mut self.current_mut()?.steps {
            Steps::Rally(rally) => rally.activity.as_mut(),
            Steps::March(march) => march.activity.as_mut(),
            Steps::Terror(terror) => terror.syndicate_activity_mut(),
            Steps::Construct(construct) => construct.activity.as_mut(),
            _ => None,
        }
    }

    /// Marks [`OperationInProgress::side_effect`] on the Operation in progress, if any. It
    /// commits the Operation, so Back closes.
    pub(super) fn mark_side_effect(&mut self) {
        if let Some(operation) = self.current_mut() {
            operation.side_effect = true;
        }
    }

    /// Pays `cost` for the Operation in progress from its faction's Resources (R 3.1), or
    /// nothing if it is free (R 3.1.2).
    pub(super) fn pay(&mut self, cost: u8, resources: &mut [u8; 4]) {
        let operation = self.current_mut().expect("an Operation pays");
        if operation.free {
            return;
        }
        operation.paid += cost;
        resources[operation.faction().index()] -= cost;
    }

    /// Pays `cost` of the added Resources that Civic Action takes, "even if Training was free"
    /// (R 3.2.1).
    pub(super) fn pay_added(&mut self, cost: u8, resources: &mut [u8; 4]) {
        let operation = self.current_mut().expect("an Operation pays");
        operation.paid += cost;
        resources[operation.faction().index()] -= cost;
    }

    pub(super) fn set_cash_requests(&mut self, requests: CashRequests) {
        self.current_mut()
            .expect("an Operation is in progress")
            .cash_requests = Some(requests);
    }

    /// Resources moved, so every owner of Cash can be asked again (local policy, #808).
    pub(super) fn reopen_cash_requests(&mut self) {
        for operation in &mut self.0 {
            operation.cash_requests = None;
        }
    }

    /// Opens, changes or closes the Launder of the Operation in progress.
    pub(super) fn set_launder(&mut self, launder: Option<Launder>) {
        self.current_mut()
            .expect("an Operation is in progress")
            .launder = launder;
    }

    /// Ends the Operation in progress. One that waited goes on where it stopped.
    pub(super) fn finish(&mut self) {
        self.current_mut().expect("an Operation finishes").finished = true;
    }

    /// Withdraws the Operation in progress, which has done nothing.
    pub(super) fn leave(&mut self) {
        let at = self.0.iter().rposition(|operation| !operation.finished);
        self.0.remove(at.expect("an Operation is left"));
    }

    /// Clears the card's Operations as the next card turns up.
    pub(super) fn turn_card(&mut self) {
        self.0.clear();
    }
}

/// The steps of the Operation in progress, read and changed: `None` while another one, or
/// none, is in progress.
macro_rules! current_steps {
    ($($get:ident, $get_mut:ident: $steps:ident($state:ty);)*) => {
        impl Operations {
            $(
                pub(super) fn $get(&self) -> Option<&$state> {
                    match &self.current()?.steps {
                        Steps::$steps(state) => Some(state),
                        _ => None,
                    }
                }

                pub(super) fn $get_mut(&mut self) -> Option<&mut $state> {
                    match &mut self.current_mut()?.steps {
                        Steps::$steps(state) => Some(state),
                        _ => None,
                    }
                }
            )*
        }
    };
}

current_steps! {
    terror, terror_mut: Terror(Terror);
    attack, attack_mut: Attack(Attack);
    march, march_mut: March(March);
    rally, rally_mut: Rally(PaidRally);
    event_rally, event_rally_mut: EventRally(Rally);
    train, train_mut: Train(train::Train);
    garrison, garrison_mut: Garrison(garrison::Garrison);
    sweep, sweep_mut: Sweep(sweep::Sweep);
    assault, assault_mut: Assault(assault::Assault);
    construct, construct_mut: Construct(construct::Construct);
}

/// The state of the Special Activity beside the Operation in progress: `None` while another
/// one, or none, is open or used.
macro_rules! current_activity {
    ($($get:ident: $activity:ident($state:ty);)*) => {
        impl Operations {
            $(
                pub(super) fn $get(&self) -> Option<&$state> {
                    match self.current()?.activity.as_ref()? {
                        Activity::$activity(state) => Some(state),
                        _ => None,
                    }
                }
            )*
        }
    };
}

current_activity! {
    infiltrate: Infiltrate(Infiltrate);
    subvert: Subvert(Subvert);
    transport: Transport(Transport);
    air_strike: AirStrike(AirStrike);
    reprisal: Reprisal(Reprisal);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R 2.3.6: a faction that has paid for an Operation may execute an additional, free,
    /// Limited Operation at once, and the first then goes on.
    #[test]
    fn an_operation_waits_while_a_second_by_its_faction_runs_to_its_end() {
        let mut resources = [10; 4];
        let mut operations = Operations::default();
        operations.open(false, Steps::Rally(PaidRally::new(Faction::Directorio)));
        operations.pay(1, &mut resources);
        operations.pay(1, &mut resources);
        operations.set_activity(Activity::Subvert(Subvert::Used(subvert::Subverted {
            space: "camaguey-province".into(),
            gained: 1,
        })));
        operations.mark_side_effect();
        let rally = operations.current().unwrap().clone();
        let known = |operation: &OperationInProgress| {
            (
                operation.faction(),
                operation.operation(),
                operation.limited(),
                operation.free(),
                operation.paid(),
                operation.special_activity(),
            )
        };
        let subvert = Some(SpecialActivity::Subvert);
        assert_eq!(
            known(&rally),
            (
                Faction::Directorio,
                Operation::Rally,
                false,
                false,
                2,
                subvert
            )
        );

        // The second may be of the first's type (R 2.3.6), and neither writes into the other.
        operations.open_free(true, Steps::Rally(PaidRally::new(Faction::Directorio)));
        assert!(!operations.committed());
        operations.pay(1, &mut resources);
        let free = operations.current().unwrap().clone();
        assert_eq!(
            known(&free),
            (Faction::Directorio, Operation::Rally, true, true, 0, None)
        );
        assert_eq!(operations.waiting(), Some(&rally));

        // A save between the two holds both.
        let saved = serde_json::to_string(&operations).unwrap();
        let mut operations: Operations = serde_json::from_str(&saved).unwrap();
        assert_eq!(operations.current(), Some(&free));
        assert_eq!(operations.waiting(), Some(&rally));

        operations.finish();
        assert_eq!(operations.current(), Some(&rally));
        assert_eq!(operations.waiting(), None);
        operations.pay(1, &mut resources);
        assert_eq!(operations.current().unwrap().paid(), 3);
        assert_eq!(resources, [10, 10, 7, 10]);
        operations.finish();
        assert_eq!(operations.current(), None);
    }

    /// Back from the second Operation leaves the first as it was (R 2.3.6).
    #[test]
    fn leaving_the_second_operation_returns_to_the_first() {
        let mut operations = Operations::default();
        operations.open(false, Steps::Rally(PaidRally::new(Faction::Directorio)));
        operations.pay(1, &mut [10; 4]);
        let first = operations.clone();
        operations.open_free(true, Steps::March(March::open(Faction::Directorio)));
        operations.leave();
        assert_eq!(operations, first);
    }
}
