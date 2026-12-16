//! Government's Transport Special Activity on Alberto Bayo (R 4.1, 4.1.1, 4.2.1).
//!
//! Moves 1 to 3 Government Troops (never Police) from 1 City or Province with a
//! Government Base (no Government Control required on origin; Insurgent Bases and
//! Syndicate Casinos excluded) to any 1 other space on the map (City, Province or
//! Economic Center; no adjacency required), recalculating Control immediately (R 1.7).
//! Accompanies Train, Garrison, Sweep or Assault immediately before, during or
//! immediately after the Operation, once per Operation, and is excluded from Limited
//! Operations (R 2.3.5, 4.1).
use super::sweep::troops_words;
use super::*;

pub(crate) const OPEN: &str = "transport";
pub(crate) const ORIGIN_PREFIX: &str = "transport:origin:";
pub(crate) const MOVE_PREFIX: &str = "transport:move:";
pub(crate) const CHANGE_ORIGIN: &str = "transport:change-origin";
pub(crate) const CANCEL: &str = "transport:cancel";

const FACTION: Faction = Faction::Government;
const RULE: &str = "R 4.1, 4.2.1";
const LIMITED_RULE: &str = "R 2.3.5, 4.1, 4.2.1";
const MAX_TROOPS: u8 = 3;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransportOutcome {
    pub origin: String,
    pub destination: String,
    pub troops: u8,
}

impl TransportOutcome {
    pub fn summary(&self, origin_name: &str, destination_name: &str) -> String {
        format!(
            "Transport · {origin_name} → {destination_name} · {}",
            troops_words(self.troops)
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum TransportPhaseView {
    SelectingOrigin,
    SelectingDestination,
    Used,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TransportView {
    pub phase: TransportPhaseView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<TransportOutcome>,
}

impl TransportView {
    /// Whether Transport is currently open awaiting origin or destination map selection.
    pub fn is_open(&self) -> bool {
        matches!(
            self.phase,
            TransportPhaseView::SelectingOrigin | TransportPhaseView::SelectingDestination
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Transport {
    SelectingOrigin,
    SelectingDestination { origin: String },
    Used(TransportOutcome),
}

/// Whether `action` commits a Transport move (`transport:move:<dest>:<count>`).
pub(super) fn resolves(action: &str) -> bool {
    action.starts_with(MOVE_PREFIX)
}

fn is_city_or_govt_base(space: &Space) -> bool {
    space.terrain == Terrain::City || total(&space.pieces, FACTION, Kind::Base) > 0
}

fn origin_has_troop_cash(space: &Space) -> bool {
    space
        .cash
        .iter()
        .any(|h| h.faction == FACTION && h.kind == Kind::Troops)
}

/// Why `space` cannot be chosen as a Transport origin now (R 4.2.1, 4.5.2).
fn transport_origin_refusal(space: &Space) -> Option<&'static str> {
    if !is_city_or_govt_base(space) {
        Some("Transport origin must be a City or a Province with a Government Base (R 4.2.1).")
    } else if total(&space.pieces, FACTION, Kind::Troops) == 0 {
        Some("No Government Troops in this space to Transport (R 4.2.1).")
    } else if origin_has_troop_cash(space) {
        Some(
            "Transporting Government Troops that hold Cash is not supported in this build (R 4.2.1, 4.5.2; #553).",
        )
    } else {
        None
    }
}

impl Game {
    pub(crate) fn selecting_transport(&self) -> bool {
        matches!(
            self.transport,
            Some(Transport::SelectingOrigin | Transport::SelectingDestination { .. })
        )
    }

    pub(super) fn transported(&self) -> bool {
        matches!(self.transport, Some(Transport::Used(_)))
    }

    pub(super) fn transport_outcome(&self) -> Option<&TransportOutcome> {
        match &self.transport {
            Some(Transport::Used(outcome)) => Some(outcome),
            _ => None,
        }
    }

    pub(super) fn transport_view(&self) -> Option<TransportView> {
        match &self.transport {
            None => None,
            Some(Transport::SelectingOrigin) => Some(TransportView {
                phase: TransportPhaseView::SelectingOrigin,
                origin: None,
                outcome: None,
            }),
            Some(Transport::SelectingDestination { origin }) => Some(TransportView {
                phase: TransportPhaseView::SelectingDestination,
                origin: Some(origin.clone()),
                outcome: None,
            }),
            Some(Transport::Used(outcome)) => Some(TransportView {
                phase: TransportPhaseView::Used,
                origin: None,
                outcome: Some(outcome.clone()),
            }),
        }
    }

    /// Whether a Government Operation on card 17 is currently in a phase where the Transport
    /// choice belongs on its step list (enabled for ordinary Operations, disabled for Limited
    /// Operations; R 2.3.5, 4.1, 4.2.1).
    fn transport_phase_eligible(&self) -> bool {
        if self.current_card != 17
            || self.transfer.is_some()
            || self.removal.is_some()
            || self.transport.is_some()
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

    /// Whether an ordinary Government Operation on card 17 may open Transport right now
    /// (R 4.1, 4.2.1).
    fn transport_phase_allowed(&self) -> bool {
        if !self.transport_phase_eligible() {
            return false;
        }
        if self.train.is_some() {
            return !self.train_limited();
        }
        if self.garrison.is_some() {
            return !self.garrison_limited();
        }
        if self.sweep.is_some() {
            return !self.sweep_limited();
        }
        if self.assault_open() {
            return !self.assault_limited();
        }
        false
    }

    /// Whether the currently open Government Operation has already paid for a space.
    fn govt_operation_paid(&self) -> bool {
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

    /// The Transport offer inside Government's Train, Garrison, Sweep or Assault.
    ///
    /// A Limited Operation takes no Special Activity (R 2.3.5), so there the offer stays
    /// visible and disabled with its rule citation (matching `#548` Subvert). Before the
    /// accompanying Operation has paid for its first space, early Transport requires
    /// `balance >= alliance.coin_cost()` (local policy extending `#563`/`#547`/`#548`).
    pub(super) fn transport_offer(&self, limited: bool, operation_paid: bool) -> Option<Choice> {
        if !self.transport_phase_eligible() {
            return None;
        }
        if limited {
            return Some(self.offer(
                OPEN,
                "Transport",
                false,
                LIMITED_RULE,
                "A Limited Operation takes no Special Activity.",
            ));
        }
        let has_origin = self
            .spaces
            .iter()
            .any(|space| transport_origin_refusal(space).is_none());
        if !has_origin {
            return None;
        }
        let cost = self.coin_cost();
        let balance = self.resources[FACTION.index()];
        let possible = operation_paid || balance >= cost;
        let mut choice = self.offer(
            OPEN,
            "Transport",
            possible,
            RULE,
            if possible {
                format!(
                    "Move 1 to {MAX_TROOPS} Government Troops from 1 City or Government Base to any 1 other space (R 4.2.1). Police never move by Transport."
                )
            } else {
                format!(
                    "Government has {} and needs {} for its accompanying Operation before committing early Transport (R 4.1, 6.3.1; local policy, #553).",
                    resources(balance),
                    resources(cost)
                )
            },
        );
        if !possible && self.balance_after_transfers(FACTION) >= cost {
            choice.remedies.push(TRANSFER_REMEDY.into());
        }
        Some(choice)
    }

    /// Concise one-line map tag reason while Transport mode is open.
    pub(super) fn transport_reason(&self, space: &Space) -> String {
        match &self.transport {
            Some(Transport::SelectingOrigin) => {
                if !is_city_or_govt_base(space) {
                    "Not a City or Base".into()
                } else {
                    let troops = total(&space.pieces, FACTION, Kind::Troops);
                    if troops == 0 {
                        "No Troops".into()
                    } else if origin_has_troop_cash(space) {
                        "Cash on Troops".into()
                    } else {
                        format!("Transport · up to {}", troops_words(troops.min(MAX_TROOPS)))
                    }
                }
            }
            Some(Transport::SelectingDestination { origin }) => {
                if space.id == *origin {
                    "Transport origin".into()
                } else {
                    "Transport here".into()
                }
            }
            _ => String::new(),
        }
    }

    pub(super) fn transport_choices(&self) -> Vec<Choice> {
        let mut choices = Vec::new();
        match &self.transport {
            Some(Transport::SelectingOrigin) => {
                for space in &self.spaces {
                    if transport_origin_refusal(space).is_some() {
                        continue;
                    }
                    let troops = total(&space.pieces, FACTION, Kind::Troops);
                    let cap = troops.min(MAX_TROOPS);
                    choices.push(
                        self.offer(
                            &format!("{ORIGIN_PREFIX}{}", space.id),
                            format!("Transport from {}", space.name),
                            true,
                            RULE,
                            format!(
                                "Select {} as the Transport origin (up to {} of {} present; Police stay in place, R 4.2.1).",
                                space.name,
                                troops_words(cap),
                                troops_words(troops)
                            ),
                        )
                        .at(&space.id, true),
                    );
                }
                choices.push(self.offer(
                    CANCEL,
                    "Back to Operation",
                    true,
                    RULE,
                    "Leave Transport without moving any Troops. Transport stays unused.",
                ));
            }
            Some(Transport::SelectingDestination { origin }) => {
                let origin_space = self.space_named(origin);
                let origin_troops = total(&origin_space.pieces, FACTION, Kind::Troops);
                let max_move = origin_troops.min(MAX_TROOPS);
                for dest in &self.spaces {
                    if dest.id == *origin {
                        continue;
                    }
                    for count in 1..=max_move {
                        let dest_troops = total(&dest.pieces, FACTION, Kind::Troops);
                        let moved = troops_words(count);
                        choices.push(
                            self.offer(
                                &format!("{MOVE_PREFIX}{}:{count}", dest.id),
                                format!("Transport {moved}"),
                                true,
                                RULE,
                                format!(
                                    "Move {moved} from {} ({origin_troops} → {}) to {} ({dest_troops} → {}). Control updates immediately (R 4.2.1, 1.7).",
                                    origin_space.name,
                                    origin_troops - count,
                                    dest.name,
                                    dest_troops + count
                                ),
                            )
                            .at(&dest.id, true),
                        );
                    }
                }
                choices.push(self.offer(
                    CHANGE_ORIGIN,
                    "Change origin",
                    true,
                    RULE,
                    "Choose a different City or Government Base as the Transport origin.",
                ));
                choices.push(self.offer(
                    CANCEL,
                    "Back to Operation",
                    true,
                    RULE,
                    "Leave Transport without moving any Troops. Transport stays unused.",
                ));
            }
            _ => {}
        }
        choices
    }

    pub(super) fn apply_transport_open(&mut self) -> Result<(), String> {
        if !self.transport_phase_allowed() {
            return Err("Transport is not available in this state (R 4.1, 4.2.1).".into());
        }
        if !self.govt_operation_paid() && self.resources[FACTION.index()] < self.coin_cost() {
            return Err(format!(
                "Government needs {} for its accompanying Operation before committing early Transport (R 4.1, 6.3.1; local policy, #553).",
                resources(self.coin_cost())
            ));
        }
        if !self
            .spaces
            .iter()
            .any(|space| transport_origin_refusal(space).is_none())
        {
            return Err(
                "No qualifying City or Government Base has Troops to Transport (R 4.2.1).".into(),
            );
        }
        self.transport = Some(Transport::SelectingOrigin);
        Ok(())
    }

    pub(super) fn apply_transport_origin(&mut self, action: &str) -> Result<(), String> {
        if self.transport != Some(Transport::SelectingOrigin) {
            return Err("Not selecting a Transport origin.".into());
        }
        let origin_id = action
            .strip_prefix(ORIGIN_PREFIX)
            .ok_or("Unknown Transport origin choice.")?;
        let space = self
            .spaces
            .iter()
            .find(|s| s.id == origin_id)
            .ok_or("Unknown Transport origin space.")?;
        if let Some(reason) = transport_origin_refusal(space) {
            return Err(reason.into());
        }
        self.transport = Some(Transport::SelectingDestination {
            origin: origin_id.to_owned(),
        });
        Ok(())
    }

    pub(super) fn apply_transport_change_origin(&mut self) -> Result<(), String> {
        if !matches!(self.transport, Some(Transport::SelectingDestination { .. })) {
            return Err("Not selecting a Transport destination.".into());
        }
        self.transport = Some(Transport::SelectingOrigin);
        Ok(())
    }

    pub(super) fn apply_transport_cancel(&mut self) -> Result<(), String> {
        if !self.selecting_transport() {
            return Err("Transport is not open.".into());
        }
        self.transport = None;
        Ok(())
    }

    pub(super) fn apply_transport_move(&mut self, action: &str) -> Result<(), String> {
        let origin_id = match &self.transport {
            Some(Transport::SelectingDestination { origin }) => origin.clone(),
            _ => return Err("Not selecting a Transport destination.".into()),
        };
        let (dest_id, count_str) = action
            .strip_prefix(MOVE_PREFIX)
            .and_then(|tail| tail.rsplit_once(':'))
            .ok_or("Unknown Transport destination choice.")?;
        let count: u8 = count_str
            .parse()
            .map_err(|_| "Invalid Transport Troop count.")?;
        if count == 0 || count > MAX_TROOPS {
            return Err(format!(
                "Transport moves between 1 and {MAX_TROOPS} Troops (R 4.2.1; local policy, #553)."
            ));
        }
        if dest_id == origin_id {
            return Err(
                "Transport destination must be a different space from origin (R 4.2.1).".into(),
            );
        }
        let origin_idx = self
            .spaces
            .iter()
            .position(|s| s.id == origin_id)
            .ok_or("Unknown Transport origin space.")?;
        let dest_idx = self
            .spaces
            .iter()
            .position(|s| s.id == dest_id)
            .ok_or("Unknown Transport destination space.")?;
        if let Some(reason) = transport_origin_refusal(&self.spaces[origin_idx]) {
            return Err(reason.into());
        }
        let available = total(&self.spaces[origin_idx].pieces, FACTION, Kind::Troops);
        if count > available {
            return Err("Not enough Government Troops in the origin space (R 4.2.1).".into());
        }
        let delta = i16::from(count);
        rally::adjust(
            &mut self.spaces[origin_idx].pieces,
            FACTION,
            Kind::Troops,
            State::Ordinary,
            -delta,
        )?;
        self.spaces[origin_idx].pieces.retain(|g| g.count > 0);
        rally::adjust(
            &mut self.spaces[dest_idx].pieces,
            FACTION,
            Kind::Troops,
            State::Ordinary,
            delta,
        )?;
        self.transport = Some(Transport::Used(TransportOutcome {
            origin: origin_id,
            destination: dest_id.to_owned(),
            troops: count,
        }));
        self.after_transport_commit();
        Ok(())
    }

    /// Updates the accompanying Government Operation after Transport commits:
    /// - Marks `side_effect_committed = true` when the Operation has not yet paid,
    ///   closing `Back` and reserving `coin_cost()` in outgoing transfers.
    /// - Clears stale uncommitted planned moves in Garrison and Sweep (preserving selected
    ///   Sweep destinations).
    /// - Refreshes pending Activation spaces in Garrison (`Activating`) and Sweep
    ///   (`Activating` or `Done`, supporting Oerjan BGG #1849404 and #2239116).
    fn after_transport_commit(&mut self) {
        if let Some(train) = &mut self.train {
            if train.paid.is_empty() {
                train.side_effect_committed = true;
            }
            return;
        }
        if self.garrison.is_some() {
            self.update_garrison_after_transport();
            return;
        }
        if self.sweep.is_some() {
            self.update_sweep_after_transport();
            return;
        }
        if self.assault_open() {
            self.mark_assault_transport_committed();
        }
    }

    /// Builds `ON COMMIT` items for a Transport move preview (used by `results.rs`).
    pub(super) fn transport_commit_items(&self, after: &Game, action: &str) -> Vec<ResultItem> {
        if !resolves(action) {
            return vec![];
        }
        let Some(outcome) = after.transport_outcome() else {
            return vec![];
        };
        let origin_before = self.space_named(&outcome.origin);
        let dest_before = self.space_named(&outcome.destination);
        let from_t = total(&origin_before.pieces, FACTION, Kind::Troops);
        let to_t = total(&dest_before.pieces, FACTION, Kind::Troops);
        vec![ResultItem::new(format!(
            "Transport {} Government {}: {} ({} → {}) → {} ({} → {})",
            outcome.troops,
            if outcome.troops == 1 {
                "Troop"
            } else {
                "Troops"
            },
            origin_before.name,
            from_t,
            from_t - outcome.troops,
            dest_before.name,
            to_t,
            to_t + outcome.troops,
        ))]
    }

    /// Notes appended when Transport commits before the accompanying Operation has paid.
    pub(super) fn transport_owed_note(&self) -> Option<&'static str> {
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

    /// Records Government's finished Operation with Transport, when used (R 2.3.4, 4.1).
    pub(super) fn record_with_transport(&mut self, operation: Operation) -> bool {
        if self.transported() {
            self.transport = None;
            self.sequence.record(
                FACTION,
                CardActionKind::OperationWithSpecialActivity {
                    operation,
                    special_activity: Some(SpecialActivity::Transport),
                },
            );
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::cash::fixture::hold;

    fn reach_1st_eligible_govt() -> Game {
        let mut game = Game::opening();
        game.apply("pass").unwrap();
        game.apply("directorio:pass").unwrap();
        game
    }

    fn move_supply(
        game: &mut Game,
        id: &str,
        faction: Faction,
        kind: Kind,
        state: State,
        delta: i16,
    ) {
        let s = game.spaces.iter_mut().find(|s| s.id == id).unwrap();
        rally::adjust(&mut s.pieces, faction, kind, state, delta).unwrap();
        s.pieces.retain(|g| g.count > 0);
        let avail_state = if kind == Kind::Guerrilla {
            State::Underground
        } else {
            State::Ordinary
        };
        rally::adjust(&mut game.available, faction, kind, avail_state, -delta).unwrap();
        game.available.retain(|g| g.count > 0);
    }

    fn space<'a>(game: &'a Game, id: &str) -> &'a Space {
        game.spaces.iter().find(|s| s.id == id).unwrap()
    }

    fn troops(game: &Game, id: &str) -> u8 {
        total(&space(game, id).pieces, Faction::Government, Kind::Troops)
    }

    /// Rule fixture: origin legality across all space types (City with/without Control,
    /// Government Base, 26July Base, Syndicate Casino, plain Province, EC, Police-only City).
    #[test]
    fn origin_legality_requires_city_or_government_base_with_troops_and_no_control_requirement() {
        let mut game = reach_1st_eligible_govt();
        // Put Government Troops in Sierra Maestra (has M26 Base), La Habana (has Syndicate Casino),
        // and an Economic Center; remove Troops from Camagüey City (leaving Police only);
        // make Santiago de Cuba M26-Controlled while keeping 1 Troop there.
        let mut adjust = |id: &str, faction, kind, state, delta| {
            let s = game.spaces.iter_mut().find(|s| s.id == id).unwrap();
            rally::adjust(&mut s.pieces, faction, kind, state, delta).unwrap();
            s.pieces.retain(|g| g.count > 0);
        };
        adjust(
            "sierra-maestra",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        adjust(
            "la-habana",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        adjust(
            "ec-pinar-la-habana",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        adjust(
            "camaguey-city",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            -1,
        );
        adjust(
            "santiago",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            -1,
        );
        adjust(
            "santiago",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        // Add a Directorio Base to Pinar del Río with 2 Troops (Insurgent Base still excluded).
        adjust(
            "pinar-del-rio",
            Faction::Directorio,
            Kind::Base,
            State::Ordinary,
            1,
        );
        adjust(
            "pinar-del-rio",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        // Add a Government Base to Matanzas with 2 Troops (valid Base origin).
        adjust(
            "matanzas",
            Faction::Government,
            Kind::Base,
            State::Ordinary,
            1,
        );
        adjust(
            "matanzas",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        drop(adjust);
        assert_eq!(space(&game, "santiago").control(), Some(Faction::M26));

        game.apply("government:assault").unwrap();
        game.apply(OPEN).unwrap();

        let offered: Vec<String> = game
            .choices()
            .into_iter()
            .filter(|c| c.supported)
            .map(|c| c.action().to_owned())
            .collect();

        // Qualifying origins: Havana (City, Govt Control), Santiago (City, M26 Control!),
        // Matanzas (Province with Government Base).
        assert!(offered.contains(&"transport:origin:havana".to_owned()));
        assert!(offered.contains(&"transport:origin:santiago".to_owned()));
        assert!(offered.contains(&"transport:origin:matanzas".to_owned()));

        // Excluded origins: Las Villas (plain Province), Sierra Maestra (M26 Base),
        // Pinar del Río (Directorio Base), La Habana (Syndicate Casino), EC, Camagüey City
        // (Police only, 0 Troops).
        for rejected in [
            "las-villas",
            "sierra-maestra",
            "pinar-del-rio",
            "la-habana",
            "ec-pinar-la-habana",
            "camaguey-city",
        ] {
            let action = format!("transport:origin:{rejected}");
            assert!(!offered.contains(&action), "unexpected origin {rejected}");
            assert!(
                game.apply(&action).is_err(),
                "apply should refuse {rejected}"
            );
        }

        // Uncontrolled City (Santiago) succeeds and caps at its 1 Troop.
        game.apply("transport:origin:santiago").unwrap();
        let dest_choices: Vec<String> = game
            .choices()
            .into_iter()
            .filter(|c| c.action().starts_with(MOVE_PREFIX))
            .map(|c| c.action().to_owned())
            .collect();
        assert!(dest_choices.contains(&"transport:move:oriente:1".to_owned()));
        assert!(!dest_choices.contains(&"transport:move:oriente:2".to_owned()));
        assert!(
            !dest_choices
                .iter()
                .any(|a| a.starts_with("transport:move:santiago:"))
        );
        assert!(game.apply("transport:move:santiago:1").is_err());
        assert!(game.apply("transport:move:oriente:0").is_err());
        assert!(game.apply("transport:move:oriente:2").is_err());

        // Change origin to Havana (6 Troops -> caps at 3) and commit 3 to Oriente.
        game.apply(CHANGE_ORIGIN).unwrap();
        game.apply("transport:origin:havana").unwrap();
        let havana_dests: Vec<String> = game
            .choices()
            .into_iter()
            .filter(|c| c.action().starts_with("transport:move:oriente:"))
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(
            havana_dests,
            vec![
                "transport:move:oriente:1",
                "transport:move:oriente:2",
                "transport:move:oriente:3",
            ]
        );
        assert!(game.apply("transport:move:oriente:4").is_err());
        game.apply("transport:move:oriente:3").unwrap();
        assert_eq!(troops(&game, "havana"), 3);
        assert_eq!(troops(&game, "oriente"), 3);

        // One-Activity limit: Transport cannot be opened a second time.
        assert!(!game.choices().iter().any(|c| c.action() == OPEN));
        assert!(game.apply(OPEN).is_err());
    }

    /// Rule fixture: Reluctant (3) and Embargoed (4) US Alliance rates gate early Transport
    /// with transfer remedy and reserve `coin_cost()` in outgoing transfers after commit.
    #[test]
    fn reluctant_and_embargoed_rates_gate_early_transport_and_reserve_outgoing_transfers() {
        for (alliance, rate) in [(UsAlliance::Reluctant, 3u8), (UsAlliance::Embargoed, 4u8)] {
            let mut game = reach_1st_eligible_govt();
            game.alliance = alliance;
            game.resources[Faction::Government.index()] = rate - 1;
            game.apply("government:assault").unwrap();

            // Below coin_cost(): Transport is disabled with transfer remedy.
            let offer = game
                .choices()
                .into_iter()
                .find(|c| c.action() == OPEN)
                .expect("Transport offer present");
            assert!(!offer.supported);
            assert!(
                offer.remedies.iter().any(|r| r == TRANSFER_REMEDY),
                "{:?}",
                offer.remedies
            );
            assert!(game.apply(OPEN).is_err());

            // Give Government +2 so it holds `rate + 1`, cancel Transport once (keeps Back open),
            // then commit early Transport -> closes Back and reserves `rate` in outgoing transfers.
            game.resources[Faction::Government.index()] = rate + 1;
            game.apply(OPEN).unwrap();
            game.apply(CANCEL).unwrap();
            assert!(
                game.choices()
                    .iter()
                    .any(|c| c.action() == "back-to-choice")
            );

            game.apply(OPEN).unwrap();
            game.apply("transport:origin:havana").unwrap();
            game.apply("transport:move:sierra-maestra:2").unwrap();
            assert!(
                !game
                    .choices()
                    .iter()
                    .any(|c| c.action() == "back-to-choice")
            );

            game.apply("transfer").unwrap();
            let view = game.observe();
            let give_syn = view
                .transfer_terms
                .iter()
                .find(|t| t.giver == Faction::Government && t.recipient == Faction::Syndicate)
                .unwrap();
            assert_eq!(give_syn.reserved, rate);
            assert_eq!(give_syn.limit, 1);
        }
    }

    /// Rule fixture: Mid-Garrison `Activating` refreshes pending ECs when Transport adds Troops
    /// to an EC with Underground Guerrillas, and `OptionalAssault` boosts free Assault capacity
    /// immediately without re-running Activation.
    #[test]
    fn mid_garrison_activating_and_optional_assault_update_immediately_after_transport() {
        // Case A: Mid-Garrison Activating — put Underground M26 in two ECs, Garrison 1 cube to
        // EC-1 only (enters Activating with pending_ecs = [EC-1]), then Transport 2 Troops from
        // Havana to EC-2 -> EC-2 enters pending_ecs!
        let mut game = reach_1st_eligible_govt();
        let ec1 = "ec-pinar-la-habana";
        let ec2 = "ec-oriente-sierra";
        for ec in [ec1, ec2] {
            move_supply(
                &mut game,
                ec,
                Faction::M26,
                Kind::Guerrilla,
                State::Underground,
                2,
            );
        }
        game.apply("government:garrison").unwrap();
        game.apply("garrison:origin:havana").unwrap();
        game.apply(&format!("garrison:destination:{ec1}")).unwrap();
        game.apply("garrison:quantity:troops:add").unwrap();
        game.apply("garrison:plan-move").unwrap();
        game.apply("garrison:commit-moves").unwrap();
        assert_eq!(
            game.observe().garrison.as_ref().unwrap().pending_ecs,
            vec![ec1.to_owned()]
        );

        game.apply(OPEN).unwrap();
        game.apply("transport:origin:havana").unwrap();
        game.apply(&format!("transport:move:{ec2}:2")).unwrap();
        let pending = game
            .observe()
            .garrison
            .as_ref()
            .unwrap()
            .pending_ecs
            .clone();
        assert_eq!(pending, vec![ec1.to_owned(), ec2.to_owned()]);

        // Case B: Mid-Garrison OptionalAssault — EC-2 has 2 Active M26 Guerrillas and 1 Underground;
        // Garrison commits with 0 cubes in ECs -> skips directly to OptionalAssault -> Transport
        // 2 Troops Havana -> EC-2 -> stays in OptionalAssault (no re-Activation) and now offers
        // free Assault removing 2 Active M26 Guerrillas!
        let mut game2 = reach_1st_eligible_govt();
        move_supply(
            &mut game2,
            ec2,
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            2,
        );
        move_supply(
            &mut game2,
            ec2,
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        game2.apply("government:garrison").unwrap();
        game2.apply("garrison:commit-moves").unwrap();
        assert_eq!(
            game2.observe().garrison.as_ref().unwrap().phase,
            GarrisonPhaseView::OptionalAssault
        );
        game2.apply(OPEN).unwrap();
        game2.apply("transport:origin:havana").unwrap();
        game2.apply(&format!("transport:move:{ec2}:2")).unwrap();
        assert_eq!(
            game2.observe().garrison.as_ref().unwrap().phase,
            GarrisonPhaseView::OptionalAssault
        );
        assert!(
            game2
                .choices()
                .iter()
                .any(|c| c.action() == format!("garrison:assault:{ec2}:m26=2") && c.supported)
        );
    }

    /// Rule fixture: Mid-Sweep Activating drops a pending City when all its Troops leave and it
    /// has no Police, while adding an unresolved selected destination that receives those Troops.
    #[test]
    fn mid_sweep_activating_drops_depleted_origin_and_activates_destination() {
        let mut game = reach_1st_eligible_govt();
        // Remove Santiago's 1 Police so Santiago has 2T + 0P beside 2U M26.
        move_supply(
            &mut game,
            "santiago",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            -1,
        );
        game.apply("government:sweep").unwrap();
        game.apply("sweep:dest:add:santiago").unwrap();
        game.apply("sweep:dest:add:oriente").unwrap();
        game.apply("sweep:commit").unwrap();
        assert_eq!(
            game.observe().sweep.as_ref().unwrap().pending_spaces,
            vec!["santiago".to_owned()]
        );

        // Transport both Troops out of Santiago -> Oriente before resolving Santiago.
        game.apply(OPEN).unwrap();
        game.apply("transport:origin:santiago").unwrap();
        game.apply("transport:move:oriente:2").unwrap();
        // Santiago dropped (0 cubes left); Oriente entered (2 Troops in Forest -> capacity 1).
        assert_eq!(
            game.observe().sweep.as_ref().unwrap().pending_spaces,
            vec!["oriente".to_owned()]
        );
        game.apply("sweep:activate:oriente:m26=1").unwrap();
        assert_eq!(
            game.observe().sweep.as_ref().unwrap().phase,
            SweepPhaseView::Done
        );
    }

    /// Rule fixture: Defensive Cash guard refuses Transporting from an origin with Government
    /// Cash on Troops without mutating state, while Cash on Police does not block Transporting
    /// Troops.
    #[test]
    fn defensive_cash_guard_blocks_troop_cash_only_and_leaves_police_cash_legal() {
        let mut troop_cash = reach_1st_eligible_govt();
        hold(
            &mut troop_cash,
            "havana",
            (Faction::Government, Kind::Troops, State::Ordinary),
            1,
        );
        troop_cash.apply("government:assault").unwrap();
        troop_cash.apply(OPEN).unwrap();
        let view = troop_cash.observe();
        assert!(
            !view
                .choices
                .iter()
                .any(|c| c.action() == "transport:origin:havana")
        );
        let reason = view
            .space_reasons
            .iter()
            .find(|r| r.space == "havana")
            .unwrap();
        assert_eq!(reason.reason, "Cash on Troops");
        assert!(troop_cash.apply("transport:origin:havana").is_err());
        let err = troop_cash
            .apply_transport_origin("transport:origin:havana")
            .unwrap_err();
        assert!(err.contains("Cash"), "{err}");
        assert_eq!(troops(&troop_cash, "havana"), 6);

        let mut police_cash = reach_1st_eligible_govt();
        hold(
            &mut police_cash,
            "havana",
            (Faction::Government, Kind::Police, State::Ordinary),
            1,
        );
        police_cash.apply("government:assault").unwrap();
        police_cash.apply(OPEN).unwrap();
        police_cash.apply("transport:origin:havana").unwrap();
        police_cash
            .apply("transport:move:sierra-maestra:2")
            .unwrap();
        assert_eq!(troops(&police_cash, "havana"), 4);
        assert_eq!(troops(&police_cash, "sierra-maestra"), 2);
    }

    #[test]
    fn prepayment_transport_clears_uncommitted_garrison_and_sweep_moves_keeping_sweep_destinations()
    {
        // Garrison: plan a move, open early Transport and commit, planned moves are cleared.
        let mut garrison_game = reach_1st_eligible_govt();
        garrison_game.apply("government:garrison").unwrap();
        garrison_game.apply("garrison:origin:havana").unwrap();
        garrison_game
            .apply("garrison:destination:ec-las-villas-camaguey")
            .unwrap();
        garrison_game.apply("garrison:quantity:troops:add").unwrap();
        garrison_game.apply("garrison:plan-move").unwrap();
        assert_eq!(garrison_game.observe().garrison.unwrap().moves.len(), 1);
        garrison_game.apply(OPEN).unwrap();
        garrison_game.apply("transport:origin:havana").unwrap();
        garrison_game
            .apply("transport:move:camaguey-province:1")
            .unwrap();
        let view = garrison_game.observe();
        assert!(view.garrison.unwrap().moves.is_empty());
        assert!(
            !view.choices.iter().any(|c| c.action() == "back-to-choice"),
            "early Transport closes Back"
        );

        // Sweep: select destination + plan a move, open early Transport and commit; planned
        // moves clear while selected Sweep destinations remain.
        let mut sweep_game = reach_1st_eligible_govt();
        sweep_game.apply("government:sweep").unwrap();
        sweep_game
            .apply("sweep:dest:add:camaguey-province")
            .unwrap();
        sweep_game.apply("sweep:move:camaguey-province").unwrap();
        sweep_game.apply("sweep:origin:las-villas").unwrap();
        sweep_game.apply("sweep:quantity:troops:add").unwrap();
        sweep_game.apply("sweep:plan-move").unwrap();
        assert_eq!(sweep_game.observe().sweep.unwrap().moves.len(), 1);
        sweep_game.apply(OPEN).unwrap();
        sweep_game.apply("transport:origin:havana").unwrap();
        sweep_game.apply("transport:move:oriente:1").unwrap();
        let view = sweep_game.observe();
        let sweep = view.sweep.unwrap();
        assert!(sweep.moves.is_empty());
        assert_eq!(sweep.destinations, vec!["camaguey-province".to_owned()]);
        assert!(
            !view.choices.iter().any(|c| c.action() == "back-to-choice"),
            "early Transport closes Back"
        );
    }

    #[test]
    fn sweep_moved_troops_into_city_can_transport_and_reenter_activating_in_another_selected_space()
    {
        // Oerjan BGG #2239116 rule fixture: Troops Sweep-moved into Camagüey City can then
        // Transport from Camagüey City into Oriente (already selected in Phase 1) and Activate
        // Oriente's Underground Guerrilla by reopening Activating from Done.
        let mut game = reach_1st_eligible_govt();
        move_supply(
            &mut game,
            "camaguey-province",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        game.apply("government:sweep").unwrap();
        game.apply("sweep:dest:add:camaguey-city").unwrap();
        game.apply("sweep:dest:add:oriente").unwrap();
        game.apply("sweep:move:camaguey-city").unwrap();
        game.apply("sweep:origin:camaguey-province").unwrap();
        game.apply("sweep:quantity:troops:add").unwrap();
        game.apply("sweep:plan-move").unwrap();
        game.apply("sweep:commit").unwrap();
        assert_eq!(
            game.observe().sweep.unwrap().phase,
            SweepPhaseView::Done,
            "neither Camagüey City nor empty Oriente has pending Activation yet"
        );

        game.apply(OPEN).unwrap();
        game.apply("transport:origin:camaguey-city").unwrap();
        game.apply("transport:move:oriente:2").unwrap();
        let reopened = game.observe();
        let sweep = reopened.sweep.unwrap();
        assert_eq!(sweep.phase, SweepPhaseView::Activating);
        assert_eq!(sweep.pending_spaces, vec!["oriente".to_owned()]);
        game.apply("sweep:activate:oriente:m26=1").unwrap();
        assert_eq!(game.observe().sweep.unwrap().phase, SweepPhaseView::Done);
        game.apply("sweep:finish").unwrap();
    }

    #[test]
    fn train_civic_action_active_allows_transport_and_limited_train_disables_it() {
        // Ordinary Train: Train Havana (2 Res) + Civic Action in Havana (4 Res -> 0 left) keeps
        // Train in CivicActionActive; Transport must remain offered and executable before Finish.
        let mut game = reach_1st_eligible_govt();
        game.spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap()
            .terror = 1;
        game.apply("government:train").unwrap();
        game.apply("train:select:havana").unwrap();
        game.apply("train:place:confirm").unwrap();
        game.apply("train:followup:civic-action").unwrap();
        game.apply("train:civic:space:havana").unwrap();
        assert_eq!(
            game.observe().train.unwrap().phase,
            train::TrainPhaseView::CivicActionActive
        );
        game.apply(OPEN).unwrap();
        game.apply("transport:origin:havana").unwrap();
        game.apply("transport:move:oriente:2").unwrap();
        assert_eq!(troops(&game, "oriente"), 2);
        assert_eq!(troops(&game, "havana"), 4);
        game.apply("train:finish").unwrap();
        assert_eq!(
            game.sequence.action_of(Faction::Government),
            Some(CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Train,
                special_activity: Some(SpecialActivity::Transport),
            })
        );

        // Limited Train: after Civic Action in Havana (CivicActionActive), the disabled Transport
        // row (R 2.3.5, 4.1, 4.2.1) must remain offered and refused.
        let mut limited = Game::opening_with_seed(5);
        limited.apply("march").unwrap();
        limited.apply("march:origin:oriente").unwrap();
        limited
            .apply("march:destination:ec-oriente-sierra")
            .unwrap();
        limited.apply("march:group:1:0").unwrap();
        limited.apply("march:finish").unwrap();
        limited.apply("directorio:pass").unwrap();
        limited
            .spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap()
            .terror = 1;
        limited.apply("government:train").unwrap();
        limited.apply("train:select:havana").unwrap();
        limited.apply("train:place:confirm").unwrap();
        limited.apply("train:followup:civic-action").unwrap();
        limited.apply("train:civic:space:havana").unwrap();
        let view = limited.observe();
        assert_eq!(
            view.train.unwrap().phase,
            train::TrainPhaseView::CivicActionActive
        );
        let tr = view
            .choices
            .iter()
            .find(|c| c.action() == OPEN)
            .expect("Limited Train must still show disabled Transport in CivicActionActive");
        assert!(!tr.supported);
        assert_eq!(tr.rule, LIMITED_RULE);
        assert!(limited.apply(OPEN).is_err());
    }

    #[test]
    fn garrison_assault_done_allows_transport_before_finish() {
        // After Garrison's optional free Assault completes (AssaultDone), Transport remains
        // offered and executable before Finish Garrison (R 4.1, 4.2.1).
        let mut game = reach_1st_eligible_govt();
        move_supply(
            &mut game,
            "ec-oriente-sierra",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            2,
        );
        move_supply(
            &mut game,
            "ec-oriente-sierra",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        game.apply("government:garrison").unwrap();
        game.apply("garrison:commit-moves").unwrap();
        game.apply("garrison:assault:ec-oriente-sierra:m26=1")
            .unwrap();
        assert_eq!(
            game.observe().garrison.unwrap().phase,
            garrison::GarrisonPhaseView::AssaultDone
        );
        game.apply(OPEN).unwrap();
        game.apply("transport:origin:havana").unwrap();
        game.apply("transport:move:sierra-maestra:2").unwrap();
        assert_eq!(troops(&game, "sierra-maestra"), 2);
        game.apply("garrison:finish").unwrap();
        assert_eq!(
            game.sequence.action_of(Faction::Government),
            Some(CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Garrison,
                special_activity: Some(SpecialActivity::Transport),
            })
        );
    }

    #[test]
    fn every_government_operation_phase_offering_finish_also_offers_transport() {
        // Exhaustive phase guard (#553 retro): every card-17 Government Train, Garrison, and
        // Sweep phase that offers its `finish` choice must also offer `transport` (enabled for
        // ordinary Operations, disabled with LIMITED_RULE for Limited Operations).
        let reach_limited_govt = || {
            let mut limited = Game::opening_with_seed(5);
            limited.apply("march").unwrap();
            limited.apply("march:origin:oriente").unwrap();
            limited
                .apply("march:destination:ec-oriente-sierra")
                .unwrap();
            limited.apply("march:group:1:0").unwrap();
            limited.apply("march:finish").unwrap();
            limited.apply("directorio:pass").unwrap();
            limited
        };
        let assert_finish_implies_transport = |choices: &[Choice], phase: &str, limited: bool| {
            let finish_present = choices
                .iter()
                .any(|c| matches!(c.action(), train::FINISH | garrison::FINISH | sweep::FINISH));
            if !finish_present {
                return;
            }
            let tr = choices
                .iter()
                .find(|c| c.action() == OPEN)
                .unwrap_or_else(|| {
                    panic!("{phase} (limited={limited}) offers finish without transport")
                });
            if limited {
                assert!(
                    !tr.supported && tr.rule == LIMITED_RULE,
                    "Limited {phase} should show disabled transport with LIMITED_RULE"
                );
            } else {
                assert!(tr.supported, "ordinary {phase} should enable transport");
            }
        };

        let train_phases = vec![
            train::TrainPhase::SelectingSpace,
            train::TrainPhase::PlacingCubes {
                space: "havana".into(),
                troops: 1,
                police: 0,
            },
            train::TrainPhase::ChoosingBaseSpace,
            train::TrainPhase::ChoosingBaseCubes {
                space: "havana".into(),
            },
            train::TrainPhase::AssigningBaseCash(train::PendingTrainBase {
                space: "havana".into(),
                troops: 2,
                police: 0,
                holders: vec![],
            }),
            train::TrainPhase::ChoosingCivicSpace,
            train::TrainPhase::CivicActionActive,
            train::TrainPhase::FollowUpDone,
        ];
        let mut train_checked_finish = 0usize;
        for phase in train_phases {
            let label = match &phase {
                train::TrainPhase::SelectingSpace => "TrainPhase::SelectingSpace",
                train::TrainPhase::PlacingCubes { .. } => "TrainPhase::PlacingCubes",
                train::TrainPhase::ChoosingBaseSpace => "TrainPhase::ChoosingBaseSpace",
                train::TrainPhase::ChoosingBaseCubes { .. } => "TrainPhase::ChoosingBaseCubes",
                train::TrainPhase::AssigningBaseCash(_) => "TrainPhase::AssigningBaseCash",
                train::TrainPhase::ChoosingCivicSpace => "TrainPhase::ChoosingCivicSpace",
                train::TrainPhase::CivicActionActive => "TrainPhase::CivicActionActive",
                train::TrainPhase::FollowUpDone => "TrainPhase::FollowUpDone",
            };
            for (limited, mut game) in [
                (false, reach_1st_eligible_govt()),
                (true, reach_limited_govt()),
            ] {
                game.apply("government:train").unwrap();
                game.apply("train:select:havana").unwrap();
                game.apply("train:place:confirm").unwrap();
                game.train.as_mut().unwrap().phase = phase.clone();
                let choices = game.observe().choices;
                if !limited && choices.iter().any(|c| c.action() == train::FINISH) {
                    train_checked_finish += 1;
                }
                assert_finish_implies_transport(&choices, label, limited);
            }
        }
        assert_eq!(train_checked_finish, 3);

        let garrison_phases = vec![
            garrison::GarrisonPhase::PlanningOrigin,
            garrison::GarrisonPhase::PlanningDestination {
                origin: "havana".into(),
            },
            garrison::GarrisonPhase::PlanningQuantity {
                origin: "havana".into(),
                destination: "camaguey-city".into(),
                troops: 1,
                police: 0,
            },
            garrison::GarrisonPhase::Activating {
                pending_ecs: vec!["ec-oriente-sierra".into()],
            },
            garrison::GarrisonPhase::OptionalAssault,
            garrison::GarrisonPhase::AssaultDone,
        ];
        let mut garrison_checked_finish = 0usize;
        for phase in garrison_phases {
            let label = match &phase {
                garrison::GarrisonPhase::PlanningOrigin => "GarrisonPhase::PlanningOrigin",
                garrison::GarrisonPhase::PlanningDestination { .. } => {
                    "GarrisonPhase::PlanningDestination"
                }
                garrison::GarrisonPhase::PlanningQuantity { .. } => {
                    "GarrisonPhase::PlanningQuantity"
                }
                garrison::GarrisonPhase::Activating { .. } => "GarrisonPhase::Activating",
                garrison::GarrisonPhase::OptionalAssault => "GarrisonPhase::OptionalAssault",
                garrison::GarrisonPhase::AssaultDone => "GarrisonPhase::AssaultDone",
            };
            for (limited, mut game) in [
                (false, reach_1st_eligible_govt()),
                (true, reach_limited_govt()),
            ] {
                game.apply("government:garrison").unwrap();
                game.garrison.as_mut().unwrap().paid = Some(3);
                game.garrison.as_mut().unwrap().phase = phase.clone();
                let choices = game.observe().choices;
                if !limited && choices.iter().any(|c| c.action() == garrison::FINISH) {
                    garrison_checked_finish += 1;
                }
                assert_finish_implies_transport(&choices, label, limited);
            }
        }
        assert_eq!(garrison_checked_finish, 2);

        let sweep_phases = vec![
            sweep::SweepPhase::Planning,
            sweep::SweepPhase::PlanningOrigin {
                destination: "sierra-maestra".into(),
            },
            sweep::SweepPhase::PlanningQuantity {
                origin: "havana".into(),
                destination: "sierra-maestra".into(),
                troops: 1,
            },
            sweep::SweepPhase::Activating {
                pending_spaces: vec!["sierra-maestra".into()],
            },
            sweep::SweepPhase::Done,
        ];
        let mut sweep_checked_finish = 0usize;
        for phase in sweep_phases {
            let label = match &phase {
                sweep::SweepPhase::Planning => "SweepPhase::Planning",
                sweep::SweepPhase::PlanningOrigin { .. } => "SweepPhase::PlanningOrigin",
                sweep::SweepPhase::PlanningQuantity { .. } => "SweepPhase::PlanningQuantity",
                sweep::SweepPhase::Activating { .. } => "SweepPhase::Activating",
                sweep::SweepPhase::Done => "SweepPhase::Done",
            };
            for (limited, mut game) in [
                (false, reach_1st_eligible_govt()),
                (true, reach_limited_govt()),
            ] {
                game.apply("government:sweep").unwrap();
                game.sweep.as_mut().unwrap().paid = Some(3);
                game.sweep.as_mut().unwrap().phase = phase.clone();
                let choices = game.observe().choices;
                if !limited && choices.iter().any(|c| c.action() == sweep::FINISH) {
                    sweep_checked_finish += 1;
                }
                assert_finish_implies_transport(&choices, label, limited);
            }
        }
        assert_eq!(sweep_checked_finish, 1);
    }
}
