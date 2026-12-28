//! Government's Reprisal Special Activity (R 4.1, 4.1.1, 4.2.3, 1.7).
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
//! - Government chooses which Guerrilla moves: where some of a faction and face hold Cash,
//!   it chooses one without Cash or a holder by its Cash, which moves with it (R 4.5.2).
//!
//! It accompanies only Garrison, Sweep or Assault, once per Operation, never a Limited
//! Operation (R 2.3.5, 4.1).
use super::*;

pub(crate) const OPEN: &str = "reprisal";
/// Chooses a space holding Guerrillas; the relocation follows.
pub(crate) const SPACE_PREFIX: &str = "reprisal:space:";
/// Commits Reprisal in a space without Guerrillas.
pub(crate) const HERE_PREFIX: &str = "reprisal:here:";
/// Commits Reprisal, relocating 1 Guerrilla: `reprisal:move:<destination>:<faction>:<face>`
/// moves one holding no Cash, and `…:<face>:cash:<n>` one holding `n` Cash (R 4.5.2).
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

/// The Guerrilla Government chooses to relocate: its faction and face, the adjacent
/// destination, and the Cash it holds (`None` for one holding none; R 4.2.3, 4.5.2).
#[derive(Clone, Copy)]
struct Chosen<'a> {
    faction: Faction,
    state: State,
    destination: &'a str,
    cash: Option<u8>,
}

/// The faction-and-face kinds of Insurgent Guerrilla in `space` Reprisal could relocate.
fn guerrilla_kinds(space: &Space) -> Vec<(Faction, State)> {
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

/// `reprisal:move:<destination>:<faction>:<face>`, as `face_word` spells the face, with
/// `:cash:<n>` for a Guerrilla holding `n` Cash.
fn relocation_action(
    destination: &Space,
    faction: Faction,
    state: State,
    cash: Option<u8>,
) -> String {
    let held = cash.map_or(String::new(), |n| format!(":cash:{n}"));
    format!(
        "{MOVE_PREFIX}{}:{}:{}{held}",
        destination.id,
        faction.slug(),
        face_word(state).to_lowercase()
    )
}

/// Whether `action` moves a Guerrilla that holds Cash, which moves with it (R 4.5.2).
#[cfg(feature = "tabletop")]
pub(crate) fn moves_cash(action: &str) -> bool {
    action.starts_with(MOVE_PREFIX) && action.contains(":cash:")
}

/// The Guerrillas of `faction` and face `state` in `space` Government may choose between:
/// `None` while one holds no Cash, and each distinct Cash count its holders hold
/// (R 4.5.2). Unlike a holder's return, which names holders by their order, Reprisal names
/// them by their Cash: moving either of two holders of equal Cash leaves the same
/// position, so the count lists each distinct choice once.
fn holder_choices(space: &Space, faction: Faction, state: State) -> Vec<Option<u8>> {
    let piece = (faction, Kind::Guerrilla, state);
    let mut held: Vec<u8> = space
        .cash
        .iter()
        .filter(|h| h.piece() == piece)
        .map(|h| h.cash)
        .collect();
    let free = usize::from(total_of(&space.pieces, piece)) > held.len();
    held.sort_unstable();
    held.dedup();
    free.then_some(None)
        .into_iter()
        .chain(held.into_iter().map(Some))
        .collect()
}

/// A Guerrilla's face, as the rules name it.
pub(crate) fn face_word(state: State) -> &'static str {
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
            let cash = match moved.cash {
                0 => String::new(),
                n => format!(" + {n} Cash"),
            };
            parts.push(format!(
                "{} {} Guerrilla{cash} → {to}",
                moved.faction.name(),
                face_word(moved.state)
            ));
        }
        parts.join(" · ")
    }

    /// Reprisal as a DONE or ON COMMIT item, in words where it relocated no Guerrilla.
    pub fn done(&self, space_name: &str, destination_name: Option<&str>) -> ResultItem {
        let item = ResultItem::new(self.summary(space_name, destination_name));
        let (Some(moved), Some(to)) = (&self.relocated, destination_name) else {
            return item;
        };
        let guerrilla = Shown::pieces(moved.faction, Kind::Guerrilla, moved.state, 1);
        // The marker and the level are the space's that the Guerrilla left, so they stand
        // with the name of what was done there.
        let mut did = vec!["Reprisal".to_owned()];
        did.push(if self.marker {
            "Terror marker".into()
        } else {
            "no Terror marker left".into()
        });
        if self.support_after != self.support_before {
            did.push(format!(
                "{} → {}",
                support_level(self.support_before),
                support_level(self.support_after)
            ));
        }
        let pieces = [guerrilla, Shown::cash(moved.cash)];
        item.drawn(
            PieceLine::new(to, pieces)
                .from(space_name)
                .say(did.join(", ")),
        )
    }

    /// The newspaper and report sentence: "Government's Reprisal in Camagüey Province
    /// placed a Terror marker, shifted the space from Passive Opposition to Neutral and moved 1
    /// Underground Directorio Guerrilla to Las Villas."
    pub fn sentence(&self, space_name: &str, destination_name: Option<&str>) -> String {
        let mut done = vec![if self.marker {
            "placed a Terror marker".to_owned()
        } else {
            "found no Terror marker left to place".to_owned()
        }];
        if self.support_after != self.support_before {
            done.push(format!(
                "shifted the space from {} to {}",
                support_level(self.support_before),
                support_level(self.support_after)
            ));
        }
        if let (Some(moved), Some(to)) = (&self.relocated, destination_name) {
            let cash = match moved.cash {
                0 => String::new(),
                n => format!(" with its {n} Cash"),
            };
            done.push(format!(
                "moved 1 {} {} Guerrilla{cash} to {to}",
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
    pub(super) fn reprisal_outcome(&self) -> Option<&ReprisalOutcome> {
        match self.operations.reprisal() {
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
        self.operations.reprisal().map(|state| match state {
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
            self.operations.reprisal(),
            Some(Reprisal::SelectingSpace | Reprisal::Relocating { .. })
        )
    }

    /// Why Reprisal cannot be opened in the open Government Operation, before payment is
    /// considered: Train, a Limited Operation, or no Government-Controlled space.
    fn reprisal_refusal(&self) -> Option<(&'static str, String)> {
        if self.operations.train().is_some() {
            Some((
                TRAIN_RULE,
                "Reprisal does not accompany Train (R 4.2.3).".into(),
            ))
        } else if self.operations.limited() {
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
        if self.operations.train().is_none() || !self.operation_may_go_back() {
            return false;
        }
        let mut left = self.clone();
        left.leave_operation();
        OPERATIONS.into_iter().any(|operation| {
            let mut opened = left.clone();
            opened.apply(operation).is_ok()
                && opened
                    .reprisal_offer()
                    .is_some_and(|choice| choice.supported)
        })
    }

    /// The Reprisal row inside Government's Train, Garrison, Sweep or Assault.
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
            if !self.reprisal_after_back() {
                return Some(choice.refused_as(Refusal::Rules));
            }
            choice.remedies.push(BACK_REMEDY.into());
            return Some(choice.refused_as(Refusal::OtherOperation));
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
        )
        .refused_as(Refusal::Rules);
        if !possible && self.balance_after_transfers(FACTION) >= cost {
            choice.needs_transfer();
        }
        Some(choice)
    }

    /// The one-line map reason for `space` while Reprisal is open.
    pub(super) fn reprisal_reason(&self, space: &Space) -> String {
        match self.operations.reprisal() {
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
            .map(|outcome| {
                let to = outcome.relocated.as_ref();
                let to = to.map(|moved| self.space_named(&moved.destination).name.as_str());
                outcome.done(&self.space_named(&outcome.space).name, to)
            })
            .into_iter()
            .collect()
    }

    pub(super) fn reprisal_choices(&self) -> Vec<Choice> {
        let mut choices = Vec::new();
        if let Some(Reprisal::SelectingSpace) = self.operations.reprisal() {
            for space in self.spaces.iter().filter(|s| qualifies(s)) {
                let (prefix, what) = if guerrilla_kinds(space).is_empty() {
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
        if let Some(Reprisal::Relocating { space }) = self.operations.reprisal() {
            let origin = self.space_named(space);
            for destination in self
                .spaces
                .iter()
                .filter(|d| march::adjacent(&origin.id, &d.id))
            {
                for (faction, state) in guerrilla_kinds(origin) {
                    let choices_here = holder_choices(origin, faction, state);
                    let some_hold = choices_here.iter().any(Option::is_some);
                    for cash in choices_here {
                        let (label, holding, carried) = match cash {
                            None if some_hold => (
                                ", no Cash".to_owned(),
                                " without Cash".to_owned(),
                                String::new(),
                            ),
                            None => (" here".to_owned(), String::new(), String::new()),
                            Some(n) => (
                                format!(", {n} Cash"),
                                format!(" holding {n} Cash"),
                                format!(" Its {n} Cash moves with it (R 4.5.2)."),
                            ),
                        };
                        choices.push(
                            self.offer(
                                &relocation_action(destination, faction, state, cash),
                                format!(
                                    "Move 1 {} {} Guerrilla{label}",
                                    faction.name(),
                                    face_word(state)
                                ),
                                true,
                                RULE,
                                format!(
                                    "{} Relocate 1 {} {} Guerrilla{holding} from {} to {}; it stays {}.{carried} Control updates in both spaces (R 4.2.3, 1.7).",
                                    self.reprisal_effect_words(origin),
                                    face_word(state),
                                    faction.name(),
                                    origin.name,
                                    destination.name,
                                    face_word(state),
                                ),
                            )
                            .at(&destination.id, true),
                        );
                    }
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
                "No Terror marker is left to place in {}, and Reprisal acts without one (Oerjan Ariander, BGG, 28 Jul 2020)",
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

    /// Commits Reprisal in `space_id`, relocating the `chosen` Guerrilla when given.
    /// Every check is made before the marker, the shift or the move, so a refusal leaves
    /// the match as it was.
    fn commit_reprisal(&mut self, space_id: &str, chosen: Option<Chosen>) -> Result<(), String> {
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
        let present = guerrilla_kinds(space);
        let destination = match chosen {
            None if present.is_empty() => None,
            None => {
                return Err(format!(
                    "A Guerrilla is in {}: Reprisal must relocate 1 to an adjacent space (R 4.2.3; local policy, #555).",
                    space.name
                ));
            }
            Some(Chosen {
                faction,
                state,
                destination,
                cash,
            }) => {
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
                if !holder_choices(space, faction, state).contains(&cash) {
                    return Err(match cash {
                        None => format!(
                            "Every {} {} Guerrilla in {} holds Cash: choose one by its Cash (R 4.5.2).",
                            face_word(state),
                            faction.name(),
                            space.name
                        ),
                        Some(n) => format!(
                            "No {} {} Guerrilla in {} holds {n} Cash (R 4.5.2).",
                            face_word(state),
                            faction.name(),
                            space.name
                        ),
                    });
                }
                Some((faction, state, to, cash))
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
            Some((faction, state, to, cash)) => {
                Some(self.relocate(index, to, faction, state, cash)?)
            }
        };
        self.operations
            .set_activity(Activity::Reprisal(Reprisal::Used(ReprisalOutcome {
                space: space_id.to_owned(),
                marker,
                support_before,
                support_after,
                relocated,
            })));
        self.after_government_activity_commit(false);
        Ok(())
    }

    /// Moves 1 of `faction`'s Guerrillas with face `state` from space `from` to space `to`:
    /// one holding no Cash, or with `cash` Some(n) a holder of `n` Cash, whose Cash moves
    /// with it (R 4.5.2). `commit_reprisal` has checked that such a Guerrilla is there.
    fn relocate(
        &mut self,
        from: usize,
        to: usize,
        faction: Faction,
        state: State,
        cash: Option<u8>,
    ) -> Result<Relocation, String> {
        let piece = (faction, Kind::Guerrilla, state);
        let origin = &mut self.spaces[from];
        rally::adjust(&mut origin.pieces, faction, Kind::Guerrilla, state, -1)?;
        origin.pieces.retain(|g| g.count > 0);
        let carried = match cash {
            None => None,
            Some(n) => {
                let at = origin
                    .cash
                    .iter()
                    .position(|h| h.piece() == piece && h.cash == n)
                    .ok_or("No such Cash holder.")?;
                Some(origin.cash.remove(at))
            }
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
        self.operations
            .set_activity(Activity::Reprisal(Reprisal::SelectingSpace));
        Ok(())
    }

    pub(super) fn apply_reprisal(&mut self, action: &str) -> Result<(), String> {
        if !self.selecting_reprisal() {
            return Err("Reprisal is not open.".into());
        }
        if let Some(space_id) = action.strip_prefix(HERE_PREFIX) {
            if self.operations.reprisal() != Some(&Reprisal::SelectingSpace) {
                return Err("Reprisal's space is already chosen.".into());
            }
            return self.commit_reprisal(space_id, None);
        }
        let Some(Reprisal::Relocating { space }) = self.operations.reprisal().cloned() else {
            return Err("Choose Reprisal's space first.".into());
        };
        let mut parts = action
            .strip_prefix(MOVE_PREFIX)
            .ok_or("Unknown Reprisal choice.")?
            .split(':');
        let (Some(destination), Some(faction), Some(face)) =
            (parts.next(), parts.next(), parts.next())
        else {
            return Err("Unknown Reprisal choice.".into());
        };
        let cash = match (parts.next(), parts.next(), parts.next()) {
            (None, _, _) => None,
            (Some("cash"), Some(n), None) => {
                Some(n.parse::<u8>().map_err(|_| "Unknown Cash count.")?)
            }
            _ => return Err("Unknown Reprisal choice.".into()),
        };
        let faction = INSURGENTS
            .into_iter()
            .find(|f| f.slug() == faction)
            .ok_or("Reprisal relocates a 26July, Directorio or Syndicate Guerrilla (R 4.2.3).")?;
        let state = FACES
            .into_iter()
            .find(|s| face_word(*s).eq_ignore_ascii_case(face))
            .ok_or("Unknown Guerrilla face.")?;
        self.commit_reprisal(
            &space,
            Some(Chosen {
                faction,
                state,
                destination,
                cash,
            }),
        )
    }

    /// Chooses the space holding Guerrillas in which Reprisal occurs; its relocation follows.
    pub(super) fn apply_reprisal_space(&mut self, action: &str) -> Result<(), String> {
        if self.operations.reprisal() != Some(&Reprisal::SelectingSpace) {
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
        if guerrilla_kinds(space).is_empty() {
            return Err(format!("No Guerrilla is in {} to relocate.", space.name));
        }
        self.operations
            .set_activity(Activity::Reprisal(Reprisal::Relocating {
                space: id.into(),
            }));
        Ok(())
    }

    pub(super) fn apply_reprisal_change_space(&mut self) -> Result<(), String> {
        if !matches!(
            self.operations.reprisal(),
            Some(Reprisal::Relocating { .. })
        ) {
            return Err("Not choosing a Reprisal relocation.".into());
        }
        self.operations
            .set_activity(Activity::Reprisal(Reprisal::SelectingSpace));
        Ok(())
    }

    pub(super) fn apply_reprisal_cancel(&mut self) -> Result<(), String> {
        if !self.selecting_reprisal() {
            return Err("Reprisal is not open.".into());
        }
        self.operations.clear_activity();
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
        let markers_left = game.marker_supply().available;
        game.apply(&format!("{HERE_PREFIX}camaguey-city")).unwrap();
        let city = space(&game, "camaguey-city");
        assert_eq!((city.terror, city.support), (1, 1));
        assert_eq!(game.marker_supply().available, markers_left - 1);
        assert_eq!(
            game.operations.reprisal(),
            Some(&Reprisal::Used(ReprisalOutcome {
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
            game.operations.reprisal(),
            Some(&Reprisal::Used(ReprisalOutcome {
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
            game.operations.sweep().unwrap().phase,
            sweep::SweepPhase::Activating { .. }
        ));
        game.apply(OPEN).unwrap();
        assert!(spaces(&game).contains(&"camaguey-province".to_owned()));
        assert!(!spaces(&game).contains(&"las-villas".to_owned()));
        game.apply(&format!("{SPACE_PREFIX}camaguey-province"))
            .unwrap();
        // The preview shows the marker, the shift, Directorio's Control of the Las Villas
        // the Troops left, and the standings: 26July 7 → 6 (Total Opposition loses
        // Camagüey Province's 1), Directorio 0 → 2 (it now Controls Population 2).
        let move_to = relocate("las-villas", Faction::Directorio, State::Underground);
        let offered = game
            .observe()
            .choices
            .into_iter()
            .find(|c| c.action() == move_to)
            .unwrap();
        let preview = offered.preview.unwrap();
        assert_eq!(preview.terror, vec!["camaguey-province".to_owned()]);
        let shifts: Vec<_> = preview
            .support
            .iter()
            .map(|s| (s.space.as_str(), s.from, s.to))
            .collect();
        assert_eq!(shifts, vec![("camaguey-province", -1, 0)]);
        let control: Vec<_> = preview
            .control
            .iter()
            .map(|c| (c.space.as_str(), c.from, c.to))
            .collect();
        assert_eq!(
            control,
            vec![("las-villas", None, Some(Faction::Directorio))]
        );
        let standings: Vec<_> = preview
            .standings
            .iter()
            .map(|s| (s.faction, s.score_from, s.score_to))
            .collect();
        assert_eq!(
            standings,
            vec![(Faction::M26, 7, 6), (Faction::Directorio, 0, 2)]
        );
        game.apply(&move_to).unwrap();
        let province = space(&game, "camaguey-province");
        assert_eq!((province.terror, province.support), (1, 0));
        assert_eq!(province.control(), Some(Faction::Government));
        assert_eq!(
            space(&game, "las-villas").control(),
            Some(Faction::Directorio)
        );
        assert_eq!(
            game.operations.sweep().unwrap().phase,
            sweep::SweepPhase::Done
        );
        assert!(offer(&game).is_none(), "one Special Activity per Operation");
        game.apply("sweep:finish").unwrap();
        assert_eq!(
            game.sequence.action_of(Faction::Government),
            Some(CardActionKind::OperationWithSpecialActivity {
                operation: Operation::Sweep,
                special_activity: SpecialActivity::Reprisal,
            })
        );
        assert!(game.operations.reprisal().is_none());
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
        assert!(game.operations.current().unwrap().side_effect());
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
    fn from_available(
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
        from_available(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            -1,
        );
        from_available(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Active,
            1,
        );
        from_available(
            &mut game,
            "oriente",
            Faction::M26,
            Kind::Base,
            State::Ordinary,
            1,
        );
        from_available(
            &mut game,
            "oriente",
            FACTION,
            Kind::Troops,
            State::Ordinary,
            1,
        );
        from_available(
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
                special_activity: SpecialActivity::Reprisal,
            })
        );
    }

    /// With all 20 markers on the map, Reprisal places none but still shifts and relocates
    /// (Oerjan Ariander, BGG, 28 Jul 2020: "You can still use Terror or Reprisal actions to
    /// shift a space even if there is no more Terror marker left to place"). Santiago, put
    /// at Passive Opposition here, goes to Neutral, and 1 of its Underground 26July
    /// Guerrillas moves to Sierra Maestra.
    #[test]
    fn an_empty_marker_supply_still_shifts_and_relocates() {
        let mut game = reach_1st_eligible_govt();
        let left = game.marker_supply().available;
        game.spaces
            .iter_mut()
            .find(|s| s.id == "havana")
            .unwrap()
            .terror += left;
        game.spaces
            .iter_mut()
            .find(|s| s.id == "santiago")
            .unwrap()
            .support = -1;
        game.apply("government:garrison").unwrap();
        game.apply(OPEN).unwrap();
        let choose = format!("{SPACE_PREFIX}santiago");
        let told = game
            .choices()
            .into_iter()
            .find(|c| c.action() == choose)
            .unwrap()
            .explanation;
        assert!(
            told.starts_with(
                "No Terror marker is left to place in Santiago de Cuba, and Reprisal acts without one (Oerjan Ariander, BGG, 28 Jul 2020); shift Passive Opposition → Neutral (R 4.2.3)."
            ),
            "{told}"
        );
        game.apply(&choose).unwrap();
        game.apply(&relocate(
            "sierra-maestra",
            Faction::M26,
            State::Underground,
        ))
        .unwrap();
        let santiago = space(&game, "santiago");
        assert_eq!((santiago.terror, santiago.support), (0, 0));
        assert_eq!(
            on_map(&game, "santiago", Faction::M26, State::Underground),
            1
        );
        assert_eq!(
            on_map(&game, "sierra-maestra", Faction::M26, State::Underground),
            1
        );
        let outcome = game.reprisal_outcome().unwrap();
        assert!(!outcome.marker);
        assert_eq!(
            outcome.sentence("Santiago de Cuba", Some("Sierra Maestra")),
            "Government's Reprisal in Santiago de Cuba found no Terror marker left to place, shifted the space from Passive Opposition to Neutral and moved 1 Underground 26July Guerrilla to Sierra Maestra."
        );
    }

    /// Reprisal's marker stacks on one already there (R 4.2.3; the 2018 playbook's worked
    /// example places "a second Terror marker in Santiago").
    #[test]
    fn the_marker_stacks_on_one_already_there() {
        let mut game = reach_1st_eligible_govt();
        game.spaces
            .iter_mut()
            .find(|s| s.id == "santiago")
            .unwrap()
            .terror = 1;
        let markers_left = game.marker_supply().available;
        game.apply("government:garrison").unwrap();
        game.apply(OPEN).unwrap();
        game.apply(&format!("{SPACE_PREFIX}santiago")).unwrap();
        game.apply(&relocate(
            "sierra-maestra",
            Faction::M26,
            State::Underground,
        ))
        .unwrap();
        assert_eq!(space(&game, "santiago").terror, 2);
        assert!(game.reprisal_outcome().unwrap().marker);
        assert_eq!(game.marker_supply().available, markers_left - 1);
    }

    /// Government chooses which Guerrilla moves (R 4.2.3), and Cash under it moves with it
    /// (R 4.5.2). With 1 of Havana's 2 Underground Directorio Guerrillas holding 1 Cash, La
    /// Habana offers the one without Cash and the holder; with both holding 1 Cash, only a
    /// holder, and one without Cash is refused. Havana is at Active Support, so it takes the
    /// marker and keeps its level.
    #[test]
    fn government_chooses_a_guerrilla_with_or_without_its_cash() {
        use crate::game::cash::fixture::hold;
        let underground = (Faction::Directorio, Kind::Guerrilla, State::Underground);
        let plain = relocate("la-habana", Faction::Directorio, State::Underground);
        let holder = format!("{plain}:cash:1");
        let without = "Move 1 Directorio Underground Guerrilla, no Cash";
        let holding = "Move 1 Directorio Underground Guerrilla, 1 Cash";
        for (holders, chosen, carried) in [(1, &plain, 0), (1, &holder, 1), (2, &holder, 1)] {
            let mut game = reach_1st_eligible_govt();
            for _ in 0..holders {
                hold(&mut game, "havana", underground, 1);
            }
            game.apply("government:assault").unwrap();
            game.apply(OPEN).unwrap();
            game.apply(&format!("{SPACE_PREFIX}havana")).unwrap();
            let mut labels: Vec<String> = game
                .choices()
                .into_iter()
                .filter(|c| c.supported && c.action().starts_with(MOVE_PREFIX))
                .map(|c| c.label)
                .collect();
            labels.sort();
            if holders == 1 {
                assert_eq!(relocations(&game), vec![plain.clone(), holder.clone()]);
                assert_eq!(labels, vec![holding, without]);
            } else {
                assert_eq!(relocations(&game), vec![holder.clone()]);
                assert_eq!(labels, vec![holding]);
                let before = game.clone();
                assert!(game.apply(&plain).is_err());
                assert_eq!(game, before, "a refusal changes nothing");
            }
            game.apply(chosen).unwrap();
            let havana = space(&game, "havana");
            assert_eq!((havana.terror, havana.support), (1, 2));
            assert_eq!(havana.held_cash(), holders - carried, "{holders} holders");
            assert_eq!(space(&game, "la-habana").held_cash(), carried);
            let outcome = game.reprisal_outcome().unwrap();
            assert_eq!(outcome.relocated.as_ref().unwrap().cash, carried);
            let carrying = if carried == 1 { " with its 1 Cash" } else { "" };
            assert_eq!(
                outcome.sentence("Havana", Some("La Habana")),
                format!(
                    "Government's Reprisal in Havana placed a Terror marker and moved 1 Underground Directorio Guerrilla{carrying} to La Habana."
                )
            );
            assert_eq!(game.cash_violation(), None);
        }
    }
}
