//! 26July's Infiltrate with paid Rally or March (R 4.1, 4.3.1).
use super::*;

pub(super) const OPEN: &str = "infiltrate";
pub(super) const CANCEL: &str = "infiltrate:cancel";
const RULE: &str = "R 4.1, 4.3.1";

fn cube_name(cube: Kind) -> &'static str {
    match cube {
        Kind::Police => "Police cube",
        Kind::Troops => "Troop",
        _ => unreachable!("Infiltrate targets Government cubes"),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Infiltrate {
    Selecting,
    Used(Infiltrated),
}

/// What a committed Infiltrate did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Infiltrated {
    pub(super) space: String,
    /// The Government cube that returned to Available Forces.
    pub(super) cube: Kind,
    /// Whether an Available 26July Guerrilla took its place, Underground.
    pub(super) replaced: bool,
}

#[cfg(feature = "tabletop")]
impl Infiltrated {
    /// Infiltrate as a DONE item, `space` being where it acted: "Infiltrate in Santiago de Cuba
    /// · replaced 1 Police cube with 1 Guerrilla" (R 4.3.1).
    pub(super) fn done(&self, space: &Space) -> ResultItem {
        let cube = cube_name(self.cube);
        let did = if self.replaced {
            format!("replaced 1 {cube} with 1 Guerrilla")
        } else {
            format!("removed 1 {cube}")
        };
        ResultItem::new(format!("Infiltrate in {} · {did}", space.name))
    }
}

impl Game {
    pub(crate) fn selecting_infiltrate(&self) -> bool {
        self.operations.infiltrate() == Some(&Infiltrate::Selecting)
    }

    pub(super) fn infiltrated(&self) -> bool {
        matches!(self.operations.infiltrate(), Some(Infiltrate::Used(_)))
    }

    fn infiltrate_cube(&self, space: &Space) -> Result<Kind, &'static str> {
        if space.support > 0 {
            return Err("Support blocks Infiltrate.");
        }
        if !self.spaces.iter().any(|near| {
            (near.id == space.id || march::adjacent(&near.id, &space.id))
                && near.pieces.iter().any(|piece| {
                    piece.piece() == (Faction::M26, Kind::Guerrilla, State::Underground)
                        && piece.count > 0
                })
        }) {
            // Short enough for the space tag's one-line reason row (#548's retrospective);
            // "nearby" is the space or one adjacent to it (R 4.3.1).
            return Err("No Underground 26July nearby");
        }
        let cube = [Kind::Police, Kind::Troops]
            .into_iter()
            .find(|kind| total(&space.pieces, Faction::Government, *kind) > 0)
            .ok_or("No Government cube to remove or replace.")?;
        let count = usize::from(total(&space.pieces, Faction::Government, cube));
        let holders = space
            .cash
            .iter()
            .filter(|holder| holder.faction == Faction::Government && holder.kind == cube)
            .count();
        if count == holders {
            // This needs the Cash owner's decision (R 4.5.2) before 26July commandeers (#804).
            return Err(cash::CASH_BLOCKS);
        }
        Ok(cube)
    }

    pub(super) fn infiltrate_reason(&self, space: &Space) -> String {
        match self.infiltrate_cube(space) {
            Ok(cube) => format!("Infiltrate · {} first", cube_name(cube)),
            Err(reason) => reason.to_owned(),
        }
    }

    pub(super) fn may_use_infiltrate(&self) -> bool {
        self.is_turned_card() && self.operations.infiltrate().is_none()
    }

    pub(super) fn infiltrate_offer(&self, accompanying_space_possible: bool) -> Option<Choice> {
        if !self.may_use_infiltrate() {
            return None;
        }
        let cubes = || self.spaces.iter().map(|space| self.infiltrate_cube(space));
        if !cubes().any(|cube| cube.is_ok()) {
            return cubes().any(|cube| cube == Err(cash::CASH_BLOCKS)).then(|| {
                self.offer(
                    OPEN,
                    "Infiltrate",
                    false,
                    "R 4.3.1, 4.5.2",
                    "Every cube that Infiltrate could take holds Cash, and this build does not commandeer Cash yet.",
                )
                .refused_as(Refusal::NotBuilt)
            });
        }
        let mut choice = self.offer(
            OPEN,
            "Infiltrate",
            accompanying_space_possible,
            RULE,
            if accompanying_space_possible {
                "Choose one space on the map. Remove Police first, otherwise Troops, or replace that cube with an Available 26July Guerrilla."
            } else {
                "Keep an affordable accompanying Operation space before committing Infiltrate."
            },
        )
        .refused_as(Refusal::Rules);
        if !accompanying_space_possible && self.balance_after_transfers(Faction::M26) > 0 {
            choice.needs_transfer();
        }
        Some(choice)
    }

    pub(super) fn infiltrate_choices(&self) -> Vec<Choice> {
        let mut choices = Vec::new();
        let available = total(&self.available, Faction::M26, Kind::Guerrilla) > 0;
        for space in &self.spaces {
            let Ok(cube) = self.infiltrate_cube(space) else {
                continue;
            };
            let cube = cube_name(cube);
            choices.push(
                self.offer(
                    &format!("infiltrate:{}:remove", space.id),
                    format!("Remove one {cube}"),
                    true,
                    RULE,
                    "Return the Government cube to Available Forces.",
                )
                .at(&space.id, true),
            );
            choices.push(
                self.offer(
                    &format!("infiltrate:{}:replace", space.id),
                    format!("Replace one {cube} with a Guerrilla"),
                    available,
                    RULE,
                    if available {
                        "Return the cube and place one Available Underground 26July Guerrilla here."
                    } else {
                        "No 26July Guerrilla is Available."
                    },
                )
                .at(&space.id, true),
            );
        }
        choices.push(self.offer(
            CANCEL,
            "Back to Operation",
            true,
            RULE,
            "Return to the Operation.",
        ));
        choices
    }

    pub(super) fn apply_infiltrate(&mut self, action: &str) -> Result<(), String> {
        let (target, procedure) = action
            .strip_prefix("infiltrate:")
            .and_then(|tail| tail.rsplit_once(':'))
            .filter(|(_, procedure)| matches!(*procedure, "remove" | "replace"))
            .ok_or("Unknown Infiltrate choice.")?;
        let index = self
            .spaces
            .iter()
            .position(|space| space.id == target)
            .ok_or("Unknown Infiltrate space.")?;
        let cube = self.infiltrate_cube(&self.spaces[index])?;
        let space = &mut self.spaces[index];
        rally::adjust(
            &mut space.pieces,
            Faction::Government,
            cube,
            State::Ordinary,
            -1,
        )?;
        rally::adjust(
            &mut self.available,
            Faction::Government,
            cube,
            State::Ordinary,
            1,
        )?;
        let replaced = procedure == "replace";
        if replaced {
            rally::adjust(
                &mut self.available,
                Faction::M26,
                Kind::Guerrilla,
                State::Underground,
                -1,
            )?;
            rally::adjust(
                &mut space.pieces,
                Faction::M26,
                Kind::Guerrilla,
                State::Underground,
                1,
            )?;
        }
        space.pieces.retain(|group| group.count > 0);
        let done = Infiltrated {
            space: target.to_owned(),
            cube,
            replaced,
        };
        self.operations
            .set_activity(Activity::Infiltrate(Infiltrate::Used(done)));
        self.operations.place_activity_after_its_steps();
        self.operations.mark_side_effect();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn economic_center_accepts_infiltrate_when_a_troop_and_adjacent_guerrilla_are_present() {
        // Construct this worked position from the opening inventories. Before
        // 26July acts on card 17, the played route cannot get a cube onto an EC.
        let mut game = Game::opening();
        let mut adjust = |id: &str, faction, kind, state, delta| {
            let space = game.spaces.iter_mut().find(|space| space.id == id).unwrap();
            rally::adjust(&mut space.pieces, faction, kind, state, delta).unwrap();
            space.pieces.retain(|group| group.count > 0);
        };
        let ec = "ec-las-villas-camaguey";
        adjust(
            "las-villas",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            -1,
        );
        adjust(ec, Faction::Government, Kind::Troops, State::Ordinary, 1);
        adjust(
            "oriente",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            -1,
        );
        adjust(
            "camaguey-province",
            Faction::M26,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        for action in ["march", OPEN, "infiltrate:ec-las-villas-camaguey:replace"] {
            game.apply(action).unwrap();
        }
        let seen = game.observe();
        let space = seen.spaces.iter().find(|space| space.id == ec).unwrap();
        assert_eq!(space.control(), None);
        assert_eq!(space.pieces, [group(Faction::M26, Kind::Guerrilla, 1)]);
    }
}
