//! The planned groups of a March, Garrison or Sweep, as the decision panel lists them (#816):
//! the selected design **D · Moves as pieces** (`art/proposals/long-plans`, CHOICE.md).
//!
//! The groups stand above the option rows in a list of their own, PLANNED, below DONE. Each is
//! one line: its pieces as graphics, then its origin and, in bold, its destination. Groups
//! bound for one space stand together. A line pins its group's **Remove plan** choice, as an
//! option row pins its option. A plan longer than the room above the seat cards turns pages.
//!
//! The rules authority owns the plan and offers one choice to remove each group. This module
//! only arranges them; the page shown is presentation state.
use super::choice::{self, Part, fig, rect, rs, rx, ry, style};
use super::emblems::Naming;
use super::lettering::{Column, Face};
use super::palette::{DESK, INK, PRIMARY, QUIET};
use super::results::{self, LineKind};
use super::*;
use crate::{Choice, Observation};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::text::LetterSpacing;
use std::ops::Range;

/// What each Operation calls the choice that removes a planned group, before the group's place
/// in the plan.
const UNDO: [&str; 3] = ["march:undo:", "garrison:undo:", "sweep:undo:"];
/// The page controls' seat names.
const PREVIOUS: &str = "planned:previous";
const NEXT: &str = "planned:next";
/// The most groups on a page.
const PAGE: usize = 15;
/// The fewest groups on a page while the window has the room. Beside many Cash transfers the
/// panel reaches over the seat cards for them, as it already does for the transfers themselves.
const LEAST: usize = 5;
/// The top of the seat cards and Save · quit on a 16:9 window, in reference px
/// (`atlas-main-view.layout.json`). A wider or taller window leaves the panel more room.
const SEAT_CARDS: f32 = 1896. * HEIGHT / 2160.;

/// Sizes and places in the panel's frame units, from the node `D · Moves as pieces` in
/// `art/proposals/long-plans/long-plans.figcraft`, whose panels stand at the frame's scale.
/// Places across are from the rows' left.
mod at {
    /// A line's height and type size, as in the result lists.
    pub const LINE: f32 = super::fig::ASSAULT_RECORD[1];
    pub const SIZE: f32 = super::fig::ASSAULT_RECORD[2];
    /// The words' place below their line's top.
    pub const WORDS: f32 = 2.;
    /// The remove mark's left, its place against the line's top, and its size.
    pub const REMOVE: [f32; 3] = [34., -2., 43.2];
    /// The pieces' left.
    pub const PIECES: f32 = 77.8;
    /// A piece's place below the line's top, and its height.
    pub const PIECE: [f32; 2] = [5.5, 38.];
    pub const CYLINDER: f32 = 25.;
    pub const CUBE: f32 = 36.;
    /// The Active star on a Guerrilla: its left, top, width and height from the piece's own.
    pub const STAR: [f32; 4] = [4., 12.5, 17., 16.];
    /// Between a piece and its count, one kind and the next, and the pieces and the route.
    pub const GAPS: [f32; 3] = [8., 14., 20.];
    /// A line's plate: its left, its outline and the bar at its left edge.
    pub const PLATE: [f32; 3] = [14., 4.05, 8.];
    /// The page line: its words' place below its top, their size, the space between its two
    /// controls and how far a control reaches past its words.
    pub const PAGE: [f32; 4] = [6., 35.1, 48., 12.];
}

/// Whether `action` removes a planned group.
pub(super) fn removes(action: &str) -> bool {
    UNDO.iter().any(|undo| action.starts_with(undo))
}

/// A piece that a group moves, as the Available Forces ledger draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Piece {
    Underground(Faction),
    Active(Faction),
    Troops,
    Police,
}

impl Piece {
    fn image(self) -> String {
        match self {
            Self::Underground(faction) | Self::Active(faction) => {
                format!("atlas-available-{}-guerrilla.png", faction.slug())
            }
            Self::Troops => "atlas-available-troops.png".into(),
            Self::Police => "atlas-available-police.png".into(),
        }
    }

    fn width(self) -> f32 {
        match self {
            Self::Underground(_) | Self::Active(_) => at::CYLINDER,
            Self::Troops | Self::Police => at::CUBE,
        }
    }
}

/// A planned move: the spaces' ids, and its pieces as they arrive, with how many of each.
struct Move<'a> {
    origin: &'a str,
    destination: &'a str,
    pieces: Vec<(Piece, u8)>,
}

/// The plan as it stands, in the order planned, which is the order of its choices.
fn moves(view: &Observation) -> Vec<Move<'_>> {
    let planned = |origin, destination, pieces: [(Piece, u8); 2]| Move {
        origin,
        destination,
        pieces: pieces.into_iter().filter(|(_, count)| *count > 0).collect(),
    };
    if let Some(march) = &view.march {
        let faction = march.faction();
        march
            .planned(&view.spaces)
            .map(|(origin, destination, [underground, active])| {
                let pieces = [
                    (Piece::Underground(faction), underground),
                    (Piece::Active(faction), active),
                ];
                planned(origin, destination, pieces)
            })
            .collect()
    } else if let Some(garrison) = &view.garrison {
        let moves = garrison.moves.iter();
        moves
            .map(|m| {
                let pieces = [(Piece::Troops, m.troops), (Piece::Police, m.police)];
                planned(&m.origin, &m.destination, pieces)
            })
            .collect()
    } else if let Some(sweep) = &view.sweep {
        let moves = sweep.moves.iter();
        moves
            .map(|m| {
                let pieces = [(Piece::Troops, m.troops), (Piece::Police, 0)];
                planned(&m.origin, &m.destination, pieces)
            })
            .collect()
    } else {
        vec![]
    }
}

/// The places in the plan of `moves`, in the order listed: the destinations in the order they
/// were first planned, each with its groups in the order planned.
fn listed(moves: &[Move]) -> Vec<usize> {
    let first = |destination| moves.iter().position(|m| m.destination == destination);
    let mut places: Vec<usize> = (0..moves.len()).collect();
    places.sort_by_key(|&place| first(moves[place].destination));
    places
}

/// Which page of the plan the panel shows.
#[derive(Default)]
pub(super) struct Page {
    /// The line whose page is shown.
    line: usize,
    /// How many groups the plan had after the last decision.
    groups: usize,
    /// The pointer is on the list, so the wheel turns its pages and leaves the map alone.
    pub(super) takes_wheel: bool,
}

impl Page {
    /// A decision was committed. The page follows a group that it planned; one that it removed
    /// leaves the page where it was, so that the next can go too.
    pub(super) fn decided(&mut self, view: &Observation) {
        let moves = moves(view);
        if moves.len() > self.groups {
            let newest = moves.len() - 1;
            let line = listed(&moves).iter().position(|&place| place == newest);
            self.line = line.unwrap_or_default();
        }
        self.groups = moves.len();
    }

    /// Shows the page of `line`.
    pub(super) fn turn(&mut self, line: usize) {
        self.line = line;
    }
}

/// A planned group on its line.
#[derive(Debug)]
pub(super) struct Group<'a> {
    /// The choice that removes it.
    pub choice: &'a Choice,
    pub origin: &'a str,
    pub destination: &'a str,
    pub pieces: Vec<(Piece, u8)>,
}

fn width(face: Face, size: f32, words: &str) -> f32 {
    Column {
        size,
        width: fig::ROW_W,
        naming: Naming::Names,
    }
    .width_in(face, words, &[false; 4])
}

impl Group<'_> {
    /// Each piece's left, from the pieces' left, with the left of its count.
    fn placed(&self) -> impl Iterator<Item = ((Piece, u8), [f32; 2])> + '_ {
        let [count_gap, kind_gap, _] = at::GAPS;
        self.pieces.iter().scan(0., move |x, &(piece, count)| {
            let counted = *x + piece.width() + count_gap;
            let left = std::mem::replace(
                x,
                counted + width(Face::Bold, at::SIZE, &count.to_string()) + kind_gap,
            );
            Some(((piece, count), [left, counted]))
        })
    }

    /// How wide its pieces and their counts are.
    fn pieces_width(&self) -> f32 {
        self.placed()
            .last()
            .map_or(0., |((_, count), [_, counted])| {
                counted + width(Face::Bold, at::SIZE, &count.to_string())
            })
    }

    /// Its origin with the arrow, as drawn before the destination.
    fn from(&self) -> String {
        format!("{} → ", self.origin)
    }
}

/// The PLANNED list as the panel draws it.
#[derive(Debug)]
pub(super) struct List<'a> {
    /// The whole plan, in the order listed.
    pub groups: Vec<Group<'a>>,
    /// The heading's top.
    top: f32,
    /// How many groups a page holds; all of them where the plan needs one page.
    page: usize,
    /// The first line shown.
    first: usize,
}

/// The plan that the panel lists at `view`: the groups that the authority offers to remove, or
/// `None` where it offers none.
pub(super) fn list<'a>(view: &'a Observation, ui: &Interface) -> Option<List<'a>> {
    let offered: Vec<&Choice> = choice::panel_options(view, ui)
        .filter(|choice| removes(choice.action()))
        .collect();
    if offered.is_empty() {
        return None;
    }
    let moves = moves(view);
    let name = |id: &str| {
        let space = view.spaces.iter().find(|space| space.id == id);
        &*space.expect("a planned space is on the map").name
    };
    let choice_of = |place: usize| {
        let place = place.to_string();
        let mut offered = offered.iter();
        offered.find(|choice| choice.action().rsplit(':').next() == Some(&*place))
    };
    let groups: Vec<Group> = listed(&moves)
        .into_iter()
        .filter_map(|place| {
            let planned = &moves[place];
            Some(Group {
                choice: choice_of(place)?,
                origin: name(planned.origin),
                destination: name(planned.destination),
                pieces: planned.pieces.clone(),
            })
        })
        .collect();
    let top = choice::column_bottom(view) + fig::LIST_GAP;
    // How many lines leave the panel's end above `limit`, in reference px.
    let lines_above = |limit| {
        let first_row = choice::lowest_first_row(view, ui, limit);
        let room = first_row - fig::ROWS_GAP - (top + fig::LIST_ITEMS);
        (room / at::LINE).max(0.) as usize
    };
    // Where the plan needs pages, the last line of the room is the page line's.
    let fits = lines_above(SEAT_CARDS).max(lines_above(HEIGHT).min(LEAST + 1));
    let page = if groups.len() <= fits.min(PAGE + 1) {
        groups.len()
    } else {
        fits.saturating_sub(1).clamp(1, PAGE)
    };
    let last = groups.len() - 1;
    let first = ui.choice.planned.line.min(last) / page * page;
    Some(List {
        groups,
        top,
        page,
        first,
    })
}

impl List<'_> {
    /// The lines on the page shown.
    fn lines(&self) -> Range<usize> {
        self.first..(self.first + self.page).min(self.groups.len())
    }

    /// The groups on the page shown.
    pub(super) fn shown(&self) -> &[Group<'_>] {
        &self.groups[self.lines()]
    }

    fn turns(&self) -> bool {
        self.page < self.groups.len()
    }

    fn items_top(&self) -> f32 {
        self.top + fig::LIST_ITEMS
    }

    /// The top of the page line, which every page has at one place, so that turning a page
    /// moves nothing beneath it.
    fn page_line(&self) -> f32 {
        self.items_top() + at::LINE * self.page as f32
    }

    /// The top of the panel's first option row beneath the list.
    pub(super) fn rows_top(&self) -> f32 {
        let page_line = if self.turns() { at::LINE } else { 0. };
        self.page_line() + page_line + fig::ROWS_GAP
    }

    /// The place of the line that `option` pins (left, top, width, height), if it is shown.
    pub(super) fn line(&self, option: &str) -> Option<[f32; 4]> {
        let mut shown = self.shown().iter();
        let at = shown.position(|group| group.choice.action() == option)?;
        let [left, ..] = at::PLATE;
        let top = self.items_top() + at::LINE * at as f32;
        Some([fig::ROW_X + left, top, fig::ROW_W - left, at::LINE])
    }

    /// The routes' left, past the widest pieces of the plan, so that they stand in one column
    /// on every page.
    fn routes(&self) -> f32 {
        let widths = self.groups.iter().map(Group::pieces_width);
        at::PIECES + widths.fold(0., f32::max) + at::GAPS[2]
    }

    /// The groups whose line is wider than the panel's column.
    #[cfg(test)]
    pub(super) fn too_wide(&self) -> Vec<String> {
        let routes = self.routes();
        let right = |group: &Group| {
            routes
                + width(Face::Regular, at::SIZE, &group.from())
                + width(Face::Bold, at::SIZE, group.destination)
        };
        let wide = self.groups.iter().filter(|g| right(g) > fig::ROW_W);
        wide.map(|g| format!("`{}` ends at {:.1}", g.choice.label, right(g)))
            .collect()
    }

    /// The page controls shown: the seat name, the words and the line whose page each shows.
    fn controls(&self) -> Vec<(&'static str, String, usize)> {
        let mut controls = vec![];
        if let Some(before) = self.first.checked_sub(self.page) {
            controls.push((PREVIOUS, format!("‹ Previous {}", self.page), before));
        }
        let after = self.first + self.page;
        if after < self.groups.len() {
            let count = (self.groups.len() - after).min(self.page);
            controls.push((NEXT, format!("Next {count} ›"), after));
        }
        controls
    }

    /// The list's stops for Tab, in the order drawn: the groups shown, then the page controls.
    pub(super) fn focusable(&self) -> Vec<(String, Action)> {
        let groups = self.shown().iter().map(|group| {
            let action = group.choice.action();
            (format!("option:{action}"), Action::Pin(action.into()))
        });
        let controls = self.controls().into_iter();
        groups
            .chain(controls.map(|(name, _, line)| (name.to_owned(), Action::Page(line))))
            .collect()
    }
}

/// Turns the panel to the page of `line`. A pin or a focus on a group leaves with its page, so
/// the commit never reads a group out of sight.
pub(super) fn turn(ui: &mut Interface, line: usize) {
    let state = &mut ui.choice;
    state.planned.turn(line);
    if state.pinned.as_deref().is_some_and(removes) {
        state.pinned = None;
    }
    let focus = state.focus.as_deref();
    if focus.is_some_and(|name| name.strip_prefix("option:").is_some_and(removes)) {
        state.focus = None;
    }
    ui.dirty = true;
}

/// After Enter turned a page from its control: the focus stays on it, or goes to the other
/// where the page it turned to has none of that name.
pub(super) fn refocus(view: &Observation, ui: &mut Interface) {
    let Some(list) = list(view, ui) else { return };
    let controls = list.controls();
    let kept = controls
        .iter()
        .find(|(name, ..)| ui.choice.focus.as_deref() == Some(name))
        .or(controls.first());
    ui.choice.focus = kept.map(|(name, ..)| (*name).to_owned());
}

/// The mouse wheel over the list turns its page, one page to a notch. This runs before the panel
/// is redrawn, which takes away the line that the pointer is on: the camera, which looks for that
/// line later in the frame, reads [`Page::takes_wheel`] instead.
pub(super) fn wheel(
    mut wheel: MessageReader<MouseWheel>,
    mut turned: Local<f32>,
    hover: Res<HoverMap>,
    controls: Query<&Control>,
    play: Res<Play>,
    mut ui: ResMut<Interface>,
) {
    let notches: f32 = wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y / 40.,
        })
        .sum();
    let over = hover.get(&PointerId::Mouse).is_some_and(|hits| {
        hits.keys().any(|&entity| {
            let name = controls.get(entity).map_or("", |control| &control.name);
            name == PREVIOUS || name == NEXT || name.strip_prefix("option:").is_some_and(removes)
        })
    });
    if ui.choice.planned.takes_wheel != over {
        ui.choice.planned.takes_wheel = over;
    }
    if notches == 0. || !over {
        if !over {
            *turned = 0.;
        }
        return;
    }
    *turned += notches;
    if turned.abs() < 1. {
        return;
    }
    let name = if *turned > 0. { PREVIOUS } else { NEXT };
    *turned = 0.;
    let Some(session) = &play.session else { return };
    let view = session.observe();
    let line = list(&view, &ui).and_then(|list| {
        let mut controls = list.controls().into_iter();
        controls.find_map(|(control, _, line)| (control == name).then_some(line))
    });
    if let Some(line) = line {
        turn(&mut ui, line);
    }
}

/// The pinned, focused or hovered line's plate at `place` (frame units), below the words.
pub(super) fn outline(commands: &mut Commands, place: [f32; 4], s: f32, o: Vec2) -> Entity {
    let [_, border, bar] = at::PLATE;
    let [x, y, w, h] = place;
    let [x, y, w, h] = rect(x, y, w, h);
    let bar = commands
        .spawn((
            Node {
                width: px(rs(bar) * s),
                height: percent(100.),
                ..default()
            },
            BackgroundColor(PRIMARY),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(o.x + x * s),
                top: px(o.y + y * s),
                width: px(w * s),
                height: px(h * s),
                border: UiRect::all(px(rs(border) * s)),
                ..default()
            },
            BackgroundColor(DESK),
            BorderColor::all(INK),
            GlobalZIndex(4),
            Pickable::IGNORE,
        ))
        .add_child(bar)
        .id()
}

/// Draws the list in the panel of `faction`. While an agent plays it, the lines have no remove
/// mark, as its options have no plates; they still open their briefings and turn pages.
#[allow(clippy::too_many_arguments)] // The panel's own drawing context.
pub(super) fn draw(
    commands: &mut Commands,
    art: &Art,
    list: &List,
    ui: &Interface,
    faction: Faction,
    s: f32,
    o: Vec2,
) {
    let words = |commands: &mut Commands,
                 words: &str,
                 [x, y, size]: [f32; 3],
                 (face, ink): (Face, Color),
                 part: String| {
        let place = [rx(fig::ROW_X + x), ry(y), rs(fig::ROW_W), rs(size)];
        let [left, top, width, size] = place;
        let words = Prose::named(words);
        let entity = text(commands, art, words, left, top, width, size, s, o, 5);
        commands
            .entity(entity)
            .insert((TextColor(ink), TextLayout::no_wrap(), Part(part)));
        let bold = face == Face::Bold;
        style(commands, entity, art, bold, size * s, 0., None);
        entity
    };
    let kind = LineKind::Planned;
    let groups = list.groups.len();
    let heading = format!(
        "PLANNED · {groups} {}",
        if groups == 1 { "GROUP" } else { "GROUPS" }
    );
    let label = words(
        commands,
        &heading,
        [0., list.top, fig::CAPS_SIZE],
        (Face::Bold, QUIET),
        "results-label:planned".into(),
    );
    commands.entity(label).insert((
        LetterSpacing::Px(rs(fig::CAPS_SPACING) * s),
        results::Listed {
            part: "results-label:planned".into(),
            kind,
            items: list
                .shown()
                .iter()
                .map(|group| group.choice.label.clone())
                .collect(),
        },
    ));
    let height = at::LINE * list.lines().len() as f32;
    let place = rect(fig::ROW_X, list.items_top(), fig::LIST_RULE_W, height);
    let rule = choice::list_rule(commands, art, kind, faction, place, s, o);
    commands
        .entity(rule)
        .insert((GlobalZIndex(5), Part("results-rule:planned".into())));

    let area = |commands: &mut Commands, place: [f32; 4], name: &str, action: Action| {
        let [x, y, w, h] = place;
        let [x, y, w, h] = rect(x, y, w, h);
        commands
            .spawn((
                UiRoot,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(o.x + x * s),
                    top: px(o.y + y * s),
                    width: px(w * s),
                    height: px(h * s),
                    ..default()
                },
                GlobalZIndex(3),
                Control {
                    name: name.into(),
                    choice: false,
                    action,
                },
                Part(name.into()),
            ))
            .observe(super::click);
    };
    let routes = list.routes();
    for group in list.shown() {
        let action = group.choice.action();
        let name = format!("option:{action}");
        let place = list.line(action).expect("a shown group has its line");
        let top = place[1];
        area(commands, place, &name, Action::Pin(action.into()));
        if ui.can_confirm(group.choice) {
            let [x, y, size] = at::REMOVE;
            let part = format!("{name}-remove");
            let ink = (Face::Bold, PRIMARY);
            words(commands, "×", [x, top + y, size], ink, part);
        }
        for (n, ((piece, count), [left, counted])) in (1..).zip(group.placed()) {
            let [below, height] = at::PIECE;
            let x = fig::ROW_X + at::PIECES + left;
            let place = rect(x, top + below, piece.width(), height);
            let icon = picture(commands, art, &piece.image(), place, s, o, 5);
            commands
                .entity(icon)
                .insert(Part(format!("{name}-piece:{n}")));
            if let Piece::Active(_) = piece {
                let [sx, sy, sw, sh] = at::STAR;
                let place = rect(x + sx, top + below + sy, sw, sh);
                picture(commands, art, "atlas-active-star.png", place, s, o, 6);
            }
            words(
                commands,
                &count.to_string(),
                [at::PIECES + counted, top + at::WORDS, at::SIZE],
                (Face::Bold, INK),
                format!("{name}-count:{n}"),
            );
        }
        let from = group.from();
        words(
            commands,
            &from,
            [routes, top + at::WORDS, at::SIZE],
            (Face::Regular, INK),
            format!("{name}-label"),
        );
        let x = routes + width(Face::Regular, at::SIZE, &from);
        words(
            commands,
            group.destination,
            [x, top + at::WORDS, at::SIZE],
            (Face::Bold, INK),
            format!("{name}-destination"),
        );
    }
    if !list.turns() {
        return;
    }
    let [below, size, apart, past] = at::PAGE;
    let top = list.page_line();
    let lines = list.lines();
    words(
        commands,
        &format!("{}–{} of {groups}", lines.start + 1, lines.end),
        [at::PIECES, top + below, size],
        (Face::Regular, QUIET),
        "planned-range".into(),
    );
    let mut right = fig::ROW_W;
    for (name, label, line) in list.controls().into_iter().rev() {
        let wide = width(Face::Bold, size, &label);
        let x = right - wide;
        let place = [fig::ROW_X + x - past, top, wide + 2. * past, at::LINE];
        area(commands, place, name, Action::Page(line));
        let part = format!("{name}-label");
        let ink = (Face::Bold, PRIMARY);
        words(commands, &label, [x, top + below, size], ink, part);
        right = x - apart;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Group, Kind, Start, faction_seats::SeatState};

    /// The top of the seat cards and Save · quit on a 16:9 window, in reference px.
    fn seat_cards_top() -> f32 {
        let layout: serde_json::Value =
            serde_json::from_str(include_str!("../../art/atlas/atlas-main-view.layout.json"))
                .unwrap();
        let top = layout["areas"]["seats"]["bounds"][1].as_f64().unwrap();
        top as f32 * results::WINDOW_HEIGHT / 2160.
    }

    /// `card` dealt on the standard set-up, with `faction`'s pieces of `kinds` replaced by one of
    /// each in every space and three in La Habana, which adjoins three Cities and Provinces: 15
    /// of each.
    fn position(card: u8, faction: Faction, kinds: &[Kind]) -> Start {
        let mut start = Start {
            current_card: card,
            draw_deck: vec![45],
            ..Start::standard(1)
        };
        start.resources[faction.index()] = 40;
        for space in &mut start.spaces {
            space
                .pieces
                .retain(|group| group.faction != faction || !kinds.contains(&group.kind));
            let state = if kinds[0] == Kind::Guerrilla {
                crate::State::Underground
            } else {
                crate::State::Ordinary
            };
            for &kind in kinds {
                space.pieces.push(Group {
                    faction,
                    kind,
                    state,
                    count: if space.id == "la-habana" { 3 } else { 1 },
                });
            }
        }
        start
    }

    fn submitted(mut game: Game, actions: &[&str]) -> Game {
        for action in actions {
            let view = game.observe();
            let id = format!("{}:{action}", view.revision);
            game.submit(view.owner, view.revision, &id)
                .unwrap_or_else(|e| {
                    let offered: Vec<&str> = view.choices.iter().map(Choice::action).collect();
                    panic!("{action}: {e}; offered {offered:?}")
                });
        }
        game
    }

    /// The first offered choice whose action starts with one of `steps`, tried in turn.
    fn offered(game: &Game, steps: &[&str]) -> Option<String> {
        let choices = game.observe().choices;
        steps.iter().find_map(|step| {
            let mut choices = choices.iter().filter(|c| c.supported);
            let found = choices.find(|c| c.action().starts_with(step));
            found.map(|c| c.action().to_owned())
        })
    }

    /// Takes the first offered choice of `steps`, if there is one.
    fn stepped(game: &Game, steps: &[&str]) -> Option<Game> {
        offered(game, steps).map(|choice| submitted(game.clone(), &[&choice]))
    }

    /// Plans groups of one piece until the rules offer no other, `most` at the most.
    fn planned(mut game: Game, operation: &str, most: usize) -> Game {
        let [first, second] = match operation {
            "sweep" => ["sweep:move:", "sweep:origin:"],
            "garrison" => ["garrison:origin:", "garrison:destination:"],
            _ => ["march:origin:", "march:destination:"],
        };
        for _ in 0..most {
            let Some(mut next) = stepped(&game, &[first]) else {
                break;
            };
            next = stepped(&next, &[second]).expect("the place has another end");
            if operation == "march" {
                for fewer in ["march:quantity:0:2", "march:quantity:0:1"] {
                    next = stepped(&next, &[fewer]).unwrap_or(next);
                }
                game = submitted(next, &["march:group:1:0"]);
            } else {
                let adds = ["troops", "police"].map(|c| format!("{operation}:quantity:{c}:add"));
                next = stepped(&next, &[&adds[0], &adds[1]]).expect("a cube to add");
                game = submitted(next, &[&format!("{operation}:plan-move")]);
            }
        }
        game
    }

    const PASSES: [&str; 3] = ["government:pass", "directorio:pass", "syndicate:pass"];

    /// 26July's March open, with 15 Guerrillas on the map.
    fn m26_march() -> Game {
        let start = position(7, Faction::M26, &[Kind::Guerrilla]);
        submitted(submitted(start.game().unwrap(), &PASSES), &["march"])
    }

    /// Directorio's March open, with 15 Guerrillas on the map.
    fn directorio_march() -> Game {
        let start = position(7, Faction::Directorio, &[Kind::Guerrilla]);
        let actions = ["government:pass", "directorio:march"];
        submitted(start.game().unwrap(), &actions)
    }

    /// Government's Operation `open`, with 15 Troops and 15 Police on the map.
    fn government(open: &str) -> Game {
        let start = position(7, Faction::Government, &[Kind::Troops, Kind::Police]);
        submitted(start.game().unwrap(), &[open])
    }

    /// Government's Garrison as a Limited Operation, after Syndicate's Rally on card 40.
    fn limited_garrison() -> Game {
        let start = position(40, Faction::Government, &[Kind::Troops, Kind::Police]);
        let rally = [
            "syndicate:rally",
            "paid-rally:havana:place:1",
            "paid-rally:finish",
            "government:garrison",
        ];
        submitted(start.game().unwrap(), &rally)
    }

    /// Government's Sweep into every City and Province.
    fn sweep() -> Game {
        let mut game = government("government:sweep");
        while let Some(next) = stepped(&game, &["sweep:dest:add:"]) {
            game = next;
        }
        game
    }

    /// The first use that the rules offer of a Special Activity, `activity`.
    fn used(game: Game, activity: &str) -> Game {
        let mut game = submitted(game, &[activity]);
        while game
            .observe()
            .choices
            .iter()
            .any(|choice| choice.action() == format!("{activity}:cancel"))
        {
            let choices = game.observe().choices;
            let use_of = |c: &&Choice| {
                c.supported
                    && c.action().starts_with(&format!("{activity}:"))
                    && !c.action().ends_with(":cancel")
            };
            let choice = choices
                .iter()
                .find(use_of)
                .expect("a use of it")
                .action()
                .to_owned();
            game = submitted(game, &[&choice]);
        }
        game
    }

    /// How many groups the rules offer to remove.
    fn removable(view: &Observation) -> usize {
        let choices = view.choices.iter();
        choices.filter(|c| c.action().contains(":undo:")).count()
    }

    /// The human deciding, and the deciding faction's agent.
    fn seatings(view: &Observation) -> [(&'static str, Interface); 2] {
        let mut agent = Interface::default();
        agent.seats[view.owner.index()] = SeatState::Thinking;
        [("a person", Interface::default()), ("an agent", agent)]
    }

    /// #816: the commit, or the strip while an agent plays, stands inside the window and above
    /// the seat cards with the largest plan that the pieces allow.
    #[test]
    fn the_longest_plans_end_above_the_seat_cards() {
        let mut wrong = vec![];
        for (plan, game, groups) in [
            ("26July's March", planned(m26_march(), "march", 15), 15),
            (
                "26July's March after Infiltrate",
                planned(used(m26_march(), "infiltrate"), "march", 16),
                15,
            ),
            (
                "Directorio's March",
                planned(directorio_march(), "march", 15),
                15,
            ),
            (
                "Directorio's March after Subvert",
                planned(used(directorio_march(), "subvert"), "march", 15),
                15,
            ),
            (
                "Garrison",
                planned(government("government:garrison"), "garrison", 30),
                30,
            ),
            (
                "Garrison after Transport",
                planned(
                    used(government("government:garrison"), "transport"),
                    "garrison",
                    30,
                ),
                30,
            ),
            (
                "Limited Garrison",
                planned(limited_garrison(), "garrison", 30),
                12,
            ),
            ("Sweep", planned(sweep(), "sweep", 15), 15),
        ] {
            let view = game.observe();
            if removable(&view) != groups {
                wrong.push(format!("{plan}: {} groups, not {groups}", removable(&view)));
            }
            for (who, ui) in seatings(&view) {
                let extents = choice::panel_extents(&view, &ui);
                if extents.bottom > seat_cards_top() {
                    wrong.push(format!("{plan}, {who}: {extents:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// A group's pieces, origin and destination.
    type Line<'a> = (&'a [(Piece, u8)], &'a str, &'a str);

    /// The plan as the panel lists it.
    fn read<'a>(list: &'a List) -> Vec<Line<'a>> {
        let shown = list.shown().iter();
        shown
            .map(|group| (&*group.pieces, group.origin, group.destination))
            .collect()
    }

    /// The chosen design's ordinary plan: one line for each group, with its own pieces and
    /// faces, and the groups bound for one space together whenever they were planned.
    #[test]
    fn a_short_plan_lists_its_pieces_with_each_destination_s_groups_together() {
        let mut start = position(7, Faction::M26, &[Kind::Guerrilla]);
        for space in &mut start.spaces {
            // An Active Guerrilla joins the Underground one in Santiago.
            match space.id.as_str() {
                "la-habana" => space.pieces.last_mut().unwrap().count = 2,
                "santiago" => space.pieces.push(Group {
                    faction: Faction::M26,
                    kind: Kind::Guerrilla,
                    state: crate::State::Active,
                    count: 1,
                }),
                _ => {}
            }
        }
        let game = submitted(submitted(start.game().unwrap(), &PASSES), &["march"]);
        let game = submitted(
            game,
            &[
                "march:origin:oriente",
                "march:destination:sierra-maestra",
                "march:group:1:0",
                "march:origin:sierra-maestra",
                "march:destination:oriente",
                "march:group:1:0",
                "march:origin:santiago",
                "march:destination:sierra-maestra",
                "march:group:1:1",
            ],
        );
        let view = game.observe();
        let ui = Interface::default();
        let list = list(&view, &ui).expect("a plan");
        let [underground, active] = [Piece::Underground, Piece::Active].map(|p| p(Faction::M26));
        assert_eq!(
            read(&list),
            [
                (&[(underground, 1)][..], "Oriente", "Sierra Maestra"),
                (
                    &[(underground, 1), (active, 1)],
                    "Santiago de Cuba",
                    "Sierra Maestra"
                ),
                (&[(underground, 1)], "Sierra Maestra", "Oriente"),
            ]
        );
        assert!(!list.turns());
    }

    /// R 3.3.2: more than 3 Guerrillas and cubes together make a group that enters an Economic
    /// Center arrive Active, and the line shows the faces on arrival, as the choice says them.
    #[test]
    fn a_march_shows_the_faces_that_its_group_arrives_with() {
        let mut start = position(7, Faction::M26, &[Kind::Guerrilla]);
        for space in &mut start.spaces {
            let count = match space.id.as_str() {
                "las-villas" => 4,
                "la-habana" | "ec-las-villas-camaguey" => 0,
                _ => continue,
            };
            // `position` adds its Guerrillas last.
            space.pieces.last_mut().unwrap().count = count;
            space.pieces.retain(|group| group.count > 0);
        }
        let march = submitted(submitted(start.game().unwrap(), &PASSES), &["march"]);
        let planned = [
            "march:origin:las-villas",
            "march:destination:ec-las-villas-camaguey",
            "march:group:4:0",
        ];
        let view = submitted(march, &planned).observe();
        let list = list(&view, &Interface::default()).expect("a plan");
        assert!(list.groups[0].choice.label.ends_with("4 Active"));
        assert_eq!(list.groups[0].pieces, [(Piece::Active(Faction::M26), 4)]);
    }

    #[test]
    fn a_garrison_lists_its_troops_and_police() {
        let game = submitted(
            government("government:garrison"),
            &[
                "garrison:origin:matanzas",
                "garrison:destination:havana",
                "garrison:quantity:troops:add",
                "garrison:quantity:police:add",
                "garrison:plan-move",
            ],
        );
        let view = game.observe();
        let ui = Interface::default();
        let list = list(&view, &ui).expect("a plan");
        let cubes = [(Piece::Troops, 1), (Piece::Police, 1)];
        assert_eq!(read(&list), [(&cubes[..], "Matanzas", "Havana")]);
    }

    /// Every stop of the panel, by name, from its first page to its last, turned by the page
    /// control that Tab reaches.
    fn pages(view: &Observation, ui: &mut Interface) -> Vec<Vec<String>> {
        let mut pages = vec![];
        loop {
            let stops = choice::panel_focusable(view, ui);
            pages.push(stops.iter().map(|(name, _)| name.clone()).collect());
            let Some((_, next)) = stops.into_iter().find(|(name, _)| name == NEXT) else {
                return pages;
            };
            choice::activate(ui, &next);
        }
    }

    /// #816: with the longest plan of each Operation, every group is on a page, and Tab reaches
    /// it there before the options and the commit.
    #[test]
    fn every_planned_group_has_one_stop_on_one_page() {
        for (plan, game, lengths) in [
            ("March", planned(m26_march(), "march", 15), vec![15]),
            (
                "Garrison",
                planned(government("government:garrison"), "garrison", 30),
                vec![15, 15],
            ),
            ("Sweep", planned(sweep(), "sweep", 15), vec![15]),
        ] {
            let view = game.observe();
            let offered = view.choices.iter().filter(|c| removes(c.action()));
            let mut offered: Vec<String> =
                offered.map(|c| format!("option:{}", c.action())).collect();
            let pages = pages(&view, &mut Interface::default());
            let groups = |page: &Vec<String>| -> Vec<String> {
                let is_group = |name: &&String| offered.contains(name);
                page.iter().take_while(is_group).cloned().collect()
            };
            let mut stops: Vec<Vec<String>> = pages.iter().map(groups).collect();
            let found: Vec<usize> = stops.iter().map(Vec::len).collect();
            assert_eq!(found, lengths, "{plan}");
            let mut stops: Vec<String> = stops.drain(..).flatten().collect();
            stops.sort();
            offered.sort();
            assert_eq!(stops, offered, "{plan}");
        }
    }

    /// Pinning a group's line makes the commit read "Remove plan" and remove that group alone.
    /// Turning the page lets go of the pin, so the commit names nothing out of sight.
    #[test]
    fn a_pinned_group_is_removed_and_a_turned_page_lets_it_go() {
        let game = planned(government("government:garrison"), "garrison", 30);
        let view = game.observe();
        let mut ui = Interface::default();
        choice::activate(&mut ui, &Action::Page(PAGE));
        let (name, pin) = list(&view, &ui).unwrap().focusable().remove(3);
        choice::activate(&mut ui, &pin);
        assert_eq!(choice::commit_label(&view, &ui), "Remove plan");

        let action = name.strip_prefix("option:").unwrap();
        let label = |view: &Observation| -> Vec<String> {
            let undo = view.choices.iter().filter(|c| removes(c.action()));
            undo.map(|c| c.label.clone()).collect()
        };
        let mut left = label(&view);
        let removed = view.choices.iter().find(|c| c.action() == action).unwrap();
        left.retain(|label| *label != removed.label);
        assert_eq!(label(&submitted(game.clone(), &[action]).observe()), left);

        choice::activate(&mut ui, &Action::Page(0));
        assert_eq!(ui.choice.pinned, None);
        assert_ne!(choice::commit_label(&view, &ui), "Remove plan");
    }

    /// A group just planned is in view wherever its destination puts it, and removing one keeps
    /// the page.
    #[test]
    fn the_page_follows_a_new_group_and_stays_for_a_removed_one() {
        let mut game = government("government:garrison");
        let mut ui = Interface::default();
        let shown = |game: &Game, ui: &Interface| -> Vec<String> {
            let view = game.observe();
            let list = list(&view, ui).expect("a plan");
            let shown = list.shown().iter();
            shown.map(|group| group.choice.label.clone()).collect()
        };
        for groups in 1..=30 {
            game = planned(game, "garrison", 1);
            let view = game.observe();
            ui.choice.decided(&view);
            let newest = view.choices.iter().rfind(|c| removes(c.action())).unwrap();
            assert!(shown(&game, &ui).contains(&newest.label), "group {groups}");
        }
        choice::activate(&mut ui, &Action::Page(PAGE));
        let before = shown(&game, &ui);
        let view = game.observe();
        let first = list(&view, &ui).unwrap().shown()[0]
            .choice
            .action()
            .to_owned();
        game = submitted(game, &[&first]);
        ui.choice.decided(&game.observe());
        assert_eq!(shown(&game, &ui), before[1..]);
    }

    /// Turning a page redraws the panel, which takes the line under the pointer away before the
    /// camera looks for it. The list claims the wheel first, so the map keeps its distance.
    #[test]
    fn the_wheel_turns_the_page_and_leaves_the_map_alone() {
        use bevy::{ecs::system::RunSystemOnce, picking::backend::HitData};

        let start = position(7, Faction::Government, &[Kind::Troops, Kind::Police]);
        let game = submitted(start.game().unwrap(), &["government:garrison"]);
        let game = planned(game, "garrison", 30);
        let view = game.observe();
        let mut ui = Interface::default();
        turn(&mut ui, PAGE);
        let first = |ui: &Interface| {
            let list = list(&view, ui).unwrap();
            let (_, action) = list.shown()[0].choice.id.split_once(':').unwrap();
            action.to_owned()
        };
        let last_page = first(&ui);
        let dir = tempfile::tempdir().unwrap();
        let mut play = super::super::test_play(dir.path().join("task.json"));
        let session = play.session.as_mut().unwrap();
        session.prepare_rule_fixture(|prepared| *prepared = game);

        let mut app = App::new();
        app.add_message::<MouseWheel>()
            .insert_resource(play)
            .insert_resource(ui);
        let line = app.world_mut().spawn(Control {
            name: format!("option:{last_page}"),
            choice: false,
            action: Action::Pin(last_page.clone()),
        });
        let (line, camera) = (line.id(), Entity::PLACEHOLDER);
        let mut hover = HoverMap::default();
        let hit = HitData::new(camera, 0., None, None);
        hover.entry(PointerId::Mouse).or_default().insert(line, hit);
        app.insert_resource(hover);
        app.world_mut().write_message(MouseWheel {
            unit: MouseScrollUnit::Line,
            x: 0.,
            y: 1.,
            window: Entity::PLACEHOLDER,
            phase: bevy::input::touch::TouchPhase::Moved,
        });
        app.world_mut().run_system_once(wheel).unwrap();
        let ui = app.world().resource::<Interface>();
        assert_ne!(first(ui), last_page, "the page turned");
        let play = app.world().resource::<Play>();
        let facts = super::super::camera_facts(play, ui, &die::Roll::default());
        assert!(facts.takes_wheel);

        app.insert_resource(HoverMap::default());
        app.world_mut().run_system_once(wheel).unwrap();
        let world = app.world();
        let facts = super::super::camera_facts(
            world.resource::<Play>(),
            world.resource::<Interface>(),
            &die::Roll::default(),
        );
        assert!(!facts.takes_wheel, "away from the list the wheel zooms");
    }

    /// Beside the transfer rows of three Cash holders the page keeps 5 groups, over part of the
    /// seat cards, and the panel still ends inside the window.
    #[test]
    fn a_page_keeps_five_groups_beside_many_cash_transfers() {
        let mut start = position(7, Faction::Government, &[Kind::Troops, Kind::Police]);
        for space in &mut start.spaces {
            if ["havana", "santiago", "la-habana"].contains(&space.id.as_str()) {
                space.cash.push(crate::CashHolder {
                    faction: Faction::Government,
                    kind: Kind::Police,
                    state: crate::State::Ordinary,
                    cash: 1,
                });
            }
        }
        let game = submitted(start.game().unwrap(), &["government:garrison"]);
        let view = planned(game, "garrison", 30).observe();
        for (who, ui) in seatings(&view) {
            let list = list(&view, &ui).expect("a plan");
            assert!(list.shown().len() >= 5, "{who}: {}", list.shown().len());
            let extents = choice::panel_extents(&view, &ui);
            assert!(
                extents.bottom <= results::WINDOW_HEIGHT,
                "{who}: {extents:?}"
            );
        }
    }

    /// A group of every piece, between the spaces with the longest names, fits its one line.
    #[test]
    fn the_widest_groups_fit_one_line() {
        let massed = |faction, groups: &[(Kind, crate::State, u8)], at: &str| {
            let kinds: Vec<Kind> = groups.iter().map(|group| group.0).collect();
            let mut start = position(7, faction, &kinds);
            for space in &mut start.spaces {
                space
                    .pieces
                    .retain(|g| g.faction != faction || !kinds.contains(&g.kind));
                if space.id == at {
                    space
                        .pieces
                        .extend(groups.iter().map(|&(kind, state, count)| Group {
                            faction,
                            kind,
                            state,
                            count,
                        }));
                }
            }
            start.game().unwrap()
        };
        use crate::State::{Active, Ordinary, Underground};
        let guerrillas = [
            (Kind::Guerrilla, Underground, 5),
            (Kind::Guerrilla, Active, 10),
        ];
        let march = massed(Faction::M26, &guerrillas, "ec-las-villas-camaguey");
        let march = submitted(
            submitted(march, &PASSES),
            &[
                "march",
                "march:origin:ec-las-villas-camaguey",
                "march:destination:camaguey-province",
                "march:group:5:10",
            ],
        );
        let cubes = [(Kind::Troops, Ordinary, 15), (Kind::Police, Ordinary, 15)];
        let garrison = massed(Faction::Government, &cubes, "ec-pinar-la-habana");
        let mut garrison = submitted(
            garrison,
            &[
                "government:garrison",
                "garrison:origin:ec-pinar-la-habana",
                "garrison:destination:ec-oriente-sierra",
            ],
        );
        for kind in ["troops", "police"] {
            for _ in 0..15 {
                garrison = submitted(garrison, &[&format!("garrison:quantity:{kind}:add")]);
            }
        }
        let garrison = submitted(garrison, &["garrison:plan-move"]);
        for (game, counts) in [(march, [5, 10]), (garrison, [15, 15])] {
            let view = game.observe();
            let list = list(&view, &Interface::default()).expect("a plan");
            let drawn: Vec<u8> = list.groups[0].pieces.iter().map(|p| p.1).collect();
            assert_eq!(drawn, counts);
            assert_eq!(list.too_wide(), Vec::<String>::new());
        }
    }
}
