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
use reprisal::Reprisal;
use subvert::Subvert;
use transport::Transport;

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
    /// Strike or Reprisal (#656), 26July's Infiltrate (#791), or Directorio's Subvert or
    /// Assassinate (#813).
    #[serde(deserialize_with = "Option::deserialize")]
    activity_after: Option<OperationProgress>,
}

/// How far an Operation has gone, in its own terms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Steps {
    M26Terror(M26Terror),
    DirectorioTerror(directorio_terror::DirectorioTerror),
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

/// 26July's Terror on *Alberto Bayo* and its Kidnap (R 3.3.4, 4.3.3).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct M26Terror {
    /// The spaces where it resolved, in the order resolved (#171): the execution panel lists
    /// them so, which the map's markers cannot tell.
    pub(super) resolved: Vec<Resolved>,
    /// Kidnap opened and not yet rolled or cancelled (#63). Opening consumes no randomness;
    /// only the roll does.
    pub(super) kidnap_open: bool,
    #[serde(deserialize_with = "Option::deserialize")]
    pub(super) kidnap: Option<Kidnap>,
}

impl M26Terror {
    fn committed(&self) -> bool {
        self.kidnap.is_some() || !self.resolved.is_empty()
    }
}

impl Steps {
    /// Which Operation of R 3 they are.
    pub(super) fn operation(&self) -> Operation {
        match self {
            Steps::M26Terror(_) | Steps::DirectorioTerror(_) => Operation::Terror,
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
            Steps::M26Terror(terror) => terror.committed(),
            Steps::DirectorioTerror(terror) => terror.committed(),
            Steps::Attack(attack) => !attack.selecting(),
            Steps::March(march) => march.has_moved(),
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
            Steps::M26Terror(_) => Faction::M26,
            Steps::DirectorioTerror(_) => Faction::Directorio,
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

    /// Whether its payments are over and its faction decides whether to Launder Cash
    /// (R 2.3.6).
    pub(super) fn launder_pending(&self) -> bool {
        match &self.steps {
            Steps::Rally(rally) => rally.launder_pending,
            Steps::Construct(construct) => construct.launder_pending,
            // This build offers the decision after those two only.
            Steps::M26Terror(_)
            | Steps::DirectorioTerror(_)
            | Steps::Attack(_)
            | Steps::March(_)
            | Steps::EventRally(_)
            | Steps::Train(_)
            | Steps::Garrison(_)
            | Steps::Sweep(_)
            | Steps::Assault(_) => false,
        }
    }

    /// The Special Activity committed in it (R 4.1). The match has an arm for each Operation,
    /// so a new one must say which Special Activities it can take (#756).
    pub(super) fn special_activity(&self) -> Option<SpecialActivity> {
        match &self.steps {
            Steps::M26Terror(terror) => terror.kidnap.as_ref().map(|_| SpecialActivity::Kidnap),
            Steps::DirectorioTerror(terror) => terror
                .assassinated()
                .then_some(SpecialActivity::Assassinate),
            // Only Ambush resolves an Attack without a die.
            Steps::Attack(attack) => matches!(attack, Attack::Resolved { face: None, .. })
                .then_some(SpecialActivity::Ambush),
            Steps::Rally(PaidRally {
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

    /// The state of the Special Activity that Syndicate's Rally or Construct may take.
    pub(super) fn syndicate_activity(&self) -> Option<&SyndicateActivity> {
        match &self.steps {
            Steps::Rally(rally) => rally.activity.as_ref(),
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

    /// The Operation in progress.
    pub(super) fn current(&self) -> Option<&OperationInProgress> {
        self.unfinished().next_back()
    }

    fn current_mut(&mut self) -> Option<&mut OperationInProgress> {
        self.0
            .iter_mut()
            .rev()
            .find(|operation| !operation.finished)
    }

    /// The Operation that waits while the one in progress runs to its end.
    pub(super) fn waiting(&self) -> Option<&OperationInProgress> {
        self.unfinished().rev().nth(1)
    }

    /// The card's Operations: the one in progress first, then the others from the last opened.
    pub(super) fn newest_first(&self) -> impl Iterator<Item = &OperationInProgress> {
        let current = self.0.iter().rposition(|operation| !operation.finished);
        let others = (0..self.0.len())
            .rev()
            .filter(move |at| Some(*at) != current);
        current.into_iter().chain(others).map(|at| &self.0[at])
    }

    /// What `read` finds in the steps of the first of [`Self::newest_first`] that has it.
    pub(super) fn latest<'a, T>(&'a self, read: impl Fn(&'a Steps) -> Option<T>) -> Option<T> {
        self.newest_first()
            .find_map(|operation| read(&operation.steps))
    }

    pub(super) fn finished(&self) -> impl Iterator<Item = &OperationInProgress> {
        self.0.iter().filter(|operation| operation.finished)
    }

    /// Whether the card has had no Operation, finished or not.
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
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

    /// Ends the Operation in progress. One that waited goes on where it stopped.
    pub(super) fn finish(&mut self) {
        self.current_mut().expect("an Operation finishes").finished = true;
    }

    /// Withdraws the Operation in progress, which has done nothing.
    pub(super) fn leave(&mut self) {
        let at = self.0.iter().rposition(|operation| !operation.finished);
        self.0.remove(at.expect("an Operation is left"));
    }

    /// Clears the card's Operations as `next` turns up. Pact of Caracas still reads 26July's
    /// Terror and the Event's Rally on *Alberto Bayo* (`Game::pact_plays_on`), so those stay
    /// through card 18.
    pub(super) fn turn_card(&mut self, next: u8) {
        self.0.retain(|operation| {
            next == 18 && matches!(operation.steps, Steps::M26Terror(_) | Steps::EventRally(_))
        });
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
    m26_terror, m26_terror_mut: M26Terror(M26Terror);
    directorio_terror, directorio_terror_mut: DirectorioTerror(directorio_terror::DirectorioTerror);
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
    /// Limited Operation at once, and the first then goes on. No player can do so yet.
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
        operations.rally_mut().unwrap().launder_pending = true;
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
