//! What Government's Special Activities share (R 4.1): Transport
//! (R 4.2.1), Air Strike (R 4.2.2) and Reprisal (R 4.2.3). An Operation takes 1 type of
//! Special Activity, once, immediately before, during or immediately after it; none
//! accompanies a Limited Operation (R 2.3.5). `special_activities::SPECIAL_ACTIVITIES`
//! lists them for the tabletop.
use super::*;
use air_strike::AirStrike;
use reprisal::Reprisal;
use transport::Transport;

/// How far an Operation had gone when its Special Activity committed, which R 4.1
/// lets come "at any one time immediately before, during, or immediately after" it (#656), or
/// when the free Operation of its Launder had its first effect (#806, #807).
/// Each count only grows while the Operation is open, so a step committed before then
/// counts within these.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationProgress {
    /// Train's, Assault's, Rally's, Attack's or Construct's paid spaces, March's moved groups,
    /// the spaces where Terror resolved, or 1 once Garrison or Sweep has paid for its moves.
    pub paid: usize,
    /// Whether Garrison, Sweep or March had paid ahead and its pieces had not moved yet: a
    /// payment can come apart from the moves where a Launder may follow it (R 2.3.6).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub before_moves: bool,
    /// Garrison's or Sweep's resolved Activations.
    pub activations: usize,
    /// Train's Base or Civic Action had begun, or Garrison's free Assault was done.
    pub follow_up: bool,
}

/// Government's finished Operation with its Special Activity, as
/// `Observation::finished_operation` publishes it from its Finish until the card turns
/// (#656). An Assault's paid spaces are in
/// `Observation::assault_paid`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FinishedOperationView {
    pub operation: Operation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub train: Option<TrainView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub garrison: Option<GarrisonView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sweep: Option<SweepView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<TransportOutcome>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub air_strike: Option<AirStrikeOutcome>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reprisal: Option<ReprisalOutcome>,
    /// How far the Operation had gone when its Special Activity committed, or its Launder's free
    /// Operation had its first effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_after: Option<OperationProgress>,
}

impl OperationInProgress {
    /// What [`FinishedOperationView`] says of it: `None` unless it is one of Government's.
    pub(super) fn finished_view(&self) -> Option<FinishedOperationView> {
        let (train, garrison, sweep) = match self.steps() {
            Steps::Train(train) => (Some(train.view()), None, None),
            Steps::Garrison(garrison) => (None, Some(garrison.view()), None),
            Steps::Sweep(sweep) => (None, None, Some(sweep.view())),
            Steps::Assault(_) => (None, None, None),
            _ => return None,
        };
        let (mut transport, mut air_strike, mut reprisal) = (None, None, None);
        match self.activity() {
            Some(Activity::Transport(Transport::Used(done))) => transport = Some(done.clone()),
            Some(Activity::AirStrike(AirStrike::Used(done))) => air_strike = Some(done.clone()),
            Some(Activity::Reprisal(Reprisal::Used(done))) => reprisal = Some(done.clone()),
            _ => {}
        }
        Some(FinishedOperationView {
            operation: self.operation(),
            train,
            garrison,
            sweep,
            transport,
            air_strike,
            reprisal,
            activity_after: self.activity_after(),
        })
    }
}

impl OperationInProgress {
    /// How far this Operation has gone ([`OperationProgress`]).
    pub(super) fn progress(&self) -> OperationProgress {
        let of = OperationProgress::default();
        match self.steps() {
            Steps::Train(train) => OperationProgress {
                paid: train.paid.len(),
                follow_up: !matches!(train.follow_up, train::TrainFollowUp::None),
                ..of
            },
            Steps::Garrison(garrison) => OperationProgress {
                paid: usize::from(garrison.paid.is_some()),
                before_moves: garrison.paid.is_some() && !garrison.moved,
                activations: garrison.activations.len(),
                follow_up: garrison.assault_outcome.is_some(),
            },
            Steps::Sweep(sweep) => OperationProgress {
                paid: usize::from(sweep.paid.is_some()),
                before_moves: sweep.paid.is_some() && !sweep.moved,
                activations: sweep.activations.len(),
                ..of
            },
            Steps::Assault(assault) => OperationProgress {
                paid: assault.paid.len(),
                ..of
            },
            Steps::Rally(rally) => OperationProgress {
                paid: rally.resolutions.len(),
                ..of
            },
            Steps::March(march) => OperationProgress {
                paid: march.resolved_group_count(),
                before_moves: march.has_paid_ahead() && !march.has_moved(),
                ..of
            },
            Steps::Attack(attack) => OperationProgress {
                paid: attack
                    .spaces()
                    .iter()
                    .filter(|s| s.result.is_some())
                    .count(),
                ..of
            },
            Steps::Terror(terror) => OperationProgress {
                paid: terror.resolved().len(),
                ..of
            },
            Steps::Construct(construct) => OperationProgress {
                paid: construct.paid_count(),
                ..of
            },
            Steps::EventRally(_) => unreachable!("an Event Rally cannot Launder"),
        }
    }
}

impl Game {
    /// Government's finished Operation for the seat, even if another faction acted later. The
    /// free one of a Launder is in `Observation::launder`.
    pub(super) fn finished_operation_view(&self) -> Option<FinishedOperationView> {
        self.operations
            .finished()
            .filter(|operation| !operation.laundered())
            .find_map(OperationInProgress::finished_view)
    }

    /// Whether the open Government Operation is in a phase where a Special
    /// Activity's row belongs on its step list and none is open or used (R 4.1): once
    /// Transport, Air Strike or Reprisal is open or committed, none is offered again.
    pub(super) fn government_activity_phase(&self) -> bool {
        let activity = (self.operations.current()).and_then(OperationInProgress::activity);
        activity.is_none() && self.government_steps_open()
    }

    /// Whether the open Government Operation shows its step list, and no half-made choice: the
    /// rows of its Special Activities and of Launder belong there.
    pub(super) fn government_steps_open(&self) -> bool {
        if self.transfer.is_some() || self.removal.is_some() {
            return false;
        }
        if let Some(train) = self.operations.train() {
            return match &train.phase {
                train::TrainPhase::SelectingSpace
                | train::TrainPhase::CivicActionActive
                | train::TrainPhase::FollowUpDone => true,
                train::TrainPhase::PlacingCubes { paid, .. } => *paid,
                train::TrainPhase::ChoosingBaseSpace
                | train::TrainPhase::ChoosingBaseCubes { .. }
                | train::TrainPhase::AssigningBaseCash(_)
                | train::TrainPhase::ChoosingCivicSpace => false,
            };
        }
        if let Some(garrison) = self.operations.garrison() {
            return match &garrison.phase {
                garrison::GarrisonPhase::PlanningOrigin
                | garrison::GarrisonPhase::Activating { .. }
                | garrison::GarrisonPhase::OptionalAssault
                | garrison::GarrisonPhase::AssaultDone => true,
                garrison::GarrisonPhase::PlanningDestination { .. }
                | garrison::GarrisonPhase::PlanningQuantity { .. }
                | garrison::GarrisonPhase::ResolvingAssault { .. } => false,
            };
        }
        if let Some(sweep) = self.operations.sweep() {
            return match &sweep.phase {
                sweep::SweepPhase::Planning
                | sweep::SweepPhase::Activating { .. }
                | sweep::SweepPhase::Done => true,
                sweep::SweepPhase::PlanningOrigin { .. }
                | sweep::SweepPhase::PlanningQuantity { .. } => false,
            };
        }
        self.assault_open() && self.cash_removal.is_none()
    }

    /// Whether the currently open Government Operation has already paid for a space.
    pub(super) fn government_operation_paid(&self) -> bool {
        self.operations
            .current()
            .is_some_and(|operation| operation.paid() > 0)
    }

    /// Updates the accompanying Government Operation after Transport, Air Strike or Reprisal
    /// commits:
    /// - Records how far the Operation had gone ([`OperationProgress`]) to order its steps.
    /// - Marks the effect, which closes `Back` and keeps `coin_cost()` from outgoing transfers
    ///   until the Operation has paid.
    /// - When `moved_troops` (Transport), clears the stale uncommitted planned moves in
    ///   Garrison and Sweep (preserving selected Sweep destinations). Air Strike and
    ///   Reprisal move no cube, so their plans stand.
    /// - Refreshes pending Activation spaces in Garrison (until its free Assault) and Sweep
    ///   (`Activating` or `Done`), supporting Oerjan BGG #1849404 and #2239116.
    ///
    /// Assault and Garrison's free Assault read the board when offered, so an Air Strike's
    /// removal or a Reprisal's relocation re-evaluates their targets without further
    /// bookkeeping.
    pub(super) fn after_government_activity_commit(&mut self, moved_troops: bool) {
        let operation = self.operations.current();
        let progress = operation.expect("its Operation is open").progress();
        self.operations.set_activity_after(progress);
        self.operations.mark_side_effect();
        self.update_garrison_after_activity(moved_troops);
        self.update_sweep_after_activity(moved_troops);
    }

    /// The Special Activity Government committed in its open Operation, if any.
    pub(super) fn government_special_activity(&self) -> Option<SpecialActivity> {
        self.operations
            .current()
            .filter(|operation| operation.faction() == Faction::Government)?
            .special_activity()
    }

    /// The committed Special Activity's line in a Finish summary: "Transport · Havana →
    /// Oriente · 3 Troops" or "Air Strike · Oriente · 26July Active Guerrilla removed".
    pub(super) fn government_activity_summary(&self) -> Option<String> {
        if let Some(t) = self.transport_outcome() {
            return Some(t.summary(
                &self.space_named(&t.origin).name,
                &self.space_named(&t.destination).name,
            ));
        }
        if let Some(strike) = self.air_strike_outcome() {
            return Some(strike.summary(&self.space_named(&strike.space).name));
        }
        self.reprisal_outcome().map(|r| self.reprisal_summary(r))
    }

    /// Notes appended when Transport, Air Strike or Reprisal commits before the accompanying
    /// Operation has paid.
    pub(super) fn government_activity_owed_note(&self) -> Option<&'static str> {
        if self.train_payment_owed() {
            Some("Government still owes a paid Train space (R 4.1).")
        } else if self.garrison_payment_owed() {
            Some("Government still owes Garrison payment (R 4.1).")
        } else if self.sweep_payment_owed() {
            Some("Government still owes Sweep payment (R 4.1).")
        } else if self.assault_payment_owed() {
            Some("Government still owes a paid Assault space (R 4.1).")
        } else {
            None
        }
    }
}
