//! The shaded Event of The Twelve (card 20): "From the space with the most
//! Guerrillas, remove half its Guerrillas, rounded up." 26July executes it as 1st
//! Eligible (R 2.3.4, 5.2) and so selects the space among those tied for the most and
//! which Guerrillas return (R 5.1). Every faction's Guerrillas count, Active and
//! Underground alike, its own included, and each returned piece goes to its owner's
//! Available Forces (R 1.4.1).
//!
//! Each legal mix is its own checked choice, `the-twelve:remove:<space>:<mix>`, whose
//! preview the authority computes. A mix names each faction/face group it returns,
//! such as `directorio-underground-1,syndicate-underground-1`.
use super::*;

pub(super) const REMOVE: &str = "the-twelve:remove:";
/// The executing faction: 26July is 1st Eligible on card 20.
pub(super) const EXECUTOR: Faction = CARD_20_ORDER[0];

/// The shaded Event once 26July selects it. Until a mix is committed it is open, and
/// 26July owns the decision; afterwards it records what returned.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TheTwelve {
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) removal: Option<TwelveRemoval>,
}

impl TheTwelve {
    pub fn removal(&self) -> Option<&TwelveRemoval> {
        self.removal.as_ref()
    }
}

/// The committed return: the space and each faction/face group that left it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TwelveRemoval {
    pub space: String,
    pub pieces: Vec<Group>,
}

/// One space tied for the most Guerrillas, as the rules authority states it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TwelveTarget {
    pub space: String,
    /// Every Guerrilla there: all factions, both faces.
    pub guerrillas: u8,
    /// How many the Event returns: half, rounded up.
    pub quota: u8,
    /// Each faction/face group present, in the order the choices name them.
    pub groups: Vec<Group>,
}

/// What the observation tells of the shaded Event on card 20.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TwelveView {
    /// The spaces tied for the most Guerrillas while the Event is open; empty once it
    /// is resolved.
    pub targets: Vec<TwelveTarget>,
    pub removal: Option<TwelveRemoval>,
}

/// The lower-case faction word a mix uses.
fn slug(faction: Faction) -> &'static str {
    match faction {
        Faction::Government => "government",
        Faction::M26 => "26july",
        Faction::Directorio => "directorio",
        Faction::Syndicate => "syndicate",
    }
}

fn face(state: State) -> Option<&'static str> {
    match state {
        State::Underground => Some("underground"),
        State::Active => Some("active"),
        _ => None,
    }
}

/// Every Guerrilla in `space`, of any faction and either face.
pub(crate) fn guerrillas(space: &Space) -> u8 {
    space
        .pieces
        .iter()
        .filter(|piece| piece.kind == Kind::Guerrilla)
        .map(|piece| piece.count)
        .sum()
}

/// Half of `count`, rounded up: 2 of 3 or 4, 3 of 5.
pub(crate) fn quota(count: u8) -> u8 {
    count.div_ceil(2)
}

/// The spaces sharing the largest positive Guerrilla count, in map order.
pub(crate) fn targets(spaces: &[Space]) -> Vec<&Space> {
    let most = spaces.iter().map(guerrillas).max().unwrap_or(0);
    if most == 0 {
        return vec![];
    }
    spaces.iter().filter(|s| guerrillas(s) == most).collect()
}

/// The Guerrilla groups in `space`, by faction in `Faction::ALL` order, Underground
/// before Active.
fn groups(space: &Space) -> Vec<Group> {
    let mut groups = vec![];
    for faction in Faction::ALL {
        for state in [State::Underground, State::Active] {
            let count: u8 = space
                .pieces
                .iter()
                .filter(|p| p.faction == faction && p.kind == Kind::Guerrilla && p.state == state)
                .map(|p| p.count)
                .sum();
            if count > 0 {
                groups.push(Group {
                    faction,
                    kind: Kind::Guerrilla,
                    state,
                    count,
                });
            }
        }
    }
    groups
}

/// Every way to take exactly `quota` pieces from `groups`, each group bounded by its
/// count. Each mix lists only the groups it takes from, in the groups' order.
fn mixes(groups: &[Group], quota: u8) -> Vec<Vec<Group>> {
    let Some((first, rest)) = groups.split_first() else {
        return if quota == 0 { vec![vec![]] } else { vec![] };
    };
    let mut all = vec![];
    for take in (0..=first.count.min(quota)).rev() {
        for mut tail in mixes(rest, quota - take) {
            if take > 0 {
                tail.insert(
                    0,
                    Group {
                        count: take,
                        ..first.clone()
                    },
                );
            }
            all.push(tail);
        }
    }
    all
}

fn mix_id(space: &str, mix: &[Group]) -> String {
    let groups: Vec<String> = mix
        .iter()
        .map(|g| {
            format!(
                "{}-{}-{}",
                slug(g.faction),
                face(g.state).expect("a Guerrilla face"),
                g.count
            )
        })
        .collect();
    format!("{REMOVE}{space}:{}", groups.join(","))
}

/// The space and groups a mix choice names, or `None` for another action.
pub fn mix(action: &str) -> Option<(&str, Vec<Group>)> {
    let (space, groups) = action.strip_prefix(REMOVE)?.split_once(':')?;
    let groups = groups
        .split(',')
        .map(|group| {
            let (faction, rest) = group.split_once('-')?;
            let (face, count) = rest.split_once('-')?;
            let faction = Faction::ALL.into_iter().find(|f| slug(*f) == faction)?;
            let state = [State::Underground, State::Active]
                .into_iter()
                .find(|s| face_word(*s) == face)?;
            Some(Group {
                faction,
                kind: Kind::Guerrilla,
                state,
                count: count.parse().ok()?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((space, groups))
}

fn face_word(state: State) -> &'static str {
    face(state).unwrap_or("")
}

/// "1 Directorio Underground Guerrilla and 1 Syndicate Underground Guerrilla".
pub(crate) fn describe(mix: &[Group]) -> String {
    let parts: Vec<String> = mix
        .iter()
        .map(|g| {
            format!(
                "{} {} {} Guerrilla{}",
                g.count,
                g.faction.name(),
                state_word(g.state),
                if g.count == 1 { "" } else { "s" }
            )
        })
        .collect();
    match parts.as_slice() {
        [] => "no Guerrillas".into(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

fn state_word(state: State) -> &'static str {
    match state {
        State::Active => "Active",
        _ => "Underground",
    }
}

impl Game {
    pub(super) fn the_twelve_open(&self) -> bool {
        self.current_card == 20
            && self
                .the_twelve
                .as_ref()
                .is_some_and(|event| event.removal.is_none())
    }

    pub(super) fn the_twelve_resolved(&self) -> bool {
        self.current_card == 20
            && self
                .the_twelve
                .as_ref()
                .is_some_and(|event| event.removal.is_some())
    }

    /// The tied spaces with their quotas and groups (R 5.1).
    pub(crate) fn twelve_targets(&self) -> Vec<TwelveTarget> {
        targets(&self.spaces)
            .into_iter()
            .map(|space| {
                let count = guerrillas(space);
                TwelveTarget {
                    space: space.id.clone(),
                    guerrillas: count,
                    quota: quota(count),
                    groups: groups(space),
                }
            })
            .collect()
    }

    pub(super) fn twelve_view(&self) -> Option<TwelveView> {
        let event = self
            .the_twelve
            .as_ref()
            .filter(|_| self.current_card == 20)?;
        Some(TwelveView {
            targets: if event.removal.is_none() {
                self.twelve_targets()
            } else {
                vec![]
            },
            removal: event.removal.clone(),
        })
    }

    /// 26July's shaded Event at the action choice: it opens the removal, and states the
    /// spaces it can act on.
    pub(super) fn the_twelve_selection(&self, text: &str) -> Choice {
        let tied = self.twelve_targets();
        let Some(first) = tied.first() else {
            return self.offer(
                "event:shaded",
                "Event · shaded",
                false,
                format!("{text} No Guerrilla is on the map, so the Event would remove none (R 5.1.3). This build does not yet resolve it without a target."),
            );
        };
        let names: Vec<&str> = tied
            .iter()
            .map(|t| self.space_named(&t.space).name.as_str())
            .collect();
        let n = first.guerrillas;
        let spaces = match names.as_slice() {
            [one] => format!("{one} has the most Guerrillas, {n}"),
            [init @ .., last] => format!(
                "{} and {last} are tied for the most Guerrillas, {n} each",
                init.join(", ")
            ),
            [] => unreachable!("a target exists"),
        };
        self.offer(
            "event:shaded",
            "Event · shaded",
            true,
            format!(
                "{text} {spaces}, so the Event removes {}. 26July chooses the space and which Guerrillas return, its own included (R 5.1).",
                first.quota
            ),
        )
    }

    /// While the Event is open: every legal mix in every tied space.
    pub(super) fn the_twelve_mixes(&self) -> Vec<Choice> {
        let tied = self.twelve_targets();
        let names: Vec<&str> = tied
            .iter()
            .map(|t| self.space_named(&t.space).name.as_str())
            .collect();
        let mut choices = vec![];
        for target in &tied {
            let space = self.space_named(&target.space);
            let others: Vec<&str> = names
                .iter()
                .copied()
                .filter(|name| *name != space.name)
                .collect();
            let tie = if others.is_empty() {
                "It has the most Guerrillas".to_owned()
            } else {
                format!("It is tied for the most with {}", others.join(", "))
            };
            for mix in mixes(&target.groups, target.quota) {
                choices.push(
                    self.offer(
                        &mix_id(&space.id, &mix),
                        format!("Remove {}", describe(&mix)),
                        true,
                        format!(
                            "{}: {} Guerrillas. {tie}. Remove half, rounded up: {}. Return {} to Available Forces (R 1.4.1, 5.1). Syndicate is then 2nd Eligible.",
                            space.name,
                            target.guerrillas,
                            target.quota,
                            describe(&mix),
                        ),
                    )
                    .at(&space.id, true),
                );
            }
        }
        choices
    }

    /// Syndicate's 2nd Eligible options after 26July's Event (R 2.3.4), for inspection.
    pub(super) fn twelve_syndicate_choices(&self) -> Vec<Choice> {
        const INSPECT: &str = "This build offers inspection only.";
        [
            (
                "syndicate:pass",
                "Pass",
                "R 2.3.3: Syndicate gains 1 Resource, up to the limit, and stays Eligible.",
            ),
            (
                "syndicate:operation",
                "Operation · without a Special Activity",
                "R 2.3.4: after the 1st Eligible faction executes the Event, the 2nd Eligible may execute an Operation: Rally, March, Terror or Construct.",
            ),
            (
                "syndicate:operation-special",
                "Operation · with a Special Activity",
                "R 2.3.4, 4.1: the Operation may include a Special Activity: Profit, Muscle or Bribe.",
            ),
        ]
        .into_iter()
        .map(|(id, label, rule)| self.offer(id, label, false, format!("{rule} {INSPECT}")))
        .collect()
    }

    /// Returns the selected mix, refusing one that is no longer legal.
    pub(super) fn apply_twelve_removal(&mut self, action: &str) -> Result<(), String> {
        let legal = self
            .the_twelve_mixes()
            .into_iter()
            .any(|choice| choice.action() == action);
        let (space, mix) = mix(action)
            .filter(|_| legal)
            .ok_or("This removal is no longer legal.")?;
        let space = space.to_owned();
        let target = self
            .spaces
            .iter_mut()
            .find(|s| s.id == space)
            .expect("A legal mix names a map space");
        for group in &mix {
            let piece = target
                .pieces
                .iter_mut()
                .find(|p| {
                    p.faction == group.faction && p.kind == group.kind && p.state == group.state
                })
                .expect("A legal mix names a group present");
            piece.count -= group.count;
            self.available
                .iter_mut()
                .find(|p| p.faction == group.faction && p.kind == group.kind)
                .expect("Every Guerrilla has an Available box")
                .count += group.count;
        }
        target.pieces.retain(|p| p.count > 0);
        self.the_twelve.as_mut().expect("The Event is open").removal =
            Some(TwelveRemoval { space, pieces: mix });
        Ok(())
    }

    /// Why `space` is in its map state while the Event is open.
    pub(super) fn the_twelve_space_reason(&self, space: &Space, here: &[&Choice]) -> String {
        let count = guerrillas(space);
        let most = self.spaces.iter().map(guerrillas).max().unwrap_or(0);
        // One line of the map's space tag.
        let tied = targets(&self.spaces).len() > 1;
        if !here.is_empty() && tied {
            format!("Tied for most: {count} · remove {}", quota(count))
        } else if !here.is_empty() {
            format!("Most Guerrillas: {count} · remove {}", quota(count))
        } else if count == 0 {
            "No Guerrillas here".into()
        } else {
            format!(
                "{count} Guerrilla{} · fewer than {most}",
                if count == 1 { "" } else { "s" }
            )
        }
    }

    fn space_named(&self, id: &str) -> &Space {
        self.spaces
            .iter()
            .find(|s| s.id == id)
            .expect("A map space")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guerrilla(faction: Faction, state: State, count: u8) -> Group {
        Group {
            faction,
            kind: Kind::Guerrilla,
            state,
            count,
        }
    }

    #[test]
    fn the_quota_is_half_rounded_up() {
        assert_eq!([3, 4, 5].map(quota), [2, 2, 3]);
        assert_eq!(quota(1), 1);
    }

    /// Havana's two Directorio and two Syndicate Underground Guerrillas give three
    /// mixes of two, and a mix outside them does not exist.
    #[test]
    fn every_mix_takes_exactly_the_quota_within_each_group() {
        let groups = [
            guerrilla(Faction::Directorio, State::Underground, 2),
            guerrilla(Faction::Syndicate, State::Underground, 2),
        ];
        let ids: Vec<String> = mixes(&groups, 2)
            .iter()
            .map(|mix| mix_id("havana", mix))
            .collect();
        assert_eq!(
            ids,
            [
                "the-twelve:remove:havana:directorio-underground-2",
                "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
                "the-twelve:remove:havana:syndicate-underground-2",
            ]
        );
        // Five pieces in three groups, three to return: a group never gives more
        // than it holds.
        let groups = [
            guerrilla(Faction::M26, State::Active, 1),
            guerrilla(Faction::Directorio, State::Underground, 2),
            guerrilla(Faction::Directorio, State::Active, 2),
        ];
        let all = mixes(&groups, 3);
        assert_eq!(all.len(), 5);
        for mix in &all {
            assert_eq!(mix.iter().map(|g| g.count).sum::<u8>(), 3);
            let (space, parsed) = super::mix(&mix_id("x", mix))
                .map(|(s, g)| (s.to_owned(), g))
                .unwrap();
            assert_eq!((space.as_str(), &parsed), ("x", mix));
        }
    }
}
