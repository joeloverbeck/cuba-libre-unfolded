//! Some pieces of a group, told apart by the Cash they hold, and what an action does to them. The
//! Cash stays with its piece whatever the piece does (R 4.5.2), so every action that turns pieces
//! or takes them from a space does it here.
use super::{
    holder::{CashPlacement, Piece, holder_kind},
    leaving::{HOLDER, cash_words},
};
use crate::game::*;

/// `count` pieces that are alike but for their Cash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::game) struct Pick {
    pub piece: Piece,
    pub count: u8,
    /// Which of the group's holders are among them, in their order. The others hold no Cash.
    pub holders: Vec<u8>,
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

    /// Every way to pick 1 piece alike `piece` in `space`, with what the choice of it adds to its
    /// action: `:holder:<k>` for the group's `k`-th holder, or nothing for a piece without Cash
    /// and where there is only one way.
    pub fn one(space: &Space, piece: Piece) -> Vec<(String, Self)> {
        let ways = Self::ways(space, piece, 1);
        let named = |way: Self, only: bool| {
            let holder = way.holders.first().filter(|_| !only);
            let id = holder.map_or(String::new(), |k| format!("{HOLDER}{k}"));
            (id, way)
        };
        let only = ways.len() == 1;
        ways.into_iter().map(|way| named(way, only)).collect()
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
    /// or for several pieces "1 holding 2 Cash, 1 no Cash".
    pub fn words(&self, space: &Space) -> String {
        let holding = |cash: u8| format!("holding {}", cash_words(cash));
        let free = self.count - self.holders.len() as u8;
        match self.held(space).as_slice() {
            [] => "no Cash".into(),
            [(_, cash)] if self.count == 1 => holding(*cash),
            held => {
                let each = held.iter().map(|(_, cash)| format!("1 {}", holding(*cash)));
                let free = (free > 0).then(|| format!("{free} no Cash"));
                each.chain(free).collect::<Vec<_>>().join(", ")
            }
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
