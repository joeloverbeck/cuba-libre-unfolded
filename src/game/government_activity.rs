//! What Government's Special Activities on Alberto Bayo share (R 4.1): Transport
//! (R 4.2.1) and Air Strike (R 4.2.2) are playable; [`SPECIAL_ACTIVITIES`] lists them
//! with Reprisal (R 4.2.3). An Operation takes 1 type of Special Activity,
//! once, immediately before, during or immediately after it; neither accompanies a
//! Limited Operation (R 2.3.5).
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
    // Inspection-only until #555.
    GovernmentSpecialActivity {
        menu: "government:reprisal",
        open: None,
        name: "Reprisal",
    },
];

impl Game {
    /// Whether the open Government Operation on card 17 is in a phase where a Special
    /// Activity's row belongs on its step list and none is open or used (R 4.1): once
    /// Transport or Air Strike is open or committed, neither is offered again.
    pub(super) fn government_activity_phase(&self) -> bool {
        if self.current_card != 17
            || self.transfer.is_some()
            || self.removal.is_some()
            || self.transport.is_some()
            || self.air_strike.is_some()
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

    /// Updates the accompanying Government Operation after Transport or Air Strike
    /// commits:
    /// - Marks `side_effect_committed = true` when the Operation has not yet paid,
    ///   closing `Back` and reserving `coin_cost()` in outgoing transfers.
    /// - When `moved_troops` (Transport), clears the stale uncommitted planned moves in
    ///   Garrison and Sweep (preserving selected Sweep destinations). Air Strike moves no
    ///   cube, so its plans stand.
    /// - Refreshes pending Activation spaces in Garrison (`Activating`) and Sweep
    ///   (`Activating` or `Done`, supporting Oerjan BGG #1849404 and #2239116).
    ///
    /// Assault and Garrison's free Assault read the board when offered, so an Air Strike's
    /// removal re-evaluates their targets without further bookkeeping.
    pub(super) fn after_government_activity_commit(&mut self, moved_troops: bool) {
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
        self.air_strike_outcome()
            .map(|strike| strike.summary(&self.space_named(&strike.space).name))
    }

    /// Notes appended when Transport or Air Strike commits before the accompanying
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
    /// used (R 2.3.4, 4.1), and clears both Special Activity states.
    pub(super) fn record_with_special_activity(&mut self, operation: Operation) -> bool {
        let used = self.government_special_activity();
        self.transport = None;
        self.air_strike = None;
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

    /// Leaves both Special Activity states, as going back from an Operation does.
    pub(super) fn clear_government_activity(&mut self) {
        self.transport = None;
        self.air_strike = None;
    }
}
