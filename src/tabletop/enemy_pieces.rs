//! The enemy pieces that Attack, Ambush and Assassinate may remove, as the decision panel lists
//! them (#846): the selected design **E · What can be removed, and what cannot**
//! (`art/proposals/enemy-pieces`, CHOICE.md).
//!
//! The list stands above the option rows. First stand the pieces that can be removed now, a line
//! for each owner, each piece a button that pins its choice as an option row pins its option.
//! Below them, on a band, stand those that cannot, a line for each reason. Pieces alike in
//! owner, kind, face and Cash share one place, since taking any of them leaves the same position.
//!
//! The rules authority offers the choices and says which piece each stands for
//! ([`crate::EnemyPiece`]). This module only arranges them.
use super::cash_transfers;
use super::choice::{self, Part, fig, rect, rs};
use super::emblems;
use super::lettering::{Face, line_width};
use super::palette::{DESK, INK, QUIET};
use super::pieces::Piece;
use super::planned;
use super::*;
use crate::{Choice, EnemyPiece, Kind, Observation, Token};

/// Sizes and places in the panel's frame units, from the node `E · What can be removed, and what
/// cannot` in `art/proposals/enemy-pieces/enemy-pieces.figcraft`. Places across are from the
/// rows' left, and places down from the top of their line.
mod at {
    /// How far the first heading stands above the place of the first option row, and from a
    /// heading to its first line.
    pub const ABOVE: f32 = 8.;
    pub const HEADING: f32 = 42.;
    /// The height of an owner's line, and the space between two.
    pub const LINE: f32 = 80.;
    pub const LINES_GAP: f32 = 6.;
    /// An owner's emblem: its left, top and size.
    pub const EMBLEM: [f32; 3] = [0., 17., 46.];
    /// A line's name: its left, its type size, and its top in an owner's line and in a reason's.
    pub const NAME: [f32; 4] = [54., 36.45, 17., 10.];
    /// From the widest reason, with its lock, to the first button.
    pub const AFTER_NAME: f32 = 24.;
    /// A piece's height, and its place in its button from the left and the top.
    pub const PIECE: [f32; 2] = [62., 9.];
    /// The Cash that a piece holds stands behind it: its top from the piece's, how far the first
    /// one shows past the piece, and each other one past the one before.
    pub const CASH: [f32; 3] = [8., 44., 18.];
    /// Between two buttons.
    pub const BUTTONS_GAP: f32 = 6.;
    /// The band: its space above it, from its top to its heading, below its last line, and how
    /// far it reaches past the rows on each side.
    pub const BAND: [f32; 4] = [10., 14., 6., 20.];
    /// The height of a reason's line.
    pub const REASON: f32 = 72.;
    /// The lock before a reason: its left, top, width and height.
    pub const LOCK: [f32; 4] = [1., 13., 43.1, 38.];
    /// The pieces that cannot be removed: the first one's left from the first button's, their
    /// top, the space between two, and the space more between two owners'.
    pub const KEPT: [f32; 4] = [9., 1., 22., 14.];
    /// How far the place of such a piece reaches past it, across and up and down.
    pub const AROUND: [f32; 2] = [7., 2.];
    /// From the last line to the first option row.
    pub const ROWS: f32 = 18.;
    /// From a line to the words of its piece under the pointer.
    pub const WORDS: f32 = 12.;
}

const OTHERS_FIRST: &str = "Other pieces first";

/// Why a piece cannot be removed now, in the order drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stays {
    /// The success has targeted another faction, whose other pieces come first (R 3.1).
    Targeted(Faction),
    /// A Base or a Casino, while the pieces that protect it are there (R 3.3.3).
    Protected,
}

impl Stays {
    fn of(view: &Observation, choice: &Choice) -> Self {
        choice::waits_for(view, choice).map_or(Self::Protected, Self::Targeted)
    }

    /// The name of its line.
    fn line(self) -> String {
        match self {
            Self::Targeted(first) => format!("{} first", first.name()),
            Self::Protected => OTHERS_FIRST.into(),
        }
    }

    /// What it says of `piece`.
    fn words(self, piece: &EnemyPiece) -> String {
        match (self, piece.kind) {
            // Beside the words of its Cash only the shorter ones of its line fit.
            (Self::Targeted(_), _) if piece.holds > 0 => self.line(),
            (Self::Targeted(first), _) => choice::come_first(first),
            (_, Kind::Casino) => "safe while Syndicate Guerrillas, Troops or Police stay".into(),
            _ if piece.faction == Faction::Government => "after all its cubes".into(),
            _ => "after all its Guerrillas".into(),
        }
    }
}

/// An enemy piece in the list: one place to point at, and one stop for Tab.
#[derive(Debug)]
pub(super) struct Target<'a> {
    pub choice: &'a Choice,
    piece: Piece,
    enemy: &'a EnemyPiece,
    stays: Option<Stays>,
    /// Its button, or the place around a piece that cannot be removed (frame units).
    pub place: [f32; 4],
}

/// How wide `piece` is with the Cash behind it.
fn width(piece: Piece, cash: u8) -> f32 {
    let [_, first, next] = at::CASH;
    let behind = match cash {
        0 => 0.,
        cash => first + f32::from(cash - 1) * next,
    };
    piece.size(at::PIECE[0])[0] + behind
}

impl Target<'_> {
    /// The width of the piece with its Cash.
    fn width(&self) -> f32 {
        width(self.piece, self.enemy.holds)
    }

    /// The piece's left and top.
    fn drawn(&self) -> [f32; 2] {
        let [x, y, ..] = self.place;
        [
            x + self.stays.map_or(at::PIECE[1], |_| at::AROUND[0]),
            y + self.stays.map_or(at::PIECE[1], |_| at::AROUND[1]),
        ]
    }

    /// What the plate beside it says: "Government Base · after all its cubes".
    fn words(&self) -> String {
        let piece = self.enemy.label();
        match self.stays {
            None => piece,
            Some(stays) => format!("{piece} · {}", stays.words(self.enemy)),
        }
    }
}

/// Whose or which pieces a line holds.
#[derive(Debug, PartialEq)]
enum LineName {
    Owner(Faction),
    Reason(String),
}

/// A line of the list with its top.
#[derive(Debug)]
pub(super) struct Line<'a> {
    name: LineName,
    top: f32,
    pub targets: Vec<Target<'a>>,
}

impl Line<'_> {
    /// The place of the words of one of its pieces at `x`.
    fn below(&self) -> f32 {
        let height = match self.name {
            LineName::Owner(_) => at::LINE,
            LineName::Reason(_) => at::REASON,
        };
        self.top + height + at::WORDS
    }
}

/// The list as the panel draws it, and where it stands (frame units).
#[derive(Debug)]
pub(super) struct Block<'a> {
    /// The headings, each with its part's name and its top.
    headings: Vec<(&'static str, &'static str, f32)>,
    pub lines: Vec<Line<'a>>,
    /// The band behind the pieces that cannot be removed.
    band: Option<[f32; 4]>,
    bottom: f32,
}

/// The left of the first button, from the rows' left.
fn first_button() -> f32 {
    let [left, size, ..] = at::NAME;
    left + line_width(Face::Bold, size, OTHERS_FIRST) + at::AFTER_NAME
}

/// The enemy pieces that the panel lists at `view`, or `None` where it lists none. They stand
/// from `first`, where the first option row would stand without them (frame units).
pub(super) fn block<'a>(view: &'a Observation, ui: &Interface, first: f32) -> Option<Block<'a>> {
    let mut targets: Vec<Target> = vec![];
    for choice in choice::panel_options(view, ui) {
        let Some(enemy) = &choice.enemy else {
            continue;
        };
        if targets.iter().any(|target| target.enemy == enemy) {
            continue;
        }
        targets.push(Target {
            choice,
            piece: Token::Piece(enemy.faction, enemy.kind, enemy.state).into(),
            enemy,
            stays: (!choice.supported).then(|| Stays::of(view, choice)),
            place: [0.; 4],
        });
    }
    if targets.is_empty() {
        return None;
    }
    targets.sort_by_key(|target| {
        let EnemyPiece { faction, kind, .. } = *target.enemy;
        let state = target.enemy.state as u8;
        (faction.index(), kind as u8, state, target.enemy.holds)
    });
    let (taken, mut kept): (Vec<_>, Vec<_>) = targets
        .into_iter()
        .partition(|target| target.stays.is_none());
    let from = fig::ROW_X + first_button();
    let mut block = Block {
        headings: vec![],
        lines: vec![],
        band: None,
        bottom: first,
    };
    let mut top = first;
    if !taken.is_empty() {
        top -= at::ABOVE;
        let any = taken.iter().any(|target| ui.can_confirm(target.choice));
        let heading = if any {
            "CAN BE REMOVED · CLICK ONE"
        } else {
            "CAN BE REMOVED"
        };
        block.headings.push(("enemy-pieces:can", heading, top));
        top += at::HEADING;
        for mut target in taken {
            let name = LineName::Owner(target.enemy.faction);
            if block.lines.last().is_none_or(|line| line.name != name) {
                block.lines.push(Line {
                    name,
                    top,
                    targets: vec![],
                });
                top += at::LINE + at::LINES_GAP;
            }
            let line = block.lines.last_mut().expect("its owner's line");
            let left = line.targets.last().map_or(from, |before| {
                before.place[0] + before.place[2] + at::BUTTONS_GAP
            });
            let wide = target.width() + 2. * at::PIECE[1];
            target.place = [left, line.top, wide, at::LINE];
            line.targets.push(target);
        }
        block.bottom = top - at::LINES_GAP;
    }
    if !kept.is_empty() {
        let [above, inset, below, past] = at::BAND;
        // It stands the space above it from the place of a next line.
        let band = if block.lines.is_empty() {
            top
        } else {
            top + above
        };
        top = band + inset;
        let heading = "CANNOT BE REMOVED NOW";
        block.headings.push(("enemy-pieces:cannot", heading, top));
        top += at::HEADING;
        // The reasons in their order, each with its pieces in theirs.
        kept.sort_by_key(|target| match target.stays {
            Some(Stays::Targeted(_)) => 1,
            _ => 2,
        });
        let [inside, down, apart, owners] = at::KEPT;
        let [across, up] = at::AROUND;
        for mut target in kept {
            let name = LineName::Reason(target.stays.expect("it stays").line());
            if block.lines.last().is_none_or(|line| line.name != name) {
                block.lines.push(Line {
                    name,
                    top,
                    targets: vec![],
                });
                top += at::REASON;
            }
            let line = block.lines.last_mut().expect("its reason's line");
            let left = line.targets.last().map_or(from + inside, |before| {
                let next = before.place[0] + before.place[2] - across + apart;
                let same = before.enemy.faction == target.enemy.faction;
                if same { next } else { next + owners }
            });
            let height = at::PIECE[0] + 2. * up;
            let wide = target.width() + 2. * across;
            target.place = [left - across, line.top + down - up, wide, height];
            line.targets.push(target);
        }
        block.bottom = top + below;
        let wide = fig::ROW_W + 2. * past;
        block.band = Some([fig::ROW_X - past, band, wide, block.bottom - band]);
    }
    Some(block)
}

impl<'a> Block<'a> {
    /// Where the option rows begin below it.
    pub(super) fn rows_top(&self) -> f32 {
        self.bottom + at::ROWS
    }

    /// Its first heading's top.
    #[cfg(test)]
    pub(super) fn top(&self) -> f32 {
        self.headings[0].2
    }

    fn targets(&self) -> impl Iterator<Item = (&Line<'a>, &Target<'a>)> {
        (self.lines.iter()).flat_map(|line| line.targets.iter().map(move |target| (line, target)))
    }

    /// Whether it lists the piece of `choice`, or one like it.
    #[cfg(test)]
    pub(super) fn lists(&self, choice: &Choice) -> bool {
        let enemy = choice.enemy.as_ref();
        self.targets()
            .any(|(_, target)| Some(target.enemy) == enemy)
    }

    /// Its stops for Tab, in the order drawn.
    pub(super) fn focusable(&self) -> Vec<(String, Action)> {
        let stop = |target: &Target| {
            let action = target.choice.action();
            (format!("option:{action}"), Action::Pin(action.into()))
        };
        self.targets().map(|(_, target)| stop(target)).collect()
    }

    /// Its names, lines and words wider than their room.
    #[cfg(test)]
    pub(super) fn too_wide(&self) -> Vec<String> {
        let mut wide = vec![];
        for line in &self.lines {
            let name = match &line.name {
                LineName::Owner(faction) => faction.name(),
                LineName::Reason(reason) => reason,
            };
            let [left, size, ..] = at::NAME;
            let right = left + line_width(Face::Bold, size, name);
            if right > first_button() {
                wide.push(format!("{name:?} ends at {right:.1}"));
            }
            for target in &line.targets {
                let [x, _, w, _] = target.place;
                if x + w > fig::ROW_X + fig::ROW_W {
                    wide.push(format!("{target:?} ends at {:.1}", x + w - fig::ROW_X));
                }
                let [left, _, w, _] = cash_transfers::plate_at(&target.words(), x, 0.);
                if left < fig::ROW_X || left + w > fig::ROW_X + fig::ROW_W + 0.1 {
                    wide.push(format!("{:?} measures {w:.1}", target.words()));
                }
            }
        }
        wide
    }
}

/// Draws the block. While an agent decides, the pieces that can be removed have no plates, as its
/// options have none; they still open their briefings. A pinned piece without a plate has a ring.
pub(super) fn draw(
    commands: &mut Commands,
    art: &Art,
    block: &Block,
    ui: &Interface,
    s: f32,
    o: Vec2,
) {
    let words = |commands: &mut Commands, content: &str, at, kind, part: String| {
        planned::words(commands, art, content, at, kind, part, s, o)
    };
    if let Some([x, y, w, h]) = block.band {
        let [x, y, w, h] = rect(x, y, w, h);
        commands.spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(o.x + x * s),
                top: px(o.y + y * s),
                width: px(w * s),
                height: px(h * s),
                border_radius: BorderRadius::all(px(rs(cash_transfers::CORNER) * s)),
                ..default()
            },
            BackgroundColor(DESK),
            // Above the panel's frame and below a piece's ring: equal levels have no order.
            GlobalZIndex(2),
            ZIndex(1),
            Pickable::IGNORE,
            Part("enemy-pieces:band".into()),
        ));
    }
    for (part, heading, top) in &block.headings {
        let place = [0., *top, fig::CAPS_SIZE];
        let kind = (Face::Bold, QUIET);
        let label = words(commands, heading, place, kind, (*part).into());
        commands
            .entity(label)
            .insert(bevy::text::LetterSpacing::Px(rs(fig::CAPS_SPACING) * s));
    }
    for line in &block.lines {
        let [left, size, owner_top, reason_top] = at::NAME;
        let (file, place, name, ink, top) = match &line.name {
            LineName::Owner(faction) => {
                let [x, y, size] = at::EMBLEM;
                let file = emblems::image(*faction);
                (file, [x, y, size, size], faction.name(), INK, owner_top)
            }
            LineName::Reason(reason) => (LOCK.into(), at::LOCK, &**reason, QUIET, reason_top),
        };
        let [x, y, w, h] = place;
        let place = rect(fig::ROW_X + x, line.top + y, w, h);
        let part = format!("enemy-pieces:{name}");
        let icon = picture(commands, art, &file, place, s, o, 5);
        commands.entity(icon).insert(Part(format!("{part}-emblem")));
        let place = [left, line.top + top, size];
        words(commands, name, place, (Face::Bold, ink), part);
        for target in &line.targets {
            let action = target.choice.action();
            let part = format!("option:{action}");
            let pin = Action::Pin(action.into());
            let area = planned::area(commands, target.place, &part, pin, s, o);
            let pinned = ui.choice.pinned.as_deref() == Some(action);
            if ui.can_confirm(target.choice) {
                cash_transfers::button(commands, area, pinned, s);
            } else if pinned {
                cash_transfers::ring(commands, area, INK, s);
            }
            {
                let [x, y] = target.drawn();
                let [w, h] = target.piece.size(at::PIECE[0]);
                let [below, first, next] = at::CASH;
                let part = format!("{part}-piece:1");
                for n in 1..=target.enemy.holds {
                    let right = x + w + first + f32::from(n - 1) * next;
                    let place = [right - cash_transfers::CASH, y + below];
                    let part = format!("{part}-cash:{n}");
                    cash_transfers::cash(commands, art, n, place, 4, part, s, o);
                }
                let place = [x, y + (at::PIECE[0] - h) / 2., w, h];
                target.piece.draw(commands, art, place, part, s, o);
            }
        }
    }
}

/// Draws the plate that names the hovered or focused piece of `option`, and why it stays, unless
/// `option` is `pinned`: then the commit names it. Returns what it drew.
pub(super) fn say(
    commands: &mut Commands,
    art: &Art,
    block: &Block,
    (option, pinned): (&str, bool),
    s: f32,
    o: Vec2,
) -> Option<Entity> {
    if pinned {
        return None;
    }
    let mut targets = block.targets();
    let (line, target) = targets.find(|(_, target)| target.choice.action() == option)?;
    let said = target.words();
    let place = cash_transfers::plate_at(&said, target.place[0], line.below());
    let part = Part("enemy-piece-words".into());
    Some(cash_transfers::plate(
        commands, art, &said, place, part, s, o,
    ))
}

/// The lock of a reason: the protected mark's own (HIGHLIGHTS.md).
const LOCK: &str = "atlas-choice-lock.png";

#[cfg(test)]
mod tests {
    use super::super::cash_transfers::tests::{
        BESIDE_CUBES, Board, D, DA, EVERY, Kept, LONG, M, MA, P, Place, S, SA, T, TALLEST,
        TALLEST_OF_OTHERS, seated, shares, start,
    };
    use super::super::*;
    use super::{Line, LineName};
    use crate::{CashHolder, Choice, Group, Kind, Observation, Start, State};
    use Faction::{Directorio, Government, M26, Syndicate};

    /// Government's Base, and an open Casino.
    const BASE: Kept = (Government, Kind::Base, State::Ordinary);
    const CASINO: Kept = (Syndicate, Kind::Casino, State::Open);
    /// Directorio's 6 Guerrillas, whose Attack always succeeds, beside every kind and face of
    /// enemy piece that a space can hold (R 1.4.2: 2 Bases or Casinos).
    const FULL: [Kept; 21] = [
        D, DA, DA, DA, DA, DA, T, T, P, P, P, BASE, M, M, MA, MA, S, S, SA, SA, CASINO,
    ];
    const CENTER: [Kept; 8] = [T, T, P, P, M, MA, S, D];

    /// `board`, whose spaces alone have Guerrillas and cubes, with Directorio first on card 26 and
    /// a roll of 3.
    fn dealt(board: Board) -> Start {
        let mut start = Start {
            random: Start::prepared(5).random,
            ..start(26, board)
        };
        for space in &mut start.spaces {
            if board.iter().all(|(id, ..)| *id != space.id) {
                let stays = |group: &Group| matches!(group.kind, Kind::Base | Kind::Casino);
                space.pieces.retain(stays);
            }
        }
        start
    }

    fn at(board: Board, steps: &[&str]) -> Observation {
        submitted(dealt(board).game().unwrap(), steps).observe()
    }

    const ATTACK: [&str; 3] = ["directorio:attack", "attack:las-villas", "attack:roll"];
    const SECOND: [&str; 4] = [
        ATTACK[0],
        ATTACK[1],
        ATTACK[2],
        "attack:remove:government:troops",
    ];
    const ASSASSINATE: [&str; 4] = [
        "directorio:terror",
        "terror:las-villas",
        "directorio:assassinate",
        "directorio:assassinate:space:las-villas",
    ];

    /// #889: the same decision in two matches, then a different faction moves its Cash
    /// while Directorio is still choosing the first piece.
    #[test]
    fn an_ambush_tracks_the_cash_of_this_match_through_a_transfer_and_reopen() {
        use crate::save::Submit::Refused;

        let dir = tempfile::tempdir().unwrap();
        let ambush = |name: &str, held: &[(Kept, u8)]| {
            let start = dealt(&[("las-villas", &FULL, held)]);
            let mut session = Session::create_from(&dir.path().join(name), start).unwrap();
            for (rev, action) in [ATTACK[0], ATTACK[1], "attack:ambush"].iter().enumerate() {
                session
                    .submit(Directorio, rev as u64, &format!("{rev}:{action}"))
                    .unwrap();
            }
            session
        };
        let mut session = ambush("four", &[(T, 1), (P, 1), (MA, 1), (S, 1)]);
        let bare = ambush("bare", &[]);
        let before = session.observe();
        assert_eq!(before, session.game().observe());
        let transfers = |view: &Observation| {
            view.choices
                .iter()
                .filter(|c| c.action().starts_with("cash-transfer:"))
                .count()
        };
        assert_eq!(
            (before.revision, before.choices.len(), transfers(&before)),
            (3, 51, 36)
        );
        let control = bare.observe();
        assert_eq!((control.revision, transfers(&control)), (3, 0));
        // The one that holds Cash, beside the one that holds none.
        let troop = "attack:remove:government:troops:holder:1";
        assert!(
            before
                .choices
                .iter()
                .any(|c| c.action() == troop && c.supported)
        );
        let id = "3:cash-transfer:las-villas:government:troops:1:to:government:police:1";
        assert!(matches!(session.submit(Directorio, 3, id), Err(Refused(_))));
        assert_eq!(session.observe(), before);

        session.submit(Government, 3, id).unwrap();
        let after = session.observe();
        assert_eq!(after, session.game().observe());
        assert_eq!((after.revision, after.owner), (4, Directorio));
        assert_eq!((after.choices.len(), transfers(&after)), (47, 33));
        let space = after.spaces.iter().find(|s| s.id == "las-villas").unwrap();
        assert_eq!(space.cash.len(), 3);
        assert!(space.cash.iter().any(|h| h.piece() == P && h.cash == 2));
        assert!(!after.choices.iter().any(|c| c.action() == troop));
        let split = "cash-transfer:las-villas:government:police:1:to:government:troops:amount:1";
        assert!(
            after
                .choices
                .iter()
                .any(|c| c.action() == split && c.supported && c.preview.is_some())
        );
        assert!(matches!(session.submit(Government, 3, id), Err(Refused(_))));
        assert_eq!(session.observe(), after);
        drop(session);
        let reopened = Session::open(&dir.path().join("four"), None).unwrap();
        assert_eq!(reopened.observe(), after);
    }

    /// The panel ends where the owner's accepted drawings of E do, in reference px
    /// (`art/proposals/enemy-pieces/enemy-pieces.figcraft`). Those of scenes 2 to 5 have a line more,
    /// "Holding Cash", which went when Attack began to take the pieces that hold Cash (#805).
    #[test]
    fn the_panel_ends_where_the_accepted_drawings_do() {
        let ordinary: Board = &[("las-villas", &[D, D, D, T, T, P, P], &[])];
        let four: Board = &[("las-villas", &FULL, &[(T, 1), (P, 1), (MA, 1), (S, 1)])];
        let three_elsewhere: Board = &[
            ("las-villas", &FULL, &[(T, 1)]),
            ("ec-pinar-la-habana", &CENTER, &[(T, 1), (P, 1)]),
            ("ec-oriente-sierra", &CENTER, &[(T, 1)]),
        ];
        let police: Board = &[("las-villas", &FULL, &[(P, 1), (P, 2), (S, 1)])];
        let fewer: Vec<Kept> = [&FULL[..16], &[S, SA, CASINO]].concat();
        let tallest: Board = &[
            ("matanzas", &[D, D, D, T, T, P], &[]),
            ("las-villas", &fewer, &[]),
            ("ec-pinar-la-habana", &BESIDE_CUBES, &[(T, 1), (P, 1)]),
            ("ec-oriente-sierra", &BESIDE_CUBES, &[(T, 1), (P, 1)]),
        ];
        let after_an_ambush = [
            &["directorio:attack", "attack:matanzas", "attack:ambush"],
            &["attack:remove:government:troops"; 2][..],
            &ATTACK[1..],
        ]
        .concat();
        // 72 frame units at 2.7 to a reference px.
        let holding_cash = 72. / 2.7;
        let mut wrong = vec![];
        for (scene, board, steps, agent, ends) in [
            ("1 an ordinary space", ordinary, &ATTACK[..], false, 940.),
            ("2 four there", four, &ATTACK, false, 979. - holding_cash),
            (
                "3 four there, an agent",
                four,
                &ATTACK,
                true,
                1034. - holding_cash,
            ),
            (
                "4 one there",
                three_elsewhere,
                &ATTACK,
                false,
                979. - holding_cash,
            ),
            (
                "5 one there, an agent",
                three_elsewhere,
                &ATTACK,
                true,
                1034. - holding_cash,
            ),
            ("6 the second piece", police, &SECOND, false, 940.),
            ("7 Assassinate", police, &ASSASSINATE, false, 940.),
            (
                "8 the tallest lines",
                tallest,
                &after_an_ambush,
                true,
                1091.,
            ),
        ] {
            let agents: &[Faction] = if agent { &[Directorio] } else { &[] };
            let bottom = choice::panel_extents(&at(board, steps), &seated(agents)).bottom;
            if (bottom - ends).abs() > 1. {
                wrong.push(format!("{scene}: {bottom} for {ends}"));
            }
        }
        assert_eq!(wrong, [""; 0]);
    }

    /// A line as it reads: "Government: Troops, Police+1".
    fn read(line: &Line) -> String {
        let name = match &line.name {
            LineName::Owner(faction) => faction.name(),
            LineName::Reason(reason) => reason,
        };
        let pieces = line.targets.iter().map(|target| match target.enemy.holds {
            0 => format!("{:?}", target.piece),
            cash => format!("{:?}+{cash}", target.piece),
        });
        format!("{name}: {}", pieces.collect::<Vec<_>>().join(", "))
    }

    /// The headings and the lines of the list that `steps` from `board` open.
    fn listed(board: Board, steps: &[&str], ui: &Interface) -> Vec<String> {
        let view = at(board, steps);
        let block = choice::enemy_pieces(&view, ui).expect("the list");
        let headings = block
            .headings
            .iter()
            .map(|(_, words, _)| (*words).to_owned());
        headings.chain(block.lines.iter().map(read)).collect()
    }

    /// What can be removed stands by owner, and what cannot by reason, in the order of the accepted
    /// drawings. Pieces alike share one place, and those that hold other Cash have their own: they
    /// can be removed as those without Cash can (R 3.3.3, 4.4.3).
    #[test]
    fn each_piece_stands_with_what_can_or_cannot_be_removed() {
        let (person, agent) = (seated(&[]), seated(&[Directorio]));
        let four: Board = &[("las-villas", &FULL, &[(T, 1), (P, 1), (MA, 1), (S, 1)])];
        let can = [
            "Government: Troops, Troops+1, Police, Police+1",
            "26July: Underground(M26), Active(M26), Active(M26)+1",
            "Syndicate: Underground(Syndicate), Underground(Syndicate)+1, Active(Syndicate)",
        ];
        let cannot = ["Other pieces first: Base(Government), OpenCasino"];
        for (ui, heading) in [
            (&person, "CAN BE REMOVED · CLICK ONE"),
            (&agent, "CAN BE REMOVED"),
        ] {
            let headings = [heading, "CANNOT BE REMOVED NOW"];
            let expected = [&headings[..], &can, &cannot].concat();
            assert_eq!(listed(four, &ATTACK, ui), expected);
        }
        // After a Government Troop, the other factions' pieces wait for Government's.
        let police: Board = &[("las-villas", &FULL, &[(P, 1), (P, 2), (S, 1)])];
        assert_eq!(
            listed(police, &SECOND, &person),
            [
                "CAN BE REMOVED · CLICK ONE",
                "CANNOT BE REMOVED NOW",
                "Government: Troops, Police, Police+1, Police+2",
                "Government first: Underground(M26), Active(M26), Underground(Syndicate), Underground(Syndicate)+1, Active(Syndicate)",
                "Other pieces first: Base(Government), OpenCasino",
            ]
        );
        // Assassinate takes any piece, those that hold Cash and the protected ones too (R 4.4.3).
        // Two Police that hold as much share one place.
        let alike: Board = &[("las-villas", &FULL, &[(P, 1), (P, 2), (P, 1)])];
        for (board, police, syndicate) in [
            (police, "Police, Police+1", "Underground(Syndicate)+1, "),
            (alike, "Police+1", ""),
        ] {
            assert_eq!(
                listed(board, &ASSASSINATE, &person),
                [
                    "CAN BE REMOVED · CLICK ONE",
                    &format!("Government: Troops, {police}, Police+2, Base(Government)"),
                    "26July: Underground(M26), Active(M26)",
                    &format!(
                        "Syndicate: Underground(Syndicate), {syndicate}Active(Syndicate), OpenCasino"
                    ),
                ]
            );
        }
        // Where every piece left to take holds Cash, each can be removed.
        let held: Board = &[(
            "las-villas",
            &[D, D, D, D, D, D, T, P, P],
            &[(T, 1), (P, 1), (P, 2)],
        )];
        assert_eq!(
            listed(held, &ATTACK, &person),
            [
                "CAN BE REMOVED · CLICK ONE",
                "Government: Troops+1, Police+1, Police+2",
            ]
        );
    }

    /// Each place is a stop for Tab and one to point at, and pins its choice. It says which piece
    /// it is and why it stays, and the commit gives the same reason as the refused row did.
    #[test]
    fn a_piece_says_what_it_is_and_why_it_stays() {
        let police: Board = &[("las-villas", &FULL, &[(P, 1), (P, 2), (S, 1)])];
        let read = |steps: &[&str], agents: &[Faction]| {
            let view = at(police, steps);
            let mut ui = seated(agents);
            let block = choice::enemy_pieces(&view, &ui).unwrap();
            let words = block.targets().map(|(_, target)| target.words());
            let words: Vec<String> = words.collect();
            let stops = choice::panel_focusable(&view, &ui).into_iter();
            let stops = stops.filter(|(name, _)| {
                name.starts_with("option:attack:remove:") || name.contains(":target:")
            });
            let read = stops.zip(words).map(|((name, action), words)| {
                let option = name.strip_prefix("option:").unwrap().to_owned();
                assert!(matches!(action, Action::Pin(pinned) if pinned == option));
                assert!(briefing::content(&view, &option).is_some(), "{option}");
                ui.choice.pinned = Some(option.clone());
                let commit = choice::commit_label(&view, &ui);
                format!("{option} | {words} | {commit}")
            });
            read.collect::<Vec<_>>()
        };
        assert_eq!(
            read(&SECOND, &[]),
            [
                "attack:remove:government:troops | Government Troops | Remove Government Troop",
                "attack:remove:government:police | Government Police | Remove Government Police · no Cash",
                "attack:remove:government:police:holder:1 | Government Police · holding 1 Cash | Remove Government Police · 1 Cash",
                "attack:remove:government:police:holder:2 | Government Police · holding 2 Cash | Remove Government Police · 2 Cash",
                "attack:remove:26july:underground | 26July Guerrilla · Underground · Government's pieces come first | Government's pieces come first",
                "attack:remove:26july:active | 26July Guerrilla · Active · Government's pieces come first | Government's pieces come first",
                "attack:remove:syndicate:underground | Syndicate Guerrilla · Underground · Government's pieces come first | Government's pieces come first",
                "attack:remove:syndicate:underground:holder:1 | Syndicate Guerrilla · Underground · holding 1 Cash · Government first | Government's pieces come first",
                "attack:remove:syndicate:active | Syndicate Guerrilla · Active · Government's pieces come first | Government's pieces come first",
                "attack:remove:government:base | Government Base · after all its cubes | The Base comes last",
                "attack:remove:syndicate:open-casino | Syndicate open Casino · safe while Syndicate Guerrillas, Troops or Police stay | The Casino is safe",
            ]
        );
        let taken = read(&ASSASSINATE, &[]);
        assert_eq!(
            taken[1..5],
            [
                "directorio:assassinate:target:government:police | Government Police | Remove Government Police · no Cash",
                "directorio:assassinate:target:government:police:holder:1 | Government Police · holding 1 Cash | Remove Government Police · 1 Cash",
                "directorio:assassinate:target:government:police:holder:2 | Government Police · holding 2 Cash | Remove Government Police · 2 Cash",
                "directorio:assassinate:target:government:base | Government Base | Remove Government Base",
            ]
        );
        // An agent's choices can be read, and only its seat commits them.
        let read = read(&ASSASSINATE, &[Directorio]);
        assert_eq!(read.len(), taken.len());
        assert!(
            read.iter()
                .all(|line| line.ends_with("| Directorio's seat chooses"))
        );
    }

    /// Whose list is open.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Mode {
        Attack,
        Ambush,
        Assassinate,
    }

    /// The Cash in some spaces, by the pieces that hold it.
    type Held = Vec<(&'static str, Vec<(Kept, u8)>)>;

    /// Every way to hold the 4 Cash markers in Las Villas and other spaces, or in others alone, by
    /// Government's cubes, whose Cash an agent's turn lists too, and by a mix of the factions'
    /// pieces, and the tallest Cash lines that there can be.
    fn spreads() -> Vec<Held> {
        let cubes = [T, P, T, P];
        let mixes = [[T, D, S, M], [P, MA, DA, SA]];
        let mut spreads: Vec<Held> = vec![];
        for (share, mix) in shares().iter().zip(mixes.iter().cycle()) {
            for (there, givers) in [(true, &cubes), (true, mix), (false, &cubes), (false, mix)] {
                let mut givers = givers.iter().cycle();
                let spaces = there.then_some("las-villas").into_iter().chain(LONG);
                let held = spaces.zip(share).map(|(space, held)| {
                    let held = held.iter().map(|cash| (*givers.next().unwrap(), *cash));
                    (space, held.collect())
                });
                spreads.push(held.collect());
            }
        }
        let tallest = TALLEST.into_iter().chain(TALLEST_OF_OTHERS);
        spreads.extend(tallest.map(|board| {
            let held = board.iter().map(|(space, _, held)| (*space, held.to_vec()));
            held.collect()
        }));
        spreads
    }

    /// The pieces for `held` without the Cash: `faction`'s Guerrillas beside every kind and face of
    /// enemy piece in Las Villas, more of them than Police (R 4.4.3), and beside a Troop and a Casino
    /// in Matanzas, enough for a roll of 3 (R 3.3.3), and every kind in the spaces of `held`, as far
    /// as the game has them (R 1.4.1).
    fn beside(held: &Held, faction: Faction) -> Start {
        let mut wanted: Vec<(&str, Kept)> = vec![];
        for (space, active) in [("las-villas", 5), ("matanzas", 2)] {
            let own = |state| (space, (faction, Kind::Guerrilla, state));
            wanted.push(own(State::Underground));
            wanted.extend(vec![own(State::Active); active]);
        }
        for (space, held) in held {
            wanted.extend(held.iter().map(|(kept, _)| (*space, *kept)));
        }
        wanted.extend([T, CASINO].map(|kept| ("matanzas", kept)));
        wanted.extend([BASE, CASINO].map(|kept| ("las-villas", kept)));
        let enemies = EVERY.into_iter().filter(|kept| kept.0 != faction);
        wanted.extend(enemies.map(|kept| ("las-villas", kept)));
        for (space, _) in held.iter().filter(|(space, _)| *space != "las-villas") {
            wanted.extend(EVERY.map(|kept| (*space, kept)));
        }
        let mut left = [(M26, 15), (Directorio, 15), (Syndicate, 6)];
        let mut board: Vec<(&str, Vec<Kept>)> = vec![];
        for (space, kept) in wanted {
            let mut guerrillas = left.iter_mut().filter(|_| kept.1 == Kind::Guerrilla);
            if let Some((_, left)) = guerrillas.find(|(faction, _)| *faction == kept.0) {
                if *left == 0 {
                    continue;
                }
                *left -= 1;
            }
            match board.iter_mut().find(|(at, _)| *at == space) {
                Some((_, pieces)) => pieces.push(kept),
                None => board.push((space, vec![kept])),
            }
        }
        let board = board
            .iter()
            .map(|(space, pieces)| (*space, &**pieces, &[][..]));
        dealt(&board.collect::<Vec<Place>>())
    }

    /// Takes the first choice offered whose action starts with each of `steps`, in turn.
    fn take(game: &mut Game, steps: &[&str]) {
        for step in steps {
            let view = game.observe();
            let starts = |choice: &&Choice| choice.supported && choice.action().starts_with(step);
            let choice = view.choices.iter().find(starts);
            let choice = choice.unwrap_or_else(|| panic!("{step} is not offered"));
            let submitted = game.submit(choice.owner, view.revision, &choice.id);
            submitted.unwrap();
        }
    }

    /// `mode`'s list in Las Villas for `faction`, after the same Operation in Matanzas if it was
    /// there `earlier`. An Attack there removes a Troop and closes the Casino, which DONE tells on
    /// lines of their own.
    fn opened(mut start: Start, faction: Faction, mode: Mode, earlier: bool) -> Game {
        start.eligible = Faction::ALL.map(|eligible| eligible == faction);
        let mut game = start.game().unwrap();
        if mode == Mode::Assassinate {
            take(&mut game, &["directorio:terror"]);
            if earlier {
                take(&mut game, &["terror:matanzas"]);
            }
            take(&mut game, &ASSASSINATE[1..]);
            return game;
        }
        // An Ambush goes with one space of the Attack.
        let (here, before) = match mode {
            Mode::Ambush => ("attack:ambush", "attack:roll"),
            _ => ("attack:roll", "attack:ambush"),
        };
        let attack = if faction == M26 { "attack" } else { ATTACK[0] };
        take(&mut game, &[attack]);
        if earlier {
            let casino = "attack:remove:syndicate:open-casino";
            take(&mut game, &["attack:matanzas", before, SECOND[3], casino]);
            // Captured Goods, where the build asks for them (R 3.3.3).
            if (game.observe().choices.iter()).any(|choice| choice.action() == "attack:place") {
                take(&mut game, &["attack:place"]);
            }
        }
        take(&mut game, &["attack:las-villas", here]);
        game
    }

    /// `first`, which may take a first piece, and a second one after a first of each faction.
    fn picks(first: Game) -> Vec<Game> {
        let mut games = vec![];
        for owner in Faction::ALL {
            let piece = format!("attack:remove:{}:", owner.slug());
            let view = first.observe();
            let mut offered = view.choices.iter().filter(|choice| choice.supported);
            if offered.any(|choice| choice.action().starts_with(&piece)) {
                let mut second = first.clone();
                take(&mut second, &[&piece]);
                games.push(second);
            }
        }
        games.push(first);
        games
    }

    /// A Guerrilla that holds Cash and waits for the targeted faction's pieces names its Cash too, and
    /// its words still fit (#846).
    #[test]
    fn the_words_of_a_waiting_holder_fit() {
        let read = |faction: Faction, first: Faction, waiting: Kept, held: &[u8]| -> Vec<String> {
            let own = |state| (faction, Kind::Guerrilla, state);
            let mut pieces = vec![own(State::Underground)];
            pieces.extend([own(State::Active); 5]);
            pieces.extend(match first {
                Government => [T; 2],
                first => [(first, Kind::Guerrilla, State::Active); 2],
            });
            pieces.extend(held.iter().map(|_| waiting));
            let held: Vec<(Kept, u8)> = held.iter().map(|&cash| (waiting, cash)).collect();
            let start = dealt(&[("las-villas", &pieces, &held)]);
            let mut game = opened(start, faction, Mode::Attack, false);
            take(&mut game, &[&format!("attack:remove:{}:", first.slug())]);
            let view = game.observe();
            let block = choice::enemy_pieces(&view, &seated(&[])).unwrap();
            assert_eq!(block.too_wide(), [""; 0]);
            let waits = block.targets().filter(|(line, _)| {
                line.name == LineName::Reason(format!("{} first", first.name()))
            });
            waits.map(|(_, target)| target.words()).collect()
        };
        for (faction, waiting) in [(Directorio, [M, MA, S, SA]), (M26, [D, DA, S, SA])] {
            for waiting in waiting {
                let others = Faction::ALL.into_iter();
                for first in others.filter(|first| ![faction, waiting.0].contains(first)) {
                    for held in [&[1][..], &[1, 3]] {
                        assert_eq!(read(faction, first, waiting, held).len(), held.len());
                    }
                }
            }
        }
        assert_eq!(
            read(Directorio, Government, S, &[1]),
            ["Syndicate Guerrilla · Underground · holding 1 Cash · Government first"]
        );
        assert_eq!(
            read(M26, Government, D, &[1, 3]),
            [1, 3].map(|cash| format!(
                "Directorio Guerrilla · Underground · holding {cash} Cash · Government first"
            ))
        );
    }

    /// However the 4 Cash markers are spread between the attacked space and others, for a person
    /// and for an agent, the panel ends above the seat cards and each piece has its place, its
    /// stop and one line on the commit (#846).
    #[test]
    fn the_panel_ends_above_the_seat_cards_however_the_cash_is_spread() {
        let modes = [
            (Directorio, Mode::Attack),
            (Directorio, Mode::Ambush),
            (Directorio, Mode::Assassinate),
            (M26, Mode::Attack),
            (M26, Mode::Ambush),
        ];
        let read = |held: &Held| {
            let (mut wrong, mut ends) = (vec![], vec![]);
            for ((faction, mode), earlier) in modes.map(|m| [(m, false), (m, true)]).concat() {
                let opened = opened(beside(held, faction), faction, mode, earlier);
                for mut game in picks(opened) {
                    for (id, held) in held {
                        let mut spaces = game.spaces.iter_mut();
                        let space = spaces.find(|space| space.id == *id).unwrap();
                        // The roll has turned the attacker's Guerrillas Active, with their Cash.
                        let pieces = &space.pieces;
                        let hold = |&((faction, kind, state), cash): &(Kept, u8)| CashHolder {
                            faction,
                            kind,
                            state: if pieces.iter().any(|g| g.piece() == (faction, kind, state)) {
                                state
                            } else {
                                State::Active
                            },
                            cash,
                        };
                        space.cash = held.iter().map(hold).collect();
                    }
                    let view = game.observe();
                    let mut found = choice::check_panel_row_and_commit_fit(&view);
                    let dropped = choice::options_without_a_row(&view);
                    found.extend(dropped.iter().map(|act| format!("{act} has no place")));
                    for agents in [&[][..], &[faction]] {
                        let ui = seated(agents);
                        let block = choice::enemy_pieces(&view, &ui).expect("the list");
                        let over = choice::over_the_seat_cards(&view, &ui);
                        found.extend(over.map(|extents| format!("agents {agents:?}: {extents}")));
                        let stops = choice::panel_focusable(&view, &ui);
                        for (_, target) in block.targets() {
                            let option = format!("option:{}", target.choice.action());
                            if stops.iter().all(|(stop, _)| *stop != option) {
                                found.push(format!("agents {agents:?}: no stop at {option}"));
                            }
                        }
                        ends.push(choice::panel_extents(&view, &ui).bottom);
                    }
                    let what = format!("{faction:?} {mode:?}, earlier {earlier}, {held:?}");
                    wrong.extend(found.iter().map(|found| format!("{what}: {found}")));
                }
            }
            (wrong, ends)
        };
        let spreads = spreads();
        let read: Vec<(Vec<String>, Vec<f32>)> = std::thread::scope(|scope| {
            let running: Vec<_> = (spreads.iter())
                .map(|held| scope.spawn(|| read(held)))
                .collect();
            let read = running.into_iter().map(|thread| thread.join().unwrap());
            read.collect()
        });
        let wrong: Vec<&String> = read.iter().flat_map(|(wrong, _)| wrong).collect();
        assert_eq!(wrong, [""; 0]);
        // No taller than the drawings' own scan, 1103, and 18 for the line of the closed Casino.
        let ends = read.into_iter().flat_map(|(_, ends)| ends);
        let lowest = ends.fold(0., f32::max);
        assert!(lowest <= 1121., "{lowest}");
    }
}
