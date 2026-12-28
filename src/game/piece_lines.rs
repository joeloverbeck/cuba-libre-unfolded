//! What a result item shows as pieces (#820): the selected design **D · Pieces first**
//! (`art/proposals/drawn-results`).
//!
//! The rules authority words each result ([`ResultItem`]) and, where the result places, moves,
//! turns or removes pieces or Cash, also states them here as data, in the one place that writes
//! the item. The interface draws these lines and never reads the words. Agents and the
//! development seat still get the words: the lines are not serialized.
use super::{CashDestination, CashPlacement, Faction, Kind, ResultItem, State};

/// Something that a result line draws: a piece with the face it shows, or Cash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Piece(Faction, Kind, State),
    Cash,
}

/// A token in a line with its number. It has none where the line has given it already: the same
/// pieces on their new face, and the holder that Cash leaves or reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub token: Token,
    pub count: Option<u8>,
}

impl Shown {
    /// `count` pieces of one faction, kind and face.
    pub(super) fn pieces(faction: Faction, kind: Kind, state: State, count: u8) -> Self {
        Self {
            token: Token::Piece(faction, kind, state),
            count: Some(count),
        }
    }

    pub(super) fn cash(count: u8) -> Self {
        Self {
            token: Token::Cash,
            count: Some(count),
        }
    }

    /// `count` cubes of Government.
    pub(super) fn cubes(kind: Kind, count: u8) -> Self {
        Self::pieces(Faction::Government, kind, State::Ordinary, count)
    }

    /// Troops and Police, as Government's Operations count them.
    pub(super) fn cube_mix(troops: u8, police: u8) -> [Self; 2] {
        [
            Self::cubes(Kind::Troops, troops),
            Self::cubes(Kind::Police, police),
        ]
    }

    /// Guerrillas of `faction`, by face: Underground, then Active.
    pub(super) fn guerrillas(faction: Faction, [underground, active]: [u8; 2]) -> [Self; 2] {
        [
            Self::pieces(faction, Kind::Guerrilla, State::Underground, underground),
            Self::pieces(faction, Kind::Guerrilla, State::Active, active),
        ]
    }

    /// The piece that holds or receives Cash.
    pub(super) fn holder(at: &CashPlacement) -> Self {
        Self {
            token: Token::Piece(at.faction, at.kind, at.state),
            count: None,
        }
    }
}

/// A line of a drawn result: its pieces, what they became, where they are and a few words.
/// "\[Active] 2 → \[Base] 1 **Oriente** · paid 1".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceLine {
    pub pieces: Vec<Shown>,
    /// What `pieces` became, after an arrow: their new face, what replaced them, or the piece
    /// that Cash went under. Empty where they became nothing else.
    pub became: Vec<Shown>,
    /// The space that they left, where they moved: its name, and after it the number of pieces there
    /// before and after where the item states them, "Havana (6 → 5)".
    pub from: Option<String>,
    /// The name of the space where it happened, or to which they moved.
    pub space: String,
    /// What the pieces do not say, part by part: "placed", "paid 1".
    pub words: Vec<String>,
}

impl PieceLine {
    /// `pieces` in the space named `space`, without those that count none.
    pub(super) fn new(space: &str, pieces: impl IntoIterator<Item = Shown>) -> Self {
        Self {
            pieces: some(pieces),
            became: vec![],
            from: None,
            space: space.to_owned(),
            words: vec![],
        }
    }

    /// `count` pieces that turned from one face to the other.
    pub(super) fn turned(
        space: &str,
        (faction, kind): (Faction, Kind),
        [from, to]: [State; 2],
        count: u8,
    ) -> Self {
        let turned = Shown {
            token: Token::Piece(faction, kind, to),
            count: None,
        };
        Self::new(space, [Shown::pieces(faction, kind, from, count)]).into_pieces([turned])
    }

    /// Syndicate's Casinos that closed in place (R 1.4.5).
    pub(super) fn closed(space: &str, count: u8) -> Self {
        let casinos = (Faction::Syndicate, Kind::Casino);
        Self::turned(space, casinos, [State::Open, State::Closed], count).say("closed")
    }

    /// `cash` that a removed holder leaves, or that is placed: under the piece that receives it,
    /// or back in Available (R 4.5.2).
    pub(super) fn cash(space: &str, cash: u8, to: &CashDestination) -> Self {
        match to {
            CashDestination::Available => Self::new(space, [Shown::cash(cash)]).say(TO_AVAILABLE),
            CashDestination::Holder(at) => Self::cash_under(space, cash, at),
        }
    }

    /// `cash` that goes under the piece `at`.
    pub(super) fn cash_under(space: &str, cash: u8, at: &CashPlacement) -> Self {
        Self::new(space, [Shown::cash(cash)]).into_pieces([Shown::holder(at)])
    }

    /// The pieces moved to this line's space from the one named `origin`.
    pub(super) fn from(mut self, origin: &str) -> Self {
        self.from = Some(origin.to_owned());
        self
    }

    /// The pieces became `pieces`.
    pub(super) fn into_pieces(mut self, pieces: impl IntoIterator<Item = Shown>) -> Self {
        self.became = some(pieces);
        self
    }

    /// Adds `words` after the space.
    pub(super) fn say(mut self, words: impl Into<String>) -> Self {
        self.words.push(words.into());
        self
    }

    /// Whether `other` says the same of other pieces in the same space, so that one line can
    /// hold both.
    fn joins(&self, other: &Self) -> bool {
        let plain = |line: &Self| line.became.is_empty() && line.from.is_none();
        plain(self) && plain(other) && self.space == other.space && self.words == other.words
    }
}

/// What a line says of pieces, or Cash, that go back to Available Forces.
pub(super) const TO_AVAILABLE: &str = "to Available";

/// `pieces` without those that count none.
fn some(pieces: impl IntoIterator<Item = Shown>) -> Vec<Shown> {
    let pieces = pieces.into_iter();
    pieces.filter(|shown| shown.count != Some(0)).collect()
}

impl ResultItem {
    /// The item, drawn as `line`.
    pub(super) fn drawn(self, line: PieceLine) -> Self {
        self.drawn_as(vec![line])
    }

    /// The item, drawn as `lines`; with none, a line of another item in its list draws it.
    pub(super) fn drawn_as(mut self, lines: Vec<PieceLine>) -> Self {
        self.lines = Some(lines);
        self
    }

    /// The lines of pieces that draw the item, or `None` where it is drawn in its words. Empty
    /// where a line of another item in the list draws it too.
    pub fn piece_lines(&self) -> Option<&[PieceLine]> {
        self.lines.as_deref()
    }

    /// The item's only line, which another item may join.
    fn one_line(&mut self) -> Option<&mut PieceLine> {
        match self.lines.as_deref_mut() {
            Some([line]) => Some(line),
            _ => None,
        }
    }
}

/// Puts the pieces of which neighbouring items say the same in the same space on one line, the
/// first item's: all that return to Available from Havana, or that are placed there.
pub(super) fn share_lines(items: &mut [ResultItem]) {
    let mut open: Option<usize> = None;
    for i in 0..items.len() {
        let Some(line) = items[i].one_line().cloned() else {
            // An item that another draws leaves the line before it open.
            if items[i]
                .lines
                .as_ref()
                .is_none_or(|lines| !lines.is_empty())
            {
                open = None;
            }
            continue;
        };
        let shared = open.and_then(|at| items[at].one_line());
        match shared.filter(|shared| shared.joins(&line)) {
            Some(shared) => {
                shared.pieces.extend(line.pieces);
                items[i].lines = Some(vec![]);
            }
            None => open = Some(i),
        }
    }
}
