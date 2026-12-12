use std::collections::BTreeSet;

use super::*;

pub(super) const FINISH: &str = "march:finish";
const RULE: &str = "R 3.3.2";
const FACES: [State; 2] = [State::Underground, State::Active];

// Neighbor pairs from the printed map. A City touches its own Province, and
// an EC touches the two Provinces on whose boundary it lies (R 1.3, 3.3.2).
const BORDERS: [(&str, &str); 15] = [
    ("havana", "la-habana"),
    ("pinar-del-rio", "la-habana"),
    ("la-habana", "matanzas"),
    ("matanzas", "las-villas"),
    ("las-villas", "camaguey-province"),
    ("camaguey-province", "camaguey-city"),
    ("camaguey-province", "oriente"),
    ("oriente", "sierra-maestra"),
    ("sierra-maestra", "santiago"),
    ("pinar-del-rio", "ec-pinar-la-habana"),
    ("la-habana", "ec-pinar-la-habana"),
    ("las-villas", "ec-las-villas-camaguey"),
    ("camaguey-province", "ec-las-villas-camaguey"),
    ("oriente", "ec-oriente-sierra"),
    ("sierra-maestra", "ec-oriente-sierra"),
];

fn adjacent(origin: &str, destination: &str) -> bool {
    BORDERS.contains(&(origin, destination)) || BORDERS.contains(&(destination, origin))
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum MarchSelection {
    #[default]
    Origin,
    Destination {
        origin: String,
    },
    Quantity {
        origin: String,
        destination: String,
        count: [u8; 2],
    },
}

/// A March group is the combination of one origin and one final destination.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MovingGroup {
    origin: String,
    destination: String,
    count: [u8; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct March {
    pub(super) faction: Faction,
    groups: Vec<MovingGroup>,
    selection: MarchSelection,
    pub(super) removal_committed: bool,
}

impl March {
    pub(super) fn open(faction: Faction) -> Self {
        Self {
            faction,
            groups: Vec::new(),
            selection: MarchSelection::Origin,
            removal_committed: false,
        }
    }

    pub fn faction(&self) -> Faction {
        self.faction
    }

    #[cfg(feature = "tabletop")]
    pub(crate) fn instruction(&self) -> &'static str {
        match self.selection {
            MarchSelection::Origin if self.groups.is_empty() => "Choose a March origin on the map.",
            MarchSelection::Origin => "Choose another origin or finish March.",
            MarchSelection::Destination { .. } => "Choose an adjacent destination on the map.",
            MarchSelection::Quantity { .. } => "Choose a quantity and plan the group.",
        }
    }

    pub(crate) fn group_texts(&self, spaces: &[Space]) -> Vec<String> {
        let find = |id: &str| {
            spaces
                .iter()
                .find(|space| space.id == id)
                .expect("planned March space")
        };
        self.groups
            .iter()
            .map(|group| group_text(find(&group.origin), find(&group.destination), group.count))
            .collect()
    }

    pub(crate) fn destinations(&self) -> impl Iterator<Item = &str> {
        let mut seen = BTreeSet::new();
        self.groups
            .iter()
            .map(|group| group.destination.as_str())
            .filter(move |id| seen.insert(*id))
    }

    fn remaining(&self, origin: &Space, face: usize) -> u8 {
        let present: u8 = origin
            .pieces
            .iter()
            .filter(|group| group.piece() == (self.faction, Kind::Guerrilla, FACES[face]))
            .map(|group| group.count)
            .sum();
        let assigned: u8 = self
            .groups
            .iter()
            .filter(|group| group.origin == origin.id)
            .map(|group| group.count[face])
            .sum();
        present - assigned
    }

    fn destination_allowed(&self, origin: &Space, destination: &Space, limited: bool) -> bool {
        adjacent(&origin.id, &destination.id)
            && (!limited
                || self
                    .groups
                    .first()
                    .is_none_or(|group| group.destination == destination.id))
            && !self
                .groups
                .iter()
                .any(|group| group.origin == origin.id && group.destination == destination.id)
    }
}

fn group_text(origin: &Space, destination: &Space, count: [u8; 2]) -> String {
    let faces = if activates(destination, count) {
        format!("{} Active", count[0] + count[1])
    } else {
        match count {
            [underground, 0] => format!("{underground} Underground"),
            [0, active] => format!("{active} Active"),
            [underground, active] => format!("{underground} Underground, {active} Active"),
        }
    };
    format!("{} → {} · {faces}", origin.name, destination.name)
}

fn activates(destination: &Space, count: [u8; 2]) -> bool {
    let cubes: u8 = destination
        .pieces
        .iter()
        .filter(|group| matches!(group.kind, Kind::Troops | Kind::Police))
        .map(|group| group.count)
        .sum();
    (destination.terrain == Terrain::EconomicCenter || destination.support > 0)
        && count[0] + count[1] + cubes > 3
}

impl Game {
    fn march_space(&self, id: &str) -> &Space {
        self.spaces
            .iter()
            .find(|space| space.id == id)
            .expect("an offered March space")
    }

    pub(super) fn march_limited(&self) -> bool {
        matches!(
            self.sequence.operation_without_activity(Operation::March),
            CardActionKind::LimitedOperation(_)
        )
    }

    pub(super) fn march_offer(&self, faction: Faction, limited: bool) -> Choice {
        let id = if faction == Faction::M26 {
            "march"
        } else {
            "directorio:march"
        };
        let selectable = self.spaces.iter().any(|space| {
            space.pieces.iter().any(|group| {
                group.faction == faction && group.kind == Kind::Guerrilla && group.count > 0
            })
        });
        self.offer(
            id,
            if limited { "March · Limited Operation" } else { "March · Operation" },
            selectable,
            RULE,
            Said::colon(if limited {
                "Move Guerrillas from adjacent origins into one final destination. Pay 1 Resource for a City or Province, or 0 for an EC (R 2.3.5)."
            } else {
                "Move Guerrillas into adjacent spaces. Pay 1 Resource per final City or Province, or 0 for an EC. Resources can be requested while executing."
            },)
        )
    }

    fn march_cost(&self, march: &March) -> u8 {
        march
            .destinations()
            .filter(|id| self.march_space(id).terrain != Terrain::EconomicCenter)
            .count() as u8
    }

    /// The cheapest move still available, ignoring any uncommitted plan.
    pub(super) fn march_minimum_cost(
        &self,
        faction: Faction,
        removed: Option<(&Space, &Group)>,
    ) -> Option<u8> {
        self.spaces
            .iter()
            .filter(|space| {
                let removed_count = removed
                    .filter(|(origin, group)| {
                        origin.id == space.id && group.kind == Kind::Guerrilla
                    })
                    .map_or(0, |(_, group)| group.count);
                total(&space.pieces, faction, Kind::Guerrilla) > removed_count
            })
            .flat_map(|origin| {
                self.spaces
                    .iter()
                    .filter(move |destination| adjacent(&origin.id, &destination.id))
            })
            .map(|destination| u8::from(destination.terrain != Terrain::EconomicCenter))
            .min()
    }

    pub(super) fn clear_march_plan_after_removal(&mut self) {
        if let Some(march) = &mut self.march {
            march.groups.clear();
            march.selection = MarchSelection::Origin;
            march.removal_committed = true;
        }
    }

    pub(super) fn march_space_reason(&self, march: &March, here: &[&Choice]) -> String {
        if here.iter().any(|choice| choice.supported) {
            return match march.selection {
                MarchSelection::Origin => "Choose as March origin",
                MarchSelection::Destination { .. } => "Choose as March destination",
                MarchSelection::Quantity { .. } => "Choose how many move here",
            }
            .into();
        }
        match &march.selection {
            MarchSelection::Origin => "No unassigned group can move from here",
            MarchSelection::Destination { .. }
                if self.march_limited() && !march.groups.is_empty() =>
            {
                "Limited March: one destination"
            }
            MarchSelection::Destination { .. } => "Not an available adjacent destination",
            MarchSelection::Quantity { .. } => "Choose the group at its destination",
        }
        .into()
    }

    pub(super) fn march_choices(&self, march: &March) -> Vec<Choice> {
        let limited = self.march_limited();
        let cost = self.march_cost(march);
        let mut choices = Vec::new();
        match &march.selection {
            MarchSelection::Origin => {
                for origin in &self.spaces {
                    if (march.remaining(origin, 0) > 0 || march.remaining(origin, 1) > 0)
                        && self.spaces.iter().any(|destination| {
                            march.destination_allowed(origin, destination, limited)
                        })
                    {
                        choices.push(
                            self.offer(
                                &format!("march:origin:{}", origin.id),
                                format!("March from {}", origin.name),
                                true,
                                RULE,
                                "Choose an adjacent destination after selecting this origin.",
                            )
                            .at(&origin.id, true),
                        );
                    }
                }
                let funded = self.resources[march.faction.index()] >= cost;
                let caption = if march.groups.is_empty() {
                    "Choose a moving group on the map before finishing.".to_owned()
                } else if !funded {
                    format!("The plan costs {cost}. Request Resources or remove a planned move.")
                } else {
                    format!(
                        "Commit all planned moves together and pay {}.",
                        resources(cost)
                    )
                };
                let mut finish = self.offer(
                    FINISH,
                    format!("Finish March · {}", resources(cost)),
                    !march.groups.is_empty() && funded,
                    RULE,
                    caption,
                );
                if march.groups.is_empty()
                    && self
                        .march_minimum_cost(march.faction(), None)
                        .is_some_and(|minimum| minimum <= self.resources[march.faction().index()])
                {
                    finish.remedies.push("Plan a March group".into());
                }
                choices.push(finish);
                for (index, group) in march.groups.iter().enumerate() {
                    choices.push(self.offer(
                        &format!("march:undo:{index}"),
                        format!(
                            "Remove plan · {}",
                            group_text(
                                self.march_space(&group.origin),
                                self.march_space(&group.destination),
                                group.count
                            )
                        ),
                        true,
                        RULE,
                        "Release this group and recalculate the March cost.",
                    ));
                }
            }
            MarchSelection::Destination { origin } => {
                let origin = self.march_space(origin);
                for destination in &self.spaces {
                    if march.destination_allowed(origin, destination, limited) {
                        let paid = march
                            .groups
                            .iter()
                            .any(|group| group.destination == destination.id);
                        let price =
                            u8::from(!paid && destination.terrain != Terrain::EconomicCenter);
                        choices.push(
                            self.offer(
                                &format!("march:destination:{}", destination.id),
                                format!("March to {} · {}", destination.name, resources(price)),
                                true,
                                RULE,
                                "Select how many Guerrillas will move here.",
                            )
                            .at(&destination.id, true),
                        );
                    }
                }
            }
            MarchSelection::Quantity {
                origin,
                destination,
                count,
            } => {
                let origin_space = self.march_space(origin);
                for (face, label) in ["Underground", "Active"].into_iter().enumerate() {
                    for (amount, verb) in [
                        (count[face].checked_sub(1), "Select one fewer"),
                        (
                            (count[face] < march.remaining(origin_space, face))
                                .then_some(count[face] + 1),
                            "Select one more",
                        ),
                    ] {
                        if let Some(amount) = amount {
                            choices.push(
                                self.offer(
                                    &format!("march:quantity:{face}:{amount}"),
                                    format!("{verb} {label} · {amount} selected"),
                                    true,
                                    RULE,
                                    format!("{label} Guerrillas selected: {amount}."),
                                )
                                .at(destination, true),
                            );
                        }
                    }
                }
                choices.push(
                    self.offer(
                        &format!("march:group:{}:{}", count[0], count[1]),
                        format!(
                            "Plan · {}",
                            group_text(origin_space, self.march_space(destination), *count)
                        ),
                        count[0] + count[1] > 0,
                        RULE,
                        "Set this group's move. It goes to its destination when you finish March.",
                    )
                    .at(destination, true),
                );
            }
        }
        if march.selection != MarchSelection::Origin {
            choices.push(self.offer(
                "march:cancel-selection",
                "Cancel group selection",
                true,
                RULE,
                "Return to choosing an origin. Planned groups stay selected.",
            ));
        }
        if !march.removal_committed {
            choices.push(self.offer(
                "back-to-choice",
                "Back to the action choice",
                true,
                "local policy",
                "Drop the March plan and return to your action choice. Completed transfers stand.",
            ));
        }
        choices
    }

    pub(super) fn apply_march(&mut self, action: &str) -> Result<(), String> {
        let mut march = self.march.take().ok_or("March is not open.")?;
        let parts: Vec<_> = action.split(':').collect();
        march.selection = match (&march.selection, parts.as_slice()) {
            (MarchSelection::Origin, ["march", "origin", origin]) => MarchSelection::Destination {
                origin: (*origin).to_owned(),
            },
            (MarchSelection::Destination { origin }, ["march", "destination", destination]) => {
                let space = self.march_space(origin);
                // Start with the Guerrillas that have yet to be assigned from this origin.
                MarchSelection::Quantity {
                    origin: origin.clone(),
                    destination: (*destination).to_owned(),
                    count: [march.remaining(space, 0), march.remaining(space, 1)],
                }
            }
            (
                MarchSelection::Quantity {
                    origin,
                    destination,
                    count,
                },
                ["march", "quantity", face, amount],
            ) => {
                let mut count = *count;
                count[face
                    .parse::<usize>()
                    .map_err(|_| "Invalid Guerrilla face.")?] =
                    amount.parse().map_err(|_| "Invalid Guerrilla quantity.")?;
                MarchSelection::Quantity {
                    origin: origin.clone(),
                    destination: destination.clone(),
                    count,
                }
            }
            (
                MarchSelection::Quantity {
                    origin,
                    destination,
                    count,
                },
                ["march", "group", _, _],
            ) => {
                march.groups.push(MovingGroup {
                    origin: origin.clone(),
                    destination: destination.clone(),
                    count: *count,
                });
                MarchSelection::Origin
            }
            (MarchSelection::Origin, ["march", "undo", index]) => {
                march
                    .groups
                    .remove(index.parse::<usize>().map_err(|_| "Invalid March group.")?);
                MarchSelection::Origin
            }
            (_, ["march", "cancel-selection"]) => MarchSelection::Origin,
            (MarchSelection::Origin, ["march", "finish"]) => return self.finish_march(march),
            _ => return Err("Unknown March choice.".into()),
        };
        self.march = Some(march);
        Ok(())
    }

    fn finish_march(&mut self, march: March) -> Result<(), String> {
        self.resources[march.faction.index()] -= self.march_cost(&march);
        // Take all groups from their origins before adding any arrivals. This
        // keeps the plan independent of the order the player selected the groups.
        for group in &march.groups {
            let origin = self
                .spaces
                .iter_mut()
                .find(|space| space.id == group.origin)
                .unwrap();
            for (face, amount) in FACES.into_iter().zip(group.count).filter(|(_, n)| *n > 0) {
                rally::adjust(
                    &mut origin.pieces,
                    march.faction,
                    Kind::Guerrilla,
                    face,
                    -i16::from(amount),
                )?;
            }
            origin.pieces.retain(|group| group.count > 0);
        }
        for group in &march.groups {
            let destination = self
                .spaces
                .iter_mut()
                .find(|space| space.id == group.destination)
                .unwrap();
            let flip = activates(destination, group.count);
            for (face, amount) in FACES.into_iter().zip(group.count).filter(|(_, n)| *n > 0) {
                let face = if flip { State::Active } else { face };
                rally::adjust(
                    &mut destination.pieces,
                    march.faction,
                    Kind::Guerrilla,
                    face,
                    i16::from(amount),
                )?;
            }
        }
        self.sequence.record(
            march.faction,
            self.sequence.operation_without_activity(Operation::March),
        );
        if march.faction == Faction::M26 {
            self.m26_action_ended = true;
            self.effect = true;
        }
        self.transfer = None;
        Ok(())
    }
}
