//! What Government's Special Activities on Alberto Bayo share (R 4.1): Transport
//! (R 4.2.1), Air Strike (R 4.2.2) and Reprisal (R 4.2.3). An Operation takes 1 type of
//! Special Activity, once, immediately before, during or immediately after it; none
//! accompanies a Limited Operation (R 2.3.5). `special_activities::SPECIAL_ACTIVITIES`
//! lists them for the tabletop.
use super::*;
use air_strike::AirStrike;
use reprisal::Reprisal;
use transport::Transport;

/// How far Government's Operation had gone when its Special Activity committed, which R 4.1
/// lets come "at any one time immediately before, during, or immediately after" it (#656).
/// Each count only grows while the Operation is open, so a step committed before the
/// Special Activity counts within these.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationProgress {
    /// Train's or Assault's paid spaces, or 1 once Garrison or Sweep has paid for its moves.
    pub paid: usize,
    /// Garrison's or Sweep's resolved Activations.
    pub activations: usize,
    /// Train's Base or Civic Action had begun, or Garrison's free Assault was done.
    pub follow_up: bool,
}

/// Government's finished Operation on card 17 with its Special Activity, as
/// `Observation::finished_operation` publishes it from its Finish until the card turns, so that
/// its ended panel can list what it did (#656). An Assault's paid spaces are in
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
    /// How far the Operation had gone when its Special Activity committed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_after: Option<OperationProgress>,
}

impl OperationInProgress {
    /// What [`FinishedOperationView`] says of it: `None` unless it is one of Government's.
    fn finished_view(&self) -> Option<FinishedOperationView> {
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

impl Game {
    /// Government's finished Operation. Only card 17's ended panel reads it (#545).
    pub(super) fn finished_operation_view(&self) -> Option<FinishedOperationView> {
        if self.current_card != 17 {
            return None;
        }
        self.operations
            .finished()
            .find_map(OperationInProgress::finished_view)
    }

    /// How far the open Government Operation has gone ([`OperationProgress`]).
    fn government_operation_progress(&self) -> OperationProgress {
        if let Some(train) = self.operations.train() {
            return OperationProgress {
                paid: train.paid.len(),
                activations: 0,
                follow_up: !matches!(train.follow_up, train::TrainFollowUp::None),
            };
        }
        if let Some(garrison) = self.operations.garrison() {
            return OperationProgress {
                paid: usize::from(garrison.paid.is_some()),
                activations: garrison.activations.len(),
                follow_up: garrison.assault_outcome.is_some(),
            };
        }
        if let Some(sweep) = self.operations.sweep() {
            return OperationProgress {
                paid: usize::from(sweep.paid.is_some()),
                activations: sweep.activations.len(),
                follow_up: false,
            };
        }
        OperationProgress {
            paid: self.assault_paid().len(),
            ..OperationProgress::default()
        }
    }

    /// Whether the open Government Operation on card 17 is in a phase where a Special
    /// Activity's row belongs on its step list and none is open or used (R 4.1): once
    /// Transport, Air Strike or Reprisal is open or committed, none is offered again.
    pub(super) fn government_activity_phase(&self) -> bool {
        if self.current_card != 17
            || self.transfer.is_some()
            || self.removal.is_some()
            || self
                .operations
                .current()
                .is_some_and(|operation| operation.activity().is_some())
        {
            return false;
        }
        if let Some(train) = self.operations.train() {
            return match &train.phase {
                train::TrainPhase::SelectingSpace
                | train::TrainPhase::CivicActionActive
                | train::TrainPhase::FollowUpDone => true,
                train::TrainPhase::PlacingCubes { .. }
                | train::TrainPhase::ChoosingBaseSpace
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
                | garrison::GarrisonPhase::PlanningQuantity { .. } => false,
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
        self.assault_open()
    }

    /// Whether the currently open Government Operation has already paid for a space.
    pub(super) fn government_operation_paid(&self) -> bool {
        if let Some(train) = self.operations.train() {
            return !train.paid.is_empty();
        }
        if let Some(garrison) = self.operations.garrison() {
            return garrison.paid.is_some();
        }
        if let Some(sweep) = self.operations.sweep() {
            return sweep.paid.is_some();
        }
        if self.assault_open() {
            return !self.assault_payment_owed();
        }
        false
    }

    /// Updates the accompanying Government Operation after Transport, Air Strike or Reprisal
    /// commits:
    /// - Records how far the Operation had gone ([`OperationProgress`]), for its ended
    ///   panel (#656).
    /// - Marks `side_effect_committed = true` when the Operation has not yet paid,
    ///   closing `Back` and reserving `coin_cost()` in outgoing transfers.
    /// - When `moved_troops` (Transport), clears the stale uncommitted planned moves in
    ///   Garrison and Sweep (preserving selected Sweep destinations). Air Strike and
    ///   Reprisal move no cube, so their plans stand.
    /// - Refreshes pending Activation spaces in Garrison (`Activating`) and Sweep
    ///   (`Activating` or `Done`, supporting Oerjan BGG #1849404 and #2239116).
    ///
    /// Assault and Garrison's free Assault read the board when offered, so an Air Strike's
    /// removal or a Reprisal's relocation re-evaluates their targets without further
    /// bookkeeping.
    pub(super) fn after_government_activity_commit(&mut self, moved_troops: bool) {
        let progress = self.government_operation_progress();
        self.operations.set_activity_after(progress);
        if let Some(train) = self.operations.train_mut() {
            train.side_effect_committed |= train.paid.is_empty();
            return;
        }
        if self.operations.garrison().is_some() {
            self.update_garrison_after_activity(moved_troops);
            return;
        }
        if self.operations.sweep().is_some() {
            self.update_sweep_after_activity(moved_troops);
            return;
        }
        if self.assault_open() {
            self.operations.mark_side_effect();
        }
    }

    /// The Special Activity Government committed in its open Operation, if any.
    pub(super) fn government_special_activity(&self) -> Option<SpecialActivity> {
        if self.transported() {
            Some(SpecialActivity::Transport)
        } else if self.air_struck() {
            Some(SpecialActivity::AirStrike)
        } else if self.reprisal_used() {
            Some(SpecialActivity::Reprisal)
        } else {
            None
        }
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
