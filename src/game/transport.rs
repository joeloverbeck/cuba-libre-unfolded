//! Government's Transport Special Activity (R 4.1, 4.1.1, 4.2.1).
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
    /// Cash held by each Cash-holding Troop that moved, sorted descending.
    pub cash: Vec<u8>,
}

impl TransportOutcome {
    pub fn cash_total(&self) -> u8 {
        self.cash.iter().sum()
    }

    pub fn summary(&self, origin_name: &str, destination_name: &str) -> String {
        let total_cash = self.cash_total();
        if total_cash == 0 {
            format!(
                "Transport · {origin_name} → {destination_name} · {}",
                troops_words(self.troops)
            )
        } else {
            format!(
                "Transport · {origin_name} → {destination_name} · {} + {total_cash} Cash",
                troops_words(self.troops)
            )
        }
    }

    /// Transport as a DONE item.
    pub fn done(&self, origin_name: &str, destination_name: &str) -> ResultItem {
        ResultItem::new(self.summary(origin_name, destination_name))
            .drawn(self.line(origin_name, destination_name))
    }

    fn line(&self, origin_name: &str, destination_name: &str) -> PieceLine {
        let mut pieces = vec![Shown::cubes(Kind::Troops, self.troops)];
        let total_cash = self.cash_total();
        if total_cash > 0 {
            pieces.push(Shown::cash(total_cash));
        }
        PieceLine::new(destination_name, pieces)
            .from(origin_name)
            .say("Transport")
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

/// Whether `action` commits a Transport move (`transport:move:<dest>:<count>[:cash:<amounts>]`).
pub(super) fn resolves(action: &str) -> bool {
    action.starts_with(MOVE_PREFIX)
}

fn is_city_or_govt_base(space: &Space) -> bool {
    space.terrain == Terrain::City || total(&space.pieces, FACTION, Kind::Base) > 0
}

/// Why `space` cannot be chosen as a Transport origin now (R 4.2.1).
fn transport_origin_refusal(space: &Space) -> Option<&'static str> {
    if !is_city_or_govt_base(space) {
        Some("Transport origin must be a City or a Province with a Government Base (R 4.2.1).")
    } else if total(&space.pieces, FACTION, Kind::Troops) == 0 {
        Some("No Government Troops in this space to Transport (R 4.2.1).")
    } else {
        None
    }
}

impl Game {
    pub(crate) fn selecting_transport(&self) -> bool {
        matches!(
            self.operations.transport(),
            Some(Transport::SelectingOrigin | Transport::SelectingDestination { .. })
        )
    }

    pub(super) fn transport_outcome(&self) -> Option<&TransportOutcome> {
        match self.operations.transport() {
            Some(Transport::Used(outcome)) => Some(outcome),
            _ => None,
        }
    }

    pub(super) fn transport_view(&self) -> Option<TransportView> {
        match self.operations.transport() {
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

    /// Whether an ordinary Government Operation may open Transport right now
    /// (R 4.1, 4.2.1).
    fn transport_phase_allowed(&self) -> bool {
        self.government_activity_phase() && !self.operations.limited()
    }

    /// The Transport offer inside Government's Train, Garrison, Sweep or Assault.
    ///
    /// A Limited Operation takes no Special Activity (R 2.3.5), so there the offer stays
    /// visible and disabled with its rule citation (matching `#548` Subvert). Before the
    /// accompanying Operation has paid for its first space, early Transport requires
    /// `balance >= alliance.coin_cost()` (local policy extending `#563`/`#547`/`#548`).
    /// Once Air Strike is open or used, Transport is not offered (R 4.1).
    pub(super) fn transport_offer(&self, limited: bool, operation_paid: bool) -> Option<Choice> {
        if !self.government_activity_phase() {
            return None;
        }
        if let Some(refused) = self.closed_by_launder(OPEN, "Transport") {
            return Some(refused);
        }
        if limited {
            return Some(
                self.offer(
                    OPEN,
                    "Transport",
                    false,
                    LIMITED_RULE,
                    "A Limited Operation takes no Special Activity.",
                )
                .refused_as(Refusal::Rules),
            );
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
        )
        .refused_as(Refusal::Rules);
        if !possible && self.balance_after_transfers(FACTION) >= cost {
            choice.needs_transfer();
        }
        Some(choice)
    }

    /// Concise one-line map tag reason while Transport mode is open.
    pub(super) fn transport_reason(&self, space: &Space) -> String {
        match self.operations.transport() {
            Some(Transport::SelectingOrigin) => {
                if !is_city_or_govt_base(space) {
                    "Not a City or Base".into()
                } else {
                    let troops = total(&space.pieces, FACTION, Kind::Troops);
                    if troops == 0 {
                        "No Troops".into()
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
        match self.operations.transport() {
            Some(Transport::SelectingOrigin) => {
                for space in &self.spaces {
                    if transport_origin_refusal(space).is_some() {
                        continue;
                    }
                    let troops = total(&space.pieces, FACTION, Kind::Troops);
                    let cap = troops.min(MAX_TROOPS);
                    let mut holders = space.holders_of((FACTION, Kind::Troops, State::Ordinary));
                    holders.sort_unstable_by(|a, b| b.cmp(a));
                    let cash_note = match cash::held_cubes_words(Kind::Troops, &holders) {
                        Some(held) => {
                            format!("; includes {held} (Cash moves with its Troop, R 4.5.2)")
                        }
                        None => String::new(),
                    };
                    choices.push(
                        self.offer(
                            &format!("{ORIGIN_PREFIX}{}", space.id),
                            format!("Transport from {}", space.name),
                            true,
                            RULE,
                            format!(
                                "Select {} as the Transport origin (up to {} of {} present{cash_note}; Police stay in place, R 4.2.1).",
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
                let piece = (FACTION, Kind::Troops, State::Ordinary);
                let has_cash = origin_space.holds(FACTION, Kind::Troops);
                for dest in &self.spaces {
                    if dest.id == *origin {
                        continue;
                    }
                    let dest_troops = total(&dest.pieces, FACTION, Kind::Troops);
                    for count in 1..=max_move {
                        let moved = troops_words(count);
                        for pick in cash::Pick::ways(origin_space, piece, count) {
                            let cash = cash::pick_cash_amounts(origin_space, &pick);
                            let action = if cash.is_empty() {
                                format!("{MOVE_PREFIX}{}:{count}", dest.id)
                            } else {
                                format!(
                                    "{MOVE_PREFIX}{}:{count}:cash:{}",
                                    dest.id,
                                    cash::cash_slug(&cash)
                                )
                            };
                            let pick_words = has_cash.then(|| pick.words(origin_space));
                            let cash_total: u8 = cash.iter().sum();
                            let cash_note = if cash_total > 0 {
                                format!(" Carrying {cash_total} Cash (R 4.5.2).")
                            } else {
                                String::new()
                            };
                            choices.push(
                                self.offer(
                                    &action,
                                    format!("Transport {moved}"),
                                    true,
                                    if cash_total > 0 {
                                        "R 4.1, 4.2.1, 4.5.2"
                                    } else {
                                        RULE
                                    },
                                    format!(
                                        "Move {moved} from {} ({origin_troops} → {}) to {} ({dest_troops} → {}).{cash_note} Control updates immediately (R 4.2.1, 1.7).",
                                        origin_space.name,
                                        origin_troops - count,
                                        dest.name,
                                        dest_troops + count
                                    ),
                                )
                                .picking(pick_words.as_deref())
                                .at(&dest.id, true),
                            );
                        }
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
        if !self.government_operation_paid() && self.resources[FACTION.index()] < self.coin_cost() {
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
        self.operations
            .set_activity(Activity::Transport(Transport::SelectingOrigin));
        Ok(())
    }

    pub(super) fn apply_transport_origin(&mut self, action: &str) -> Result<(), String> {
        if self.operations.transport() != Some(&Transport::SelectingOrigin) {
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
        self.operations
            .set_activity(Activity::Transport(Transport::SelectingDestination {
                origin: origin_id.to_owned(),
            }));
        Ok(())
    }

    pub(super) fn apply_transport_change_origin(&mut self) -> Result<(), String> {
        if !matches!(
            self.operations.transport(),
            Some(Transport::SelectingDestination { .. })
        ) {
            return Err("Not selecting a Transport destination.".into());
        }
        self.operations
            .set_activity(Activity::Transport(Transport::SelectingOrigin));
        Ok(())
    }

    pub(super) fn apply_transport_cancel(&mut self) -> Result<(), String> {
        if !self.selecting_transport() {
            return Err("Transport is not open.".into());
        }
        self.operations.clear_activity();
        Ok(())
    }

    pub(super) fn apply_transport_move(&mut self, action: &str) -> Result<(), String> {
        let origin_id = match self.operations.transport() {
            Some(Transport::SelectingDestination { origin }) => origin.clone(),
            _ => return Err("Not selecting a Transport destination.".into()),
        };
        let tail = action
            .strip_prefix(MOVE_PREFIX)
            .ok_or("Unknown Transport destination choice.")?;
        let (base, cash) = match tail.split_once(":cash:") {
            Some((base, slug)) => (base, cash::parse_cash_slug(slug)?),
            None => (tail, vec![]),
        };
        let (dest_id, count_str) = base
            .rsplit_once(':')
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
        let piece = (FACTION, Kind::Troops, State::Ordinary);
        let mut spaces = self.spaces.clone();
        let carried = cash::take_with_cash(&mut spaces[origin_idx], piece, count, &cash)?;
        spaces[dest_idx].put(piece, count, &carried);
        self.spaces = spaces;
        self.operations
            .set_activity(Activity::Transport(Transport::Used(TransportOutcome {
                origin: origin_id,
                destination: dest_id.to_owned(),
                troops: count,
                cash,
            })));
        self.after_government_activity_commit(true);
        Ok(())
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
        let cash_total = outcome.cash_total();
        let cash_words = if cash_total > 0 {
            format!(" + {cash_total} Cash")
        } else {
            String::new()
        };
        vec![
            ResultItem::new(format!(
                "Transport {} Government {}{cash_words}: {} ({} → {}) → {} ({} → {})",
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
            ))
            .drawn(
                outcome
                    .line(
                        &format!(
                            "{} ({from_t} → {})",
                            origin_before.name,
                            from_t - outcome.troops
                        ),
                        &dest_before.name,
                    )
                    .say(format!("Troops there {to_t} → {}", to_t + outcome.troops)),
            ),
        ]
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

    /// Rule fixture: when Transport adds Troops to an EC with Underground Guerrillas that has
    /// had no Activation, Garrison opens it, also after the last pending one and until the
    /// free Assault is taken (R 3.2.2, 4.1; Ariander on Sweep, BGG #1849404).
    #[test]
    fn transport_opens_garrison_s_activation_in_each_unresolved_ec_until_the_free_assault() {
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

        // Case B: EC-2 has 2 Active and 1 Underground M26 Guerrillas and no cube, so Garrison with
        // 0 cubes goes straight to its free Assault. Transport of 2 Troops there opens its
        // Activation, and the free Assault then has 3 Active Guerrillas for 2 cubes.
        let mut game2 = reach_1st_eligible_govt();
        for (state, count) in [(State::Active, 2), (State::Underground, 1)] {
            move_supply(&mut game2, ec2, Faction::M26, Kind::Guerrilla, state, count);
        }
        let phase = |game: &Game| game.observe().garrison.unwrap().phase;
        game2.apply("government:garrison").unwrap();
        game2.apply("garrison:commit-moves").unwrap();
        assert_eq!(phase(&game2), GarrisonPhaseView::OptionalAssault);
        let mut assaulted = game2.clone();
        for action in [
            OPEN.to_owned(),
            "transport:origin:havana".to_owned(),
            format!("transport:move:{ec2}:2"),
        ] {
            game2.apply(&action).unwrap();
        }
        assert_eq!(phase(&game2), GarrisonPhaseView::Activating);
        assert_eq!(game2.observe().garrison.unwrap().pending_ecs, [ec2]);
        game2
            .apply(&format!("garrison:activate:{ec2}:m26=1"))
            .unwrap();
        assert_eq!(phase(&game2), GarrisonPhaseView::OptionalAssault);
        assert!(
            game2
                .choices()
                .iter()
                .any(|c| c.action() == format!("garrison:assault:{ec2}:m26=2") && c.supported)
        );

        // Case C: EC-1's Activation is done and EC-2 has had none. More Troops in EC-1 open
        // nothing there, and once the free Assault is taken nothing opens in EC-2 either.
        move_supply(
            &mut assaulted,
            ec1,
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            2,
        );
        assaulted
            .operations
            .garrison_mut()
            .unwrap()
            .activations
            .push(garrison::GarrisonActivation {
                space: ec1.to_owned(),
                activated: vec![(Faction::M26, 1)],
            });
        for action in ["transport", "transport:origin:havana"] {
            assaulted.apply(action).unwrap();
        }
        let mut taken = assaulted.clone();
        assaulted.apply(&format!("transport:move:{ec1}:2")).unwrap();
        assert_eq!(phase(&assaulted), GarrisonPhaseView::OptionalAssault);
        taken.operations.garrison_mut().unwrap().phase = garrison::GarrisonPhase::AssaultDone;
        taken.apply(&format!("transport:move:{ec2}:2")).unwrap();
        assert_eq!(phase(&taken), GarrisonPhaseView::AssaultDone);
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

    /// Rule fixture: Transport carries Cash with Cash-holding Troops while leaving Police Cash
    /// untouched at origin (R 4.2.1, 4.5.2).
    #[test]
    fn transport_moves_cash_holding_troops_and_leaves_police_cash_untouched() {
        let mut troop_cash = reach_1st_eligible_govt();
        hold(
            &mut troop_cash,
            "havana",
            (Faction::Government, Kind::Troops, State::Ordinary),
            1,
        );
        troop_cash.apply("government:assault").unwrap();
        troop_cash.apply(OPEN).unwrap();
        troop_cash.apply("transport:origin:havana").unwrap();
        troop_cash
            .apply("transport:move:sierra-maestra:2:cash:1")
            .unwrap();
        assert_eq!(troops(&troop_cash, "havana"), 4);
        assert_eq!(troops(&troop_cash, "sierra-maestra"), 2);
        assert!(space(&troop_cash, "havana").cash.is_empty());
        assert_eq!(
            space(&troop_cash, "sierra-maestra").cash,
            vec![CashHolder {
                faction: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                cash: 1,
            }]
        );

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
        assert_eq!(
            space(&police_cash, "havana").cash,
            vec![CashHolder {
                faction: Faction::Government,
                kind: Kind::Police,
                state: State::Ordinary,
                cash: 1,
            }]
        );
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
                special_activity: SpecialActivity::Transport,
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
                special_activity: SpecialActivity::Transport,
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
                paid: false,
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
                game.operations.train_mut().unwrap().phase = phase.clone();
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
                troops_cash: vec![],
                police_cash: vec![],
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
                garrison::GarrisonPhase::ResolvingAssault { .. } => {
                    "GarrisonPhase::ResolvingAssault"
                }
                garrison::GarrisonPhase::AssaultDone => "GarrisonPhase::AssaultDone",
            };
            for (limited, mut game) in [
                (false, reach_1st_eligible_govt()),
                (true, reach_limited_govt()),
            ] {
                game.apply("government:garrison").unwrap();
                game.operations.garrison_mut().unwrap().paid = Some(3);
                game.operations.garrison_mut().unwrap().phase = phase.clone();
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
                troops_cash: vec![],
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
                game.operations.sweep_mut().unwrap().paid = Some(3);
                game.operations.sweep_mut().unwrap().phase = phase.clone();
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
