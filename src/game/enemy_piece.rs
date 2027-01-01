//! The enemy pieces that Attack, Ambush and Assassinate offer to remove, as data the table reads
//! (#846): the decision panel draws them from it, and works no piece out from a choice's id or
//! its words.
use super::cash::{held_piece, holding};
use super::results::target_label;
use super::*;

/// The enemy piece that a choice removes or closes, or refuses to. Pieces of one faction, kind and
/// face in a space are alike but for the Cash they hold (R 4.5.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnemyPiece {
    pub faction: Faction,
    pub kind: Kind,
    pub state: State,
    /// The Cash that it holds, 0 for none.
    pub holds: u8,
}

impl EnemyPiece {
    /// It in words: "Government Base", "Syndicate Guerrilla · Active", "Government Police ·
    /// holding 2 Cash".
    pub fn label(&self) -> String {
        let (faction, kind, state) = (self.faction, self.kind, self.state);
        let piece = match kind {
            Kind::Base | Kind::Casino => target_label(faction, kind, state),
            _ => held_piece((faction, kind, state)),
        };
        holding(piece, &[self.holds])
    }
}

impl Choice {
    /// This choice for an enemy piece alike `group` that holds `cash`.
    pub(in crate::game) fn for_enemy(mut self, group: &Group, holds: u8) -> Self {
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
