//! Pieces drawn beside words: how a result list, PLANNED and the Cash transfers draw a piece, and
//! the lines of the selected design **D · Pieces first** (#820, `art/proposals/drawn-results`).
//!
//! The rules authority states a result's pieces as data (`crate::PieceLine`), and this module
//! only arranges them: first the pieces, each kind with its number, then in one column for the
//! whole list the space in bold and a few words. An arrow between two pieces says what became
//! what. An item without pieces keeps its words. PLANNED's groups (#816) and the Cash transfers
//! (#821) draw the same [`Piece`]. The rows of The Twelve's and a paid Rally's popover, which
//! choose pieces and list no result, have their own graphics.
use super::choice::{Part, fig, rect};
use super::emblems;
use super::lettering::{Column, Face, line_width};
use super::palette::INK;
use super::results::LineKind;
use super::*;
use crate::{Kind, PieceLine, ResultItem, Shown, State, Token};
use std::ops::Range;
use unfolded_lettering::filled;

/// A piece's proportions at the height of one of PLANNED's lines, 38 frame units, from the
/// nodes `D · Moves as pieces` (`long-plans.figcraft`) and `D · Pieces first`
/// (`drawn-results.figcraft`).
mod at {
    pub const HEIGHT: f32 = 38.;
    pub const CYLINDER: f32 = 25.;
    pub const CUBE: f32 = 36.;
    /// The Active star on a Guerrilla: its left, top, width and height from the piece's own.
    pub const STAR: [f32; 4] = [4., 12.5, 17., 16.];
    /// The flat pieces' width and height, as parts of the line's piece height. They stand in its
    /// middle.
    pub const BASE: [f32; 2] = [1.32, 0.805];
    pub const CASINO: [f32; 2] = [1.36, 0.83];
    pub const CASH: [f32; 2] = [0.95, 0.95];
    /// Between a piece and its number, as a part of the piece height.
    pub const COUNT: f32 = 0.16;
    /// Between one kind and the next, each side of an arrow, and between the widest pieces of a
    /// list and its words, in frame units.
    pub const BETWEEN: f32 = 14.;
    pub const ARROW: f32 = 10.;
    pub const COLUMN: f32 = 22.;
}

/// A piece as the Available Forces ledger and the map's Casinos draw it, or Cash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Piece {
    Underground(Faction),
    Active(Faction),
    Troops,
    Police,
    Base(Faction),
    OpenCasino,
    ClosedCasino,
    Cash,
}

impl From<Token> for Piece {
    fn from(token: Token) -> Self {
        match token {
            Token::Cash => Self::Cash,
            Token::Piece(faction, kind, state) => match (kind, state) {
                (Kind::Troops, _) => Self::Troops,
                (Kind::Police, _) => Self::Police,
                (Kind::Base, _) => Self::Base(faction),
                (Kind::Casino, State::Open) => Self::OpenCasino,
                (Kind::Casino, _) => Self::ClosedCasino,
                (Kind::Guerrilla, State::Active) => Self::Active(faction),
                (Kind::Guerrilla, _) => Self::Underground(faction),
            },
        }
    }
}

impl Piece {
    /// The Guerrilla or cube that `at` names.
    pub(super) fn of(at: &crate::CashPlacement) -> Self {
        Token::Piece(at.faction, at.kind, at.state).into()
    }

    /// `cube` for Troops and Police, `cylinder` for a Guerrilla: a measure of the pieces that
    /// hold Cash.
    pub(super) fn either(self, cube: f32, cylinder: f32) -> f32 {
        match self {
            Self::Troops | Self::Police => cube,
            _ => cylinder,
        }
    }

    /// Its width and height in a line whose pieces are `height` high.
    pub(super) fn size(self, height: f32) -> [f32; 2] {
        match self {
            Self::Underground(_) | Self::Active(_) => [height * at::CYLINDER / at::HEIGHT, height],
            Self::Troops | Self::Police => [height * at::CUBE / at::HEIGHT, height],
            Self::Base(_) => at::BASE.map(|part| part * height),
            Self::OpenCasino | Self::ClosedCasino => at::CASINO.map(|part| part * height),
            Self::Cash => at::CASH.map(|part| part * height),
        }
    }

    /// The accepted graphics that draw it at `place` (left, top, width, height), each with its
    /// own: the piece, then the Active star where it has one.
    pub(super) fn images(self, place: [f32; 4]) -> impl Iterator<Item = (String, [f32; 4])> {
        let [x, y, w, h] = place;
        let file = match self {
            Self::Underground(faction) | Self::Active(faction) => {
                format!("atlas-available-{}-guerrilla.png", faction.slug())
            }
            Self::Troops => "atlas-available-troops.png".into(),
            Self::Police => "atlas-available-police.png".into(),
            Self::Base(faction) => format!("atlas-available-{}-base.png", faction.slug()),
            Self::OpenCasino => "atlas-casino-open.png".into(),
            Self::ClosedCasino => "atlas-casino-plain.png".into(),
            Self::Cash => "atlas-top-cash.png".into(),
        };
        let star = matches!(self, Self::Active(_)).then(|| {
            let [across, down] = [w / at::CYLINDER, h / at::HEIGHT];
            let [sx, sy, sw, sh] = at::STAR;
            let place = [x + sx * across, y + sy * down, sw * across, sh * down];
            ("atlas-active-star.png".to_owned(), place)
        });
        std::iter::once((file, place)).chain(star)
    }

    /// Draws it at `place` (frame units) in the panel, with the Active star where it has one.
    /// Returns what it drew.
    pub(super) fn draw(
        self,
        commands: &mut Commands,
        art: &Art,
        place: [f32; 4],
        part: String,
        s: f32,
        o: Vec2,
    ) -> Vec<Entity> {
        let mut part = Some(part);
        self.images(place)
            .enumerate()
            .map(|(over, (file, [x, y, w, h]))| {
                let z = 5 + i32::try_from(over).expect("a piece and its star");
                let icon = picture(commands, art, &file, rect(x, y, w, h), s, o, z);
                if let Some(part) = part.take() {
                    commands.entity(icon).insert(Part(part));
                }
                icon
            })
            .collect()
    }
}

/// How a surface sets a result list, in its own units.
#[derive(Clone, Copy, Debug)]
pub(super) struct Setting {
    /// The type size and the width of an item's words, and how those of an item without pieces
    /// name factions.
    pub column: Column,
    /// The height of a line.
    pub line: f32,
    /// The words' place below their line's top, and the pieces' with their height.
    pub words: f32,
    pub piece: [f32; 2],
    /// The surface's units to one frame unit, for the gaps between pieces.
    pub unit: f32,
}

/// Words of a line of pieces, from the line's own left and top.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Run {
    pub words: String,
    pub at: [f32; 2],
    pub bold: bool,
}

/// A line of pieces as a surface draws it, from its item's words' left and its top.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Laid {
    /// Each piece with its place: left, top, width and height.
    pub pieces: Vec<(Piece, [f32; 4])>,
    /// The pieces' numbers, and the arrow.
    pub counts: Vec<Run>,
    pub words: Vec<Run>,
    /// How many lines the words take.
    pub rows: usize,
    /// Its pieces moved from one space to another.
    pub moves: bool,
    /// The words alone, line by line, for tests.
    #[cfg(test)]
    pub said: String,
}

/// One drawn line of a result list: an item in words, or one of an item's lines of pieces.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Drawn {
    /// The item it draws, by its place in the list.
    pub item: usize,
    /// Its place among that item's lines, from 0.
    pub nth: usize,
    /// The factions that the column's words mentioned before it, so that a faction's first
    /// mention keeps its name and later ones are emblems (#60).
    pub before: [bool; 4],
    pub body: Body,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Body {
    /// The words, broken into the lines they draw.
    Words(String),
    Pieces(Laid),
}

impl Drawn {
    /// How many lines of the list it takes.
    pub(super) fn rows(&self) -> usize {
        match &self.body {
            Body::Words(words) => words.lines().count(),
            Body::Pieces(laid) => laid.rows,
        }
    }

    /// Whether it draws pieces that moved from one space to another.
    pub(super) fn moves(&self) -> bool {
        matches!(&self.body, Body::Pieces(laid) if laid.moves)
    }

    /// The mark before it in a list of `kind`: an item of several lines has one, on its first.
    pub(super) fn mark(&self, kind: LineKind) -> Option<&'static str> {
        kind.mark().filter(|_| self.nth == 0)
    }

    /// Its words as drawn, one line each.
    #[cfg(test)]
    pub(super) fn words(&self) -> &str {
        match &self.body {
            Body::Words(words) => words,
            Body::Pieces(laid) => &laid.said,
        }
    }

    /// The name of its part, where its item's is `name`.
    pub(super) fn part(&self, name: &str) -> String {
        match self.nth {
            0 => name.to_owned(),
            nth => format!("{name}:{}", nth + 1),
        }
    }
}

/// The lines that draw `items`, a list of `kind`. DONE keeps the order in which things were
/// done; ON COMMIT puts the lines of pieces first and the words after them. In a popover, `here`
/// is the space it opens on, which its lines do not name again. `seen` holds the factions
/// mentioned before the list, and afterwards those its words mention.
pub(super) fn drawn(
    kind: LineKind,
    items: &[ResultItem],
    setting: &Setting,
    here: Option<&str>,
    seen: &mut [bool; 4],
) -> Vec<Drawn> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    if kind.is_on_commit() {
        order.sort_by_key(|&item| items[item].piece_lines().is_none());
    }
    let every = items.iter().filter_map(ResultItem::piece_lines).flatten();
    let wide = every.map(|line| Pieces::of(line, setting).width);
    let column = wide.fold(0., f32::max) + at::COLUMN * setting.unit;
    let mut drawn = vec![];
    for item in order {
        let Some(lines) = items[item].piece_lines() else {
            let text = &items[item].text;
            let before = *seen;
            let words = setting.column.lines(text, seen).join("\n");
            emblems::segments_after(text, setting.column.naming, false, seen);
            drawn.push(Drawn {
                item,
                nth: 0,
                before,
                body: Body::Words(words),
            });
            continue;
        };
        drawn.extend(lines.iter().enumerate().map(|(nth, line)| Drawn {
            item,
            nth,
            before: *seen,
            body: Body::Pieces(laid(line, setting, column, here)),
        }));
    }
    drawn
}

/// What is wrong with the drawn lines of `items`: a piece or number that is not the authority's, a
/// line that does not fit its column, or words that stand on the pieces.
#[cfg(test)]
pub(super) fn misdrawn(kind: LineKind, items: &[ResultItem], setting: &Setting) -> Vec<String> {
    let mut wrong = vec![];
    let size = setting.column.size;
    let drawn = drawn(kind, items, setting, None, &mut [false; 4]);
    for (item, stated) in items.iter().enumerate() {
        let mut lines = drawn.iter().filter(|line| line.item == item);
        for stated in stated.piece_lines().unwrap_or_default() {
            let line = lines.next().expect("a line of pieces is drawn");
            let Body::Pieces(laid) = &line.body else {
                panic!("{stated:?} is drawn in words");
            };
            let shown = || stated.pieces.iter().chain(&stated.became);
            let pieces: Vec<Piece> = shown().map(|shown| shown.token.into()).collect();
            let number = |shown: &Shown| shown.count.map(|count| count.to_string());
            let mut numbers: Vec<String> = stated.pieces.iter().filter_map(number).collect();
            if !stated.became.is_empty() {
                numbers.push("→".into());
            }
            numbers.extend(stated.became.iter().filter_map(number));
            let counted: Vec<String> = laid.counts.iter().map(|run| run.words.clone()).collect();
            let right = |run: &Run| {
                let face = if run.bold { Face::Bold } else { Face::Regular };
                run.at[0] + line_width(face, size, &run.words)
            };
            let pieces_end = laid.pieces.iter().map(|(_, [x, _, w, _])| x + w);
            let pieces_end = pieces_end
                .chain(laid.counts.iter().map(right))
                .fold(0., f32::max);
            let end = laid.words.iter().map(right).fold(pieces_end, f32::max);
            if !laid.pieces.iter().map(|(piece, _)| *piece).eq(pieces)
                || counted != numbers
                || end > setting.column.width + 0.5
                || laid.words.iter().any(|run| run.at[0] < pieces_end)
            {
                wrong.push(format!("{stated:?} is drawn as {laid:?}, ending at {end}"));
            }
        }
        if stated.piece_lines().is_none() && lines.next().is_none() {
            wrong.push(format!("{:?} is not drawn", stated.text));
        }
    }
    wrong
}

/// A line's pieces, their numbers and the arrow, as placed from the line's left.
struct Pieces {
    pieces: Vec<(Piece, [f32; 4])>,
    counts: Vec<Run>,
    width: f32,
}

impl Pieces {
    fn of(line: &PieceLine, setting: &Setting) -> Self {
        let Setting { unit, column, .. } = *setting;
        let [top, height] = setting.piece;
        let mut placed = Self {
            pieces: vec![],
            counts: vec![],
            width: 0.,
        };
        placed.add(&line.pieces, setting, [top, height]);
        if !line.became.is_empty() {
            let x = placed.width + at::ARROW * unit;
            placed.counts.push(Run {
                words: "→".into(),
                at: [x, setting.words],
                bold: false,
            });
            placed.width = x + line_width(Face::Regular, column.size, "→") + at::ARROW * unit;
            placed.add(&line.became, setting, [top, height]);
        }
        placed
    }

    fn add(&mut self, shown: &[Shown], setting: &Setting, [top, height]: [f32; 2]) {
        for (n, shown) in shown.iter().enumerate() {
            if n > 0 {
                self.width += at::BETWEEN * setting.unit;
            }
            let piece = Piece::from(shown.token);
            let [w, h] = piece.size(height);
            let place = [self.width, top + (height - h) / 2., w, h];
            self.pieces.push((piece, place));
            self.width += w;
            let Some(count) = shown.count else { continue };
            let count = count.to_string();
            let x = self.width + at::COUNT * height;
            self.width = x + line_width(Face::Bold, setting.column.size, &count);
            self.counts.push(Run {
                words: count,
                at: [x, setting.words],
                bold: true,
            });
        }
    }
}

/// A piece of a line's words that no line break parts.
struct Unit {
    words: String,
    bold: bool,
}

/// The words of `line`: the space that its pieces left, the one where they are in bold, unless
/// it is `here`, then the rest, each part with the dot before it.
fn units(line: &PieceLine, here: Option<&str>, setting: &Setting, width: f32) -> Vec<Unit> {
    let mut units = vec![];
    let split = |units: &mut Vec<Unit>, words: &str, bold: bool| {
        units.extend(words.split(' ').map(|word| Unit {
            words: word.to_owned(),
            bold,
        }));
    };
    if let Some(from) = &line.from {
        split(&mut units, from, false);
        let last = units.last_mut().expect("a space has a name");
        last.words.push_str(" →");
    }
    if line.from.is_some() || here != Some(&*line.space) {
        split(&mut units, &line.space, true);
    }
    for part in &line.words {
        let part = if units.is_empty() {
            part.clone()
        } else {
            format!("· {part}")
        };
        if line_width(Face::Regular, setting.column.size, &part) <= width {
            units.push(Unit {
                words: part,
                bold: false,
            });
        } else {
            split(&mut units, &part, false);
        }
    }
    units
}

/// `line` with its words from `column` on, broken where a line is full.
fn laid(line: &PieceLine, setting: &Setting, column: f32, here: Option<&str>) -> Laid {
    let size = setting.column.size;
    let width = setting.column.width - column;
    let face = |bold: bool| if bold { Face::Bold } else { Face::Regular };
    let space = line_width(Face::Regular, size, " ");
    let units = units(line, here, setting, width);
    let wide: Vec<f32> = (units.iter())
        .map(|unit| line_width(face(unit.bold), size, &unit.words))
        .collect();
    let drawn = |run: Range<usize>| {
        let gaps = space * (run.len() as f32 - 1.);
        wide[run].iter().sum::<f32>() + gaps
    };
    let Pieces { pieces, counts, .. } = Pieces::of(line, setting);
    let mut words: Vec<Run> = vec![];
    let lines = filled(units.len(), |_| width, drawn);
    let rows = lines.len().max(1);
    #[cfg(test)]
    let mut said: Vec<String> = vec![];
    for (row, line) in lines.into_iter().enumerate() {
        let top = setting.words + setting.line * row as f32;
        let mut x = column;
        #[cfg(test)]
        said.push(
            units[line.clone()]
                .iter()
                .map(|unit| &*unit.words)
                .collect::<Vec<_>>()
                .join(" "),
        );
        for unit in line {
            let Unit {
                words: unit_words,
                bold,
            } = &units[unit];
            match words.last_mut() {
                Some(run) if run.bold == *bold && run.at[1] == top => {
                    run.words.push(' ');
                    run.words.push_str(unit_words);
                }
                _ => words.push(Run {
                    words: unit_words.clone(),
                    at: [x, top],
                    bold: *bold,
                }),
            }
            x += wide[unit] + space;
        }
    }
    Laid {
        pieces,
        counts,
        words,
        rows,
        moves: line.from.is_some(),
        #[cfg(test)]
        said: said.join("\n"),
    }
}

impl Laid {
    /// The part names of its runs, where the line's is `name`: its first words carry it, or its
    /// first number where it has no words.
    pub(super) fn parts(&self, name: &str) -> impl Iterator<Item = (String, bool, &Run)> {
        let main = if self.words.is_empty() {
            0
        } else {
            self.counts.len()
        };
        let name = name.to_owned();
        let runs = self.counts.iter().chain(&self.words);
        runs.enumerate().map(move |(n, run)| {
            let main = n == main;
            let part = if main {
                name.clone()
            } else {
                format!("{name}-text:{}", n + 1)
            };
            (part, main, run)
        })
    }

    /// Draws it in the panel, its words' left and top at `[x, y]` (frame units). Its first words
    /// carry `name` and `kind` for the development seat. Returns what it drew.
    #[allow(clippy::too_many_arguments)] // The line, its place, its name and the shared layout.
    pub(super) fn draw(
        &self,
        commands: &mut Commands,
        art: &Art,
        [x, y]: [f32; 2],
        size: f32,
        (name, kind): (&str, LineKind),
        s: f32,
        o: Vec2,
    ) -> Vec<Entity> {
        let mut drawn = vec![];
        for (n, (piece, [left, top, w, h])) in (1..).zip(&self.pieces) {
            let place = [x + left, y + top, *w, *h];
            let part = format!("{name}-piece:{n}");
            drawn.extend(piece.draw(commands, art, place, part, s, o));
        }
        for (part, main, run) in self.parts(name) {
            let face = if run.bold { Face::Bold } else { Face::Regular };
            let place = [x - fig::ROW_X + run.at[0], y + run.at[1], size];
            let words = planned::words(commands, art, &run.words, place, (face, INK), part, s, o);
            if main {
                commands.entity(words).insert(kind);
            }
            drawn.push(words);
        }
        drawn
    }

    /// Draws it in a popover inside `parent`, a node at its words' left and top, at `scale` window
    /// pixels to one of the popover's units.
    #[allow(clippy::too_many_arguments)] // The line, its place, its name and the faces.
    pub(super) fn draw_in(
        &self,
        commands: &mut Commands,
        art: &Art,
        parent: Entity,
        size: f32,
        (name, kind): (Option<&str>, LineKind),
        bold: &Handle<Font>,
        scale: f32,
    ) {
        let node = |[x, y]: [f32; 2]| Node {
            position_type: PositionType::Absolute,
            left: px(x * scale),
            top: px(y * scale),
            ..default()
        };
        for (n, (piece, place)) in (1..).zip(&self.pieces) {
            for (over, (file, [x, y, w, h])) in piece.images(*place).enumerate() {
                let mut icon = commands.spawn((
                    ImageNode::new(art.images[&file].clone()),
                    Node {
                        width: px(w * scale),
                        height: px(h * scale),
                        ..node([x, y])
                    },
                    Pickable::IGNORE,
                    ChildOf(parent),
                ));
                if let (0, Some(name)) = (over, name) {
                    icon.insert(popover::Part(format!("{name}-piece:{n}")));
                }
            }
        }
        for (part, main, run) in self.parts(name.unwrap_or_default()) {
            let font = if run.bold { bold } else { &art.font }.clone();
            let mut words = commands.spawn((
                Text::new(run.words.clone()),
                emblems::Plain(run.words.clone()),
                TextFont {
                    font: font.into(),
                    font_size: (size * scale).into(),
                    ..default()
                },
                TextColor(INK),
                TextLayout::no_wrap(),
                node(run.at),
                Pickable::IGNORE,
                ChildOf(parent),
            ));
            if main {
                words.insert(kind);
            }
            if name.is_some() {
                words.insert(popover::Part(part));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each piece is drawn with its own faction's, kind's and face's graphic, as the Available
    /// Forces ledger and the map's Casinos show it, and only an Active Guerrilla has the star.
    #[test]
    fn each_piece_has_its_own_graphic() {
        use Faction::*;
        use State::*;
        let piece = |faction, kind, state| Token::Piece(faction, kind, state);
        let star = "atlas-active-star.png";
        for (token, files) in [
            (
                piece(Government, Kind::Troops, Ordinary),
                &["atlas-available-troops.png"][..],
            ),
            (
                piece(Government, Kind::Police, Ordinary),
                &["atlas-available-police.png"],
            ),
            (
                piece(Government, Kind::Base, Ordinary),
                &["atlas-available-government-base.png"],
            ),
            (
                piece(M26, Kind::Guerrilla, Underground),
                &["atlas-available-26july-guerrilla.png"],
            ),
            (
                piece(M26, Kind::Guerrilla, Active),
                &["atlas-available-26july-guerrilla.png", star],
            ),
            (
                piece(M26, Kind::Base, Ordinary),
                &["atlas-available-26july-base.png"],
            ),
            (
                piece(Directorio, Kind::Guerrilla, Underground),
                &["atlas-available-directorio-guerrilla.png"],
            ),
            (
                piece(Directorio, Kind::Guerrilla, Active),
                &["atlas-available-directorio-guerrilla.png", star],
            ),
            (
                piece(Directorio, Kind::Base, Ordinary),
                &["atlas-available-directorio-base.png"],
            ),
            (
                piece(Syndicate, Kind::Guerrilla, Underground),
                &["atlas-available-syndicate-guerrilla.png"],
            ),
            (
                piece(Syndicate, Kind::Guerrilla, Active),
                &["atlas-available-syndicate-guerrilla.png", star],
            ),
            (
                piece(Syndicate, Kind::Casino, Open),
                &["atlas-casino-open.png"],
            ),
            (
                piece(Syndicate, Kind::Casino, Closed),
                &["atlas-casino-plain.png"],
            ),
            (Token::Cash, &["atlas-top-cash.png"]),
        ] {
            let drawn = Piece::from(token).images([0., 0., 25., 38.]);
            let drawn: Vec<String> = drawn.map(|(file, _)| file).collect();
            assert_eq!(drawn, files, "{token:?}");
        }
    }
}
