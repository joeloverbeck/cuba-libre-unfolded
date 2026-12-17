//! Government's Reprisal Special Activity on Alberto Bayo (R 4.1, 4.1.1, 4.2.3, 1.7).
//!
//! In exactly 1 space Government Controls when Reprisal commits (a Province or City;
//! Economic Centers are never Controlled, R 1.7), not necessarily one the Operation
//! selected (R 4.1.1): place a Terror marker, shift Opposition (if any) 1 level toward
//! Neutral, and relocate 1 Guerrilla of any Insurgent faction, Active or Underground, to
//! an adjacent space, where it keeps its face (R 4.2.3).
//!
//! - A space without Guerrillas still qualifies; Reprisal there places the marker and
//!   shifts. Where a Guerrilla is present, relocating one is mandatory (local policy,
//!   #555, after Niko's BGG answer "Government Reprisal Questions").
//! - With no marker left in the supply, Reprisal places none but still shifts and
//!   relocates (Oerjan Ariander, BGG "Terror vs Rally and March", 28 Jul 2020).
//! - Cash under the relocated Guerrilla moves with it (R 4.5.2): a Guerrilla without
//!   Cash moves when one of that faction and face is there, as Terror flips one.
//!
//! It accompanies only Garrison, Sweep or Assault, once per Operation, never a Limited
//! Operation (R 2.3.5, 4.1).
use super::*;

pub(crate) const OPEN: &str = "reprisal";
/// Chooses a space holding Guerrillas; the relocation follows.
pub(crate) const SPACE_PREFIX: &str = "reprisal:space:";
/// Commits Reprisal in a space without Guerrillas.
pub(crate) const HERE_PREFIX: &str = "reprisal:here:";
/// Commits Reprisal, relocating 1 Guerrilla: `reprisal:move:<destination>:<faction>:<face>`.
pub(crate) const MOVE_PREFIX: &str = "reprisal:move:";
pub(crate) const CHANGE_SPACE: &str = "reprisal:change-space";
pub(crate) const CANCEL: &str = "reprisal:cancel";
/// The remedy on Train's disabled row while Back can still reach an Operation it accompanies.
pub(crate) const BACK_REMEDY: &str = "Go back and choose Garrison, Sweep or Assault";
const OPERATIONS: [&str; 3] = [
    "government:garrison",
    "government:sweep",
    "government:assault",
];

const FACTION: Faction = Faction::Government;
const RULE: &str = "R 4.1, 4.2.3";
const LIMITED_RULE: &str = "R 2.3.5, 4.1, 4.2.3";
const TRAIN_RULE: &str = "R 4.1.1, 4.2.3";
const INSURGENTS: [Faction; 3] = [Faction::M26, Faction::Directorio, Faction::Syndicate];
const FACES: [State; 2] = [State::Active, State::Underground];

/// The Guerrilla Reprisal relocated and where it went (R 4.2.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relocation {
    pub faction: Faction,
    /// Its face, which relocation keeps: Active or Underground.
    pub state: State,
    pub destination: String,
    /// The Cash markers it carried (R 4.5.2); 0 for a Guerrilla holding none.
    pub cash: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReprisalOutcome {
    pub space: String,
    /// Whether a Terror marker was placed; none is when the supply is empty.
    pub marker: bool,
    /// The space's Support or Opposition level before and after (R 1.6).
    pub support_before: i8,
    pub support_after: i8,
    #[serde(deserialize_with = "Option::deserialize")]
    pub relocated: Option<Relocation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ReprisalPhaseView {
    SelectingSpace,
    Relocating,
    Used,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReprisalView {
    pub phase: ReprisalPhaseView,
    /// The chosen space while a Guerrilla's relocation is being chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub space: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<ReprisalOutcome>,
}

impl ReprisalView {
    /// Whether Reprisal is open, awaiting its space or relocation on the map.
    pub fn is_open(&self) -> bool {
        self.phase != ReprisalPhaseView::Used
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Reprisal {
    SelectingSpace,
    Relocating { space: String },
    Used(ReprisalOutcome),
}

/// Whether `action` commits a Reprisal.
pub(super) fn resolves(action: &str) -> bool {
    action.starts_with(HERE_PREFIX) || action.starts_with(MOVE_PREFIX)
}

/// Whether Reprisal may occur in `space` now: Government Controls it (R 4.2.3, 1.7).
fn qualifies(space: &Space) -> bool {
    space.control() == Some(FACTION)
}

/// The Insurgent Guerrillas in `space` Reprisal could relocate, by faction and face.
fn guerrillas(space: &Space) -> Vec<(Faction, State)> {
    INSURGENTS
        .into_iter()
        .flat_map(|faction| FACES.map(|state| (faction, state)))
        .filter(|&(faction, state)| total_of(&space.pieces, (faction, Kind::Guerrilla, state)) > 0)
        .collect()
}

fn total_of(pieces: &[Group], piece: (Faction, Kind, State)) -> u8 {
    pieces
        .iter()
        .filter(|g| g.piece() == piece)
        .map(|g| g.count)
        .sum()
}

/// `support` after Reprisal's shift: Opposition 1 level toward Neutral, Support and
/// Neutral unchanged (R 4.2.3).
fn shifted(support: i8) -> i8 {
    if support < 0 { support + 1 } else { support }
}

/// `reprisal:move:<destination>:<faction>:<face>`, as `face_word` spells the face.
fn relocation_action(destination: &Space, faction: Faction, state: State) -> String {
    format!(
        "{MOVE_PREFIX}{}:{}:{}",
        destination.id,
        faction.slug(),
        face_word(state).to_lowercase()
    )
}

/// What a relocation from `origin` does with Cash (R 4.5.2): empty where no Guerrilla of
/// that faction and face holds any.
fn cash_words(origin: &Space, faction: Faction, state: State) -> String {
    let piece = (faction, Kind::Guerrilla, state);
    let holders = origin.cash.iter().filter(|h| h.piece() == piece).count();
    if holders == 0 {
        String::new()
    } else if holders < usize::from(total_of(&origin.pieces, piece)) {
        " One holding no Cash moves (R 4.5.2; local policy, #555).".to_owned()
    } else {
        " Every one there holds Cash, so it carries its Cash (R 4.5.2; local policy, #555)."
            .to_owned()
    }
}

fn face_word(state: State) -> &'static str {
    match state {
        State::Active => "Active",
        _ => "Underground",
    }
}

impl ReprisalOutcome {
    /// "Reprisal · Camagüey Province · Terror marker · Passive Opposition → Neutral ·
    /// Directorio Underground Guerrilla → Las Villas", given the two spaces' names.
    pub fn summary(&self, space_name: &str, destination_name: Option<&str>) -> String {
        let mut parts = vec![format!("Reprisal · {space_name}")];
        parts.push(if self.marker {
            "Terror marker".into()
        } else {
            "no Terror marker left".into()
        });
        if self.support_after != self.support_before {
            parts.push(format!(
                "{} → {}",
                support_level(self.support_before),
                support_level(self.support_after)
            ));
        }
        if let (Some(moved), Some(to)) = (&self.relocated, destination_name) {
            parts.push(format!(
                "{} {} Guerrilla → {to}",
                moved.faction.name(),
                face_word(moved.state)
            ));
        }
        parts.join(" · ")
    }

    /// The newspaper and report sentence: "Government's Reprisal in Camagüey Province
    /// placed a Terror marker, shifted it from Passive Opposition to Neutral and moved 1
    /// Underground Directorio Guerrilla to Las Villas."
    pub fn sentence(&self, space_name: &str, destination_name: Option<&str>) -> String {
        let mut done = vec![if self.marker {
            "placed a Terror marker".to_owned()
        } else {
            "found no Terror marker left to place".to_owned()
        }];
        if self.support_after != self.support_before {
            done.push(format!(
                "shifted it from {} to {}",
                support_level(self.support_before),
                support_level(self.support_after)
            ));
        }
        if let (Some(moved), Some(to)) = (&self.relocated, destination_name) {
            done.push(format!(
                "moved 1 {} {} Guerrilla to {to}",
                face_word(moved.state),
                moved.faction.name()
            ));
        }
        let last = done.pop().expect("a marker clause");
        let joined = if done.is_empty() {
            last
        } else {
            format!("{} and {last}", done.join(", "))
        };
        format!("Government's Reprisal in {space_name} {joined}.")
    }
}

impl Game {
    pub(super) fn reprisal_used(&self) -> bool {
        matches!(self.reprisal, Some(Reprisal::Used(_)))
    }

    pub(super) fn reprisal_outcome(&self) -> Option<&ReprisalOutcome> {
        match &self.reprisal {
            Some(Reprisal::Used(outcome)) => Some(outcome),
            _ => None,
        }
    }

    /// `outcome`'s summary line with its spaces named from this match.
    pub(super) fn reprisal_summary(&self, outcome: &ReprisalOutcome) -> String {
        outcome.summary(
            &self.space_named(&outcome.space).name,
            outcome
                .relocated
                .as_ref()
                .map(|m| self.space_named(&m.destination).name.as_str()),
        )
    }

    pub(super) fn reprisal_view(&self) -> Option<ReprisalView> {
        self.reprisal.as_ref().map(|state| match state {
            Reprisal::SelectingSpace => ReprisalView {
                phase: ReprisalPhaseView::SelectingSpace,
                space: None,
                outcome: None,
            },
            Reprisal::Relocating { space } => ReprisalView {
                phase: ReprisalPhaseView::Relocating,
                space: Some(space.clone()),
                outcome: None,
            },
            Reprisal::Used(outcome) => ReprisalView {
                phase: ReprisalPhaseView::Used,
                space: None,
                outcome: Some(outcome.clone()),
            },
        })
    }

    pub(crate) fn selecting_reprisal(&self) -> bool {
        matches!(
            self.reprisal,
            Some(Reprisal::SelectingSpace | Reprisal::Relocating { .. })
        )
    }

    /// Why Reprisal cannot be opened in the open Government Operation, before payment is
    /// considered: Train, a Limited Operation, or no Government-Controlled space.
    fn reprisal_refusal(&self) -> Option<(&'static str, String)> {
        if self.train.is_some() {
            Some((
                TRAIN_RULE,
                "Reprisal does not accompany Train (R 4.2.3).".into(),
            ))
        } else if self.government_operation_limited() {
            Some((
                LIMITED_RULE,
                "A Limited Operation takes no Special Activity.".into(),
            ))
        } else if !self.spaces.iter().any(qualifies) {
            Some((
                RULE,
                "Government Controls no Province or City (R 4.2.3, 1.7).".into(),
            ))
        } else {
            None
        }
    }

    /// Whether Government, still free to leave an uncommitted Train, could take Back and
    /// open an Operation in which Reprisal is offered, as `air_strike_after_back` asks.
    fn reprisal_after_back(&self) -> bool {
        if self.train.is_none() || !self.train_may_go_back() {
            return false;
        }
        let mut left = self.clone();
        left.train = None;
        left.transfer = None;
        OPERATIONS.into_iter().any(|operation| {
            let mut opened = left.clone();
            opened.apply(operation).is_ok()
                && opened
                    .reprisal_offer()
                    .is_some_and(|choice| choice.supported)
        })
    }

    /// The Reprisal row inside Government's Train, Garrison, Sweep or Assault on card 17.
    ///
    /// It stays listed and disabled, with its rule, where it cannot be taken: in Train
    /// (R 4.2.3), in a Limited Operation (R 2.3.5) or with no Government-Controlled space.
    /// Before the Operation's first paid space, opening it waits until Government holds the
    /// Operation's cost (local policy extending #563, #553 and #554).
    pub(super) fn reprisal_offer(&self) -> Option<Choice> {
        if !self.government_activity_phase() {
            return None;
        }
        if let Some((rule, why)) = self.reprisal_refusal() {
            let mut choice = self.offer(OPEN, "Reprisal", false, rule, why);
            if self.reprisal_after_back() {
                choice.remedies.push(BACK_REMEDY.into());
            }
            return Some(choice);
        }
        let cost = self.coin_cost();
        let balance = self.resources[FACTION.index()];
        let possible = self.government_operation_paid() || balance >= cost;
        let mut choice = self.offer(
            OPEN,
            "Reprisal",
            possible,
            RULE,
            if possible {
                "In 1 Government-controlled space, place a Terror marker, shift Opposition 1 level toward Neutral and relocate 1 Guerrilla to an adjacent space (R 4.2.3).".to_owned()
            } else {
                format!(
                    "Government has {} and needs {} for its accompanying Operation before committing an early Reprisal (R 4.1, 6.3.1; local policy, #555).",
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

    /// The one-line map reason for `space` while Reprisal is open.
    pub(super) fn reprisal_reason(&self, space: &Space) -> String {
        match &self.reprisal {
            Some(Reprisal::Relocating { space: chosen }) => {
                if space.id == *chosen {
                    "Reprisal space".into()
                } else if march::adjacent(chosen, &space.id) {
                    "Relocate here".into()
                } else {
                    "Not adjacent".into()
                }
            }
            _ if space.terrain == Terrain::EconomicCenter => "Economic center".into(),
            _ if !qualifies(space) => "Not Government-controlled".into(),
            _ => "Reprisal here".into(),
        }
    }

    /// `ON COMMIT` text for a Reprisal preview (used by `results.rs`).
    pub(super) fn reprisal_commit_items(&self, after: &Game, action: &str) -> Vec<ResultItem> {
        if !resolves(action) {
            return vec![];
        }
        after
            .reprisal_outcome()
            .map(|outcome| ResultItem::new(self.reprisal_summary(outcome)))
            .into_iter()
            .collect()
    }

    pub(super) fn reprisal_choices(&self) -> Vec<Choice> {
        let mut choices = Vec::new();
        if let Some(Reprisal::SelectingSpace) = &self.reprisal {
            for space in self.spaces.iter().filter(|s| qualifies(s)) {
                let (prefix, what) = if guerrillas(space).is_empty() {
                    (
                        HERE_PREFIX,
                        format!(
                            "{} No Guerrilla is there to relocate (local policy, #555).",
                            self.reprisal_effect_words(space)
                        ),
                    )
                } else {
                    (
                        SPACE_PREFIX,
                        format!(
                            "{} Then choose 1 Guerrilla there and the adjacent space it moves to.",
                            self.reprisal_effect_words(space)
                        ),
                    )
                };
                choices.push(
                    self.offer(
                        &format!("{prefix}{}", space.id),
                        format!("Reprisal in {}", space.name),
                        true,
                        RULE,
                        what,
                    )
                    .at(&space.id, true),
                );
            }
        }
        if let Some(Reprisal::Relocating { space }) = &self.reprisal {
            let origin = self.space_named(space);
            for destination in self
                .spaces
                .iter()
                .filter(|d| march::adjacent(&origin.id, &d.id))
            {
                for (faction, state) in guerrillas(origin) {
                    choices.push(
                        self.offer(
                            &relocation_action(destination, faction, state),
                            format!(
                                "Move 1 {} {} Guerrilla here",
                                faction.name(),
                                face_word(state)
                            ),
                            true,
                            RULE,
                            format!(
                                "{} Relocate 1 {} {} Guerrilla from {} to {}; it stays {}.{} Control updates in both spaces (R 4.2.3, 1.7).",
                                self.reprisal_effect_words(origin),
                                face_word(state),
                                faction.name(),
                                origin.name,
                                destination.name,
                                face_word(state),
                                cash_words(origin, faction, state)
                            ),
                        )
                        .at(&destination.id, true),
                    );
                }
            }
            choices.push(self.offer(
                CHANGE_SPACE,
                "Change space",
                true,
                RULE,
                "Choose a different Government-controlled space for Reprisal.",
            ));
        }
        if self.selecting_reprisal() {
            choices.push(self.offer(
                CANCEL,
                "Back to Operation",
                true,
                RULE,
                "Leave Reprisal without placing a marker or moving a Guerrilla. Reprisal stays unused.",
            ));
        }
        choices
    }

    /// What Reprisal does to `space` itself: "Place a Terror marker in Santiago de Cuba;
    /// Neutral stays." (R 4.2.3).
    fn reprisal_effect_words(&self, space: &Space) -> String {
        let marker = if self.marker_supply().available > 0 {
            format!("Place a Terror marker in {}", space.name)
        } else {
            format!(
                "No Terror marker is left to place in {}, but Reprisal still shifts (Oerjan Ariander, BGG, 28 Jul 2020)",
                space.name
            )
        };
        let after = shifted(space.support);
        let shift = if after == space.support {
            format!("{} stays", support_level(space.support))
        } else {
            format!(
                "shift {} → {}",
                support_level(space.support),
                support_level(after)
            )
        };
        format!("{marker}; {shift} (R 4.2.3).")
    }

    /// Commits Reprisal in `space_id`, relocating `relocation`'s Guerrilla when given.
    /// Every check is made before any change, so a refusal leaves the match as it was.
    fn commit_reprisal(
        &mut self,
        space_id: &str,
        relocation: Option<(Faction, State, &str)>,
    ) -> Result<(), String> {
        let index = self
            .spaces
            .iter()
            .position(|s| s.id == space_id)
            .ok_or("Unknown Reprisal space.")?;
        let space = &self.spaces[index];
        if !qualifies(space) {
            return Err(format!(
                "Government does not Control {}: Reprisal occurs in 1 Government-controlled space (R 4.2.3, 1.7).",
                space.name
            ));
        }
        let present = guerrillas(space);
        let destination = match relocation {
            None if present.is_empty() => None,
            None => {
                return Err(format!(
                    "A Guerrilla is in {}: Reprisal must relocate 1 to an adjacent space (R 4.2.3; local policy, #555).",
                    space.name
                ));
            }
            Some((faction, state, destination)) => {
                if !present.contains(&(faction, state)) {
                    return Err(format!(
                        "No {} {} Guerrilla is in {} (R 4.2.3).",
                        face_word(state),
                        faction.name(),
                        space.name
                    ));
                }
                let to = self
                    .spaces
                    .iter()
                    .position(|s| s.id == destination)
                    .ok_or("Unknown Reprisal destination.")?;
                if !march::adjacent(space_id, destination) {
                    return Err(format!(
                        "{} is not adjacent to {}: Reprisal relocates to an adjacent space (R 4.2.3).",
                        self.spaces[to].name, space.name
                    ));
                }
                Some((faction, state, to))
            }
        };
        let marker = self.marker_supply().available > 0;
        let space = &mut self.spaces[index];
        let support_before = space.support;
        space.terror += u8::from(marker);
        space.support = shifted(space.support);
        let support_after = space.support;
        let relocated = match destination {
            None => None,
            Some((faction, state, to)) => Some(self.relocate(index, to, faction, state)?),
        };
        self.reprisal = Some(Reprisal::Used(ReprisalOutcome {
            space: space_id.to_owned(),
            marker,
            support_before,
            support_after,
            relocated,
        }));
        self.after_government_activity_commit(false);
        Ok(())
    }

    /// Moves 1 of `faction`'s Guerrillas with face `state` from space `from` to space `to`.
    /// Its Cash goes with it (R 4.5.2): a Guerrilla holding none moves while one of that
    /// faction and face is there, as Terror flips one, so only the last holder's Cash moves.
    fn relocate(
        &mut self,
        from: usize,
        to: usize,
        faction: Faction,
        state: State,
    ) -> Result<Relocation, String> {
        let piece = (faction, Kind::Guerrilla, state);
        let origin = &mut self.spaces[from];
        rally::adjust(&mut origin.pieces, faction, Kind::Guerrilla, state, -1)?;
        origin.pieces.retain(|g| g.count > 0);
        let left = total_of(&origin.pieces, piece);
        let holders = origin.cash.iter().filter(|h| h.piece() == piece).count();
        let carried = if usize::from(left) < holders {
            let at = origin
                .cash
                .iter()
                .rposition(|h| h.piece() == piece)
                .expect("a holder of this piece");
            Some(origin.cash.remove(at))
        } else {
            None
        };
        let destination = &mut self.spaces[to];
        rally::adjust(&mut destination.pieces, faction, Kind::Guerrilla, state, 1)?;
        let cash = carried.as_ref().map_or(0, |h| h.cash);
        destination.cash.extend(carried);
        Ok(Relocation {
            faction,
            state,
            destination: destination.id.clone(),
            cash,
        })
    }

    pub(super) fn apply_reprisal_open(&mut self) -> Result<(), String> {
        if !self.government_activity_phase() {
            return Err("Reprisal is not available in this state (R 4.1, 4.2.3).".into());
        }
        if let Some((_, why)) = self.reprisal_refusal() {
            return Err(why);
        }
        if !self.government_operation_paid() && self.resources[FACTION.index()] < self.coin_cost() {
            return Err(format!(
                "Government needs {} for its accompanying Operation before committing an early Reprisal (R 4.1, 6.3.1; local policy, #555).",
                resources(self.coin_cost())
            ));
        }
        self.reprisal = Some(Reprisal::SelectingSpace);
        Ok(())
    }

    pub(super) fn apply_reprisal(&mut self, action: &str) -> Result<(), String> {
        if !self.selecting_reprisal() {
            return Err("Reprisal is not open.".into());
        }
        if let Some(space_id) = action.strip_prefix(HERE_PREFIX) {
            if self.reprisal != Some(Reprisal::SelectingSpace) {
                return Err("Reprisal's space is already chosen.".into());
            }
            return self.commit_reprisal(space_id, None);
        }
        let Some(Reprisal::Relocating { space }) = self.reprisal.clone() else {
            return Err("Choose Reprisal's space first.".into());
        };
        let mut parts = action
            .strip_prefix(MOVE_PREFIX)
            .ok_or("Unknown Reprisal choice.")?
            .split(':');
        let (Some(destination), Some(faction), Some(face), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err("Unknown Reprisal choice.".into());
        };
        let faction = INSURGENTS
            .into_iter()
            .find(|f| f.slug() == faction)
            .ok_or("Reprisal relocates a 26July, Directorio or Syndicate Guerrilla (R 4.2.3).")?;
        let state = FACES
            .into_iter()
            .find(|s| face_word(*s).eq_ignore_ascii_case(face))
            .ok_or("Unknown Guerrilla face.")?;
        self.commit_reprisal(&space, Some((faction, state, destination)))
    }

    /// Chooses the space holding Guerrillas in which Reprisal occurs; its relocation follows.
    pub(super) fn apply_reprisal_space(&mut self, action: &str) -> Result<(), String> {
        if self.reprisal != Some(Reprisal::SelectingSpace) {
            return Err("Not choosing Reprisal's space.".into());
        }
        let id = action
            .strip_prefix(SPACE_PREFIX)
            .ok_or("Unknown Reprisal space choice.")?;
        let space = self
            .spaces
            .iter()
            .find(|s| s.id == id)
            .ok_or("Unknown Reprisal space.")?;
        if !qualifies(space) {
            return Err(format!(
                "Government does not Control {}: Reprisal occurs in 1 Government-controlled space (R 4.2.3, 1.7).",
                space.name
            ));
        }
        if guerrillas(space).is_empty() {
            return Err(format!("No Guerrilla is in {} to relocate.", space.name));
        }
        self.reprisal = Some(Reprisal::Relocating { space: id.into() });
        Ok(())
    }

    pub(super) fn apply_reprisal_change_space(&mut self) -> Result<(), String> {
        if !matches!(self.reprisal, Some(Reprisal::Relocating { .. })) {
            return Err("Not choosing a Reprisal relocation.".into());
        }
        self.reprisal = Some(Reprisal::SelectingSpace);
        Ok(())
    }

    pub(super) fn apply_reprisal_cancel(&mut self) -> Result<(), String> {
        if !self.selecting_reprisal() {
            return Err("Reprisal is not open.".into());
        }
        self.reprisal = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    // Independently worked Reprisal fixtures (R 4.1, 4.1.1, 4.2.3, 1.7, 4.5.2), starting
    // from the prepared *Alberto Bayo* opening.
    use super::*;

    fn reach_1st_eligible_govt() -> Game {
        let mut game = Game::opening();
        game.apply("pass").unwrap();
        game.apply("directorio:pass").unwrap();
        game
    }

    fn offer(game: &Game) -> Option<Choice> {
        game.choices().into_iter().find(|c| c.action() == OPEN)
    }

    /// The supported space choices offered while Reprisal awaits its space.
    fn spaces(game: &Game) -> Vec<String> {
        let mut found: Vec<String> = game
            .choices()
            .iter()
            .filter(|c| c.supported)
            .filter_map(|c| {
                c.action()
                    .strip_prefix(SPACE_PREFIX)
                    .or_else(|| c.action().strip_prefix(HERE_PREFIX))
            })
            .map(str::to_owned)
            .collect();
        found.sort();
        found
    }

    /// From the opening, Government Controls Havana (10 cubes against 2 Directorio
    /// Guerrillas and a Casino), Camagüey City (3 cubes), Santiago (3 cubes against 2
    /// 26July Guerrillas) and Las Villas (3 Troops); no other Province or City.
    #[test]
    fn the_opening_offers_the_four_government_controlled_spaces() {
        let mut game = reach_1st_eligible_govt();
        game.apply("government:sweep").unwrap();
        let row = offer(&game).expect("Sweep lists Reprisal");
        assert!(row.supported, "{}", row.explanation);
        game.apply(OPEN).unwrap();
        assert_eq!(
            spaces(&game),
            vec!["camaguey-city", "havana", "las-villas", "santiago"]
        );
    }

    fn space<'a>(game: &'a Game, id: &str) -> &'a Space {
        game.spaces.iter().find(|s| s.id == id).unwrap()
    }

    /// A Government-Controlled space without Guerrillas still qualifies (local policy,
    /// #555): Reprisal there commits on choosing it, placing a Terror marker and shifting
    /// Opposition only. Camagüey City is at Passive Support and keeps it; Las Villas, put
    /// at Active Opposition here, goes to Passive Opposition.
    #[test]
    fn a_space_without_guerrillas_takes_the_marker_and_the_shift_only() {
        let mut game = reach_1st_eligible_govt();
        game.apply("government:sweep").unwrap();
        game.apply(OPEN).unwrap();
        let supply = game.marker_supply().available;
        game.apply(&format!("{HERE_PREFIX}camaguey-city")).unwrap();
        let city = space(&game, "camaguey-city");
        assert_eq!((city.terror, city.support), (1, 1));
        assert_eq!(game.marker_supply().available, supply - 1);
        assert_eq!(
            game.reprisal,
            Some(Reprisal::Used(ReprisalOutcome {
                space: "camaguey-city".into(),
                marker: true,
                support_before: 1,
                support_after: 1,
                relocated: None,
            }))
        );

        let mut game = reach_1st_eligible_govt();
        game.spaces
            .iter_mut()
            .find(|s| s.id == "las-villas")
            .unwrap()
            .support = -2;
        game.apply("government:sweep").unwrap();
        game.apply(OPEN).unwrap();
        game.apply(&format!("{HERE_PREFIX}las-villas")).unwrap();
        let villas = space(&game, "las-villas");
        assert_eq!((villas.terror, villas.support), (1, -1));
        assert_eq!(villas.control(), Some(Faction::Government));
    }

    fn on_map(game: &Game, id: &str, faction: Faction, state: State) -> u8 {
        total_of(&space(game, id).pieces, (faction, Kind::Guerrilla, state))
    }

    fn relocate(destination: &str, faction: Faction, state: State) -> String {
        format!(
            "{MOVE_PREFIX}{destination}:{}:{}",
            faction.slug(),
            face_word(state).to_lowercase()
        )
    }

    /// The supported relocations offered while Reprisal awaits its Guerrilla.
    fn relocations(game: &Game) -> Vec<String> {
        let mut found: Vec<String> = game
            .choices()
            .iter()
            .filter(|c| c.supported && c.action().starts_with(MOVE_PREFIX))
            .map(|c| c.action().to_owned())
            .collect();
        found.sort();
        found
    }

    /// The playbook's worked Reprisal (2018, step 15) moves an Underground 26July
    /// Guerrilla from Santiago to Sierra Maestra, the only space Santiago borders. Here
    /// Santiago is Neutral, so it takes the marker and keeps its level; the moved Guerrilla
    /// stays Underground, and Santiago stays Government's (3 cubes against 1 Guerrilla).
    #[test]
    fn a_guerrilla_moves_to_an_adjacent_space_keeping_its_face() {
        let mut game = reach_1st_eligible_govt();
        game.apply("government:garrison").unwrap();
        game.apply(OPEN).unwrap();
        let before = game.clone();
        assert!(
            game.apply(&format!("{HERE_PREFIX}santiago")).is_err(),
            "Santiago holds Guerrillas, so one must be relocated"
        );
        game.apply(&format!("{SPACE_PREFIX}santiago")).unwrap();
        assert_eq!(
            relocations(&game),
            vec![relocate("sierra-maestra", Faction::M26, State::Underground)]
        );
        let chosen = game.clone();
        assert!(
            game.apply(&relocate("oriente", Faction::M26, State::Underground))
                .is_err()
        );
        assert!(
            game.apply(&relocate("sierra-maestra", Faction::M26, State::Active))
                .is_err()
        );
        assert_eq!(game, chosen, "refusals change nothing");
        game.apply(CHANGE_SPACE).unwrap();
        game.apply(&format!("{SPACE_PREFIX}santiago")).unwrap();
        // The ON COMMIT preview names the move once, and neither a return to Available
        // nor a placement.
        let move_to = relocate("sierra-maestra", Faction::M26, State::Underground);
        let offered = game
            .observe()
            .choices
            .into_iter()
            .find(|c| c.action() == move_to)
            .unwrap();
        let preview = offered.preview.as_ref().unwrap();
        assert!(preview.removed.is_empty(), "{:?}", preview.removed);
        let items: Vec<&str> = preview.on_commit.iter().map(|i| i.text.as_str()).collect();
        assert_eq!(
            items,
            vec![
                "Reprisal · Santiago de Cuba · Terror marker · 26July Underground Guerrilla → Sierra Maestra",
                "Santiago de Cuba: Terror marker placed",
            ]
        );
        game.apply(&move_to).unwrap();
        let santiago = space(&game, "santiago");
        assert_eq!((santiago.terror, santiago.support), (1, 0));
        assert_eq!(
            on_map(&game, "santiago", Faction::M26, State::Underground),
            1
        );
        assert_eq!(santiago.control(), Some(Faction::Government));
        assert_eq!(
            on_map(&game, "sierra-maestra", Faction::M26, State::Underground),
            1
        );
        assert_eq!(space(&game, "sierra-maestra").terror, 0);
        assert_eq!(
            game.reprisal,
            Some(Reprisal::Used(ReprisalOutcome {
                space: "santiago".into(),
                marker: true,
                support_before: 0,
                support_after: 0,
                relocated: Some(Relocation {
                    faction: Faction::M26,
                    state: State::Underground,
                    destination: "sierra-maestra".into(),
                    cash: 0,
                }),
            }))
        );
        assert_ne!(game, before);
    }

    /// The Sweep that creates its target: 3 Troops from Las Villas give Government
    /// Camagüey Province (3 cubes against 1 Directorio Guerrilla). Reprisal there, while
    /// its Activation is still pending, places a marker, shifts Passive Opposition to
    /// Neutral and moves the Underground Directorio Guerrilla into the Las Villas the Troops
    /// left, where Directorio now Controls. Nothing Underground is left to Activate, so the
    /// Sweep is done (R 3.2.3, 4.1), and Finish records Sweep with Reprisal (R 2.3.4).
    #[test]
    fn reprisal_where_sweep_took_control_refreshes_its_activation_and_is_recorded() {
        let mut game = sweep_camaguey_province();
        assert!(matches!(
            game.sweep.as_ref().unwrap().phase,
            sweep::SweepPhase::Activating { .. }
        ));
        game.apply(OPEN).unwrap();
        assert!(spaces(&game).contains(&"camaguey-province".to_owned()));
        assert!(!spaces(&game).contains(&"las-villas".to_owned()));
        game.apply(&format!("{SPACE_PREFIX}camaguey-province"))
            .unwrap();
        game.apply(&relocate(
            "las-villas",
            Faction::Directorio,
            State::Underground,
        ))
        .unwrap();
        let province = space(&game, "camaguey-province");
        assert_eq!((province.terror, province.support), (1, 0));
        assert_eq!(province.control(), Some(Faction::Government));
        assert_eq!(
            space(&game, "las-villas").control(),
            Some(Faction::Directorio)
        );
        assert_eq!(game.sweep.as_ref().unwrap().phase, sweep::SweepPhase::Done);
        assert!(offer(&game).is_none(), "one Special Activity per Operation");
        game.apply("sweep:finish").unwrap();
        assert_eq!(
            game.sequence.action_of(Faction::Government),
            Some(CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Sweep,
                special_activity: Some(SpecialActivity::Reprisal),
            })
        );
        assert!(game.reprisal.is_none());
    }

    /// 1st Eligible after two Passes, Government Sweeps Camagüey Province with Las Villas'
    /// 3 Troops and commits, leaving its Activation pending.
    fn sweep_camaguey_province() -> Game {
        let mut game = reach_1st_eligible_govt();
        game.apply("government:sweep").unwrap();
        game.apply("sweep:dest:add:camaguey-province").unwrap();
        game.apply("sweep:move:camaguey-province").unwrap();
        game.apply("sweep:origin:las-villas").unwrap();
        for _ in 0..3 {
            game.apply("sweep:quantity:troops:add").unwrap();
        }
        game.apply("sweep:plan-move").unwrap();
        game.apply("sweep:commit").unwrap();
        game
    }

    /// An economic center adjacent to the Reprisal space takes the relocated Guerrilla
    /// (R 4.2.3 "an adjacent space"): Camagüey Province's Underground Directorio Guerrilla
    /// moves into the Las Villas–Camagüey economic center, which no faction can Control
    /// (R 1.7), and Camagüey Province stays Government's.
    #[test]
    fn a_guerrilla_relocates_into_an_adjacent_economic_center() {
        let mut game = sweep_camaguey_province();
        game.apply(OPEN).unwrap();
        game.apply(&format!("{SPACE_PREFIX}camaguey-province"))
            .unwrap();
        game.apply(&relocate(
            "ec-las-villas-camaguey",
            Faction::Directorio,
            State::Underground,
        ))
        .unwrap();
        assert_eq!(
            on_map(
                &game,
                "ec-las-villas-camaguey",
                Faction::Directorio,
                State::Underground
            ),
            1
        );
        assert_eq!(space(&game, "ec-las-villas-camaguey").control(), None);
        let province = space(&game, "camaguey-province");
        assert_eq!((province.terror, province.support), (1, 0));
        assert_eq!(province.control(), Some(Faction::Government));
        assert_eq!(
            on_map(
                &game,
                "camaguey-province",
                Faction::Directorio,
                State::Underground
            ),
            0
        );
    }

    /// Government 2nd Eligible after 26July's March, so its Operation is Limited (R 2.3.5).
    fn reach_limited_govt() -> Game {
        let mut game = Game::opening_with_seed(5);
        game.apply("march").unwrap();
        game.apply("march:origin:oriente").unwrap();
        game.apply("march:destination:ec-oriente-sierra").unwrap();
        game.apply("march:group:1:0").unwrap();
        game.apply("march:finish").unwrap();
        game.apply("directorio:pass").unwrap();
        game
    }

    /// Reprisal accompanies only Garrison, Sweep or Assault (R 4.2.3) and never a Limited
    /// Operation (R 2.3.5): inside Train and each Limited Operation its row is disabled with
    /// its rule, and opening it is refused without a change.
    #[test]
    fn train_and_limited_operations_list_reprisal_disabled() {
        let mut game = reach_1st_eligible_govt();
        game.apply("government:train").unwrap();
        let row = offer(&game).expect("Train lists Reprisal disabled");
        assert!(!row.supported);
        assert_eq!(row.rule, TRAIN_RULE);
        assert_eq!(row.remedies, vec![BACK_REMEDY.to_owned()]);
        let before = game.clone();
        assert!(game.apply(OPEN).is_err());
        assert_eq!(game, before);

        for operation in [
            "government:garrison",
            "government:sweep",
            "government:assault",
        ] {
            let mut limited = reach_limited_govt();
            limited.apply(operation).unwrap();
            let row = offer(&limited).unwrap_or_else(|| panic!("{operation} lists Reprisal"));
            assert!(!row.supported, "{operation}");
            assert_eq!(row.rule, LIMITED_RULE, "{operation}");
            assert_eq!(
                row.explanation,
                "A Limited Operation takes no Special Activity."
            );
            let before = limited.clone();
            assert!(limited.apply(OPEN).is_err(), "{operation}");
            assert_eq!(limited, before);
        }
    }

    /// An Operation takes 1 type of Special Activity, once (R 4.1): after Transport or Air
    /// Strike no Reprisal is offered, and after Reprisal none of the three.
    #[test]
    fn one_special_activity_per_operation_across_all_three() {
        let mut game = reach_1st_eligible_govt();
        game.apply("government:assault").unwrap();
        game.apply(transport::OPEN).unwrap();
        game.apply("transport:origin:havana").unwrap();
        game.apply("transport:move:oriente:2").unwrap();
        assert!(offer(&game).is_none());
        assert!(game.apply(OPEN).is_err());

        let mut game = reach_1st_eligible_govt();
        game.apply("government:assault").unwrap();
        game.apply(air_strike::OPEN).unwrap();
        game.apply("air-strike:strike:sierra-maestra:26july:base")
            .unwrap();
        assert!(offer(&game).is_none());
        assert!(game.apply(OPEN).is_err());

        let mut game = reach_1st_eligible_govt();
        game.apply("government:assault").unwrap();
        game.apply(OPEN).unwrap();
        assert!(!game.choices().iter().any(|c| c.action() == transport::OPEN));
        game.apply(&format!("{HERE_PREFIX}las-villas")).unwrap();
        for activity in [OPEN, transport::OPEN, air_strike::OPEN] {
            assert!(
                !game.choices().iter().any(|c| c.action() == activity),
                "{activity}"
            );
            assert!(game.apply(activity).is_err(), "{activity}");
        }
    }

    /// Before the Operation's first paid space, opening Reprisal waits until Government
    /// holds that space's cost (local policy extending #563, #553 and #554), Back to
    /// Operation changes nothing, and committing it closes Back and reserves the cost.
    #[test]
    fn early_reprisal_commits_the_operation_and_reserves_its_cost() {
        let mut game = reach_1st_eligible_govt();
        game.resources[Faction::Government.index()] = 1;
        game.apply("government:sweep").unwrap();
        let row = offer(&game).unwrap();
        assert!(!row.supported);
        assert_eq!(row.remedies, vec![TRANSFER_REMEDY.to_owned()]);
        assert!(game.apply(OPEN).is_err());

        let mut game = reach_1st_eligible_govt();
        game.apply("government:sweep").unwrap();
        let before = game.clone();
        game.apply(OPEN).unwrap();
        game.apply(&format!("{SPACE_PREFIX}havana")).unwrap();
        game.apply(CHANGE_SPACE).unwrap();
        game.apply(CANCEL).unwrap();
        let mut after = game.clone();
        after.revision = before.revision;
        assert_eq!(after, before, "Back to Operation leaves Reprisal unused");

        game.apply(OPEN).unwrap();
        game.apply(&format!("{HERE_PREFIX}las-villas")).unwrap();
        assert!(game.sweep.as_ref().unwrap().side_effect_committed);
        assert!(
            !game
                .choices()
                .iter()
                .any(|c| c.action() == "back-to-choice" && c.supported),
            "an early Reprisal commits the Sweep"
        );
        assert_eq!(
            game.government_activity_owed_note(),
            Some("Government still owes Sweep payment (R 4.1).")
        );
        let balance = game.resources[Faction::Government.index()];
        let cost = game.coin_cost();
        game.apply("transfer").unwrap();
        let most = game
            .choices()
            .iter()
            .filter_map(|c| c.action().strip_prefix("give:1:")?.parse::<u8>().ok())
            .max()
            .unwrap();
        assert_eq!(most, balance - cost);
    }

    /// Moves pieces between `id` and Available, keeping the inventory whole.
    fn supply(game: &mut Game, id: &str, faction: Faction, kind: Kind, state: State, delta: i16) {
        let s = game.spaces.iter_mut().find(|s| s.id == id).unwrap();
        rally::adjust(&mut s.pieces, faction, kind, state, delta).unwrap();
        s.pieces.retain(|g| g.count > 0);
        let avail_state = match kind {
            Kind::Guerrilla => State::Underground,
            _ => State::Ordinary,
        };
        rally::adjust(&mut game.available, faction, kind, avail_state, -delta).unwrap();
        game.available.retain(|g| g.count > 0);
    }

    /// Reprisal before Assault re-evaluates the Assault (R 3.2.4 "Bases last", 4.1).
    /// Oriente holds 1 Troop and 2 Police against 1 Active 26July Guerrilla and a Base, so
    /// Government Controls it and its 1 Troop removes only the Guerrilla. After Reprisal
    /// moves that Guerrilla into the adjacent economic center, the same Assault reaches
    /// the Base.
    #[test]
    fn reprisal_before_assault_exposes_the_base() {
        let mut game = reach_1st_eligible_govt();
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            -1,
        );
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        supply(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Base,
            State::Ordinary,
            1,
        );
        supply(
            &mut game,
            "oriente",
            FACTION,
            Kind::Troops,
            State::Ordinary,
            1,
        );
        supply(
            &mut game,
            "oriente",
            FACTION,
            Kind::Police,
            State::Ordinary,
            2,
        );
        game.apply("government:assault").unwrap();
        game.apply(OPEN).unwrap();
        game.apply(&format!("{SPACE_PREFIX}oriente")).unwrap();
        game.apply(&relocate("ec-oriente-sierra", Faction::M26, State::Active))
            .unwrap();
        let oriente = space(&game, "oriente");
        assert_eq!((oriente.terror, oriente.support), (1, 0));
        assert_eq!(
            on_map(&game, "ec-oriente-sierra", Faction::M26, State::Active),
            1
        );
        let plan = game
            .choices()
            .into_iter()
            .find(|c| {
                c.space() == Some("oriente")
                    && c.supported
                    && c.site.as_ref().is_some_and(|s| s.effect)
            })
            .expect("Assault in Oriente now removes the Base");
        game.apply(plan.action()).unwrap();
        assert_eq!(
            total_of(
                &space(&game, "oriente").pieces,
                (Faction::M26, Kind::Base, State::Ordinary)
            ),
            0
        );
        game.apply(assault::FINISH).unwrap();
        assert_eq!(
            game.sequence.action_of(Faction::Government),
            Some(CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Assault,
                special_activity: Some(SpecialActivity::Reprisal),
            })
        );
    }

    /// With all 20 markers on the map, Reprisal places none but still shifts (Oerjan
    /// Ariander, BGG, 28 Jul 2020: "You can still use Terror or Reprisal actions to shift a
    /// space even if there is no more Terror marker left to place").
    #[test]
    fn an_empty_marker_supply_still_shifts() {
        let mut game = reach_1st_eligible_govt();
        let left = game.marker_supply().available;
        game.spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap()
            .terror += left;
        game.spaces
            .iter_mut()
            .find(|s| s.id == "las-villas")
            .unwrap()
            .support = -1;
        game.apply("government:sweep").unwrap();
        game.apply(OPEN).unwrap();
        game.apply(&format!("{HERE_PREFIX}las-villas")).unwrap();
        let villas = space(&game, "las-villas");
        assert_eq!((villas.terror, villas.support), (0, 0));
        let outcome = game.reprisal_outcome().unwrap();
        assert!(!outcome.marker);
        assert_eq!(
            outcome.sentence("Las Villas", None),
            "Government's Reprisal in Las Villas found no Terror marker left to place and shifted it from Passive Opposition to Neutral."
        );
    }

    /// Cash goes with the Guerrilla that moves (R 4.5.2). Of Havana's 2 Underground
    /// Directorio Guerrillas, 1 holding Cash leaves the other to move; with both holding
    /// Cash, the moved one carries its marker into La Habana. Havana is at Active Support,
    /// so it takes the marker and keeps its level.
    #[test]
    fn a_relocated_guerrilla_carries_its_cash_only_when_every_one_holds_cash() {
        use crate::game::cash::fixture::hold;
        let underground = (Faction::Directorio, Kind::Guerrilla, State::Underground);
        for (holders, carried) in [(1, 0), (2, 1)] {
            let mut game = reach_1st_eligible_govt();
            for _ in 0..holders {
                hold(&mut game, "havana", underground, 1);
            }
            game.apply("government:assault").unwrap();
            game.apply(OPEN).unwrap();
            game.apply(&format!("{SPACE_PREFIX}havana")).unwrap();
            assert_eq!(
                relocations(&game),
                vec![relocate(
                    "la-habana",
                    Faction::Directorio,
                    State::Underground
                )]
            );
            let move_to = relocate("la-habana", Faction::Directorio, State::Underground);
            let told = game
                .choices()
                .into_iter()
                .find(|c| c.action() == move_to)
                .unwrap()
                .explanation;
            let words = if carried == 0 {
                "One holding no Cash moves (R 4.5.2; local policy, #555)."
            } else {
                "Every one there holds Cash, so it carries its Cash (R 4.5.2; local policy, #555)."
            };
            assert!(told.contains(words), "{told}");
            game.apply(&move_to).unwrap();
            let havana = space(&game, "havana");
            assert_eq!((havana.terror, havana.support), (1, 2));
            assert_eq!(havana.held_cash(), holders - carried, "{holders} holders");
            assert_eq!(space(&game, "la-habana").held_cash(), carried);
            assert_eq!(
                game.reprisal_outcome()
                    .unwrap()
                    .relocated
                    .as_ref()
                    .unwrap()
                    .cash,
                carried
            );
            assert_eq!(game.cash_violation(), None);
        }
    }
}
