//! Attack on Alberto Bayo. The prepared routes give 26July an enemy in
//! Santiago and Directorio an enemy in Havana. In both, cubes are the only
//! removable pieces: Havana starts with ten cubes protecting its Casino.
use super::*;

pub(super) const DIRECTORIO_ATTACK: &str = "directorio:attack";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AttackSite {
    Santiago,
    Havana,
}

impl AttackSite {
    pub fn id(self) -> &'static str {
        match self {
            Self::Santiago => "santiago",
            Self::Havana => "havana",
        }
    }

    pub fn faction(self) -> Faction {
        match self {
            Self::Santiago => Faction::M26,
            Self::Havana => Faction::Directorio,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Santiago => "Santiago",
            Self::Havana => "Havana",
        }
    }

    fn ambush_rule(self) -> &'static str {
        match self {
            Self::Santiago => "R 4.1, 4.3.2",
            Self::Havana => "R 4.1, 4.3.2, 4.4.2",
        }
    }
}

/// The paid space is unresolved until its faction commits to a roll or Ambush.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Attack {
    Selecting {
        site: AttackSite,
        removal_committed: bool,
    },
    Paid(AttackSite),
    Resolved {
        site: AttackSite,
        /// None for Ambush, which never consumes randomness.
        #[serde(deserialize_with = "Option::deserialize")]
        face: Option<u8>,
        strength: u8,
        revision: u64,
        remaining: u8,
    },
}

impl Attack {
    pub fn site(self) -> AttackSite {
        match self {
            Self::Selecting { site, .. } | Self::Paid(site) | Self::Resolved { site, .. } => site,
        }
    }

    pub fn selecting(self) -> bool {
        matches!(self, Self::Selecting { .. })
    }
    pub(super) fn open(site: AttackSite) -> Self {
        Self::Selecting {
            site,
            removal_committed: false,
        }
    }

    pub(super) fn committed(self) -> bool {
        !matches!(
            self,
            Self::Selecting {
                removal_committed: false,
                ..
            }
        )
    }
}

const RULE: &str = "R 3.3.3";
const PROTECTED_CASINO: &str = "Government Troops and Police protect Havana's open Casino.";

impl Game {
    pub(super) fn attack_limited(&self) -> bool {
        matches!(
            self.sequence.operation_without_activity(Operation::Attack),
            CardActionKind::LimitedOperation(_)
        )
    }

    pub(super) fn attack_back_choice(&self, attack: Attack) -> Choice {
        let mut back = self.offer(
            "back-to-choice",
            "Back to the action choice",
            true,
            "local policy",
            "Reconsider before the first Operation effect. A pending request is withdrawn and completed transfers stand.",
        );
        back.owner = attack.site().faction();
        back
    }

    pub(super) fn attack_space_reason(&self, site: AttackSite, space: &Space) -> String {
        let faction = site.faction();
        if total(&space.pieces, faction, Kind::Guerrilla) == 0 {
            return format!("No {} Guerrilla", faction.name());
        }
        if space.id != site.id()
            || !space
                .pieces
                .iter()
                .any(|g| g.faction != faction && g.count > 0)
        {
            return "No enemy piece".into();
        }
        if self.resources[faction.index()] == 0 {
            "Attack costs 1 Resource".into()
        } else {
            "Attack · 1 Resource".into()
        }
    }

    pub(super) fn attack_choices(&self, attack: Attack) -> Vec<Choice> {
        let site = attack.site();
        let faction = site.faction();
        let space = self.space_named(site.id());
        let mut choices = Vec::new();
        let protected_casino = site == AttackSite::Havana
            && total(&space.pieces, Faction::Government, Kind::Troops)
                + total(&space.pieces, Faction::Government, Kind::Police)
                > 0
            && space.pieces.iter().any(|g| {
                g.piece() == (Faction::Syndicate, Kind::Casino, State::Open) && g.count > 0
            });
        match attack {
            Attack::Selecting { .. } => {
                let guerrilla = total(&space.pieces, faction, Kind::Guerrilla) > 0;
                let enemy = space
                    .pieces
                    .iter()
                    .any(|g| g.faction != faction && g.count > 0);
                let funded = self.resources[faction.index()] > 0;
                let reason = if !guerrilla || !enemy {
                    format!(
                        "Attack requires a {} Guerrilla and an enemy piece in this space.",
                        faction.name()
                    )
                } else if !funded {
                    "Request 1 Resource during execution to pay for this space.".into()
                } else if self.attack_limited() {
                    format!(
                        "Pay 1 Resource. Choose {} as the one space for Limited Attack, with no Special Activity (R 2.3.5).",
                        site.name()
                    )
                } else {
                    format!(
                        "Pay 1 Resource. Choose ordinary Attack or Ambush before resolving {}.",
                        site.name()
                    )
                };
                let mut pay = self
                    .offer(
                        &format!("attack:{}", site.id()),
                        format!("Attack · {}", site.name()),
                        guerrilla && enemy && funded,
                        RULE,
                        reason,
                    )
                    .at(site.id(), true);
                if guerrilla && enemy && !funded && self.balance_after_transfers(faction) > 0 {
                    pay.remedies.push("Request a Resource transfer".into());
                }
                choices.push(pay);
                if !attack.committed() {
                    choices.push(self.attack_back_choice(attack));
                }
            }
            Attack::Paid(_) => {
                let strength = total(&space.pieces, faction, Kind::Guerrilla);
                let mut outcome = if strength == 0 {
                    "No attackers remain. Every roll fails. A 1 still places an Available Guerrilla.".to_owned()
                } else {
                    format!(
                        "Activate every {} Guerrilla. A roll of {strength} or less removes two eligible Government cubes. After removals, a 1 places an Available Guerrilla.",
                        faction.name()
                    )
                };
                if protected_casino {
                    outcome.push(' ');
                    outcome.push_str(PROTECTED_CASINO);
                }
                choices.push(self.offer("attack:roll", "Roll for Attack", true, RULE, outcome));
                if !self.attack_limited()
                    && space.pieces.iter().any(|g| {
                        g.piece() == (faction, Kind::Guerrilla, State::Underground) && g.count > 0
                    })
                {
                    let mut outcome = "Activate one Underground Guerrilla. Succeed without rolling, remove two eligible Government cubes, then place one Available Guerrilla.".to_owned();
                    if protected_casino {
                        outcome.push(' ');
                        outcome.push_str(PROTECTED_CASINO);
                    }
                    choices.push(self.offer(
                        "attack:ambush",
                        "Ambush",
                        true,
                        site.ambush_rule(),
                        outcome,
                    ));
                }
            }
            Attack::Resolved { remaining, .. } => {
                if remaining > 0 {
                    let mut reason = "Return this Government cube to Available Forces. Targeting Government requires removing two cubes if possible.".to_owned();
                    if protected_casino {
                        reason.push(' ');
                        reason.push_str(PROTECTED_CASINO);
                    }
                    for (kind, id, label) in [
                        (Kind::Troops, "attack:troop", "Remove one Troop"),
                        (Kind::Police, "attack:police", "Remove one Police"),
                    ] {
                        if total(&space.pieces, Faction::Government, kind) > 0 {
                            choices.push(self.offer(id, label, true, RULE, reason.clone()));
                        }
                    }
                }
                let mut finish = self.offer(
                    "attack:finish",
                    "Finish Attack",
                    remaining == 0,
                    "R 1.4.1, 3.1, 3.3.3",
                    match remaining {
                        2 => format!(
                            "Remove two Government cubes in {} before finishing Attack.",
                            site.name()
                        ),
                        1 => format!(
                            "Remove one more Government cube in {} before finishing Attack.",
                            site.name()
                        ),
                        _ if site == AttackSite::Santiago => {
                            "Finish removals and give Directorio its earned choice.".into()
                        }
                        _ if self.sequence.first_non_pass().is_none() => {
                            "Finish Attack and give Government its earned choice.".into()
                        }
                        _ => "Finish Attack and settle Alberto Bayo.".into(),
                    },
                );
                if remaining > 0 {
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
        let attack = self.attack.ok_or("Attack is not open.")?;
        let site = attack.site();
        let faction = site.faction();
        match (attack, action) {
            (Attack::Selecting { .. }, target)
                if target.strip_prefix("attack:") == Some(site.id()) =>
            {
                self.resources[faction.index()] -= 1;
                self.effect |= faction == Faction::M26;
                self.attack = Some(Attack::Paid(site));
            }
            (Attack::Paid(_), "attack:roll" | "attack:ambush") => {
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
                    .find(|space| space.id == site.id())
                    .expect("prepared Attack space");
                let strength = total(&space.pieces, faction, Kind::Guerrilla);
                let underground = space
                    .pieces
                    .iter_mut()
                    .find(|g| g.piece() == (faction, Kind::Guerrilla, State::Underground));
                if let Some(group) = underground {
                    let activated = if face.is_some() { group.count } else { 1 };
                    group.count -= activated;
                    rally::adjust(
                        &mut space.pieces,
                        faction,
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
                    site,
                    face,
                    strength,
                    revision,
                    remaining,
                });
                if remaining == 0 {
                    self.place_attack_goods(site, face)?;
                }
            }
            (
                Attack::Resolved {
                    face,
                    remaining: 1..,
                    ..
                },
                "attack:troop" | "attack:police",
            ) => {
                let kind = if action == "attack:troop" {
                    "troops"
                } else {
                    "police"
                };
                self.return_own_pieces(Faction::Government, &format!("{}:{kind}:1", site.id()))?;
                if let Some(Attack::Resolved { remaining, .. }) = &mut self.attack {
                    *remaining -= 1;
                    if *remaining == 0 {
                        self.place_attack_goods(site, face)?;
                    }
                }
            }
            (
                Attack::Resolved {
                    face, remaining: 0, ..
                },
                "attack:finish",
            ) => {
                let kind = if face.is_none() {
                    CardActionKind::OperationWithSpecialActivity {
                        operation: Operation::Attack,
                        special_activity: Some(SpecialActivity::Ambush),
                    }
                } else {
                    self.sequence.operation_without_activity(Operation::Attack)
                };
                self.sequence.record(faction, kind);
                self.attack = None;
                if faction == Faction::M26 {
                    self.m26_action_ended = true;
                }
                self.transfer = None;
            }
            _ => return Err("Unknown Attack choice.".into()),
        }
        Ok(())
    }

    fn place_attack_goods(&mut self, site: AttackSite, face: Option<u8>) -> Result<(), String> {
        if face.is_some_and(|die| die != 1) {
            return Ok(());
        }
        let faction = site.faction();
        let supply = self
            .available
            .iter_mut()
            .find(|g| g.faction == faction && g.kind == Kind::Guerrilla)
            .expect("Attacker's Guerrilla supply");
        if supply.count > 0 {
            supply.count -= 1;
            let city = self
                .spaces
                .iter_mut()
                .find(|space| space.id == site.id())
                .expect("prepared Attack space");
            rally::adjust(
                &mut city.pieces,
                faction,
                Kind::Guerrilla,
                State::Underground,
                1,
            )?;
        }
        Ok(())
    }
}
