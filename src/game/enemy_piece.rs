//! The enemy pieces that Attack, Ambush and Assassinate offer to remove, as data the table reads
//! (#846): the decision panel draws them from it, and works no piece out from a choice's id or
//! its words.
use super::cash::{cash_words, held_piece};
use super::results::target_label;
use super::*;

/// The enemy piece that a choice removes or closes, or refuses to. Pieces of one faction, kind and
/// face in a space are alike but for the Cash they hold (R 4.5.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnemyPiece {
    pub faction: Faction,
    pub kind: Kind,
    pub state: State,
    /// The Cash that it holds, 0 for none. One refused choice may stand for several holders: then
    /// each of their amounts, from the least.
    pub holds: Vec<u8>,
}

impl EnemyPiece {
    /// It in words: "Government Base", "Syndicate Guerrilla · Active", "Government Police ·
    /// holding 1 or 2 Cash".
    pub fn label(&self) -> String {
        let (faction, kind, state) = (self.faction, self.kind, self.state);
        let piece = match kind {
            Kind::Base | Kind::Casino => target_label(faction, kind, state),
            _ => held_piece((faction, kind, state)),
        };
        match &self.holds[..] {
            [0] => piece,
            [least @ .., most] => {
                let mut amounts: Vec<String> = least.iter().map(u8::to_string).collect();
                amounts.push(cash_words(*most));
                format!("{piece} · holding {}", amounts.join(" or "))
            }
            [] => unreachable!("a choice stands for a piece"),
        }
    }
}

impl Choice {
    /// This choice for an enemy piece alike `group` that holds `cash`.
    pub(in crate::game) fn for_enemy(self, group: &Group, cash: u8) -> Self {
        self.for_enemies(group, vec![cash])
    }

    /// This one refused choice for every holder alike `group` in `space`.
    pub(in crate::game) fn for_holders(self, group: &Group, space: &Space) -> Self {
        let mut held = space.holders_of(group.piece());
        held.sort_unstable();
        held.dedup();
        self.for_enemies(group, held)
    }

    fn for_enemies(mut self, group: &Group, holds: Vec<u8>) -> Self {
        let (faction, kind, state) = group.piece();
        self.enemy = Some(EnemyPiece {
            faction,
            kind,
            state,
            holds,
        });
        self
    }
}
