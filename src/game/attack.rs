//! 26July's opening Attack on Alberto Bayo. Santiago is the only space in
//! the prepared position with both a 26July Guerrilla and an enemy piece.
use super::*;

/// The paid space is unresolved until 26July commits to the ordinary roll or Ambush.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Attack {
    Selecting,
    Paid,
    Resolved {
        /// None for Ambush, which never consumes randomness.
        #[serde(deserialize_with = "Option::deserialize")]
        face: Option<u8>,
        strength: u8,
        revision: u64,
        remaining: u8,
    },
}

const RULE: &str = "R 3.3.3";
const AMBUSH: &str = "R 4.1, 4.3.2";
const CITY: &str = "santiago";

impl Game {
    pub(super) fn attack_back_choice(&self) -> Choice {
        let mut back = self.offer(
            "back-to-choice",
            "Back to the action choice",
            true,
            "local policy",
            "Reconsider before the first Operation effect. A pending request is withdrawn and completed transfers stand.",
        );
        back.owner = Faction::M26;
        back
    }

    pub(super) fn attack_choices(&self, attack: Attack) -> Vec<Choice> {
        let space = self.space_named(CITY);
        let mut choices = Vec::new();
        match attack {
            Attack::Selecting => {
                let guerrilla = total(&space.pieces, Faction::M26, Kind::Guerrilla) > 0;
                let enemy = space
                    .pieces
                    .iter()
                    .any(|g| g.faction != Faction::M26 && g.count > 0);
                let funded = self.resources[Faction::M26.index()] > 0;
                let reason = if !guerrilla || !enemy {
                    "Attack requires a 26July Guerrilla and an enemy piece in this space."
                } else if !funded {
                    "Request 1 Resource during execution to pay for this space."
                } else {
                    "Pay 1 Resource. Choose ordinary Attack or Ambush before resolving Santiago."
                };
                let mut pay = self
                    .offer(
                        "attack:santiago",
                        "Attack · Santiago",
                        guerrilla && enemy && funded,
                        RULE,
                        reason,
                    )
                    .at(CITY, true);
                if guerrilla && enemy && !funded && self.balance_after_transfers(Faction::M26) > 0 {
                    pay.remedies.push("Request a Resource transfer".into());
                }
                choices.push(pay);
                if !self.effect {
                    choices.push(self.attack_back_choice());
                }
            }
            Attack::Paid => {
                let strength = total(&space.pieces, Faction::M26, Kind::Guerrilla);
                let outcome = if strength == 0 {
                    "No attackers remain. Every roll fails. A 1 still places an Available Guerrilla.".to_owned()
                } else {
                    format!(
                        "Activate every 26July Guerrilla. A roll of {strength} or less removes two eligible Government cubes. After removals, a 1 places an Available Guerrilla."
                    )
                };
                choices.push(self.offer("attack:roll", "Roll for Attack", true, RULE, outcome));
                if space.pieces.iter().any(|g| {
                    g.piece() == (Faction::M26, Kind::Guerrilla, State::Underground) && g.count > 0
                }) {
                    choices.push(self.offer("attack:ambush", "Ambush", true, AMBUSH,
                        "Activate one Underground Guerrilla. Succeed without rolling, remove two eligible Government cubes, then place one Available Guerrilla."));
                }
            }
            Attack::Resolved { remaining, .. } => {
                if remaining > 0 {
                    for (kind, id, label) in [
                        (Kind::Troops, "attack:troop", "Remove one Troop"),
                        (Kind::Police, "attack:police", "Remove one Police"),
                    ] {
                        if total(&space.pieces, Faction::Government, kind) > 0 {
                            choices.push(self.offer(id, label, true, RULE,
                                "Return this Government cube to Available Forces. Targeting Government requires removing two cubes if possible."));
                        }
                    }
                }
                let removals_due = remaining > 0;
                let mut finish = self.offer(
                    "attack:finish",
                    "Finish Attack",
                    !removals_due,
                    "R 1.4.1, 3.1, 3.3.3",
                    match remaining {
                        2 => "Remove two Government cubes in Santiago before finishing Attack.",
                        1 => "Remove one more Government cube in Santiago before finishing Attack.",
                        _ => "Finish removals and give Directorio its earned choice.",
                    },
                );
                if removals_due {
                    finish
                        .remedies
                        .push("Remove the remaining Government cubes".into());
                }
                choices.push(finish);
            }
        }
        choices
    }

    pub(super) fn apply_attack(&mut self, action: &str, revision: u64) -> Result<(), String> {
        match (self.attack, action) {
            (Some(Attack::Selecting), "attack:santiago") => {
                self.resources[Faction::M26.index()] -= 1;
                self.effect = true;
                self.attack = Some(Attack::Paid);
            }
            (Some(Attack::Paid), "attack:roll" | "attack:ambush") => {
                let face = if action == "attack:roll" {
                    let mut random = SeededRandom::new(self.random);
                    let die = (random.index(6) + 1) as u8;
                    self.random = random.state();
                    Some(die)
                } else {
                    None
                };
                let space = self
                    .spaces
                    .iter_mut()
                    .find(|space| space.id == CITY)
                    .expect("prepared Santiago");
                let strength = total(&space.pieces, Faction::M26, Kind::Guerrilla);
                let underground = space
                    .pieces
                    .iter_mut()
                    .find(|g| g.piece() == (Faction::M26, Kind::Guerrilla, State::Underground));
                if let Some(group) = underground {
                    let activated = if face.is_some() { group.count } else { 1 };
                    group.count -= activated;
                    rally::adjust(
                        &mut space.pieces,
                        Faction::M26,
                        Kind::Guerrilla,
                        State::Active,
                        i16::from(activated),
                    )?;
                }
                space.pieces.retain(|p| p.count > 0);
                let remaining = if face.is_none_or(|die| die <= strength) {
                    (total(&space.pieces, Faction::Government, Kind::Troops)
                        + total(&space.pieces, Faction::Government, Kind::Police))
                    .min(2)
                } else {
                    0
                };
                self.attack = Some(Attack::Resolved {
                    face,
                    strength,
                    revision,
                    remaining,
                });
                if remaining == 0 {
                    self.place_attack_goods(face)?;
                }
            }
            (
                Some(Attack::Resolved {
                    face,
                    remaining: 1..,
                    ..
                }),
                "attack:troop" | "attack:police",
            ) => {
                let selection = if action == "attack:troop" {
                    "santiago:troops:1"
                } else {
                    "santiago:police:1"
                };
                self.return_own_pieces(Faction::Government, selection)?;
                if let Some(Attack::Resolved { remaining, .. }) = &mut self.attack {
                    *remaining -= 1;
                    if *remaining == 0 {
                        self.place_attack_goods(face)?;
                    }
                }
            }
            (Some(Attack::Resolved { face, .. }), "attack:finish") => {
                self.sequence.record(
                    Faction::M26,
                    if face.is_none() {
                        CardActionKind::OperationWithSpecialActivity {
                            operation: Operation::Attack,
                            special_activity: Some(SpecialActivity::Ambush),
                        }
                    } else {
                        CardActionKind::OperationOnly(Operation::Attack)
                    },
                );
                self.attack = None;
                self.m26_action_ended = true;
                self.transfer = None;
            }
            _ => return Err("Unknown Attack choice.".into()),
        }
        Ok(())
    }

    fn place_attack_goods(&mut self, face: Option<u8>) -> Result<(), String> {
        if face.is_some_and(|die| die != 1) {
            return Ok(());
        }
        let supply = self
            .available
            .iter_mut()
            .find(|g| g.faction == Faction::M26 && g.kind == Kind::Guerrilla)
            .expect("26July Guerrilla supply");
        if supply.count > 0 {
            supply.count -= 1;
            let city = self
                .spaces
                .iter_mut()
                .find(|space| space.id == CITY)
                .expect("prepared Santiago");
            rally::adjust(
                &mut city.pieces,
                Faction::M26,
                Kind::Guerrilla,
                State::Underground,
                1,
            )?;
        }
        Ok(())
    }
}
