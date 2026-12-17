//! What Government's Special Activities on Alberto Bayo share (R 4.1): Transport
//! (R 4.2.1), Air Strike (R 4.2.2) and Reprisal (R 4.2.3), which [`SPECIAL_ACTIVITIES`]
//! lists. An Operation takes 1 type of Special Activity, once, immediately before,
//! during or immediately after it; none accompanies a Limited Operation (R 2.3.5).
use super::*;

/// A Government Special Activity (R 4.2): its row on the action choice, the action that
/// opens it inside a card-17 Operation once this build plays it, and the name the panel's
/// instructions give it. Only the tabletop reads it.
#[cfg(feature = "tabletop")]
pub(crate) struct GovernmentSpecialActivity {
    pub menu: &'static str,
    pub open: Option<&'static str>,
    pub name: &'static str,
}

/// Every Government Special Activity, in the menu's order: the one list read by the
/// panel's instructions and disabled rows (`tabletop::choice`, CODING_STANDARDS.md
/// "Special Activity instruction parity") and by the discovery invariant that checks
/// them. That invariant fails on a Government Special Activity row missing here, and on
/// an opener labelled with a listed name whose action is not that entry's `open`.
/// Adding one: `docs/agents/special-activities.md`.
#[cfg(feature = "tabletop")]
pub(crate) const SPECIAL_ACTIVITIES: [GovernmentSpecialActivity; 3] = [
    GovernmentSpecialActivity {
        menu: "government:transport",
        open: Some(transport::OPEN),
        name: "Transport",
    },
    GovernmentSpecialActivity {
        menu: "government:air-strike",
        open: Some(air_strike::OPEN),
        name: "Air Strike",
    },
    GovernmentSpecialActivity {
        menu: "government:reprisal",
        open: Some(reprisal::OPEN),
        name: "Reprisal",
    },
];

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

/// Government's finished Operation on card 17, kept from its Finish until card 18 starts so
/// that its ended panel can list what it did (#656): the Operation's own state at Finish
/// (an Assault keeps its own, in `Game::assault`) and the Special Activity it took.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FinishedOperation {
    steps: FinishedSteps,
    #[serde(deserialize_with = "Option::deserialize")]
    transport: Option<TransportOutcome>,
    #[serde(deserialize_with = "Option::deserialize")]
    air_strike: Option<AirStrikeOutcome>,
    #[serde(deserialize_with = "Option::deserialize")]
    reprisal: Option<ReprisalOutcome>,
    /// Where its Special Activity committed, when one was used.
    #[serde(deserialize_with = "Option::deserialize")]
    activity_after: Option<OperationProgress>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum FinishedSteps {
    Train(train::Train),
    Garrison(garrison::Garrison),
    Sweep(sweep::Sweep),
    Assault,
}

/// [`FinishedOperation`] as `Observation::finished_operation` publishes it.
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

impl FinishedOperation {
    pub(super) fn view(&self) -> FinishedOperationView {
        let (operation, train, garrison, sweep) = match &self.steps {
            FinishedSteps::Train(t) => (Operation::Train, Some(t.view()), None, None),
            FinishedSteps::Garrison(g) => (Operation::Garrison, None, Some(g.view()), None),
            FinishedSteps::Sweep(s) => (Operation::Sweep, None, None, Some(s.view())),
            FinishedSteps::Assault => (Operation::Assault, None, None, None),
        };
        FinishedOperationView {
            operation,
            train,
            garrison,
            sweep,
            transport: self.transport.clone(),
            air_strike: self.air_strike.clone(),
            reprisal: self.reprisal.clone(),
            activity_after: self.activity_after,
        }
    }
}

impl Game {
    /// How far the open Government Operation has gone ([`OperationProgress`]).
    fn government_operation_progress(&self) -> OperationProgress {
        if let Some(train) = &self.train {
            return OperationProgress {
                paid: train.paid.len(),
                activations: 0,
                follow_up: !matches!(train.follow_up, train::TrainFollowUp::None),
            };
        }
        if let Some(garrison) = &self.garrison {
            return OperationProgress {
                paid: usize::from(garrison.paid.is_some()),
                activations: garrison.activations.len(),
                follow_up: garrison.assault_outcome.is_some(),
            };
        }
        if let Some(sweep) = &self.sweep {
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
            || self.transport.is_some()
            || self.air_strike.is_some()
            || self.reprisal.is_some()
        {
            return false;
        }
        if let Some(train) = &self.train {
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
        if let Some(garrison) = &self.garrison {
            return match &garrison.phase {
                garrison::GarrisonPhase::PlanningOrigin
                | garrison::GarrisonPhase::Activating { .. }
                | garrison::GarrisonPhase::OptionalAssault
                | garrison::GarrisonPhase::AssaultDone => true,
                garrison::GarrisonPhase::PlanningDestination { .. }
                | garrison::GarrisonPhase::PlanningQuantity { .. } => false,
            };
        }
        if let Some(sweep) = &self.sweep {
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

    /// Whether the open Government Operation is a Limited Operation (R 2.3.5).
    pub(super) fn government_operation_limited(&self) -> bool {
        if self.train.is_some() {
            self.train_limited()
        } else if self.garrison.is_some() {
            self.garrison_limited()
        } else if self.sweep.is_some() {
            self.sweep_limited()
        } else {
            self.assault_open() && self.assault_limited()
        }
    }

    /// Whether the currently open Government Operation has already paid for a space.
    pub(super) fn government_operation_paid(&self) -> bool {
        if let Some(train) = &self.train {
            return !train.paid.is_empty();
        }
        if let Some(garrison) = &self.garrison {
            return garrison.paid.is_some();
        }
        if let Some(sweep) = &self.sweep {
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
        self.activity_after = Some(self.government_operation_progress());
        if let Some(train) = &mut self.train {
            if train.paid.is_empty() {
                train.side_effect_committed = true;
            }
            return;
        }
        if self.garrison.is_some() {
            self.update_garrison_after_activity(moved_troops);
            return;
        }
        if self.sweep.is_some() {
            self.update_sweep_after_activity(moved_troops);
            return;
        }
        if self.assault_open() {
            self.mark_assault_activity_committed();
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

    /// Records Government's finished Operation with its Special Activity, when one was
    /// used (R 2.3.4, 4.1), and clears the three Special Activity states. On card 17, keeps
    /// what the Operation and its Special Activity did as [`FinishedOperation`], whether
    /// or not one was used, before the Operation's Finish clears its state (#656). Returns whether a
    /// Special Activity was recorded; otherwise the caller records the Operation.
    pub(super) fn record_with_special_activity(&mut self, operation: Operation) -> bool {
        let used = self.government_special_activity();
        let steps = match operation {
            Operation::Train => self.train.clone().map(FinishedSteps::Train),
            Operation::Garrison => self.garrison.clone().map(FinishedSteps::Garrison),
            Operation::Sweep => self.sweep.clone().map(FinishedSteps::Sweep),
            Operation::Assault => Some(FinishedSteps::Assault),
            _ => None,
        };
        // Only card 17's ended panel reads the record; card 18's Assault keeps none (#545).
        if self.current_card == 17 {
            self.finished_operation = steps.map(|steps| FinishedOperation {
                steps,
                transport: self.transport_outcome().cloned(),
                air_strike: self.air_strike_outcome().cloned(),
                reprisal: self.reprisal_outcome().cloned(),
                activity_after: self.activity_after,
            });
        }
        self.transport = None;
        self.air_strike = None;
        self.reprisal = None;
        self.activity_after = None;
        match used {
            Some(activity) => {
                self.sequence.record(
                    Faction::Government,
                    CardActionKind::OperationWithSpecialActivity {
                        operation,
                        special_activity: Some(activity),
                    },
                );
                true
            }
            None => false,
        }
    }

    /// Leaves the three Special Activity states, as going back from an Operation does.
    pub(super) fn clear_government_activity(&mut self) {
        self.transport = None;
        self.air_strike = None;
        self.reprisal = None;
        self.activity_after = None;
    }
}
