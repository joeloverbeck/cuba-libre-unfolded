//! Some pieces of a group, told apart by the Cash they hold, and what an action does to them. The
//! Cash stays with its piece whatever the piece does (R 4.5.2), so every action that turns pieces
//! which may hold Cash does it here, and so do Base exchanges, Reprisal's move, March's departures,
//! Garrison, Sweep, Transport, Muscle, every removal by another faction's action (`disposal`) and every
//! return of a faction's own pieces (`leaving`).
use super::{
    holder::{CashPlacement, Piece, holder_kind},
    leaving::HOLDER,
};
use crate::game::said::and_list;
use crate::game::*;

/// `count` pieces that are alike but for their Cash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::game) struct Pick {
    pub piece: Piece,
    pub count: u8,
    /// Which of the group's holders are among them, in their order. The others hold no Cash.
    pub holders: Vec<u8>,
}

/// A way to pick 1 piece of a group, as a choice names it.
pub(in crate::game) struct Way {
    /// What it adds to the choice's id: `:holder:<k>` for the group's `k`-th holder, or nothing
    /// for a piece without Cash and where there is only one way.
    pub id: String,
    /// What tells it from the other ways, where there are any: "no Cash", "holding 2 Cash".
    pub words: Option<String>,
    pub pick: Pick,
}

/// `action` without the `:holder:<k>` that a [`Way`] adds to it, and that `k`.
pub(in crate::game) fn split_holder(action: &str) -> (&str, Option<u8>) {
    let split = action.rsplit_once(HOLDER);
    let split = split.and_then(|(rest, k)| Some((rest, k.parse().ok()?)));
    split.map_or((action, None), |(rest, k)| (rest, Some(k)))
}

/// Canonical comma-separated Cash amounts for non-empty holder lists (sorted descending),
/// as Transport and Muscle `:cash:` action slugs use it.
pub(in crate::game) fn cash_slug(cash: &[u8]) -> String {
    cash.iter().map(u8::to_string).collect::<Vec<_>>().join(",")
}

/// Parses a non-empty comma-separated list of Cash amounts (`1..=CASH_MARKERS`), sorted descending.
pub(in crate::game) fn parse_cash_slug(slug: &str) -> Result<Vec<u8>, &'static str> {
    if slug.is_empty() {
        return Err("Invalid Cash amount.");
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

/// Total carried Cash named by an action's `:cash:<amounts>` suffix, or `0` if none.
#[cfg(feature = "tabletop")]
pub(crate) fn carried_cash(action: &str) -> u8 {
    action
        .split_once(":cash:")
        .and_then(|(_, slug)| parse_cash_slug(slug).ok())
        .map_or(0, |amounts| amounts.into_iter().sum())
}

/// Unassigned bare pieces of `piece` left in `space` after subtracting `planned_bare`.
pub(in crate::game) fn unassigned_bare(space: &Space, piece: Piece, planned_bare: u8) -> u8 {
    space.free(piece).saturating_sub(planned_bare)
}

/// Unassigned Cash-holding amounts of `piece` left in `space` after subtracting `planned_cash`,
/// sorted descending.
pub(in crate::game) fn unassigned_cash(
    space: &Space,
    piece: Piece,
    planned_cash: impl IntoIterator<Item = u8>,
) -> Vec<u8> {
    let mut holders = space.holders_of(piece);
    for amount in planned_cash {
        let pos = holders
            .iter()
            .position(|&held| held == amount)
            .expect("planned Cash holder is present");
        holders.remove(pos);
    }
    holders.sort_unstable_by(|a, b| b.cmp(a));
    holders
}

/// Applies a staged cube quantity step (`add`, `remove`, `cash:<c>:add`, `cash:<c>:remove`)
/// against `bare` unassigned bare cubes and `holders` unassigned Cash amounts, updating
/// `total` and `selected_cash` (sorted descending).
pub(in crate::game) fn step_cube_quantity(
    tail: &str,
    bare: u8,
    holders: &[u8],
    total: &mut u8,
    selected_cash: &mut Vec<u8>,
) -> Result<(), String> {
    let (cash_amount, add) = match tail {
        "add" => (None, true),
        "remove" => (None, false),
        other => {
            let rest = other
                .strip_prefix("cash:")
                .ok_or("Unknown quantity choice.")?;
            let (amt_str, op) = rest.split_once(':').ok_or("Unknown quantity choice.")?;
            let amt: u8 = amt_str.parse().map_err(|_| "Invalid Cash amount.")?;
            if amt == 0 || amt > CASH_MARKERS {
                return Err("Invalid Cash amount.".into());
            }
            let add = match op {
                "add" => true,
                "remove" => false,
                _ => return Err("Unknown quantity choice.".into()),
            };
            (Some(amt), add)
        }
    };
    match cash_amount {
        None => {
            let selected_bare = *total - selected_cash.len() as u8;
            if add && selected_bare < bare {
                *total += 1;
            } else if !add && selected_bare > 0 {
                *total -= 1;
            } else {
                return Err("Cube quantity is out of range.".into());
            }
        }
        Some(amount) => {
            let available = holders.iter().filter(|&&h| h == amount).count();
            let selected = selected_cash.iter().filter(|&&h| h == amount).count();
            if add && selected < available {
                *total += 1;
                selected_cash.push(amount);
                selected_cash.sort_unstable_by(|a, b| b.cmp(a));
            } else if !add && selected > 0 {
                let pos = selected_cash.iter().position(|&h| h == amount).unwrap();
                selected_cash.remove(pos);
                *total -= 1;
            } else {
                return Err("Cube quantity is out of range.".into());
            }
        }
    }
    Ok(())
}

/// Cash amounts held by the holders in `pick` in `space`, sorted descending.
pub(in crate::game) fn pick_cash_amounts(space: &Space, pick: &Pick) -> Vec<u8> {
    let mut amounts: Vec<u8> = pick.held(space).into_iter().map(|(_, cash)| cash).collect();
    amounts.sort_unstable_by(|a, b| b.cmp(a));
    amounts
}

/// Takes `count` pieces of `piece` from `space`, including holders carrying `cash` (each > 0),
/// and returns the carried Cash amounts. Leaves `space` unchanged on error.
pub(in crate::game) fn take_with_cash(
    space: &mut Space,
    piece: Piece,
    count: u8,
    cash: &[u8],
) -> Result<Vec<u8>, String> {
    if cash.len() > usize::from(count) {
        return Err("More Cash holders named than pieces moving (R 4.5.2).".into());
    }
    let held = space.holders_of(piece);
    let mut used = vec![false; held.len()];
    let mut holders = Vec::with_capacity(cash.len());
    for &wanted in cash {
        let Some(pos) = held
            .iter()
            .enumerate()
            .find(|&(i, &amount)| !used[i] && amount == wanted)
            .map(|(i, _)| i)
        else {
            return Err(format!(
                "{} does not have a matching Cash holder to move (R 4.5.2).",
                space.name
            ));
        };
        used[pos] = true;
        holders.push(pos as u8 + 1);
    }
    let pick = Pick {
        piece,
        count,
        holders,
    };
    space.take(&pick).ok_or_else(|| {
        format!(
            "{} does not have enough matching pieces to move (R 4.5.2).",
            space.name
        )
    })
}

/// Describes a slice of Cash-holding cubes (sorted descending) for origin explanations, e.g.
/// `"1 Troop holding 2 Cash"` or `"2 Troops holding 1 Cash each"`.
pub(in crate::game) fn held_cubes_words(kind: Kind, cash: &[u8]) -> Option<String> {
    if cash.is_empty() {
        return None;
    }
    let unit = match (kind, cash.len()) {
        (Kind::Troops, 1) => "Troop",
        (Kind::Troops, _) => "Troops",
        (Kind::Police, 1) => "Police cube",
        (Kind::Police, _) => "Police cubes",
        (_, 1) => "piece",
        (_, _) => "pieces",
    };
    let held = if cash.len() > 1 && cash.iter().all(|&amount| amount == cash[0]) {
        format!("{} Cash each", cash[0])
    } else {
        let each: Vec<String> = cash.iter().map(u8::to_string).collect();
        format!("{} Cash", and_list(&each))
    };
    Some(format!("{} {unit} holding {held}", cash.len()))
}

impl Pick {
    /// `count` pieces alike `piece` that hold no Cash.
    pub fn free(piece: Piece, count: u8) -> Self {
        Self {
            piece,
            count,
            holders: vec![],
        }
    }

    /// The group's `k`-th holder.
    pub fn holder(piece: Piece, k: u8) -> Self {
        Self {
            piece,
            count: 1,
            holders: vec![k],
        }
    }

    /// Every piece in `space` that is alike `piece`.
    pub fn all(space: &Space, piece: Piece) -> Self {
        Self {
            piece,
            count: space.count(piece),
            holders: (1..=space.holders_of(piece).len() as u8).collect(),
        }
    }

    /// Every way to pick `count` pieces alike `piece` in `space` that leaves another position,
    /// with the fewest holders first. Holders of equal Cash are alike, so the first of them
    /// stands for the others.
    pub fn ways(space: &Space, piece: Piece, count: u8) -> Vec<Self> {
        let held = space.holders_of(piece);
        let free = space.free(piece);
        let mut ways: Vec<Self> = vec![];
        let mut seen: Vec<Vec<u8>> = vec![];
        // A game has 4 Cash markers, so a group has at most 4 holders.
        for set in 0u32..1 << held.len() {
            let holders = (0..held.len()).filter(|i| set & (1 << i) != 0);
            let holders: Vec<u8> = holders.map(|i| i as u8 + 1).collect();
            let taken = holders.len() as u8;
            if taken > count || count - taken > free {
                continue;
            }
            let mut cash: Vec<u8> = holders.iter().map(|k| held[usize::from(k - 1)]).collect();
            cash.sort_unstable();
            if !seen.contains(&cash) {
                seen.push(cash);
                ways.push(Self {
                    piece,
                    count,
                    holders,
                });
            }
        }
        ways.sort_by_key(|way| way.holders.len());
        ways
    }

    /// Every way to pick 1 piece alike `piece` in `space`, as a choice names it.
    pub fn one(space: &Space, piece: Piece) -> Vec<Way> {
        let ways = Self::ways(space, piece, 1);
        let only = ways.len() == 1;
        let named = |pick: Self| Way {
            id: match pick.holders.first() {
                Some(k) if !only => format!("{HOLDER}{k}"),
                _ => String::new(),
            },
            words: (!only).then(|| pick.words(space)),
            pick,
        };
        ways.into_iter().map(named).collect()
    }

    /// The piece alike `piece` in `space` that the `holder` of a choice's id names.
    pub fn named(space: &Space, piece: Piece, holder: Option<u8>) -> Option<Self> {
        let id = holder.map_or(String::new(), |k| format!("{HOLDER}{k}"));
        let way = Self::one(space, piece)
            .into_iter()
            .find(|way| way.id == id)?;
        Some(way.pick)
    }

    /// One pick for each group among `rows`, which each name some pieces of a group in `space` and the
    /// Cash that every one of them holds. Pieces of a group leave together, whatever they hold.
    pub fn merged(space: &Space, rows: impl IntoIterator<Item = (Piece, u8, u8)>) -> Vec<Self> {
        let mut picks: Vec<Self> = vec![];
        for (piece, count, cash) in rows {
            let held = (1..).zip(space.holders_of(piece));
            let alike = held.filter(|&(_, held)| held == cash).map(|(k, _)| k);
            let holders = alike.take(count.into());
            if let Some(pick) = picks.iter_mut().find(|pick| pick.piece == piece) {
                pick.count += count;
                pick.holders.extend(holders);
                pick.holders.sort_unstable();
            } else {
                picks.push(Self {
                    piece,
                    count,
                    holders: holders.collect(),
                });
            }
        }
        picks
    }

    /// The holders among it, with the Cash that each holds in `space`.
    pub fn held(&self, space: &Space) -> Vec<(CashPlacement, u8)> {
        let held = space.holders_of(self.piece);
        let holder = |&k: &u8| {
            (
                space.placement(self.piece, Some(k)),
                held[usize::from(k) - 1],
            )
        };
        self.holders.iter().map(holder).collect()
    }

    /// The Cash that goes with it from `space`.
    pub fn cash(&self, space: &Space) -> u8 {
        self.held(space).iter().map(|(_, cash)| cash).sum()
    }

    /// What tells it from another pick of the same number in `space`: "no Cash", "holding 2 Cash",
    /// or for several pieces "holding 2 and 1 Cash, 2 no Cash".
    pub fn words(&self, space: &Space) -> String {
        let held = self.held(space);
        let each: Vec<String> = held.iter().map(|(_, cash)| cash.to_string()).collect();
        let free = self.count - held.len() as u8;
        match (each.is_empty(), free) {
            (true, _) => "no Cash".into(),
            (_, 0) => format!("holding {} Cash", and_list(&each)),
            _ => format!("holding {} Cash, {free} no Cash", and_list(&each)),
        }
    }
}

impl Space {
    /// Takes `pick` out of the space and returns the Cash that each holder among it held, or
    /// `None` where such pieces are not there.
    pub(in crate::game) fn take(&mut self, pick: &Pick) -> Option<Vec<u8>> {
        let free = pick.count.checked_sub(pick.holders.len() as u8)?;
        if free > self.free(pick.piece) {
            return None;
        }
        let at = pick
            .holders
            .iter()
            .map(|&k| self.holder_index(pick.piece, k));
        let mut at: Vec<usize> = at.collect::<Option<_>>()?;
        let cash = at.iter().map(|&index| self.cash[index].cash).collect();
        at.sort_unstable();
        at.dedup();
        if at.len() != pick.holders.len() {
            return None;
        }
        for index in at.into_iter().rev() {
            self.cash.remove(index);
        }
        if let Some(group) = self
            .pieces
            .iter_mut()
            .find(|group| group.piece() == pick.piece)
        {
            group.count -= pick.count;
        }
        self.pieces.retain(|group| group.count > 0);
        Some(cash)
    }

    /// Puts `count` pieces alike `piece` in the space, the first of them holding `cash`.
    pub(in crate::game) fn put(&mut self, piece: Piece, count: u8, cash: &[u8]) {
        debug_assert!(cash.len() <= usize::from(count), "each holder is a piece");
        if count == 0 {
            return;
        }
        let (faction, kind, state) = piece;
        match self.pieces.iter_mut().find(|group| group.piece() == piece) {
            Some(group) => group.count += count,
            None => self.pieces.push(Group {
                faction,
                kind,
                state,
                count,
            }),
        }
        let holders = cash.iter().map(|&cash| CashHolder {
            faction,
            kind,
            state,
            cash,
        });
        self.cash.extend(holders);
    }

    /// Turns `pick` to its face `to`, each piece with its Cash.
    pub(in crate::game) fn turn(&mut self, pick: &Pick, to: State) -> Result<(), String> {
        let (faction, kind, _) = pick.piece;
        let cash = self.take(pick).ok_or_else(|| {
            format!(
                "{} has no such {} {} to turn.",
                self.name,
                faction.name(),
                holder_kind(kind)
            )
        })?;
        self.put((faction, kind, to), pick.count, &cash);
        Ok(())
    }
}

impl Game {
    /// That the Cash of the pieces which `flips` turn on the way to `after` stays with them.
    pub(in crate::game) fn turned_cash(&self, after: &Game, flips: &[Flip]) -> Vec<Note> {
        let carried = |flip: &Flip| {
            let to = (flip.faction, flip.kind, flip.to);
            let held = |game: &Game| game.space_named(&flip.space).holders_of(to);
            // The holders that this face had are there still, unless one turned the other way.
            let mut arrived = held(after);
            for cash in held(self) {
                if let Some(at) = arrived.iter().position(|&held| held == cash) {
                    arrived.remove(at);
                }
            }
            arrived.iter().sum::<u8>()
        };
        let turned = flips.iter().map(|flip| (flip, carried(flip)));
        let turned: Vec<_> = turned.filter(|(_, cash)| *cash > 0).collect();
        let several = turned
            .iter()
            .any(|(flip, _)| flip.space != turned[0].0.space);
        let note = |(flip, cash): (&Flip, u8)| {
            let at = match several {
                true => format!("{}: ", self.space_named(&flip.space).name),
                false => String::new(),
            };
            let does = match flip.to {
                State::Underground => "moves Underground",
                _ => "turns Active",
            };
            let whose = flip.faction.name();
            let pieces = match flip.count {
                1 => "Guerrilla",
                _ => "Guerrillas",
            };
            let words = format!(
                "{at}{cash} Cash {does} with {whose}'s {pieces} and stays {whose}'s (R 4.5.2)."
            );
            Note::of(NoteKind::CarriedCash, words)
        };
        turned.into_iter().map(note).collect()
    }
}
