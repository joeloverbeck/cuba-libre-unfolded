//! Attack in the positions playable on Alberto Bayo. Santiago starts with
//! Government cubes. Havana's cubes protect its Casino. A prior 26July Rally
//! can also place an enemy Guerrilla in Camagüey Province for a Limited Attack.
use super::*;

pub(super) const DIRECTORIO_ATTACK: &str = "directorio:attack";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AttackSite {
    Santiago,
    Havana,
    CamagueyProvince,
}

impl AttackSite {
    const ALL: [Self; 3] = [Self::Santiago, Self::Havana, Self::CamagueyProvince];

    pub fn id(self) -> &'static str {
        match self {
            Self::Santiago => "santiago",
            Self::Havana => "havana",
            Self::CamagueyProvince => "camaguey-province",
        }
    }

    pub fn faction(self) -> Faction {
        match self {
            Self::Santiago => Faction::M26,
            Self::Havana | Self::CamagueyProvince => Faction::Directorio,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Santiago => "Santiago",
            Self::Havana => "Havana",
            Self::CamagueyProvince => "Camagüey Province",
        }
    }

    fn ambush_rule(self) -> &'static str {
        match self {
            Self::Santiago => "R 4.1, 4.3.2",
            Self::Havana | Self::CamagueyProvince => "R 4.1, 4.3.2, 4.4.2",
        }
    }

    fn targets(self) -> &'static [AttackTarget] {
        match self {
            Self::CamagueyProvince => &[AttackTarget {
                action: "attack:guerrilla",
                label: "Remove the 26July Guerrilla",
                faction: Faction::M26,
                kind: Kind::Guerrilla,
                state: State::Underground,
            }],
            Self::Santiago | Self::Havana => &[
                AttackTarget {
                    action: "attack:troop",
                    label: "Remove one Troop",
                    faction: Faction::Government,
                    kind: Kind::Troops,
                    state: State::Ordinary,
                },
                AttackTarget {
                    action: "attack:police",
                    label: "Remove one Police",
                    faction: Faction::Government,
                    kind: Kind::Police,
                    state: State::Ordinary,
                },
            ],
        }
    }

    pub(crate) fn target_summary(self) -> &'static str {
        match self {
            Self::CamagueyProvince => "the 26July Guerrilla",
            Self::Santiago | Self::Havana => "eligible Government cubes",
        }
    }
}

struct AttackTarget {
    action: &'static str,
    label: &'static str,
    faction: Faction,
    kind: Kind,
    state: State,
}

impl AttackTarget {
    fn count(&self, space: &Space) -> u8 {
        space
            .pieces
            .iter()
            .filter(|group| group.piece() == (self.faction, self.kind, self.state))
            .map(|group| group.count)
            .sum()
    }

    /// Whether one of them can be removed without taking Cash from the piece that holds it.
    fn removable(&self, space: &Space) -> bool {
        let piece = (self.faction, self.kind, self.state);
        let holders = space.cash.iter().filter(|held| held.piece() == piece);
        usize::from(self.count(space)) > holders.count()
    }
}

/// The paid space is unresolved until its faction commits to a roll or Ambush.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Attack {
    Selecting {
        faction: Faction,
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
    pub fn site(self) -> Option<AttackSite> {
        match self {
            Self::Selecting { .. } => None,
            Self::Paid(site) | Self::Resolved { site, .. } => Some(site),
        }
    }

    pub fn faction(self) -> Faction {
        match self {
            Self::Selecting { faction, .. } => faction,
            Self::Paid(site) | Self::Resolved { site, .. } => site.faction(),
        }
    }

    pub fn selecting(self) -> bool {
        matches!(self, Self::Selecting { .. })
    }

    pub(super) fn open(faction: Faction) -> Self {
        Self::Selecting {
            faction,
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
        back.owner = attack.faction();
        back
    }

    pub(super) fn attack_sites(&self, faction: Faction) -> impl Iterator<Item = AttackSite> + '_ {
        AttackSite::ALL.into_iter().filter(move |site| {
            let space = self.space_named(site.id());
            site.faction() == faction
                && total(&space.pieces, faction, Kind::Guerrilla) > 0
                && space
                    .pieces
                    .iter()
                    .any(|g| g.faction != faction && g.count > 0)
        })
    }

    pub(super) fn attack_space_reason(&self, faction: Faction, space: &Space) -> String {
        if total(&space.pieces, faction, Kind::Guerrilla) == 0 {
            return format!("No {} Guerrilla", faction.name());
        }
        if !self.attack_sites(faction).any(|site| site.id() == space.id) {
            return "No enemy piece".into();
        }
        if self.resources[faction.index()] == 0 {
            "Attack costs 1 Resource".into()
        } else {
            "Attack · 1 Resource".into()
        }
    }

    pub(super) fn attack_choices(&self, attack: Attack) -> Vec<Choice> {
        let faction = attack.faction();
        let mut choices = Vec::new();
        let Some(site) = attack.site() else {
            let funded = self.resources[faction.index()] > 0;
            for site in self.attack_sites(faction) {
                let reason = if !funded {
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
                        funded,
                        RULE,
                        reason,
                    )
                    .at(site.id(), true);
                if !funded && self.balance_after_transfers(faction) > 0 {
                    pay.needs_transfer();
                }
                choices.push(pay);
            }
            if !attack.committed() {
                choices.push(self.attack_back_choice(attack));
            }
            return choices;
        };
        let space = self.space_named(site.id());
        let protected_casino = site == AttackSite::Havana
            && total(&space.pieces, Faction::Government, Kind::Troops)
                + total(&space.pieces, Faction::Government, Kind::Police)
                > 0
            && space.pieces.iter().any(|g| {
                g.piece() == (Faction::Syndicate, Kind::Casino, State::Open) && g.count > 0
            });
        match attack {
            Attack::Selecting { .. } => unreachable!("site selection returned above"),
            Attack::Paid(_) => {
                let strength = total(&space.pieces, faction, Kind::Guerrilla);
                let mut outcome = if strength == 0 {
                    "No attackers remain. Every roll fails. A 1 still places an Available Guerrilla.".to_owned()
                } else {
                    format!(
                        "Activate every {} Guerrilla. A roll of {strength} or less removes {}. After removals, a 1 places an Available Guerrilla.",
                        faction.name(),
                        if site == AttackSite::CamagueyProvince {
                            site.target_summary()
                        } else {
                            "two eligible Government cubes"
                        }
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
                    for target in site
                        .targets()
                        .iter()
                        .filter(|target| target.count(space) > 0)
                    {
                        let mut reason = if site == AttackSite::CamagueyProvince {
                            "Return the Underground 26July Guerrilla to Available Forces."
                                .to_owned()
                        } else {
                            "Return this Government cube to Available Forces. Targeting Government requires removing two cubes if possible.".to_owned()
                        };
                        if protected_casino {
                            reason.push(' ');
                            reason.push_str(PROTECTED_CASINO);
                        }
                        choices.push(self.offer(target.action, target.label, true, RULE, reason));
                    }
                }
                // The rules require the removal (R 1.4.1). Capturing Cash is not built yet
                // (#800), so under local policy holders alone do not keep the Attack open.
                let owed =
                    remaining > 0 && site.targets().iter().any(|target| target.removable(space));
                let mut finish = self.offer(
                    "attack:finish",
                    "Finish Attack",
                    !owed,
                    "R 1.4.1, 3.1, 3.3.3",
                    match remaining {
                        1.. if !owed => "Every piece left to remove holds Cash, and this build does not capture Cash yet (R 3.3.3, 4.5.2). Under local policy, the Attack may finish without them.".into(),
                        1 if site == AttackSite::CamagueyProvince => {
                            "Remove the 26July Guerrilla in Camagüey Province before finishing Attack.".into()
                        }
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
                if owed {
                    finish = finish.after_step(if site == AttackSite::CamagueyProvince {
                        "Remove the 26July Guerrilla"
                    } else {
                        "Remove the remaining Government cubes"
                    });
                }
                choices.push(finish);
            }
        }
        choices
    }

    pub(super) fn apply_attack(&mut self, action: &str, revision: u64) -> Result<(), String> {
        let attack = self.attack.ok_or("Attack is not open.")?;
        let faction = attack.faction();
        match (attack, action) {
            (Attack::Selecting { .. }, target) => {
                let site = self
                    .attack_sites(faction)
                    .find(|site| target.strip_prefix("attack:") == Some(site.id()))
                    .ok_or("Unknown Attack space.")?;
                self.resources[faction.index()] -= 1;
                self.effect |= faction == Faction::M26;
                self.attack = Some(Attack::Paid(site));
            }
            (Attack::Paid(site), "attack:roll" | "attack:ambush") => {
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
                    .iter()
                    .find(|g| g.piece() == (faction, Kind::Guerrilla, State::Underground))
                    .map_or(0, |group| group.count);
                // Attack Activates every Guerrilla there (R 3.3.3) and Ambush one (R 4.3.2).
                let activated = if face.is_some() {
                    underground
                } else {
                    underground.min(1)
                };
                for _ in 0..activated {
                    space.activate_one(faction)?;
                }
                let remaining = if face.is_none_or(|die| die <= strength) {
                    site.targets()
                        .iter()
                        .map(|target| target.count(space))
                        .sum::<u8>()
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
                    site,
                    face,
                    remaining,
                    ..
                },
                "attack:finish",
            ) => {
                if remaining > 0 {
                    self.place_attack_goods(site, face)?;
                }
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
            (
                Attack::Resolved {
                    site,
                    face,
                    remaining: 1..,
                    ..
                },
                action,
            ) => {
                let target = site
                    .targets()
                    .iter()
                    .find(|target| target.action == action)
                    .ok_or("Unknown Attack target.")?;
                let group = removal_group(target.kind, target.state);
                self.return_own_pieces(target.faction, &format!("{}:{group}:1", site.id()))?;
                if let Some(Attack::Resolved { remaining, .. }) = &mut self.attack {
                    *remaining -= 1;
                    if *remaining == 0 {
                        self.place_attack_goods(site, face)?;
                    }
                }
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
