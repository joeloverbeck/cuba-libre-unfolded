//! Pieces that a Base replaces while some of them hold Cash. Each holder is a removed piece, so its
//! owner says where the Cash goes (R 4.5.2) before the exchange commits. Train (R 3.2.1) and Rally
//! (R 3.3.1), paid or free, all ask here.
use super::{
    holder::Piece,
    leaving::{CashDestination, CashMoved, destinations},
    pick::Pick,
};
use crate::game::*;

/// A piece that a Base could replace: one that holds no Cash, or its group's `holder`-th that does,
/// with that Cash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game) struct Replaced {
    pub piece: Piece,
    pub holder: Option<(u8, u8)>,
}

impl Replaced {
    /// Every way to pick `count` pieces alike `piece` in `space` that leaves another position,
    /// each with its holders first.
    fn ways(space: &Space, piece: Piece, count: u8) -> Vec<Vec<Self>> {
        let pieces = |way: Pick| {
            let held = way.held(space).into_iter().map(|(_, cash)| cash);
            let holders = way.holders.iter().copied().zip(held).map(Some);
            let all = holders.chain(std::iter::repeat(None));
            all.take(count.into())
                .map(|holder| Self { piece, holder })
                .collect()
        };
        let ways = Pick::ways(space, piece, count).into_iter();
        ways.map(pieces).collect()
    }

    /// Every pair in `space` of a piece alike `first` and one alike `second` that leaves another
    /// position, those with the fewest holders first.
    pub fn pairs(space: &Space, first: Piece, second: Piece) -> Vec<[Self; 2]> {
        let mut pairs = vec![];
        if first == second {
            let two = Self::ways(space, first, 2).into_iter();
            pairs.extend(two.map(|two| [two[0], two[1]]));
        } else {
            for a in Self::ways(space, first, 1).concat() {
                let others = Self::ways(space, second, 1).concat().into_iter();
                pairs.extend(others.map(|b| [a, b]));
            }
        }
        pairs.sort_by_key(|pair| {
            let [a, b] = pair.map(|piece| piece.holder);
            let holders = usize::from(a.is_some()) + usize::from(b.is_some());
            (holders, a.is_none(), a, b)
        });
        pairs
    }
}

/// One of the exchange's pieces that holds Cash, and where that Cash goes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PendingHolderCash {
    pub kind: Kind,
    pub state: State,
    /// Its order among its group's holders in the space, from 1.
    pub holder: u8,
    #[serde(deserialize_with = "Option::deserialize")]
    pub destination: Option<CashDestination>,
    /// True if a voluntary removal took this holder from the map (even if another holder
    /// shifted into the same ordinal).
    pub obsolete: bool,
    /// True if Cash that moved since changed which piece the chosen destination's holder
    /// ordinal names.
    pub destination_obsolete: bool,
}

impl PendingHolderCash {
    /// The `holder`-th alike `piece`, its Cash still without a destination.
    pub(in crate::game) fn new((_, kind, state): Piece, holder: u8) -> Self {
        Self {
            kind,
            state,
            holder,
            destination: None,
            obsolete: false,
            destination_obsolete: false,
        }
    }

    /// Forgets where the Cash was to go.
    pub(in crate::game) fn ask_again(&mut self) {
        self.destination = None;
        self.destination_obsolete = false;
    }
}

/// An exchange still waiting for its commit, read against the pieces as they lie now.
pub(in crate::game) struct Exchange<'a> {
    pub space: &'a Space,
    /// How many pieces of each group the Base replaces.
    pub returns: [(Piece, u8); 2],
    /// Those among them that hold Cash.
    pub holders: &'a [PendingHolderCash],
}

/// Why an exchange cannot take the pieces that it chose any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game) enum Gone {
    /// A voluntary removal took a chosen holder.
    Removed,
    /// A chosen holder is not there.
    Absent,
    /// Too few of its pieces are left.
    TooFew,
}

/// Where the ordered walk over the chosen Cash destinations stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game) enum DestinationStage {
    /// Every walked slot has a destination the walked space still offers.
    Walked,
    /// This 0-based slot has no destination yet.
    Unassigned(usize),
    /// This 0-based slot's destination no longer applies. `marked` is true when Cash that moved
    /// since marked it obsolete; otherwise the walked space no longer offers it.
    Obsolete { slot: usize, marked: bool },
}

/// An exchange evaluated in order (R 4.5.2): its pieces leave, then each chosen Cash destination
/// applies in turn, so a later slot sees the holders an earlier slot's Cash created.
pub(in crate::game) struct ExchangeWalk {
    /// The Cash that each of the exchange's holders holds now.
    pub cash: Vec<u8>,
    /// The space after the exchange's removals and every walked Cash movement.
    pub space: Space,
    pub stage: DestinationStage,
}

impl ExchangeWalk {
    /// The 0-based slot of the holder whose Cash still needs a destination, a new one where the
    /// chosen one no longer applies.
    pub fn asks(&self) -> Option<usize> {
        match self.stage {
            DestinationStage::Walked => None,
            DestinationStage::Unassigned(slot) | DestinationStage::Obsolete { slot, .. } => {
                Some(slot)
            }
        }
    }
}

impl Exchange<'_> {
    /// Walks every chosen Cash destination.
    pub fn walk_all(&self) -> Result<ExchangeWalk, Gone> {
        self.walk(self.holders.len())
    }

    /// Walks the first `slots` chosen Cash destinations. It stops at the first slot whose
    /// destination is unassigned or obsolete.
    pub fn walk(&self, slots: usize) -> Result<ExchangeWalk, Gone> {
        let mut space = self.space.clone();
        let mut cash = vec![0; self.holders.len()];
        if self.holders.iter().any(|holder| holder.obsolete) {
            return Err(Gone::Removed);
        }
        for (piece, count) in self.returns {
            let own =
                |holder: &&PendingHolderCash| (holder.kind, holder.state) == (piece.1, piece.2);
            let holders = self.holders.iter().filter(own);
            let pick = Pick {
                piece,
                count,
                holders: holders.map(|holder| holder.holder).collect(),
            };
            let there = |&k: &u8| self.space.holder_index(piece, k).is_some();
            if !pick.holders.iter().all(there) {
                return Err(Gone::Absent);
            }
            let taken = space.take(&pick).ok_or(Gone::TooFew)?;
            let slots = self.holders.iter().zip(&mut cash);
            for ((_, slot), taken) in slots.filter(|(holder, _)| own(holder)).zip(taken) {
                *slot = taken;
            }
        }
        let mut stage = DestinationStage::Walked;
        for (slot, holder) in self.holders.iter().enumerate().take(slots) {
            let marked = holder.destination_obsolete;
            let Some(destination) = &holder.destination else {
                stage = match marked {
                    true => DestinationStage::Obsolete { slot, marked },
                    false => DestinationStage::Unassigned(slot),
                };
                break;
            };
            if marked || !destinations(&space).contains(destination) {
                stage = DestinationStage::Obsolete { slot, marked };
                break;
            }
            if let CashDestination::Holder(to) = destination {
                space.give_cash(to, cash[slot]);
            }
        }
        Ok(ExchangeWalk { cash, space, stage })
    }
}

/// Keeps `holders` with the pieces that they mean once Cash has moved in `space`. They are those
/// that hold Cash among the pieces that an exchange `returns` from there.
pub(in crate::game) fn exchange_follows(
    holders: &mut Vec<PendingHolderCash>,
    returns: [(Piece, u8); 2],
    space: &Space,
    moved: &CashMoved,
) {
    let (faction, ..) = returns[0].0;
    let from = moved.from.piece();
    let emptied = moved.from.holder.expect("the piece that held the Cash");
    let mut kept_piece = None;
    if moved.remained == 0 {
        for (slot, holder) in holders.iter_mut().enumerate() {
            if (faction, holder.kind, holder.state) != from || holder.obsolete {
                continue;
            }
            if holder.holder > emptied {
                holder.holder -= 1;
            } else if holder.holder == emptied && moved.left {
                holder.obsolete = true;
            } else if holder.holder == emptied {
                kept_piece = Some(slot);
            }
        }
        // The chosen piece stays in the exchange, and holds no Cash now.
        if let Some(slot) = kept_piece {
            holders.remove(slot);
            holders[slot..]
                .iter_mut()
                .for_each(PendingHolderCash::ask_again);
        }
        if kept_piece.is_none() {
            renumbered(holders, from, 0);
        }
    }
    let CashDestination::Holder(to) = &moved.to else {
        return;
    };
    if to.holder.is_some() {
        return;
    }
    // A piece without Cash took it, as the last of its group's holders.
    let piece = to.piece();
    let own = |holder: &&PendingHolderCash| {
        !holder.obsolete && (faction, holder.kind, holder.state) == piece
    };
    let returned = holders.iter().filter(own).count();
    let now = space.holders_of(piece).len();
    let replaced = returns.iter().find(|(group, _)| *group == piece);
    let without_cash = replaced.map_or(0, |(_, count)| usize::from(*count) - returned);
    if usize::from(space.free(piece)) < without_cash {
        // Too few of the others are left, so it is one of the exchange's pieces.
        holders.push(PendingHolderCash::new(piece, now as u8));
    } else {
        renumbered(holders, piece, now - 1 - returned);
    }
}

/// Marks each chosen destination alike `piece` whose order is above `kept`: another piece has that
/// order now. A destination counts its holders after the exchange's own have left.
fn renumbered(holders: &mut [PendingHolderCash], piece: Piece, kept: usize) {
    for holder in holders {
        if let Some(CashDestination::Holder(at)) = &holder.destination
            && at.piece() == piece
            && at.holder.is_some_and(|k| usize::from(k) > kept)
        {
            holder.destination_obsolete = true;
        }
    }
}
