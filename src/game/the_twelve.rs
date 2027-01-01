//! The shaded Event of The Twelve (card 20): "From the space with the most
//! Guerrillas, remove half its Guerrillas, rounded up." The faction that executes it
//! (R 2.3.4, 5.2) selects the space among those tied for the most and
//! which Guerrillas return (R 5.1). Every faction's Guerrillas count, Active and
//! Underground alike, its own included, and each returned piece goes to its owner's
//! Available Forces (R 1.4.1).
//!
//! Each legal mix is its own checked choice, `the-twelve:remove:<space>:<mix>`, whose
//! preview the authority computes. A mix names each faction/face group it returns,
//! such as `directorio-underground-1,syndicate-underground-1`, and those of a group that hold Cash
//! apart, by what each holds: `directorio-underground-1-cash2`. Their owner says where that Cash goes
//! before they leave, and what it lets go returns to Available (R 4.5.2). With no Guerrilla on
//! the map the Event removes none and needs no space: `the-twelve:remove-none`
//! resolves it (local policy, #301; R 5.1.3).
use super::*;
use super::{cash::cash_words, counts::divisions, said::and_list};

const REMOVE: &str = "the-twelve:remove:";
/// What each Guerrilla of a mix's group holds, after the group: `-cash<n>`.
const CASH: &str = "-cash";
/// Resolves the open Event when no Guerrilla is on the map (R 5.1.3).
pub(super) const REMOVE_NONE: &str = "the-twelve:remove-none";
/// The note on every mix's preview: the Event's own return, not a voluntary one.
pub(crate) const RETURN_NOTE: &str = "The Event's required return (R 5.1): each Guerrilla goes to its owner's Available Forces. The executing faction's voluntary removals do not count toward it.";

/// The shaded Event once a faction selects it. Until a mix is committed it is open, and
/// that faction owns the decision; afterwards it records what returned.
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

/// The committed return: the space and each faction/face group that left it. With no
/// Guerrilla on the map there is no space and no piece (R 5.1.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TwelveRemoval {
    #[serde(deserialize_with = "Option::deserialize")]
    pub space: Option<String>,
    pub pieces: Vec<Group>,
    /// Where the Cash of those pieces went.
    pub cash: Vec<CashDisposition>,
}

impl TwelveRemoval {
    /// What returned, one item for each group, as a commit's ON COMMIT list words it, then where its
    /// Cash went.
    #[cfg(feature = "tabletop")]
    pub(crate) fn items(&self, spaces: &[Space]) -> Vec<ResultItem> {
        let space = spaces.iter().find(|s| Some(&s.id) == self.space.as_ref());
        let Some(space) = space else {
            return vec![];
        };
        let returned =
            |g: &Group| results::returned_item(&space.name, g.faction, g.kind, g.state, g.count);
        let mut items: Vec<ResultItem> = self.pieces.iter().map(returned).collect();
        piece_lines::share_lines(&mut items);
        items.extend(self.cash.iter().map(CashDisposition::done));
        items
    }
}

/// Guerrillas of one faction and face that each hold the same Cash, and so are alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TwelveGroup {
    pub faction: Faction,
    pub state: State,
    /// The Cash that each of them holds.
    pub cash: u8,
    pub count: u8,
}

impl TwelveGroup {
    pub fn piece(&self) -> (Faction, Kind, State) {
        (self.faction, Kind::Guerrilla, self.state)
    }
}

/// One space tied for the most Guerrillas, as the rules authority states it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TwelveTarget {
    pub space: String,
    /// Every Guerrilla there: all factions, both faces.
    pub guerrillas: u8,
    /// How many the Event returns: half, rounded up.
    pub quota: u8,
    /// Each group of alike Guerrillas present, in the order the choices name them.
    pub groups: Vec<TwelveGroup>,
}

/// What the observation tells of the shaded Event on card 20.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TwelveView {
    /// The spaces tied for the most Guerrillas while the Event is open; empty once it
    /// is resolved.
    pub targets: Vec<TwelveTarget>,
    pub removal: Option<TwelveRemoval>,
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

/// The groups of alike Guerrillas in `space`, by faction in `Faction::ALL` order, Underground
/// before Active, and those without Cash before the others.
fn groups(space: &Space) -> Vec<TwelveGroup> {
    let mut groups = vec![];
    for faction in Faction::ALL {
        for state in [State::Underground, State::Active] {
            let piece = (faction, Kind::Guerrilla, state);
            let mut held = space.holders_of(piece);
            held.extend(vec![0; space.free(piece).into()]);
            held.sort_unstable();
            groups.extend(held.chunk_by(u8::eq).map(|alike| TwelveGroup {
                faction,
                state,
                cash: alike[0],
                count: alike.len() as u8,
            }));
        }
    }
    groups
}

/// Each mix lists only the groups it takes from, in the original group order.
/// Offer mixes that take more from the earlier groups first.
fn mixes(groups: &[TwelveGroup], quota: u8) -> Vec<Vec<TwelveGroup>> {
    let limits: Vec<_> = groups.iter().map(|group| group.count).collect();
    divisions(&limits, quota)
        .into_iter()
        .rev()
        .map(|counts| {
            groups
                .iter()
                .zip(counts)
                .filter(|&(_, count)| count > 0)
                .map(|(group, count)| TwelveGroup { count, ..*group })
                .collect()
        })
        .collect()
}

fn mix_id(space: &str, mix: &[TwelveGroup]) -> String {
    let group = |g: &TwelveGroup| {
        let face = face(g.state).expect("a Guerrilla face");
        let pieces = format!("{}-{face}-{}", g.faction.slug(), g.count);
        match g.cash {
            0 => pieces,
            cash => format!("{pieces}{CASH}{cash}"),
        }
    };
    let groups: Vec<String> = mix.iter().map(group).collect();
    format!("{REMOVE}{space}:{}", groups.join(","))
}

/// Whether `action` resolves the open Event: a mix, or the zero result.
pub(crate) fn resolves(action: &str) -> bool {
    action == REMOVE_NONE || mix(action).is_some()
}

/// The space and groups a mix choice names, or `None` for another action.
pub fn mix(action: &str) -> Option<(&str, Vec<TwelveGroup>)> {
    let (space, groups) = action.strip_prefix(REMOVE)?.split_once(':')?;
    let groups = groups
        .split(',')
        .map(|group| {
            let (group, cash) = match group.split_once(CASH) {
                Some((group, cash)) => (group, cash.parse().ok().filter(|n| *n > 0)?),
                None => (group, 0),
            };
            let (faction, rest) = group.split_once('-')?;
            let (face, count) = rest.split_once('-')?;
            let faction = Faction::ALL.into_iter().find(|f| f.slug() == faction)?;
            let state = [State::Underground, State::Active]
                .into_iter()
                .find(|s| face_word(*s) == face)?;
            Some(TwelveGroup {
                faction,
                state,
                cash,
                count: count.parse().ok()?,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((space, groups))
}

fn face_word(state: State) -> &'static str {
    face(state).unwrap_or("")
}

/// "1 Directorio Underground Guerrilla and 1 Syndicate Underground Guerrilla holding 2 Cash".
pub(crate) fn describe(mix: &[TwelveGroup]) -> String {
    let parts: Vec<String> = mix
        .iter()
        .map(|g| {
            let holding = match (g.cash, g.count) {
                (0, _) => String::new(),
                (cash, 1) => format!(" holding {}", cash_words(cash)),
                (cash, _) => format!(" each holding {}", cash_words(cash)),
            };
            format!(
                "{} {} {} Guerrilla{}{holding}",
                g.count,
                g.faction.name(),
                state_word(g.state),
                if g.count == 1 { "" } else { "s" }
            )
        })
        .collect();
    if parts.is_empty() {
        return "no Guerrillas".into();
    }
    and_list(&parts)
}

fn state_word(state: State) -> &'static str {
    match state {
        State::Active => "Active",
        _ => "Underground",
    }
}

impl Game {
    pub(super) fn the_twelve_open(&self) -> bool {
        self.the_twelve
            .as_ref()
            .is_some_and(|event| event.removal.is_none())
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
        let event = self.the_twelve.as_ref()?;
        Some(TwelveView {
            targets: if event.removal.is_none() {
                self.twelve_targets()
            } else {
                vec![]
            },
            removal: event.removal.clone(),
        })
    }

    /// The card's two texts for any faction that may execute the Event as `role` (R 2.3.4, 5.2).
    /// The shaded one opens the removal, and states the spaces it can act on. The unshaded one is
    /// not built.
    pub(super) fn the_twelve_choices(&self, faction: Faction, role: &str) -> Vec<Choice> {
        vec![
            self.unbuilt_event_choice(Some(EventText::Unshaded), "this text of The Twelve"),
            self.event_text_choice(
                EventText::Shaded,
                faction,
                role,
                format!("{THE_TWELVE_SHADED} {}", self.the_twelve_reach(faction)),
            ),
        ]
    }

    /// What the shaded Event would act on now, as `executor` executes it.
    fn the_twelve_reach(&self, executor: Faction) -> String {
        let tied = self.twelve_targets();
        let Some(first) = tied.first() else {
            return "No Guerrilla is on the map, so the Event removes none and needs no space (local policy, #301; R 5.1.3).".into();
        };
        let names: Vec<&str> = tied
            .iter()
            .map(|t| self.space_named(&t.space).name.as_str())
            .collect();
        let n = first.guerrillas;
        let spaces = match names.as_slice() {
            [one] => format!("{one} has the most Guerrillas, {n}"),
            _ => format!(
                "{} are tied for the most Guerrillas, {n} each",
                and_list(&names)
            ),
        };
        format!(
            "{spaces}, so the Event removes {}. {} chooses the space and which Guerrillas return, its own included (R 5.1).",
            first.quota,
            executor.name()
        )
    }

    /// The choices that resolve the open Event: every legal mix in every tied space,
    /// or with no Guerrilla on the map the zero result, which names no space (local
    /// policy, #301; R 5.1.3).
    pub(super) fn the_twelve_resolutions(&self) -> Vec<Choice> {
        let tied = self.twelve_targets();
        let then = self.after_event_note();
        if tied.is_empty() {
            return vec![self.offer(
                REMOVE_NONE,
                "Remove no Guerrillas",
                true,
                "R 5.1.3",
                format!("No Guerrilla is on the map, so no space has the most and half of none is none. The Event returns no piece (local policy, #301; R 5.1.3). {then}"),
            )];
        }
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
                let foretold = self.twelve_return(space, &mix).foretold(space);
                let foretold = foretold.map_or(String::new(), |note| format!(" {note}"));
                choices.push(
                    self.offer(
                        &mix_id(&space.id, &mix),
                        format!("Remove {}", describe(&mix)),
                        true,
                        "R 1.4.1, 5.1",
                        format!(
                            "{}: {} Guerrillas. {tie}. Remove half, rounded up: {}. Return {} to Available Forces (R 1.4.1, 5.1).{foretold} {then}",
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

    /// The removal of `mix` from `space`. Nobody takes the Cash that its owners let go (R 4.5.2).
    fn twelve_return(&self, space: &Space, mix: &[TwelveGroup]) -> CashRemoval {
        let rows = mix.iter().map(|g| (g.piece(), g.count, g.cash));
        let picks = Pick::merged(space, rows);
        CashRemoval::new(space, CashQuestionAction::TheTwelve, None, &picks)
    }

    /// Returns the selected mix, refusing one that is no longer legal.
    pub(super) fn apply_twelve_removal(&mut self, action: &str) -> Result<(), String> {
        let legal = self
            .the_twelve_resolutions()
            .into_iter()
            .any(|choice| choice.action() == action);
        if action == REMOVE_NONE {
            if !legal {
                return Err("This removal is no longer legal.".into());
            }
            self.the_twelve.as_mut().expect("The Event is open").removal = Some(TwelveRemoval {
                space: None,
                pieces: vec![],
                cash: vec![],
            });
            return Ok(());
        }
        let (space, mix) = mix(action)
            .filter(|_| legal)
            .ok_or("This removal is no longer legal.")?;
        let removal = self.twelve_return(self.space_named(space), &mix);
        if let Some(cash) = self.remove_pieces(removal.clone())? {
            self.finish_twelve_removal(&removal, cash);
        }
        Ok(())
    }

    /// Records the return once the Guerrillas have left with their Cash settled.
    pub(super) fn finish_twelve_removal(
        &mut self,
        removal: &CashRemoval,
        cash: Vec<CashDisposition>,
    ) {
        let returned = removal.picks.iter().map(|pick| Group {
            faction: pick.faction,
            kind: pick.kind,
            state: pick.state,
            count: pick.count,
        });
        self.the_twelve.as_mut().expect("The Event is open").removal = Some(TwelveRemoval {
            space: Some(removal.space.clone()),
            pieces: returned.collect(),
            cash,
        });
    }

    /// Where the Cash of the Guerrillas that the Event returned went.
    pub(super) fn twelve_cash(&self) -> &[CashDisposition] {
        let removal = self.the_twelve.as_ref().and_then(TheTwelve::removal);
        removal.map_or(&[], |removal| &removal.cash)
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

    /// What a preview during the shaded Event adds to its computed changes. A mix is the
    /// Event's required return. A voluntary removal (R 1.4.1) is not, and the return stays
    /// owed; when it changes which spaces have the most Guerrillas, the note names
    /// the Event's targets after it. `None` for any other step.
    pub(super) fn twelve_notes(&self, after: &Game, action: &str) -> Option<Vec<String>> {
        if !self.the_twelve_open() {
            return None;
        }
        if mix(action).is_some() {
            return Some(vec![RETURN_NOTE.into()]);
        }
        if !action.starts_with("remove:") {
            return None;
        }
        let mut notes = vec![format!(
            "R 1.4.1: the {} to {}'s Available Forces. This is not the Event's return, which is still owed.",
            // `remove:<space>:<face>:<n>`: the quantity returned.
            if action
                .rsplit_once(':')
                .and_then(|(_, n)| n.parse::<u8>().ok())
                == Some(1)
            {
                "piece returns"
            } else {
                "pieces return"
            },
            self.owner().name()
        )];
        notes.extend(self.holder_return_notes(action));
        let (was, is) = (self.twelve_targets(), after.twelve_targets());
        if was != is {
            notes.push(after.twelve_targets_note(&is));
        }
        Some(notes)
    }

    /// "The Event then acts on Havana and Camagüey Province, 4 Guerrillas each: remove 2."
    fn twelve_targets_note(&self, targets: &[TwelveTarget]) -> String {
        let Some(first) = targets.first() else {
            return "No Guerrilla would remain on the map, so the Event would remove none (local policy, #301; R 5.1.3).".into();
        };
        let names: Vec<&str> = targets
            .iter()
            .map(|t| self.space_named(&t.space).name.as_str())
            .collect();
        let spaces = match names.as_slice() {
            [one] => format!("{one}, {} Guerrillas", first.guerrillas),
            _ => format!("{}, {} Guerrillas each", and_list(&names), first.guerrillas),
        };
        format!("The Event then acts on {spaces}: remove {}.", first.quota)
    }

    pub(in crate::game) fn space_named(&self, id: &str) -> &Space {
        self.spaces
            .iter()
            .find(|s| s.id == id)
            .expect("A map space")
    }
}

/// The played Havana tie (#300) from the opening of `Session::KIDNAP_ROLLS_1`: the base
/// every rule fixture below edits.
#[cfg(test)]
pub(crate) const HAVANA_TIE_ACTIONS: &[&str] = &crate::routes::HAVANA_TIE_DECISIONS;

/// Rule fixtures (#301): positions prepared in memory from the played card 20 board,
/// for rule cases the played routes do not set up. Each moves pieces between the map
/// and Available Forces, so the inventory stays whole. No save ever holds one.
///
/// Some of these cases are also reached in play, and the integration tests play them:
/// no Guerrilla when the Event is selected, a sole five (Havana) and a quota lowered
/// by 26July's own removal. Others, such as six groups in one space, take a long game to
/// reach.
#[cfg(test)]
pub(crate) mod fixture {
    use super::*;

    /// The played holder route (spec #343): the Havana tie, The Twelve returning `mix`,
    /// Las Villas paid, Profit's Cash under a Syndicate Guerrilla in Havana, then
    /// "Manage own pieces".
    pub(crate) fn holder_route(mix: &str) -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in HAVANA_TIE_ACTIONS.iter().copied().chain([
            "event:shaded",
            mix,
            "syndicate:construct",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
            "remove",
        ]) {
            game.apply(action)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        game
    }

    /// Returns every Guerrilla on the map to its owner's Available Forces.
    pub(crate) fn clear_guerrillas(game: &mut Game) {
        for space in &mut game.spaces {
            for piece in space
                .pieces
                .iter_mut()
                .filter(|p| p.kind == Kind::Guerrilla)
            {
                game.available
                    .iter_mut()
                    .find(|a| a.faction == piece.faction && a.kind == Kind::Guerrilla)
                    .expect("Every Guerrilla has an Available box")
                    .count += piece.count;
                piece.count = 0;
            }
            space.pieces.retain(|p| p.count > 0);
        }
    }

    /// Moves `count` of the faction's `kind` from Available to `space` in `state`.
    pub(crate) fn deploy(
        game: &mut Game,
        space: &str,
        faction: Faction,
        kind: Kind,
        state: State,
        count: u8,
    ) {
        let box_ = game
            .available
            .iter_mut()
            .find(|a| a.faction == faction && a.kind == kind)
            .expect("An Available box");
        box_.count = box_.count.checked_sub(count).expect("Enough Available");
        let space = game
            .spaces
            .iter_mut()
            .find(|s| s.id == space)
            .expect("A map space");
        match space
            .pieces
            .iter_mut()
            .find(|p| p.faction == faction && p.kind == kind && p.state == state)
        {
            Some(piece) => piece.count += count,
            None => space.pieces.push(Group {
                faction,
                kind,
                state,
                count,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::{clear_guerrillas, deploy};
    use super::*;

    fn havana_tie() -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in HAVANA_TIE_ACTIONS {
            game.apply(action).unwrap();
        }
        assert_eq!(game.current_card, 20);
        game
    }

    /// The Event's own choices, without 26July's side decisions (#302).
    fn ids(game: &Game) -> Vec<String> {
        game.observe()
            .choices
            .iter()
            .map(|c| c.action().to_owned())
            .filter(|action| action.starts_with("the-twelve:"))
            .collect()
    }

    fn choice(game: &Game, action: &str) -> Choice {
        game.observe()
            .choices
            .into_iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} is not offered"))
    }

    fn submit(game: &mut Game, action: &str) -> Result<(), String> {
        let seen = game.observe();
        game.submit(
            seen.owner,
            seen.revision,
            &format!("{}:{action}", seen.revision),
        )
        .map(|_| ())
    }

    /// Each refused submission leaves the position exactly as it was.
    fn refuse(game: &mut Game, action: &str) {
        let before = game.clone();
        assert!(submit(game, action).is_err(), "{action} was accepted");
        assert_eq!(*game, before, "{action} changed the position");
    }

    fn guerrillas_in(game: &Game, space: &str) -> Vec<(Faction, State, u8)> {
        game.spaces
            .iter()
            .find(|s| s.id == space)
            .unwrap()
            .pieces
            .iter()
            .filter(|p| p.kind == Kind::Guerrilla)
            .map(|p| (p.faction, p.state, p.count))
            .collect()
    }

    fn available(game: &Game, faction: Faction) -> u8 {
        game.available
            .iter()
            .find(|a| a.faction == faction && a.kind == Kind::Guerrilla)
            .unwrap()
            .count
    }

    fn standing(game: &Game, faction: Faction) -> i16 {
        game.standings()
            .into_iter()
            .find(|s| s.faction == faction)
            .unwrap()
            .score
    }

    fn control(game: &Game, space: &str) -> Option<Faction> {
        game.spaces
            .iter()
            .find(|s| s.id == space)
            .unwrap()
            .control()
    }

    fn guerrilla(faction: Faction, state: State, count: u8) -> TwelveGroup {
        TwelveGroup {
            faction,
            state,
            cash: 0,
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

    /// R 5.1.3: with no Guerrilla on the map the Event can remove none. It still opens,
    /// as 26July's Event, and resolves without a space; Syndicate is then 2nd Eligible.
    #[test]
    fn with_no_guerrilla_the_event_resolves_without_a_space() {
        let mut game = havana_tie();
        clear_guerrillas(&mut game);
        let selection = choice(&game, "event:shaded");
        assert!(selection.supported, "{}", selection.explanation);
        assert!(selection.explanation.ends_with(
            "No Guerrilla is on the map, so the Event removes none and needs no space (local policy, #301; R 5.1.3)."
        ));
        let before = game.clone();
        submit(&mut game, "event:shaded").unwrap();
        let open = game.observe();
        assert_eq!(
            (open.owner, open.executing),
            (Faction::M26, Some(Faction::M26))
        );
        assert_eq!(open.the_twelve.as_ref().unwrap().targets, vec![]);
        assert_eq!(ids(&game), [REMOVE_NONE]);
        // 26July's side decisions keep their timing while the Event is open (#302).
        let all: Vec<String> = open.choices.iter().map(|c| c.action().to_owned()).collect();
        assert_eq!(all, [REMOVE_NONE, "transfer", "remove"]);
        let none = choice(&game, REMOVE_NONE);
        assert!(none.supported && none.site.is_none() && none.owner == Faction::M26);
        // A mix names a space, and no space qualifies.
        refuse(
            &mut game,
            "the-twelve:remove:havana:directorio-underground-1",
        );
        submit(&mut game, REMOVE_NONE).unwrap();
        assert_eq!(game.spaces, before.spaces);
        assert_eq!(game.available, before.available);
        let after = game.observe();
        assert_eq!(
            after.the_twelve.unwrap().removal,
            Some(TwelveRemoval {
                space: None,
                pieces: vec![],
                cash: vec![],
            })
        );
        assert_eq!(after.owner, Faction::Syndicate);
        assert_eq!(after.eligibility.m26_box, Some(SequenceBox::Event));
        assert_eq!(after.next.unwrap().faction, Faction::Syndicate);
        refuse(&mut game, REMOVE_NONE);
        // The zero result is saved as no space and decodes as itself.
        let saved = serde_json::to_string(&game).unwrap();
        assert!(saved.contains(r#""removal":{"space":null,"pieces":[],"cash":[]}"#));
        assert_eq!(serde_json::from_str::<Game>(&saved).unwrap(), game);
    }

    /// Half, rounded up, of a sole maximum: 1 → 1, 2 → 1, 3 → 2, 4 → 2, 5 → 3.
    /// Five in Las Villas, three Active Directorio and two Underground Syndicate,
    /// beside three Government Troops, give exactly three mixes of three, and each
    /// gives Government Control (3 of 5 pieces, where 3 of 8 held none).
    #[test]
    fn a_sole_maximum_returns_half_rounded_up() {
        for (n, quota) in [(1, 1), (2, 1), (3, 2), (4, 2), (5, 3)] {
            let mut game = havana_tie();
            clear_guerrillas(&mut game);
            deploy(
                &mut game,
                "las-villas",
                Faction::Directorio,
                Kind::Guerrilla,
                State::Active,
                n,
            );
            let targets = game.twelve_targets();
            assert_eq!(targets.len(), 1);
            assert_eq!(
                (
                    targets[0].space.as_str(),
                    targets[0].guerrillas,
                    targets[0].quota
                ),
                ("las-villas", n, quota)
            );
        }
        let mut game = havana_tie();
        clear_guerrillas(&mut game);
        deploy(
            &mut game,
            "las-villas",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Active,
            3,
        );
        deploy(
            &mut game,
            "las-villas",
            Faction::Syndicate,
            Kind::Guerrilla,
            State::Underground,
            2,
        );
        assert_eq!(control(&game, "las-villas"), None);
        submit(&mut game, "event:shaded").unwrap();
        assert_eq!(
            ids(&game),
            [
                "the-twelve:remove:las-villas:directorio-active-3",
                "the-twelve:remove:las-villas:directorio-active-2,syndicate-underground-1",
                "the-twelve:remove:las-villas:directorio-active-1,syndicate-underground-2",
            ]
        );
        for id in ids(&game) {
            let preview = choice(&game, &id).preview.unwrap();
            assert_eq!(
                preview.control,
                [ControlChange {
                    space: "las-villas".into(),
                    from: None,
                    to: Some(Faction::Government),
                }]
            );
            assert_eq!(preview.standings, []);
        }
        refuse(
            &mut game,
            "the-twelve:remove:las-villas:syndicate-underground-3",
        );
        refuse(
            &mut game,
            "the-twelve:remove:las-villas:directorio-active-2",
        );
        let (directorio, syndicate) = (
            available(&game, Faction::Directorio),
            available(&game, Faction::Syndicate),
        );
        submit(
            &mut game,
            "the-twelve:remove:las-villas:directorio-active-1,syndicate-underground-2",
        )
        .unwrap();
        assert_eq!(
            guerrillas_in(&game, "las-villas"),
            [(Faction::Directorio, State::Active, 2)]
        );
        assert_eq!(available(&game, Faction::Directorio), directorio + 1);
        assert_eq!(available(&game, Faction::Syndicate), syndicate + 2);
        assert_eq!(control(&game, "las-villas"), Some(Faction::Government));
    }

    /// Both faces of all three Guerrilla factions, one of each, in empty Matanzas:
    /// six groups and a quota of three give C(6, 3) = 20 mixes. Returning both 26July
    /// and the Underground Syndicate leaves 2 Directorio to 1 Syndicate: Directorio
    /// Control, worth Matanzas's population, 1, to its standing.
    #[test]
    fn six_groups_offer_every_mix_and_refuse_any_other() {
        use Faction::{Directorio, M26, Syndicate};
        let mut game = havana_tie();
        clear_guerrillas(&mut game);
        for faction in [M26, Directorio, Syndicate] {
            for state in [State::Underground, State::Active] {
                deploy(&mut game, "matanzas", faction, Kind::Guerrilla, state, 1);
            }
        }
        submit(&mut game, "event:shaded").unwrap();
        let target = &game.twelve_targets()[0];
        assert_eq!(
            (target.guerrillas, target.quota, target.groups.len()),
            (6, 3, 6)
        );
        let offered = ids(&game);
        let groups = [
            "26july-underground-1",
            "26july-active-1",
            "directorio-underground-1",
            "directorio-active-1",
            "syndicate-underground-1",
            "syndicate-active-1",
        ];
        let mut expected = vec![];
        for (index, first) in groups.iter().enumerate() {
            for (offset, second) in groups[index + 1..].iter().enumerate() {
                for third in &groups[index + offset + 2..] {
                    expected.push(format!(
                        "the-twelve:remove:matanzas:{first},{second},{third}"
                    ));
                }
            }
        }
        assert_eq!(expected.len(), 20);
        assert_eq!(offered, expected);
        for id in &offered {
            let (space, groups) = mix(id).unwrap();
            assert_eq!(space, "matanzas");
            assert_eq!(groups.len(), 3);
            assert!(groups.iter().all(|g| g.count == 1));
        }
        for refused in [
            // More than the group holds.
            "the-twelve:remove:matanzas:26july-underground-2,directorio-underground-1",
            // Too few and too many.
            "the-twelve:remove:matanzas:26july-underground-1,26july-active-1",
            "the-twelve:remove:matanzas:26july-underground-1,26july-active-1,directorio-underground-1,syndicate-active-1",
            // A space without the most.
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
            "the-twelve:remove-none",
        ] {
            refuse(&mut game, refused);
        }
        const CHOSEN: &str = "the-twelve:remove:matanzas:26july-underground-1,26july-active-1,syndicate-underground-1";
        let preview = choice(&game, CHOSEN).preview.unwrap();
        assert_eq!(
            preview.control,
            [ControlChange {
                space: "matanzas".into(),
                from: None,
                to: Some(Directorio),
            }]
        );
        let before = standing(&game, Directorio);
        assert_eq!(
            preview
                .standings
                .iter()
                .map(|s| (s.faction, s.score_from, s.score_to))
                .collect::<Vec<_>>(),
            [(Directorio, before, before + 1)]
        );
        let (m26, syndicate) = (available(&game, M26), available(&game, Syndicate));
        submit(&mut game, CHOSEN).unwrap();
        assert_eq!(
            guerrillas_in(&game, "matanzas"),
            [
                (Directorio, State::Underground, 1),
                (Directorio, State::Active, 1),
                (Syndicate, State::Active, 1),
            ]
        );
        assert_eq!(available(&game, M26), m26 + 2);
        assert_eq!(available(&game, Syndicate), syndicate + 1);
        assert_eq!(control(&game, "matanzas"), Some(Directorio));
        assert_eq!(standing(&game, Directorio), before + 1);
    }

    /// The played tie with three Government Police added to Camagüey Province: its
    /// 4 Underground Directorio and Base hold Control, 5 of 8 pieces. Returning two
    /// leaves 3 of 6, so no faction controls it and Directorio's standing loses the
    /// province's population, 1. Every Havana mix keeps Government Control (10 of
    /// 13) and changes no standing.
    #[test]
    fn a_tie_where_only_one_space_changes_control_and_standing() {
        let mut game = havana_tie();
        deploy(
            &mut game,
            "camaguey-province",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            3,
        );
        assert_eq!(
            control(&game, "camaguey-province"),
            Some(Faction::Directorio)
        );
        submit(&mut game, "event:shaded").unwrap();
        for id in ids(&game).iter().filter(|id| id.contains(":havana:")) {
            let preview = choice(&game, id).preview.unwrap();
            assert_eq!(
                (preview.control.len(), preview.standings.len()),
                (0, 0),
                "{id}"
            );
        }
        const CAMAGUEY: &str = "the-twelve:remove:camaguey-province:directorio-underground-2";
        let preview = choice(&game, CAMAGUEY).preview.unwrap();
        assert_eq!(
            preview.control,
            [ControlChange {
                space: "camaguey-province".into(),
                from: Some(Faction::Directorio),
                to: None,
            }]
        );
        let before = standing(&game, Faction::Directorio);
        assert_eq!(
            preview
                .standings
                .iter()
                .map(|s| (s.faction, s.score_from, s.score_to))
                .collect::<Vec<_>>(),
            [(Faction::Directorio, before, before - 1)]
        );
        submit(&mut game, CAMAGUEY).unwrap();
        assert_eq!(control(&game, "camaguey-province"), None);
        assert_eq!(standing(&game, Faction::Directorio), before - 1);
        assert_eq!(
            guerrillas_in(&game, "camaguey-province"),
            [(Faction::Directorio, State::Underground, 2)]
        );
    }

    /// The zero result's report tells that none returned and names no space, through
    /// the save session's checked decisions on the rule fixture.
    #[test]
    fn the_zero_result_is_reported_without_a_space() {
        use crate::reports::Action;
        use crate::save::Session;

        let dir = tempfile::tempdir().unwrap();
        let mut session =
            Session::create_seeded(&dir.path().join("none.json"), Session::KIDNAP_ROLLS_1).unwrap();
        let act = |session: &mut Session, action: &str| {
            let seen = session.observe();
            let id = format!("{}:{action}", seen.revision);
            let owner = seen
                .choices
                .iter()
                .find(|c| c.id == id)
                .map_or(seen.owner, |c| c.owner);
            session.submit(owner, seen.revision, &id).unwrap();
        };
        for action in HAVANA_TIE_ACTIONS {
            act(&mut session, action);
        }
        session.prepare_rule_fixture(clear_guerrillas);
        act(&mut session, "event:shaded");
        act(&mut session, REMOVE_NONE);
        let report = session.reports().into_iter().last().unwrap();
        assert_eq!(
            (report.faction, report.action),
            (Faction::M26, Action::EventShaded)
        );
        let article = report
            .articles
            .iter()
            .find(|a| a.title == "The Twelve")
            .unwrap();
        assert_eq!(
            article.lines,
            ["No Guerrilla was on the map, so none returned (local policy, #301; R 5.1.3)."]
        );
    }

    /// A prepared rule fixture, a quota change from 3 to 2 (the played one, from 2 to
    /// 1, is `the_twelve_side::returning_two_from_the_sole_maximum_lowers_the_quota`):
    /// the played three-way tie with one more 26July Underground Guerrilla moved from
    /// Available Forces to Santiago de Cuba, so Santiago alone holds 5 and the quota
    /// is 3. One voluntary
    /// removal there lowers the maximum to 4, restores the three-way tie and lowers
    /// the quota to 2; the mix of three is refused.
    #[test]
    fn a_voluntary_removal_lowers_the_quota_on_a_prepared_sole_maximum() {
        let mut game = Game::opening_with_seed(19);
        for action in [
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:shaded",
            "resolve-shaded",
            "advance-card",
            "government:pass",
            "syndicate:pass",
            "advance-card",
            "event",
            "manifesto:place:santiago:guerrilla-guerrilla",
            "manifesto:place:camaguey-province:guerrilla-base",
            "manifesto:place:havana:guerrilla-guerrilla",
            "manifesto:decline",
            "directorio:rally",
            "paid-rally:camaguey-province:place:2",
            "paid-rally:finish",
            "advance-card",
        ] {
            game.apply(action)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        // The fixture: one Guerrilla moves from Available Forces to the map, so the
        // piece count is conserved.
        game.available
            .iter_mut()
            .find(|g| g.faction == Faction::M26 && g.kind == Kind::Guerrilla)
            .unwrap()
            .count -= 1;
        game.spaces
            .iter_mut()
            .find(|s| s.id == "santiago")
            .unwrap()
            .pieces
            .iter_mut()
            .find(|p| {
                p.faction == Faction::M26
                    && p.kind == Kind::Guerrilla
                    && p.state == State::Underground
            })
            .unwrap()
            .count += 1;
        game.apply("event:shaded").unwrap();
        let sole = game.twelve_targets();
        assert_eq!(
            sole.iter()
                .map(|t| (t.space.as_str(), t.guerrillas, t.quota))
                .collect::<Vec<_>>(),
            [("santiago", 5, 3)]
        );
        let three = "the-twelve:remove:santiago:26july-underground-3";
        assert!(game.choices().iter().any(|c| c.action() == three));
        game.apply("remove").unwrap();
        game.apply("remove:santiago:underground:1").unwrap();
        game.apply("done-removal").unwrap();
        let tied = game.twelve_targets();
        assert_eq!(
            tied.iter()
                .map(|t| (t.space.as_str(), t.guerrillas, t.quota))
                .collect::<Vec<_>>(),
            [
                ("havana", 4, 2),
                ("santiago", 4, 2),
                ("camaguey-province", 4, 2)
            ]
        );
        assert_eq!(
            tied[1].groups,
            [
                guerrilla(Faction::M26, State::Underground, 2),
                guerrilla(Faction::M26, State::Active, 2)
            ]
        );
        assert!(game.choices().iter().all(|c| c.action() != three));
        assert_eq!(
            game.apply(three).unwrap_err(),
            "Stale or unknown choice identity."
        );
        let mut stale = game.clone();
        assert_eq!(
            stale.apply_twelve_removal(three).unwrap_err(),
            "This removal is no longer legal."
        );
        game.apply("the-twelve:remove:santiago:26july-underground-1,26july-active-1")
            .unwrap();
        assert_eq!(
            game.the_twelve
                .as_ref()
                .unwrap()
                .removal
                .as_ref()
                .unwrap()
                .pieces
                .iter()
                .map(|g| g.count)
                .sum::<u8>(),
            2
        );
    }

    /// The played split, then Syndicate's 2nd Eligible decision (#344).
    fn syndicate_decision() -> Game {
        let mut game = havana_tie();
        for action in [
            "event:shaded",
            "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        ] {
            game.apply(action).unwrap();
        }
        game
    }

    /// #510, defect 2: Syndicate's 2nd Eligible Pass on card 20 states the cap first in
    /// its rule notes, as every Pass does, then its income and handoff; its preview
    /// states the cap in the same words (R 1.8, 2.3.3).
    #[test]
    fn a_card_20_syndicate_pass_states_the_cap_in_its_rule_and_preview_notes() {
        let mut game = syndicate_decision();
        game.resources[Faction::Syndicate.index()] = RESOURCE_CAP;
        let pass = choice(&game, "syndicate:pass");
        let cap =
            "Syndicate is already at the 49-Resource cap, so its balance stays at 49 (R 1.8).";
        assert_eq!(
            pass.rule_notes,
            [
                cap,
                "Pass gains 1 Resource, up to 49. Government becomes 2nd Eligible (R 1.8, 2.3.3)."
            ]
        );
        let notes = &pass.preview.as_ref().unwrap().notes;
        assert!(notes.iter().any(|n| n.text == cap), "{notes:?}");
    }

    /// Rule fixture: the played route leaves Syndicate 16 Resources, so the cap of 49
    /// (R 1.8) is set here.
    #[test]
    fn a_card_20_syndicate_pass_stops_at_the_resource_cap() {
        let mut game = syndicate_decision();
        game.resources[Faction::Syndicate.index()] = RESOURCE_CAP;
        let pass = choice(&game, "syndicate:pass");
        assert!(
            pass.explanation.contains("(49 → 49)"),
            "{}",
            pass.explanation
        );
        assert_eq!(pass.preview.unwrap().resources, vec![]);
        game.apply("syndicate:pass").unwrap();
        let passed = game.observe();
        assert_eq!(passed.resources[Faction::Syndicate.index()], RESOURCE_CAP);
        assert_eq!(passed.owner, Faction::Government);
        assert_eq!(
            passed.recorded_resources,
            [ResourceChange {
                faction: Faction::Syndicate,
                from: RESOURCE_CAP,
                to: RESOURCE_CAP
            }]
        );
    }

    /// Rule fixture: a closed Casino from Available Forces fills La Habana's two
    /// Casinos (R 1.4.2), which play does not reach before card 20's Construct.
    #[test]
    fn card_20_construct_refuses_a_place_at_the_casino_limit_and_opens_instead() {
        let mut game = syndicate_decision();
        fixture::deploy(
            &mut game,
            "la-habana",
            Faction::Syndicate,
            Kind::Casino,
            State::Closed,
            1,
        );
        game.apply("syndicate:construct").unwrap();
        let plans: Vec<String> = game
            .choices()
            .iter()
            .filter(|c| c.space() == Some("la-habana"))
            .map(|c| c.action().to_owned())
            .collect();
        assert_eq!(plans, ["construct:la-habana:open"]);
        assert_eq!(
            submit(&mut game, "construct:la-habana:place").unwrap_err(),
            "This space already has two Casinos (R 1.4.2)."
        );
        let open = choice(&game, "construct:la-habana:open");
        let notes = open.preview.unwrap().notes;
        assert!(
            notes.iter().any(|note| note == "Once open, this Casino counts for Control and among Syndicate's open Casinos (R 1.4.4, 1.7)."),
            "{notes:?}"
        );
        game.apply("construct:la-habana:open").unwrap();
        let la_habana = game.spaces.iter().find(|s| s.id == "la-habana").unwrap();
        assert_eq!(
            la_habana
                .pieces
                .iter()
                .filter(|p| p.kind == Kind::Casino && p.state == State::Open)
                .map(|p| p.count)
                .sum::<u8>(),
            2
        );
        assert_eq!(game.resources[Faction::Syndicate.index()], 11);
    }
}
