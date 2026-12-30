//! 26July's Infiltrate with paid Rally or March (R 4.1, 4.3.1).
use super::*;

pub(super) const OPEN: &str = "infiltrate";

/// Whether `action` is an Infiltrate that replaces a cube with an Available Guerrilla
/// (`infiltrate:<space>:replace`).
pub(super) fn replaces(action: &str) -> bool {
    action.starts_with("infiltrate:") && action.ends_with(":replace")
}
pub(super) const CANCEL: &str = "infiltrate:cancel";
pub(super) const RULE: &str = "R 4.1, 4.3.1";
const REMOVE: &str = "remove";
const REPLACE: &str = "replace";
/// What Infiltrate may do with the cube (R 4.3.1), as its choices name it.
const PROCEDURES: [&str; 2] = [REMOVE, REPLACE];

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
        let line = PieceLine::new(&space.name, [Shown::cubes(self.cube, 1)]);
        let (did, line) = if self.replaced {
            let [placed, _] = Shown::guerrillas(Faction::M26, [1, 0]);
            (
                format!("replaced 1 {cube} with 1 Guerrilla"),
                line.into_pieces([placed]),
            )
        } else {
            (format!("removed 1 {cube}"), line.say("removed"))
        };
        ResultItem::new(format!("Infiltrate in {} · {did}", space.name))
            .drawn(line.say("Infiltrate"))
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
        let open = |procedure| self.unpayable_space_after(space, procedure).is_none();
        match self.infiltrate_cube(space) {
            Ok(_) if !PROCEDURES.into_iter().any(open) => "No affordable March after it".into(),
            Ok(cube) => format!("Infiltrate · {} first", cube_name(cube)),
            Err(reason) => reason.to_owned(),
        }
    }

    pub(super) fn may_use_infiltrate(&self) -> bool {
        self.operations.infiltrate().is_none()
    }

    /// What the open Rally or March still has to pay for its cheapest first space once
    /// Infiltrate has acted in `space` by `procedure`: 0 where it has executed one. Before a
    /// March's first move it is `None` where no Guerrilla could March after the choice, or none
    /// is Available for it to place.
    fn first_space_cost_after(&self, space: &Space, procedure: &str) -> Option<u8> {
        if self.operations.rally().is_some() {
            return Some(if self.rally_payment_owed() {
                paid_rally::COST
            } else {
                0
            });
        }
        if self.operations.march().is_some_and(march::March::has_moved) {
            return Some(0);
        }
        let mut after = self.clone();
        let action = format!("infiltrate:{}:{procedure}", space.id);
        after.apply_infiltrate(&action).ok()?;
        after.march_minimum_cost(Faction::M26, None)
    }

    /// What the Operation's cheapest first space would cost where an Infiltrate would leave it
    /// none that 26July can pay for, though a Special Activity needs that Operation "in at least
    /// 1 space" (R 4.1). A March that only Cash holds back is `Game::blocked_by_cash`'s to refuse.
    fn unpayable_space_after(&self, space: &Space, procedure: &str) -> Option<u8> {
        let balance = self.resources[Faction::M26.index()];
        self.first_space_cost_after(space, procedure)
            .filter(|&cost| cost > balance)
    }

    /// The Infiltrate offer inside 26July's Rally or March. A Limited Operation takes no Special
    /// Activity (R 2.3.5), so there the offer states its refusal, as Subvert's does.
    pub(super) fn infiltrate_offer(&self) -> Option<Choice> {
        if !self.may_use_infiltrate() {
            return None;
        }
        if self.operations.limited() {
            return Some(
                self.offer(
                    OPEN,
                    "Infiltrate",
                    false,
                    "R 2.3.5, 4.1, 4.3.1",
                    "A Limited Operation takes no Special Activity.",
                )
                .refused_as(Refusal::Rules),
            );
        }
        let cubes = || self.spaces.iter().map(|space| self.infiltrate_cube(space));
        if !cubes().any(|cube| cube.is_ok()) {
            return cubes().any(|cube| cube == Err(cash::CASH_BLOCKS)).then(|| {
                self.offer(
                    OPEN,
                    "Infiltrate",
                    false,
                    "R 4.3.1, 4.5.2",
                    Said::words("Every cube that Infiltrate could take holds Cash, and this build does not commandeer Cash yet.")
                        .gist(Gist::CashBlocks),
                )
                .refused_as(Refusal::CashBlocked)
            });
        }
        let balance = self.resources[Faction::M26.index()];
        let leaves_a_space = |game: &Self| {
            game.spaces.iter().any(|space| {
                game.infiltrate_cube(space).is_ok()
                    && PROCEDURES.into_iter().any(|procedure| {
                        game.first_space_cost_after(space, procedure)
                            .is_some_and(|cost| cost <= balance)
                    })
            })
        };
        let possible = leaves_a_space(self);
        // The March into an economic center, which is free (R 3.3.2), may need a Guerrilla that
        // holds Cash, or the cube of a space from which one could go.
        let held = !possible
            && self
                .without_cash(|_| true)
                .is_some_and(|g| leaves_a_space(&g));
        let mut choice = self.offer(
            OPEN,
            "Infiltrate",
            possible,
            RULE,
            if possible {
                Said::words("Choose one space on the map. Remove Police first, otherwise Troops, or replace that cube with an Available 26July Guerrilla.")
            } else if held {
                Said::words("Keep an affordable accompanying Operation space before committing Infiltrate.")
                    .then("Only with a piece that holds Cash could Infiltrate leave one, and this build neither commandeers Cash nor Marches with it yet (R 3.3.2, 4.3.1, 4.5.2).")
                    .gist(Gist::CashBlocks)
            } else {
                Said::words("Keep an affordable accompanying Operation space before committing Infiltrate.")
            },
        )
        .refused_as(Refusal::Rules);
        if !possible && self.balance_after_transfers(Faction::M26) > 0 {
            choice.needs_transfer();
        }
        Some(choice)
    }

    pub(super) fn infiltrate_choices(&self) -> Vec<Choice> {
        let mut choices = Vec::new();
        let available = total(&self.available, Faction::M26, Kind::Guerrilla) > 0;
        let reach = self.balance_after_transfers(Faction::M26);
        let without = self.without_cash(|_| true);
        for space in &self.spaces {
            let Ok(cube) = self.infiltrate_cube(space) else {
                continue;
            };
            let cube = cube_name(cube);
            for procedure in PROCEDURES {
                let (label, effect) = if procedure == REMOVE {
                    (
                        format!("Remove one {cube}"),
                        "Return the Government cube to Available Forces.",
                    )
                } else {
                    (
                        format!("Replace one {cube} with a Guerrilla"),
                        "Return the cube and place one Available Underground 26July Guerrilla here.",
                    )
                };
                let unpayable = self.unpayable_space_after(space, procedure);
                let leaves_one = |game: &Self| {
                    let space = game.space_named(&space.id);
                    game.unpayable_space_after(space, procedure).is_none()
                };
                let said = if procedure == REPLACE && !available {
                    Said::words("No 26July Guerrilla is Available.")
                } else if unpayable.is_none() {
                    Said::words(effect)
                } else if without.as_ref().is_some_and(leaves_one) {
                    Said::words("It would leave no March that 26July can pay for: the Guerrilla that could March for nothing holds Cash, and this build does not March with Cash yet (R 3.3.2, 4.5.2).")
                        .gist(Gist::CashBlocks)
                } else {
                    Said::words(
                        "It would leave no March that 26July can pay for, and Infiltrate accompanies a March in at least 1 space.",
                    )
                };
                let mut choice = self
                    .offer(
                        &format!("infiltrate:{}:{procedure}", space.id),
                        label,
                        unpayable.is_none() && (procedure == REMOVE || available),
                        RULE,
                        said,
                    )
                    .refused_as(Refusal::Rules)
                    .at(&space.id, true);
                if unpayable.is_some_and(|cost| cost <= reach) {
                    choice = choice.after_step("Go back and request a Resource transfer");
                }
                choices.push(choice);
            }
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
            .filter(|(_, procedure)| PROCEDURES.contains(procedure))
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
        let replaced = procedure == REPLACE;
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
