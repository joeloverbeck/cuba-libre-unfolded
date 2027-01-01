use std::collections::BTreeSet;

use super::*;

pub(super) const SYNDICATE_MARCH: &str = "syndicate:march";
pub(super) const FINISH: &str = "march:finish";
pub(super) const RESOLVE_PLAN: &str = "march:resolve-plan";
/// The choice that removes a planned group: this, then its place in the plan.
pub(crate) const UNDO_PREFIX: &str = "march:undo:";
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
        cash: [Vec<u8>; 2],
    },
}

/// A March group is the combination of one origin and one final destination.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MovingGroup {
    pub(super) origin: String,
    pub(super) destination: String,
    pub(super) count: [u8; 2],
    /// Cash held by each Cash-holding Guerrilla in this group, by face, sorted descending.
    pub(super) cash: [Vec<u8>; 2],
}

impl MovingGroup {
    /// Guerrillas of `face` in this group that hold no Cash.
    fn bare(&self, face: usize) -> u8 {
        self.count[face] - self.cash[face].len() as u8
    }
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
    /// Destinations paid ahead for before a Launder, which cost nothing more when moving there
    /// (R 2.3.6).
    paid_destinations: Vec<String>,
    selection: MarchSelection,
    pub(super) activity: Option<SyndicateActivity>,
}

impl March {
    pub(super) fn open(faction: Faction) -> Self {
        Self {
            faction,
            groups: Vec::new(),
            resolved: Vec::new(),
            paid_destinations: Vec::new(),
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

    pub(super) fn at_origin(&self) -> bool {
        self.selection == MarchSelection::Origin
    }

    pub(super) fn has_moved(&self) -> bool {
        !self.resolved.is_empty()
    }

    pub(super) fn has_paid_ahead(&self) -> bool {
        !self.paid_destinations.is_empty()
    }

    pub(super) fn committed(&self) -> bool {
        self.has_moved() || self.has_paid_ahead()
    }

    pub(super) fn paid_ahead_unmoved(&self) -> impl Iterator<Item = &str> {
        self.paid_destinations
            .iter()
            .map(String::as_str)
            .filter(|id| !self.moved_to(id))
    }

    pub(crate) fn paid_destinations(&self) -> &[String] {
        &self.paid_destinations
    }

    pub(super) fn planned_groups_mut(&mut self) -> &mut [MovingGroup] {
        &mut self.groups
    }

    fn paid_destination(&self, id: &str) -> bool {
        self.paid_destinations.iter().any(|paid| paid == id)
    }

    /// The one destination a Limited March is bound to, once any has been paid, moved to, or
    /// planned (R 2.3.5).
    fn limited_destination(&self) -> Option<&str> {
        self.paid_destinations
            .first()
            .map(String::as_str)
            .or_else(|| self.resolved.first().map(|g| g.moved.destination.as_str()))
            .or_else(|| self.groups.first().map(|g| g.destination.as_str()))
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

    /// The groups planned and not moved yet, in the order planned: origin, destination, how
    /// many Guerrillas arrive Underground and Active, and the Cash carried by each face (R 3.3.2, 4.5.2).
    pub(crate) fn planned<'a>(
        &'a self,
        spaces: &'a [Space],
    ) -> impl Iterator<Item = (&'a Space, &'a Space, [u8; 2], [Vec<u8>; 2])> {
        let find = |id: &str| {
            let mut spaces = spaces.iter();
            let space = spaces.find(|space| space.id == id);
            space.expect("planned March space")
        };
        self.groups.iter().map(move |group| {
            let destination = find(&group.destination);
            let (arrived, arrived_cash) = arrival_with_cash(destination, group.count, &group.cash);
            (find(&group.origin), destination, arrived, arrived_cash)
        })
    }

    /// Each planned group as an ON COMMIT item.
    pub(super) fn group_items(&self, spaces: &[Space]) -> Vec<ResultItem> {
        self.planned(spaces)
            .map(|(origin, destination, arrived, arrived_cash)| {
                group_item(self.faction, origin, destination, arrived, &arrived_cash)
            })
            .collect()
    }

    pub(crate) fn group_texts(&self, spaces: &[Space]) -> Vec<String> {
        self.planned(spaces)
            .map(|(origin, destination, arrived, arrived_cash)| {
                route_text(origin, destination, arrived, &arrived_cash)
            })
            .collect()
    }

    /// A copy of this March with the Cash marker spent by a Launder removed from its planned
    /// groups when the marker's holder is among the moving Guerrillas (R 2.3.6, 4.5.2).
    pub(crate) fn without_laundered_cash(&self, spaces: &[Space], cash: &LaunderedCash) -> Self {
        let mut adjusted = self.clone();
        let Some(space) = spaces.iter().find(|s| s.id == cash.from.space) else {
            return adjusted;
        };
        let (piece, held) = (cash.from.piece(), cash.held);
        if piece.0 != self.faction || piece.1 != Kind::Guerrilla {
            return adjusted;
        }
        let face = usize::from(piece.2 == State::Active);
        let alike = space
            .holders_of(piece)
            .into_iter()
            .filter(|&h| h == held)
            .count()
            .saturating_sub(1);
        let mut planned: Vec<&mut Vec<u8>> = adjusted
            .groups
            .iter_mut()
            .filter(|g| g.origin == cash.from.space)
            .map(|g| &mut g.cash[face])
            .filter(|c| c.contains(&held))
            .collect();
        let count = |c: &&mut Vec<u8>| c.iter().filter(|&&one| one == held).count();
        if planned.iter().map(count).sum::<usize>() > alike {
            let carried = &mut *planned[0];
            if let Some(at) = carried.iter().position(|&one| one == held) {
                if held > 1 {
                    carried[at] -= 1;
                    carried.sort_unstable_by(|a, b| b.cmp(a));
                } else {
                    carried.remove(at);
                }
            }
        }
        adjusted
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

    /// Cash amounts of Cash-holding Guerrillas of `face` in `origin` not yet assigned to a
    /// planned group, sorted descending.
    fn unassigned_cash(&self, origin: &Space, face: usize) -> Vec<u8> {
        let piece = (self.faction, Kind::Guerrilla, FACES[face]);
        let mut holders = origin.holders_of(piece);
        for group in self.groups.iter().filter(|group| group.origin == origin.id) {
            for &amount in &group.cash[face] {
                let pos = holders
                    .iter()
                    .position(|&held| held == amount)
                    .expect("planned Cash holder is present");
                holders.remove(pos);
            }
        }
        holders.sort_unstable_by(|a, b| b.cmp(a));
        holders
    }

    /// Guerrillas of `face` in `origin` holding no Cash and not yet assigned to a planned group.
    fn unassigned_bare(&self, origin: &Space, face: usize) -> u8 {
        let piece = (self.faction, Kind::Guerrilla, FACES[face]);
        let assigned_bare: u8 = self
            .groups
            .iter()
            .filter(|group| group.origin == origin.id)
            .map(|group| group.bare(face))
            .sum();
        origin.free(piece) - assigned_bare
    }

    /// Note naming unassigned Cash holders in `origin` on faces that still have movable
    /// Guerrillas, or empty when none can carry Cash from here.
    fn origin_cash_note(&self, origin: &Space) -> String {
        let mut parts = Vec::new();
        for (face, label) in ["Underground", "Active"].into_iter().enumerate() {
            if self.remaining(origin, face) == 0 {
                continue;
            }
            let cash = self.unassigned_cash(origin, face);
            if cash.is_empty() {
                continue;
            }
            let held = if cash.len() > 1 && cash.iter().all(|&amount| amount == cash[0]) {
                format!("{} Cash each", cash[0])
            } else {
                let each: Vec<String> = cash.iter().map(u8::to_string).collect();
                format!("{} Cash", crate::game::said::and_list(&each))
            };
            parts.push(format!("{} {label} holding {held}", cash.len()));
        }
        if parts.is_empty() {
            return String::new();
        }
        format!(
            "Includes {} (Cash moves with its piece, R 4.5.2). ",
            parts.join(" and ")
        )
    }

    /// Drops uncommitted planned groups leaving `space` and cancels an open quantity selection
    /// leaving `space`, preserving planned groups from other origins.
    pub(super) fn clear_plan_in(&mut self, space: &str) {
        self.groups.retain(|group| group.origin != space);
        if matches!(&self.selection, MarchSelection::Quantity { origin, .. } if origin == space) {
            self.selection = MarchSelection::Origin;
        }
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
    /// `bribe.space`, which leaves `present` of them there by face (R 3.3.2, 4.5.4): already-moved
    /// Guerrillas never gain a second move, simultaneous opposite flips preserve each piece's
    /// moved identity, unmoved Underground Guerrillas stay Underground where possible, and
    /// uncommitted plans are cleared so counts cannot drift.
    pub(super) fn reconcile_bribe(&mut self, bribe: &bribe::Bribe, present: [u8; 2]) {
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
        let before = [0usize, 1]
            .map(|face| present[face] + removed[face] + flipped_out[face] - flipped_out[1 - face]);
        let moved = [0usize, 1].map(|face| {
            self.resolved
                .iter()
                .filter(|group| group.moved.destination == bribe.space)
                .map(|group| group.remaining_at_destination[face])
                .sum::<u8>()
        });
        let unmoved = [0usize, 1].map(|face| before[face] - moved[face]);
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

    /// Keeps `resolved`'s already-moved Guerrilla counts consistent when a Launder's free
    /// Operation changed `before` into `after`: flips preserve moved identity, and removals or
    /// departures take moved Guerrillas first so counts never exceed what remains on the board.
    pub(super) fn reconcile_spaces(&mut self, before: &[Space], after: &[Space]) {
        for (was, is) in before.iter().zip(after) {
            if was.pieces == is.pieces {
                continue;
            }
            let counts = |space: &Space| {
                [State::Underground, State::Active]
                    .map(|state| space.count((self.faction, Kind::Guerrilla, state)))
            };
            let b = counts(was);
            let a = counts(is);
            if b == a {
                continue;
            }
            let moved_here = |resolved: &[ResolvedGroup], face: usize| -> u8 {
                resolved
                    .iter()
                    .filter(|group| group.moved.destination == is.id)
                    .map(|group| group.remaining_at_destination[face])
                    .sum()
            };
            let moved = [moved_here(&self.resolved, 0), moved_here(&self.resolved, 1)];
            if moved == [0, 0] {
                continue;
            }
            // Flips between faces (e.g. free Terror/Attack activating Underground, or free Rally
            // flipping Active Underground) keep already-moved Guerrillas marked as moved.
            let mut shift = |from: usize, to: usize, amount: u8| {
                let mut left = amount;
                for group in self
                    .resolved
                    .iter_mut()
                    .filter(|group| group.moved.destination == is.id)
                {
                    let take = left.min(group.remaining_at_destination[from]);
                    left -= take;
                    group.remaining_at_destination[from] -= take;
                    group.remaining_at_destination[to] += take;
                }
            };
            if b[0] > a[0] && a[1] > b[1] {
                let flipped = (b[0] - a[0]).min(a[1] - b[1]).min(moved[0]);
                shift(0, 1, flipped);
            } else if b[1] > a[1] && a[0] > b[0] {
                let flipped = (b[1] - a[1]).min(a[0] - b[0]).min(moved[1]);
                shift(1, 0, flipped);
            }
            for (face, &present) in a.iter().enumerate() {
                let tracked = moved_here(&self.resolved, face);
                if tracked > present {
                    self.deduct_moved(&is.id, face, tracked - present);
                }
            }
        }
    }

    fn destination_allowed(&self, origin: &Space, destination: &Space, limited: bool) -> bool {
        adjacent(&origin.id, &destination.id)
            && (!limited
                || self
                    .limited_destination()
                    .is_none_or(|dest| dest == destination.id))
            && !self
                .resolved
                .iter()
                .map(|group| &group.moved)
                .chain(&self.groups)
                .any(|group| group.origin == origin.id && group.destination == destination.id)
    }
}

/// A group of `count` carrying `cash` that would go from `origin` to `destination`.
fn group_text(origin: &Space, destination: &Space, count: [u8; 2], cash: &[Vec<u8>; 2]) -> String {
    let (arrived, arrived_cash) = arrival_with_cash(destination, count, cash);
    route_text(origin, destination, arrived, &arrived_cash)
}

/// A group of `faction`'s that arrives as `arrived` carrying `cash`, planned or moved,
/// as a result item.
pub(super) fn group_item(
    faction: Faction,
    origin: &Space,
    destination: &Space,
    arrived: [u8; 2],
    cash: &[Vec<u8>; 2],
) -> ResultItem {
    let u_cash: u8 = cash[0].iter().sum();
    let a_cash: u8 = cash[1].iter().sum();
    let [ug, ac] = Shown::guerrillas(faction, arrived);
    let pieces = [ug, Shown::cash(u_cash), ac, Shown::cash(a_cash)];
    ResultItem::new(route_text(origin, destination, arrived, cash))
        .drawn(PieceLine::new(&destination.name, pieces).from(&origin.name))
}

fn route_text(
    origin: &Space,
    destination: &Space,
    arrived: [u8; 2],
    cash: &[Vec<u8>; 2],
) -> String {
    format!(
        "{} → {} · {}",
        origin.name,
        destination.name,
        faces_with_cash(arrived, cash)
    )
}

fn faces_with_cash(count: [u8; 2], cash: &[Vec<u8>; 2]) -> String {
    let part = |n: u8, label: &str, held: &[u8]| -> Option<String> {
        if n == 0 {
            return None;
        }
        let sum: u8 = held.iter().sum();
        Some(if sum == 0 {
            format!("{n} {label}")
        } else {
            format!("{n} {label} + {sum} Cash")
        })
    };
    match (
        part(count[0], "Underground", &cash[0]),
        part(count[1], "Active", &cash[1]),
    ) {
        (Some(u), Some(a)) => format!("{u}, {a}"),
        (Some(u), None) => u,
        (None, Some(a)) => a,
        (None, None) => faces(count),
    }
}

/// A group's Guerrillas by face, such as "2 Underground, 1 Active".
pub(super) fn faces(count: [u8; 2]) -> String {
    match count {
        [underground, 0] => format!("{underground} Underground"),
        [0, active] => format!("{active} Active"),
        [underground, active] => format!("{underground} Underground, {active} Active"),
    }
}

/// The faces and carried Cash with which a group enters `destination` (R 3.3.2, 4.5.2).
fn arrival_with_cash(
    destination: &Space,
    count: [u8; 2],
    cash: &[Vec<u8>; 2],
) -> ([u8; 2], [Vec<u8>; 2]) {
    if activates(destination, count) {
        let mut combined = cash[0].clone();
        combined.extend_from_slice(&cash[1]);
        combined.sort_unstable_by(|a, b| b.cmp(a));
        ([0, count[0] + count[1]], [Vec::new(), combined])
    } else {
        (count, cash.clone())
    }
}

fn cash_slug(cash: &[u8]) -> String {
    if cash.is_empty() {
        "0".into()
    } else {
        cash.iter().map(u8::to_string).collect::<Vec<_>>().join(",")
    }
}

fn parse_cash_slug(slug: &str) -> Result<Vec<u8>, &'static str> {
    if slug == "0" {
        return Ok(Vec::new());
    }
    let mut amounts = Vec::new();
    for part in slug.split(',') {
        let amount: u8 = part.parse().map_err(|_| "Invalid Cash amount.")?;
        if amount == 0 || amount > CASH_MARKERS {
            return Err("Invalid Cash amount.");
        }
        amounts.push(amount);
    }
    amounts.sort_unstable_by(|a, b| b.cmp(a));
    Ok(amounts)
}

fn group_action(count: [u8; 2], cash: &[Vec<u8>; 2]) -> String {
    let base = format!("march:group:{}:{}", count[0], count[1]);
    if cash[0].is_empty() && cash[1].is_empty() {
        base
    } else {
        format!(
            "{base}:cash:{}:{}",
            cash_slug(&cash[0]),
            cash_slug(&cash[1])
        )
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

    pub(super) fn march_cost(&self, march: &March) -> u8 {
        if self.operations.free() {
            return 0;
        }
        march
            .destinations()
            .filter(|id| {
                !march.moved_to(id)
                    && !march.paid_destination(id)
                    && self.march_space(id).terrain != Terrain::EconomicCenter
            })
            .count() as u8
    }

    /// Pays ahead for the unpaid City or Province destinations in the open March plan, before
    /// a Launder (R 2.3.6).
    pub(super) fn pay_for_march(&mut self) -> Result<(), String> {
        let march = self.operations.march().ok_or("March is not open.")?;
        let unpaid: Vec<String> = march
            .destinations()
            .filter(|id| {
                !march.moved_to(id)
                    && !march.paid_destination(id)
                    && self.march_space(id).terrain != Terrain::EconomicCenter
            })
            .map(str::to_owned)
            .collect();
        let cost = u8::try_from(unpaid.len()).map_err(|_| "Too many March destinations.")?;
        if cost == 0 {
            return Err("No unpaid March destination to pay for.".into());
        }
        self.operations.pay(cost, &mut self.resources);
        self.operations
            .march_mut()
            .expect("March is open")
            .paid_destinations
            .extend(unpaid);
        Ok(())
    }

    /// The moving groups of a March commit, read after any Laundered Cash marker has left.
    pub(super) fn march_commit_items(&self, action: &str) -> Vec<ResultItem> {
        if !matches!(action, FINISH | RESOLVE_PLAN) {
            return vec![];
        }
        let Some(march) = self.operations.march() else {
            return vec![];
        };
        march.group_items(&self.spaces)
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
            .map(|to| {
                u8::from(
                    !self.operations.free()
                        && to.terrain != Terrain::EconomicCenter
                        && !bare.moved_to(&to.id)
                        && !bare.paid_destination(&to.id),
                )
            })
            .min()
    }

    /// The cheapest move still available, ignoring any uncommitted plan (R 3.3.2, 4.5.2).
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

    pub(super) fn clear_march_plan_after_removal(&mut self, selection: &str) {
        if let Some(march) = self.operations.march_mut() {
            let (space, piece, quantity) =
                piece_selection(cash::plain_return(selection)).expect("accepted removal");
            if let Some((Kind::Guerrilla, state)) = removal_piece(piece) {
                let face = usize::from(state == State::Active);
                march.deduct_moved(space, face, quantity);
            }
            march.clear_plan();
        }
    }

    /// Reconciles an open March with Syndicate Guerrillas that Bribe just removed or flipped
    /// (R 3.3.2, 4.5.4).
    pub(super) fn update_march_after_bribe(&mut self, bribe: &bribe::Bribe) {
        let space = self.space_named(&bribe.space);
        let present = [State::Underground, State::Active]
            .map(|state| space.count((Faction::Syndicate, Kind::Guerrilla, state)));
        if let Some(march) = self.operations.march_mut() {
            march.reconcile_bribe(bribe, present);
        }
    }

    /// Drops uncommitted March plans from spaces where Profit added or removed Cash on a
    /// Syndicate Guerrilla so Syndicate re-plans with the new Cash holders.
    pub(super) fn clear_march_plan_on_profit(&mut self, spaces: &[String]) {
        if let Some(march) = self.operations.march_mut() {
            for space in spaces {
                march.clear_plan_in(space);
            }
        }
    }

    /// Keeps an open March consistent when Cash moves onto or off one of the marching
    /// faction's Guerrillas: drops uncommitted planned groups or a quantity selection leaving
    /// that space so the player re-plans with the new Cash holders.
    pub(in crate::game) fn march_follows(&mut self, moved: &cash::CashMoved) {
        let Some(march) = self.operations.march_mut() else {
            return;
        };
        let faction = march.faction;
        let touches_from = moved.from.faction == faction && moved.from.kind == Kind::Guerrilla;
        let touches_to = matches!(
            &moved.to,
            CashDestination::Holder(to) if to.faction == faction && to.kind == Kind::Guerrilla
        );
        if touches_from || touches_to {
            march.clear_plan_in(&moved.from.space);
        }
    }

    /// Drops an open March's uncommitted plans from `space` where some of the Cash of pieces that left
    /// it went to one of the marching faction's Guerrillas: a planned group names its Guerrillas by
    /// the Cash that they held.
    pub(in crate::game) fn march_received(&mut self, space: &str, cash: &[CashDisposition]) {
        let Some(march) = self.operations.march_mut() else {
            return;
        };
        let faction = march.faction;
        let to_it = |went: &CashDisposition| matches!(&went.destination, CashDestination::Holder(to) if to.piece().1 == Kind::Guerrilla && to.faction == faction);
        if cash.iter().any(to_it) {
            march.clear_plan_in(space);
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
                        let cash_note = march.origin_cash_note(origin);
                        choices.push(
                            self.offer(
                                &format!("march:origin:{}", origin.id),
                                format!("March from {}", origin.name),
                                true,
                                RULE,
                                format!(
                                    "{cash_note}Choose an adjacent destination after selecting this origin."
                                ),
                            )
                            .at(&origin.id, true),
                        );
                    }
                }
                let free = self.operations.free();
                let funded = self.resources[march.faction.index()] >= cost;
                let finish_supported =
                    (!march.groups.is_empty() || march.has_moved() || march.has_paid_ahead())
                        && funded;
                let caption = if march.groups.is_empty()
                    && (march.has_moved() || march.has_paid_ahead())
                {
                    "Settle March with the moves and Activity already resolved.".to_owned()
                } else if march.groups.is_empty() {
                    "Choose a moving group on the map before finishing.".to_owned()
                } else if !funded {
                    format!("The plan costs {cost}. Request Resources or remove a planned move.")
                } else if free {
                    format!(
                        "Commit all planned moves together (free, R 3.1.2). {}",
                        self.finishing().records(self.current_card)
                    )
                } else {
                    format!(
                        "Commit all planned moves together and pay {}.",
                        resources(cost)
                    )
                };
                let finish_label = if free {
                    "Finish March · free".to_owned()
                } else {
                    format!("Finish March · {}", resources(cost))
                };
                let mut finish = self
                    .offer(FINISH, finish_label, finish_supported, RULE, caption)
                    .refused_as(Refusal::Rules);
                let minimum = self.march_minimum_cost(march.faction, None);
                if march.groups.is_empty() && !march.has_moved() && !march.has_paid_ahead() {
                    if minimum.is_some_and(|minimum| {
                        free || minimum <= self.balance_after_transfers(march.faction)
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
                        || march.has_paid_ahead()
                        || minimum.is_some_and(|minimum| minimum <= balance.saturating_add(gain))
                };
                let before = match march.faction {
                    Faction::M26 => {
                        choices.extend(self.infiltrate_offer());
                        (!limited && self.may_use_infiltrate()).then_some("Infiltrate")
                    }
                    Faction::Directorio => {
                        choices.extend(self.subvert_offer(limited, can_move));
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
                choices.extend(self.launder_offer());
                let paid_so_far = self
                    .operations
                    .current()
                    .is_some_and(|operation| operation.paid() > 0);
                let resolve_for_launder = before.is_none()
                    && self.launder_possible()
                    && (!limited || cost > 0 || paid_so_far);
                if (before.is_some() || resolve_for_launder) && !march.groups.is_empty() {
                    let (label, rule, words) = match before {
                        Some(activity) => {
                            let label = if march.faction == Faction::Syndicate {
                                format!("Move before {activity} · {}", resources(cost))
                            } else {
                                format!("Move groups before {activity} · {}", resources(cost))
                            };
                            (
                                label,
                                "R 3.3.2, 4.1",
                                format!(
                                    "Commit these moves and keep March open. {activity} targets are checked on the new board."
                                ),
                            )
                        }
                        None => (
                            format!("Move before Launder · {}", resources(cost)),
                            "R 2.3.6, 3.3.2",
                            "Commit these moves and keep March open so Launder may follow.".into(),
                        ),
                    };
                    let resolve = self.offer(RESOLVE_PLAN, label, funded, rule, words);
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
                                group.count,
                                &group.cash,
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
                let free = self.operations.free();
                for destination in &self.spaces {
                    if march.destination_allowed(origin, destination, limited) {
                        let paid = march.moved_to(&destination.id)
                            || march.paid_destination(&destination.id)
                            || march
                                .groups
                                .iter()
                                .any(|group| group.destination == destination.id);
                        let price = u8::from(
                            !free && !paid && destination.terrain != Terrain::EconomicCenter,
                        );
                        let label = if free {
                            format!("March to {} · free", destination.name)
                        } else {
                            format!("March to {} · {}", destination.name, resources(price))
                        };
                        choices.push(
                            self.offer(
                                &format!("march:destination:{}", destination.id),
                                label,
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
                cash,
            } => {
                let origin_space = self.march_space(origin);
                let dest_space = self.march_space(destination);
                for (face, label) in ["Underground", "Active"].into_iter().enumerate() {
                    let remaining = march.remaining(origin_space, face);
                    if remaining == 0 {
                        continue;
                    }
                    let bare = march.unassigned_bare(origin_space, face);
                    let holders = march.unassigned_cash(origin_space, face);
                    let has_holders = !holders.is_empty();
                    let selected_bare = count[face] - cash[face].len() as u8;
                    let mut offer_bucket = |held_cash: Option<u8>, selected: u8, available: u8| {
                        let pick = match held_cash {
                            Some(c) => Some(format!("holding {c} Cash")),
                            None => has_holders.then(|| "no Cash".to_owned()),
                        };
                        let rule = if held_cash.is_some() {
                            "R 3.3.2, 4.5.2"
                        } else {
                            RULE
                        };
                        let action_id = |amount: u8| match held_cash {
                            Some(c) => format!("march:quantity:{face}:cash:{c}:{amount}"),
                            None => format!("march:quantity:{face}:{amount}"),
                        };
                        let ok_words = |amount: u8| match held_cash {
                            Some(c) => format!(
                                "{label} Guerrillas holding {c} Cash selected: {amount}. Their Cash moves with them (R 4.5.2)."
                            ),
                            None if has_holders => {
                                format!("{label} Guerrillas holding no Cash selected: {amount}.")
                            }
                            None => format!("{label} Guerrillas selected: {amount}."),
                        };
                        if let Some(amount) = selected.checked_sub(1) {
                            choices.push(
                                self.offer(
                                    &action_id(amount),
                                    format!("Select one fewer {label} · {amount} selected"),
                                    true,
                                    rule,
                                    ok_words(amount),
                                )
                                .picking(pick.as_deref())
                                .at(destination, true),
                            );
                        }
                        if selected < available.min(remaining) {
                            let amount = selected + 1;
                            let can_add = count[face] < remaining;
                            let words = if can_add {
                                ok_words(amount)
                            } else {
                                let bucket = match held_cash {
                                    Some(c) => format!("holding {c} Cash"),
                                    None => "holding no Cash".to_owned(),
                                };
                                format!(
                                    "Cannot add an {label} Guerrilla {bucket}: at most {remaining} {label} {} can still move from {} (others already moved; R 3.3.2). Deselect another {label} Guerrilla first.",
                                    if remaining == 1 {
                                        "Guerrilla"
                                    } else {
                                        "Guerrillas"
                                    },
                                    origin_space.name
                                )
                            };
                            let mut choice = self
                                .offer(
                                    &action_id(amount),
                                    format!("Select one more {label} · {amount} selected"),
                                    can_add,
                                    rule,
                                    words,
                                )
                                .picking(pick.as_deref())
                                .at(destination, true);
                            if !can_add {
                                choice = choice
                                    .after_step(format!("Select one fewer {label} Guerrilla"));
                            }
                            choices.push(choice);
                        }
                    };
                    if bare > 0 {
                        offer_bucket(None, selected_bare, bare);
                    }
                    let mut distinct = holders.clone();
                    distinct.dedup();
                    for held_cash in distinct {
                        let available_c = holders.iter().filter(|&&h| h == held_cash).count() as u8;
                        let selected_c =
                            cash[face].iter().filter(|&&h| h == held_cash).count() as u8;
                        offer_bucket(Some(held_cash), selected_c, available_c);
                    }
                }
                let total_cash: u8 = cash[0].iter().sum::<u8>() + cash[1].iter().sum::<u8>();
                let explanation = if total_cash == 0 {
                    "Set this group's move. It goes to its destination when March finishes."
                        .to_owned()
                } else {
                    let mut all_holders = cash[0].clone();
                    all_holders.extend_from_slice(&cash[1]);
                    let detail = if all_holders.len() == 1 {
                        format!(
                            "Its {} moves with it (R 4.5.2).",
                            cash::cash_words(total_cash)
                        )
                    } else {
                        let each: Vec<String> = all_holders.iter().map(u8::to_string).collect();
                        format!(
                            "Carried Cash: {} ({} Cash total, stays with its Guerrillas, R 4.5.2).",
                            crate::game::said::and_list(&each),
                            total_cash
                        )
                    };
                    format!(
                        "Set this group's move. It goes to its destination when March finishes. {detail}"
                    )
                };
                choices.push(
                    self.offer(
                        &group_action(*count, cash),
                        format!(
                            "Plan · {}",
                            group_text(origin_space, dest_space, *count, cash)
                        ),
                        count[0] + count[1] > 0,
                        if total_cash > 0 {
                            "R 3.3.2, 4.5.2"
                        } else {
                            RULE
                        },
                        explanation,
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
        if self.operations.laundered() {
            return self.laundered_back_choice("back-to-choice");
        }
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
                // Start with every unassigned Guerrilla from this origin up to its remaining
                // movable limit (when none already moved here, all bare and all Cash holders fit).
                let mut count = [0u8; 2];
                let mut cash = [Vec::new(), Vec::new()];
                for face in 0..2 {
                    let rem = march.remaining(space, face);
                    let bare = march.unassigned_bare(space, face);
                    let holders = march.unassigned_cash(space, face);
                    let take_bare = bare.min(rem);
                    let take_holders = usize::from(rem - take_bare).min(holders.len());
                    count[face] = take_bare + take_holders as u8;
                    cash[face] = holders[..take_holders].to_vec();
                }
                MarchSelection::Quantity {
                    origin: origin.clone(),
                    destination: (*destination).to_owned(),
                    count,
                    cash,
                }
            }
            (
                MarchSelection::Quantity {
                    origin,
                    destination,
                    count,
                    cash,
                },
                ["march", "quantity", face, amount],
            ) => {
                let face: usize = face.parse().map_err(|_| "Invalid Guerrilla face.")?;
                if face > 1 {
                    return Err("Invalid Guerrilla face.".into());
                }
                let amount: u8 = amount.parse().map_err(|_| "Invalid Guerrilla quantity.")?;
                let space = self.march_space(origin);
                let bare = march.unassigned_bare(space, face);
                let remaining = march.remaining(space, face);
                let holders_selected = cash[face].len() as u8;
                if amount > bare || amount + holders_selected > remaining {
                    return Err("Invalid Guerrilla quantity.".into());
                }
                let mut count = *count;
                count[face] = amount + holders_selected;
                MarchSelection::Quantity {
                    origin: origin.clone(),
                    destination: destination.clone(),
                    count,
                    cash: cash.clone(),
                }
            }
            (
                MarchSelection::Quantity {
                    origin,
                    destination,
                    count,
                    cash,
                },
                ["march", "quantity", face, "cash", held_cash, amount],
            ) => {
                let face: usize = face.parse().map_err(|_| "Invalid Guerrilla face.")?;
                if face > 1 {
                    return Err("Invalid Guerrilla face.".into());
                }
                let held_cash: u8 = held_cash.parse().map_err(|_| "Invalid Cash amount.")?;
                let amount: u8 = amount.parse().map_err(|_| "Invalid Guerrilla quantity.")?;
                let space = self.march_space(origin);
                let holders = march.unassigned_cash(space, face);
                let available_c = holders.iter().filter(|&&h| h == held_cash).count() as u8;
                if held_cash == 0 || available_c == 0 {
                    return Err("Invalid Cash amount.".into());
                }
                let remaining = march.remaining(space, face);
                let current_c = cash[face].iter().filter(|&&h| h == held_cash).count() as u8;
                let other_count = count[face] - current_c;
                if amount > available_c || other_count + amount > remaining {
                    return Err("Invalid Guerrilla quantity.".into());
                }
                let mut count = *count;
                let mut cash = cash.clone();
                cash[face].retain(|&h| h != held_cash);
                cash[face].extend(std::iter::repeat_n(held_cash, usize::from(amount)));
                cash[face].sort_unstable_by(|a, b| b.cmp(a));
                count[face] = other_count + amount;
                MarchSelection::Quantity {
                    origin: origin.clone(),
                    destination: destination.clone(),
                    count,
                    cash,
                }
            }
            (
                MarchSelection::Quantity {
                    origin,
                    destination,
                    count,
                    cash,
                },
                ["march", "group", u, a, rest @ ..],
            ) => {
                let parsed_count = [
                    u.parse::<u8>().map_err(|_| "Invalid March group.")?,
                    a.parse::<u8>().map_err(|_| "Invalid March group.")?,
                ];
                let (parsed_cash, expects_cash) = match rest {
                    [] => ([Vec::new(), Vec::new()], false),
                    ["cash", u_cash, a_cash] => {
                        ([parse_cash_slug(u_cash)?, parse_cash_slug(a_cash)?], true)
                    }
                    _ => return Err("Invalid March group.".into()),
                };
                let has_cash = !cash[0].is_empty() || !cash[1].is_empty();
                if parsed_count != *count
                    || parsed_cash != *cash
                    || has_cash != expects_cash
                    || count[0] + count[1] == 0
                {
                    return Err("Invalid March group.".into());
                }
                march.groups.push(MovingGroup {
                    origin: origin.clone(),
                    destination: destination.clone(),
                    count: *count,
                    cash: cash.clone(),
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
        // Take all groups (and their Cash holders) from their origins before adding any
        // arrivals. This keeps the plan independent of the order the player selected the groups.
        let mut taken: Vec<(MovingGroup, [Vec<u8>; 2])> = Vec::with_capacity(march.groups.len());
        for group in std::mem::take(&mut march.groups) {
            let origin = self
                .spaces
                .iter_mut()
                .find(|space| space.id == group.origin)
                .unwrap();
            let mut carried = [Vec::new(), Vec::new()];
            for (face_idx, face) in FACES.into_iter().enumerate() {
                let amount = group.count[face_idx];
                if amount == 0 {
                    continue;
                }
                let piece = (march.faction, Kind::Guerrilla, face);
                let held = origin.holders_of(piece);
                let mut used = vec![false; held.len()];
                let mut holders = Vec::with_capacity(group.cash[face_idx].len());
                for &wanted in &group.cash[face_idx] {
                    let at = held
                        .iter()
                        .enumerate()
                        .find(|&(i, &c)| !used[i] && c == wanted)
                        .map(|(i, _)| i)
                        .ok_or("A planned Cash holder is no longer there (R 4.5.2).")?;
                    used[at] = true;
                    holders.push(at as u8 + 1);
                }
                let moving = Pick {
                    piece,
                    count: amount,
                    holders,
                };
                carried[face_idx] = origin
                    .take(&moving)
                    .ok_or("Planned March Guerrillas are no longer there (R 3.3.2, 4.5.2).")?;
            }
            taken.push((group, carried));
        }
        for (group, carried) in taken {
            let destination = self
                .spaces
                .iter_mut()
                .find(|space| space.id == group.destination)
                .unwrap();
            let (arrived, arrived_cash) = arrival_with_cash(destination, group.count, &carried);
            for (face_idx, face) in FACES.into_iter().enumerate() {
                if arrived[face_idx] > 0 {
                    destination.put(
                        (march.faction, Kind::Guerrilla, face),
                        arrived[face_idx],
                        &arrived_cash[face_idx],
                    );
                }
            }
            march.resolved.push(ResolvedGroup {
                moved: MovingGroup {
                    origin: group.origin,
                    destination: group.destination,
                    count: arrived,
                    cash: arrived_cash,
                },
                remaining_at_destination: arrived,
            });
        }
        Ok(())
    }

    fn finish_march(&mut self, mut march: March) -> Result<(), String> {
        self.resolve_march_plan(&mut march)?;
        self.operations.set_steps(Steps::March(march));
        self.finish_operation();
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
