use std::collections::BTreeSet;

use super::*;

pub(super) const SYNDICATE_MARCH: &str = "syndicate:march";
pub(super) const FINISH: &str = "march:finish";
pub(super) const RESOLVE_PLAN: &str = "march:resolve-plan";
/// The choice that removes a planned group: this, then its place in the plan.
pub(crate) const UNDO_PREFIX: &str = "march:undo:";
const RULE: &str = "R 3.3.2";
const NO_MOVE_WITH_CASH: &str = "March has no move to accompany: each Guerrilla left holds Cash that no other piece there could take, and this build does not March with Cash yet.";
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

pub(super) fn adjacent(origin: &str, destination: &str) -> bool {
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
pub(crate) struct MovingGroup {
    pub(super) origin: String,
    pub(super) destination: String,
    pub(super) count: [u8; 2],
}

/// One resolved origin/destination group, `moved` with the faces it arrived with. Its
/// survivors have spent their move.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ResolvedGroup {
    moved: MovingGroup,
    remaining_at_destination: [u8; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct March {
    pub(super) faction: Faction,
    groups: Vec<MovingGroup>,
    resolved: Vec<ResolvedGroup>,
    selection: MarchSelection,
    pub(super) activity: Option<SyndicateActivity>,
}

impl March {
    pub(super) fn open(faction: Faction) -> Self {
        Self {
            faction,
            groups: Vec::new(),
            resolved: Vec::new(),
            selection: MarchSelection::Origin,
            activity: None,
        }
    }

    pub(super) fn with_activity(mut self) -> Self {
        self.activity = Some(SyndicateActivity::Unused);
        self
    }

    pub fn faction(&self) -> Faction {
        self.faction
    }

    pub(super) fn has_moved(&self) -> bool {
        !self.resolved.is_empty()
    }

    /// The groups that have moved, in the order they did, with the faces they arrived with.
    pub(super) fn moved(&self) -> impl Iterator<Item = &MovingGroup> {
        self.resolved.iter().map(|group| &group.moved)
    }

    fn moved_to(&self, destination: &str) -> bool {
        self.resolved
            .iter()
            .any(|group| group.moved.destination == destination)
    }

    #[cfg(feature = "tabletop")]
    pub(crate) fn instruction(&self) -> &'static str {
        match self.selection {
            MarchSelection::Origin if self.has_moved() => {
                "Choose another March origin or finish March."
            }
            MarchSelection::Origin if self.groups.is_empty() => "Choose a March origin on the map.",
            MarchSelection::Origin => "Choose another origin or finish March.",
            MarchSelection::Destination { .. } => "Choose an adjacent destination on the map.",
            MarchSelection::Quantity { .. } => "Choose a quantity and plan the group.",
        }
    }

    /// The groups planned and not moved yet, in the order planned: origin, destination, and how
    /// many Guerrillas arrive Underground and Active (R 3.3.2).
    pub(crate) fn planned<'a>(
        &'a self,
        spaces: &'a [Space],
    ) -> impl Iterator<Item = (&'a Space, &'a Space, [u8; 2])> {
        let find = |id: &str| {
            let mut spaces = spaces.iter();
            let space = spaces.find(|space| space.id == id);
            space.expect("planned March space")
        };
        self.groups.iter().map(move |group| {
            let destination = find(&group.destination);
            let arrived = arrival(destination, group.count);
            (find(&group.origin), destination, arrived)
        })
    }

    /// Each planned group as an ON COMMIT item.
    pub(super) fn group_items(&self, spaces: &[Space]) -> Vec<ResultItem> {
        self.planned(spaces)
            .map(|(origin, destination, arrived)| {
                group_item(self.faction, origin, destination, arrived)
            })
            .collect()
    }

    pub(crate) fn group_texts(&self, spaces: &[Space]) -> Vec<String> {
        self.planned(spaces)
            .map(|(origin, destination, arrived)| route_text(origin, destination, arrived))
            .collect()
    }

    pub(crate) fn resolved_group_count(&self) -> usize {
        self.resolved.len()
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
        let already_moved: u8 = self
            .resolved
            .iter()
            .filter(|group| group.moved.destination == origin.id)
            .map(|group| group.remaining_at_destination[face])
            .sum();
        present - assigned - already_moved
    }

    /// Removes `quantity` of `face` from already-moved Guerrillas in `space` first, so
    /// returning a piece preserves every move still possible with surviving pieces.
    pub(super) fn deduct_moved(&mut self, space: &str, face: usize, quantity: u8) {
        let mut left = quantity;
        for group in self
            .resolved
            .iter_mut()
            .filter(|group| group.moved.destination == space)
        {
            let removed = left.min(group.remaining_at_destination[face]);
            left -= removed;
            group.remaining_at_destination[face] -= removed;
        }
    }

    pub(super) fn clear_plan(&mut self) {
        self.groups.clear();
        self.selection = MarchSelection::Origin;
    }

    /// Reconciles `resolved` after Bribe removed or flipped this faction's Guerrillas in
    /// `bribe.space`, using pre-Bribe face counts `pre_present` (R 3.3.2, 4.5.4): already-moved
    /// Guerrillas never gain a second move, simultaneous opposite flips preserve each piece's
    /// moved identity, unmoved Underground Guerrillas stay Underground where possible, and
    /// uncommitted plans are cleared so counts cannot drift.
    pub(super) fn reconcile_bribe(&mut self, bribe: &bribe::Bribe, pre_present: [u8; 2]) {
        let mut removed = [0u8; 2];
        let mut flipped_out = [0u8; 2];
        for row in bribe
            .pieces
            .iter()
            .filter(|row| row.faction == self.faction && row.kind == Kind::Guerrilla)
        {
            let face = usize::from(row.state == State::Active);
            match row.effect {
                bribe::BribeEffect::Remove => removed[face] += row.count,
                bribe::BribeEffect::Flip => flipped_out[face] += row.count,
            }
        }
        if removed == [0, 0] && flipped_out == [0, 0] {
            return;
        }
        let moved = [0usize, 1].map(|face| {
            self.resolved
                .iter()
                .filter(|group| group.moved.destination == bribe.space)
                .map(|group| group.remaining_at_destination[face])
                .sum::<u8>()
        });
        let unmoved = [0usize, 1].map(|face| pre_present[face] - moved[face]);
        // Removals take moved Guerrillas first, preserving unmoved ones.
        let rem_moved = [0usize, 1].map(|face| removed[face].min(moved[face]));
        let surv_moved = [0usize, 1].map(|face| moved[face] - rem_moved[face]);
        let surv_unmoved =
            [0usize, 1].map(|face| unmoved[face] - (removed[face] - rem_moved[face]));
        // UG -> AC flips already-moved UG first; AC -> UG flips unmoved AC first.
        let flip_moved = [
            flipped_out[0].min(surv_moved[0]),
            flipped_out[1].saturating_sub(surv_unmoved[1]),
        ];
        for (face, count) in rem_moved.into_iter().enumerate() {
            self.deduct_moved(&bribe.space, face, count);
        }
        let mut out = flip_moved;
        for group in self
            .resolved
            .iter_mut()
            .filter(|group| group.moved.destination == bribe.space)
        {
            let g0 = out[0].min(group.remaining_at_destination[0]);
            let g1 = out[1].min(group.remaining_at_destination[1]);
            out[0] -= g0;
            out[1] -= g1;
            group.remaining_at_destination[0] = group.remaining_at_destination[0] - g0 + g1;
            group.remaining_at_destination[1] = group.remaining_at_destination[1] - g1 + g0;
        }
        self.clear_plan();
    }

    fn destination_allowed(&self, origin: &Space, destination: &Space, limited: bool) -> bool {
        adjacent(&origin.id, &destination.id)
            && (!limited
                || self
                    .groups
                    .first()
                    .is_none_or(|group| group.destination == destination.id))
            && !self
                .resolved
                .iter()
                .map(|group| &group.moved)
                .chain(&self.groups)
                .any(|group| group.origin == origin.id && group.destination == destination.id)
    }
}

/// A group of `count` that would go from `origin` to `destination`.
fn group_text(origin: &Space, destination: &Space, count: [u8; 2]) -> String {
    route_text(origin, destination, arrival(destination, count))
}

/// A group of `faction`'s that arrives as `arrived`, planned or moved, as a result item.
pub(super) fn group_item(
    faction: Faction,
    origin: &Space,
    destination: &Space,
    arrived: [u8; 2],
) -> ResultItem {
    let guerrillas = Shown::guerrillas(faction, arrived);
    ResultItem::new(route_text(origin, destination, arrived))
        .drawn(PieceLine::new(&destination.name, guerrillas).from(&origin.name))
}

fn route_text(origin: &Space, destination: &Space, arrived: [u8; 2]) -> String {
    format!(
        "{} → {} · {}",
        origin.name,
        destination.name,
        faces(arrived)
    )
}

/// A group's Guerrillas by face, such as "2 Underground, 1 Active".
pub(super) fn faces(count: [u8; 2]) -> String {
    match count {
        [underground, 0] => format!("{underground} Underground"),
        [0, active] => format!("{active} Active"),
        [underground, active] => format!("{underground} Underground, {active} Active"),
    }
}

/// The faces with which a group of `count` enters `destination` (R 3.3.2).
fn arrival(destination: &Space, count: [u8; 2]) -> [u8; 2] {
    if activates(destination, count) {
        [0, count[0] + count[1]]
    } else {
        count
    }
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

    pub(super) fn march_offer(&self, faction: Faction, limited: bool) -> Choice {
        let id = match faction {
            Faction::M26 => "march",
            Faction::Directorio => "directorio:march",
            Faction::Syndicate => SYNDICATE_MARCH,
            Faction::Government => unreachable!("Government has no March (R 3.2)"),
        };
        let selectable = self.spaces.iter().any(|space| {
            space.pieces.iter().any(|group| {
                group.faction == faction && group.kind == Kind::Guerrilla && group.count > 0
            })
        });
        let said = if !selectable {
            Said::stop(format!(
                "{} has no Guerrilla on the map to move.",
                faction.name()
            ))
        } else if limited {
            Said::colon(
                "Move Guerrillas from adjacent origins into one final destination. Pay 1 Resource for a City or Province, or 0 for an EC (R 2.3.5).",
            )
        } else {
            Said::colon(
                "Move Guerrillas into adjacent spaces. Pay 1 Resource per final City or Province, or 0 for an EC. Resources can be requested while executing.",
            )
        };
        self.offer(
            id,
            if limited {
                "March · Limited Operation"
            } else {
                "March · Operation"
            },
            selectable,
            RULE,
            said,
        )
        .refused_as(Refusal::NoGuerrilla)
    }

    fn march_cost(&self, march: &March) -> u8 {
        march
            .destinations()
            .filter(|id| {
                !march.moved_to(id) && self.march_space(id).terrain != Terrain::EconomicCenter
            })
            .count() as u8
    }

    /// `choice`, refused because the planned moves of `march` cost more than its faction
    /// has, with what helps: a Resource transfer where the givers can reach `cost`, else
    /// removing a planned move where a cheaper plan within their reach still moves a group.
    fn with_march_cost_remedy(&self, choice: Choice, march: &March, cost: u8) -> Choice {
        let mut choice = choice.refused_as(Refusal::Rules);
        let reach = self.balance_after_transfers(march.faction);
        // Once groups have moved, Finish settles them with nothing more planned.
        let settles = march.has_moved() && choice.action() == FINISH;
        if cost <= reach {
            choice.needs_transfer();
        } else if settles
            || self
                .cheapest_march_plan(march)
                .is_some_and(|cheapest| cheapest <= reach)
        {
            choice = choice.after_step("Remove a planned move");
        }
        choice
    }

    /// The cost of the cheapest plan that `march` could hold with its planned groups
    /// removed: one group, free where it goes to an economic center or where this March
    /// has already paid.
    fn cheapest_march_plan(&self, march: &March) -> Option<u8> {
        let bare = &March {
            groups: vec![],
            ..march.clone()
        };
        let limited = self.operations.limited();
        self.spaces
            .iter()
            .filter(|origin| bare.remaining(origin, 0) + bare.remaining(origin, 1) > 0)
            .flat_map(|origin| {
                self.spaces
                    .iter()
                    .filter(move |to| bare.destination_allowed(origin, to, limited))
            })
            .map(|to| u8::from(to.terrain != Terrain::EconomicCenter && !bare.moved_to(&to.id)))
            .min()
    }

    /// The cheapest move still available, ignoring any uncommitted plan. A Guerrilla whose
    /// Cash no other Guerrilla or cube in its space could take has none, since March does not
    /// carry Cash yet (#802).
    pub(super) fn march_minimum_cost(
        &self,
        faction: Faction,
        removed: Option<(&Space, &Group)>,
    ) -> Option<u8> {
        self.spaces
            .iter()
            .filter(|space| {
                let removed = removed
                    .filter(|(origin, group)| {
                        origin.id == space.id && group.kind == Kind::Guerrilla
                    })
                    .map(|(_, group)| group);
                let removed_count = removed.map_or(0, |group| group.count);
                let could_hold = |group: &&Group| !matches!(group.kind, Kind::Base | Kind::Casino);
                let holders = space.pieces.iter().filter(could_hold);
                let left = holders.map(|group| group.count).sum::<u8>() - removed_count;
                let cash_stays = left == 1
                    && space
                        .cash
                        .iter()
                        .any(|held| removed.is_none_or(|group| group.piece() != held.piece()));
                total(&space.pieces, faction, Kind::Guerrilla) > removed_count && !cash_stays
            })
            .flat_map(|origin| {
                self.spaces
                    .iter()
                    .filter(move |destination| adjacent(&origin.id, &destination.id))
            })
            .map(|destination| u8::from(destination.terrain != Terrain::EconomicCenter))
            .min()
    }

    /// Whether March has committed to a move and no Guerrilla can make one.
    pub(super) fn march_stranded(&self) -> bool {
        self.operations.march().is_some_and(|march| {
            self.operations.committed()
                && !march.has_moved()
                && self
                    .march_minimum_cost(march.faction, None)
                    .is_none_or(|cost| cost > self.resources[march.faction.index()])
        })
    }

    pub(super) fn clear_march_plan_after_removal(&mut self, selection: &str) {
        if let Some(march) = self.operations.march_mut() {
            let (space, piece, quantity) =
                piece_selection(construct::plain_return(selection)).expect("accepted removal");
            if let Some((Kind::Guerrilla, state)) = removal_piece(piece) {
                let face = usize::from(state == State::Active);
                march.deduct_moved(space, face, quantity);
            }
            march.clear_plan();
        }
    }

    /// Reconciles an open March with Syndicate Guerrillas that Bribe just removed or flipped
    /// (R 3.3.2, 4.5.4), using the pre-Bribe Syndicate Guerrilla counts in `bribe.space`.
    pub(super) fn update_march_after_bribe(&mut self, bribe: &bribe::Bribe, pre_present: [u8; 2]) {
        if let Some(march) = self.operations.march_mut() {
            march.reconcile_bribe(bribe, pre_present);
        }
    }

    /// Clears uncommitted March plans when Profit places Cash under a Syndicate Guerrilla in a
    /// planned origin (March does not carry Cash yet, #802).
    pub(super) fn clear_march_plan_on_cash(&mut self, placements: &[construct::CashPlacement]) {
        if let Some(march) = self.operations.march_mut() {
            let affects_planned = placements.iter().any(|p| {
                p.faction == march.faction
                    && p.kind == Kind::Guerrilla
                    && march.groups.iter().any(|g| g.origin == p.space)
            });
            if affects_planned {
                march.clear_plan();
            }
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
            MarchSelection::Origin => "No group left to move",
            MarchSelection::Destination { .. }
                if self.operations.limited() && !march.groups.is_empty() =>
            {
                "Limited March: one destination"
            }
            MarchSelection::Destination { .. } => "No adjacent destination",
            MarchSelection::Quantity { .. } => "Choose at destination",
        }
        .into()
    }

    pub(super) fn march_choices(&self, march: &March) -> Vec<Choice> {
        let limited = self.operations.limited();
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
                let finish_supported = (!march.groups.is_empty() || march.has_moved()) && funded;
                let mut caption = if march.groups.is_empty() && march.has_moved() {
                    "Settle March with the moves and Activity already resolved.".to_owned()
                } else if march.groups.is_empty() {
                    "Choose a moving group on the map before finishing.".to_owned()
                } else if !funded {
                    format!("The plan costs {cost}. Request Resources or remove a planned move.")
                } else {
                    format!(
                        "Commit all planned moves together and pay {}.",
                        resources(cost)
                    )
                };
                if finish_supported && march.faction == Faction::Syndicate {
                    let note = if march.groups.is_empty() {
                        self.cash_ask_note()
                    } else {
                        let mut after = self.clone();
                        let mut resolved = march.clone();
                        let _ = after.resolve_march_plan(&mut resolved);
                        after.cash_ask_note()
                    };
                    caption.push_str(&note);
                }
                let mut finish = self
                    .offer(
                        FINISH,
                        format!("Finish March · {}", resources(cost)),
                        finish_supported,
                        RULE,
                        caption,
                    )
                    .refused_as(Refusal::Rules);
                let minimum = self.march_minimum_cost(march.faction, None);
                if march.groups.is_empty() && !march.has_moved() {
                    if minimum.is_some_and(|minimum| {
                        minimum <= self.balance_after_transfers(march.faction)
                    }) {
                        finish = finish.after_step("Plan a March group");
                    }
                } else if !funded {
                    finish = self.with_march_cost_remedy(finish, march, cost);
                }
                choices.push(finish);
                let balance = self.resources[march.faction.index()];
                let can_move = |gain: u8| {
                    march.has_moved()
                        || minimum.is_some_and(|minimum| minimum <= balance.saturating_add(gain))
                };
                let before = match march.faction {
                    Faction::M26 => {
                        choices.extend(self.infiltrate_offer());
                        (!limited && self.may_use_infiltrate()).then_some("Infiltrate")
                    }
                    Faction::Directorio => {
                        let mut subvert = self.subvert_offer(limited, can_move);
                        // Only a Guerrilla held back by its Cash stands on the map without a
                        // move, and no Resources give it one (#802). 26July's Infiltrate can
                        // place a Guerrilla that March may move.
                        if minimum.is_none()
                            && !march.has_moved()
                            && let Some(offer) = &mut subvert
                        {
                            offer.explain(
                                "R 3.3.2, 4.5.2",
                                Said::words(NO_MOVE_WITH_CASH).gist(Gist::CashBlocks),
                            );
                            offer.remedies.clear();
                            offer.refusal = Some(Refusal::CashBlocked);
                        }
                        choices.extend(subvert);
                        (!limited && self.may_use_subvert()).then_some("Subvert")
                    }
                    Faction::Syndicate => {
                        choices.extend(self.use_profit_choice());
                        choices.extend(self.use_muscle_choice());
                        choices.extend(self.use_bribe_choice());
                        if limited {
                            choices.push(self.limited_profit_choice());
                            choices.push(self.limited_muscle_choice());
                            choices.push(self.limited_bribe_choice());
                        }
                        (!limited && self.syndicate_activity_unused()).then_some("Special Activity")
                    }
                    _ => None,
                };
                if let Some(activity) = before
                    && !march.groups.is_empty()
                {
                    let label = if march.faction == Faction::Syndicate {
                        format!("Move before {activity} · {}", resources(cost))
                    } else {
                        format!("Move groups before {activity} · {}", resources(cost))
                    };
                    let resolve = self.offer(
                        RESOLVE_PLAN,
                        label,
                        funded,
                        "R 3.3.2, 4.1",
                        format!(
                            "Commit these moves and keep March open. {activity} targets are checked on the new board."
                        ),
                    );
                    choices.push(if funded {
                        resolve
                    } else {
                        self.with_march_cost_remedy(resolve, march, cost)
                    });
                }
                for (index, group) in march.groups.iter().enumerate() {
                    choices.push(self.offer(
                        &format!("{UNDO_PREFIX}{index}"),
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
                        let paid = march.moved_to(&destination.id)
                            || march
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
                        "Set this group's move. It goes to its destination when March finishes.",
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
        if !self.operations.committed() {
            choices.push(self.march_back_choice(march));
        }
        choices
    }

    pub(super) fn march_back_choice(&self, march: &March) -> Choice {
        let mut back = self.offer(
            "back-to-choice",
            "Back to the action choice",
            true,
            "local policy",
            "Drop the March plan and return to the action choice. A pending request is withdrawn and completed transfers stand.",
        );
        back.owner = march.faction;
        back
    }

    pub(super) fn apply_march(&mut self, action: &str) -> Result<(), String> {
        let mut march = self
            .operations
            .march()
            .cloned()
            .ok_or("March is not open.")?;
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
            (MarchSelection::Origin, ["march", "resolve-plan"]) => {
                self.resolve_march_plan(&mut march)?;
                MarchSelection::Origin
            }
            (MarchSelection::Origin, ["march", "finish"]) => return self.finish_march(march),
            _ => return Err("Unknown March choice.".into()),
        };
        self.operations.set_steps(Steps::March(march));
        Ok(())
    }

    fn resolve_march_plan(&mut self, march: &mut March) -> Result<(), String> {
        let cost = self.march_cost(march);
        self.operations.pay(cost, &mut self.resources);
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
        for group in std::mem::take(&mut march.groups) {
            let destination = self
                .spaces
                .iter_mut()
                .find(|space| space.id == group.destination)
                .unwrap();
            let arrived = arrival(destination, group.count);
            for (face, amount) in FACES.into_iter().zip(arrived).filter(|(_, n)| *n > 0) {
                rally::adjust(
                    &mut destination.pieces,
                    march.faction,
                    Kind::Guerrilla,
                    face,
                    i16::from(amount),
                )?;
            }
            march.resolved.push(ResolvedGroup {
                moved: MovingGroup {
                    count: arrived,
                    ..group
                },
                remaining_at_destination: arrived,
            });
        }
        Ok(())
    }

    fn finish_march(&mut self, mut march: March) -> Result<(), String> {
        let syndicate = march.faction == Faction::Syndicate;
        self.resolve_march_plan(&mut march)?;
        self.operations.set_steps(Steps::March(march));
        if syndicate {
            self.record_or_ask_cash_owner();
        } else {
            self.finish_operation();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two groups that go both ways between two spaces, one Guerrilla each: no count changes
    /// and two faces do, which piece counts alone read as two flips. None of the 55,205 March
    /// previews that #754 compared, from explored states and matches, holds such a plan, so the
    /// board is prepared: an Active Directorio Guerrilla stands in Oriente, next to the
    /// Underground one in Camagüey Province.
    #[test]
    fn groups_that_march_both_ways_read_as_two_moves_and_no_flip() {
        let mut game = Game::opening();
        for action in ["pass", "directorio:march"] {
            game.apply(action).unwrap();
        }
        let guerrilla = |state| Group {
            faction: Faction::Directorio,
            kind: Kind::Guerrilla,
            state,
            count: 1,
        };
        game.available
            .iter_mut()
            .find(|group| (group.faction, group.kind) == (Faction::Directorio, Kind::Guerrilla))
            .unwrap()
            .count -= 1;
        game.spaces
            .iter_mut()
            .find(|space| space.id == "oriente")
            .unwrap()
            .pieces
            .push(guerrilla(State::Active));
        for action in [
            "march:origin:camaguey-province",
            "march:destination:oriente",
            "march:group:1:0",
            "march:origin:oriente",
            "march:destination:camaguey-province",
            "march:group:0:1",
        ] {
            game.apply(action).unwrap();
        }
        let moves = [
            "Directorio Resources 5 → 3",
            "Camagüey Province → Oriente · 1 Underground",
            "Oriente → Camagüey Province · 1 Active",
        ];
        let records = [
            "Records Operation Only (R 2.3.4)",
            "Directorio becomes Ineligible for card 18",
        ];
        for (commit, expected) in [
            (RESOLVE_PLAN, moves.to_vec()),
            (FINISH, [&moves[..], &records].concat()),
        ] {
            let offered = game
                .observe()
                .choices
                .into_iter()
                .find(|choice| choice.action() == commit)
                .unwrap();
            let preview = offered.preview.unwrap();
            let items: Vec<&str> = preview.on_commit.iter().map(|i| i.text.as_str()).collect();
            assert_eq!(items, expected, "{commit}");
            assert_eq!(
                (preview.removed, preview.flips),
                (vec![], vec![]),
                "{commit}"
            );

            let mut after = game.clone();
            after.apply(commit).unwrap();
            for (space, arrived) in [
                ("oriente", State::Underground),
                ("camaguey-province", State::Active),
            ] {
                assert!(
                    after
                        .march_space(space)
                        .pieces
                        .contains(&guerrilla(arrived)),
                    "{commit}: {space}"
                );
            }
            assert_eq!(after.available, game.available, "{commit}");
        }
    }

    /// After another faction's Event, 26July as 2nd Eligible "may execute an Operation, with a
    /// Special Activity if desired" (R 2.3.4). Play cannot bring this about yet: 26July is first
    /// on each card whose Event this build plays, so *Armored Cars* records Government's here.
    #[test]
    fn m26_marches_and_infiltrates_after_another_faction_s_event() {
        let mut game = crate::Start {
            current_card: 1,
            draw_deck: vec![2],
            ..crate::Start::standard(1)
        }
        .game()
        .unwrap();
        game.sequence
            .record(Faction::Government, CardActionKind::Event(None));
        for action in [
            "march",
            "march:origin:la-habana",
            "march:destination:matanzas",
            "march:group:1:0",
            "march:resolve-plan",
            "infiltrate",
            "infiltrate:santiago:replace",
            // 1 Resource to Directorio, 1 from Government, and a Guerrilla returned.
            "transfer",
            "give:2:1",
            "transfer",
            "ask:0:1",
            "authorize:1",
            "remove",
            "remove:sierra-maestra:underground:1",
            "done-removal",
            "march:origin:sierra-maestra",
            "march:destination:oriente",
            "march:group:1:0",
            "march:finish",
        ] {
            let seen = game.observe();
            let id = format!("{}:{action}", seen.revision);
            game.submit(seen.owner, seen.revision, &id)
                .unwrap_or_else(|why| panic!("{action}: {why}"));
        }
        let seen = game.observe();
        // 26July paid 1 Resource for each of Matanzas and Oriente.
        assert_eq!(seen.resources, [14, 8, 6, 15]);
        let held = |id: &str, faction, kind| {
            let space = seen.spaces.iter().find(|space| space.id == id).unwrap();
            total(&space.pieces, faction, kind)
        };
        assert_eq!(held("matanzas", Faction::M26, Kind::Guerrilla), 1);
        assert_eq!(held("oriente", Faction::M26, Kind::Guerrilla), 1);
        // Infiltrate took one of Santiago's 2 Police and placed a second Guerrilla.
        assert_eq!(held("santiago", Faction::Government, Kind::Police), 1);
        assert_eq!(held("santiago", Faction::M26, Kind::Guerrilla), 2);
        assert_eq!(
            seen.eligibility.recorded_box(Faction::M26),
            Some(SequenceBox::OperationAfterEvent)
        );
    }
}
