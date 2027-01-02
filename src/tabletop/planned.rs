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
use super::lettering::{Face, line_width};
use super::pages::{self, Page, Turn};
use super::palette::{DESK, INK, PRIMARY, QUIET};
use super::pieces::Piece;
use super::results::{self, LineKind};
use super::*;
use crate::game::{garrison, march, sweep};
use crate::{Choice, Observation};
use bevy::text::LetterSpacing;
use std::ops::Range;

/// What each Operation calls the choice that removes a planned group, before the group's place
/// in the plan.
const UNDO: [&str; 3] = [
    march::UNDO_PREFIX,
    garrison::UNDO_PREFIX,
    sweep::UNDO_PREFIX,
];
/// The page controls' seat names.
const PREVIOUS: &str = "planned:previous";
const NEXT: &str = "planned:next";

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
    /// Between a piece and its count, one kind and the next, and the pieces and the route.
    pub const GAPS: [f32; 3] = [8., 14., 20.];
    /// A line's plate: its left, its outline and the bar at its left edge.
    pub const PLATE: [f32; 3] = [14., 4.05, 8.];
}

/// Whether `action` removes a planned group.
pub(super) fn removes(action: &str) -> bool {
    UNDO.iter().any(|undo| action.starts_with(undo))
}

/// A planned move: the spaces' ids, and its pieces as they arrive, with how many of each.
struct Move<'a> {
    origin: &'a str,
    destination: &'a str,
    pieces: Vec<(Piece, u8)>,
}

/// The plan as it stands, in the order planned, which is the order of its choices.
fn moves(view: &Observation) -> Vec<Move<'_>> {
    fn planned<'a>(
        origin: &'a str,
        destination: &'a str,
        pieces: impl IntoIterator<Item = (Piece, u8)>,
    ) -> Move<'a> {
        Move {
            origin,
            destination,
            pieces: pieces.into_iter().filter(|(_, count)| *count > 0).collect(),
        }
    }
    if let Some(march) = &view.march {
        let faction = march.faction();
        march
            .planned(&view.spaces)
            .map(|(origin, destination, [underground, active], cash)| {
                let u_cash: u8 = cash[0].iter().sum();
                let a_cash: u8 = cash[1].iter().sum();
                planned(
                    &origin.id,
                    &destination.id,
                    [
                        (Piece::Underground(faction), underground),
                        (Piece::Cash, u_cash),
                        (Piece::Active(faction), active),
                        (Piece::Cash, a_cash),
                    ],
                )
            })
            .collect()
    } else if let Some(garrison) = &view.garrison {
        let moves = garrison.moves.iter();
        moves
            .map(|m| {
                let pieces = [
                    (Piece::Troops, m.troops),
                    (Piece::Cash, m.troops_cash_total()),
                    (Piece::Police, m.police),
                    (Piece::Cash, m.police_cash_total()),
                ];
                planned(&m.origin, &m.destination, pieces)
            })
            .collect()
    } else if let Some(sweep) = &view.sweep {
        let moves = sweep.moves.iter();
        moves
            .map(|m| {
                let pieces = [
                    (Piece::Troops, m.troops),
                    (Piece::Cash, m.troops_cash_total()),
                ];
                planned(&m.origin, &m.destination, pieces)
            })
            .collect()
    } else {
        vec![]
    }
}

/// The places in the plan of `moves`, in the order listed: the destinations in the map's order,
/// so that no group's removal moves the others, each with its groups in the order planned.
fn listed(view: &Observation, moves: &[Move]) -> Vec<usize> {
    let on_map = |id: &str| view.spaces.iter().position(|space| space.id == id);
    let mut places: Vec<usize> = (0..moves.len()).collect();
    places.sort_by_key(|&place| on_map(moves[place].destination));
    places
}

/// The list's presentation state, kept in `choice::State`.
#[derive(Default)]
pub(super) struct State {
    /// The line whose page is shown.
    line: usize,
    /// How many groups the plan had after the last decision.
    groups: usize,
}

impl State {
    /// The list of a match just opened at `view`, on its first page.
    pub(super) fn opened(view: &Observation) -> Self {
        Self {
            groups: moves(view).len(),
            ..default()
        }
    }

    /// A decision was committed. The page follows a group that it planned; one that it removed
    /// leaves the page where it was, so that the next can go too. Returns whether it changed
    /// the plan.
    pub(super) fn decided(&mut self, view: &Observation) -> bool {
        let moves = moves(view);
        let changed = moves.len() != self.groups;
        if moves.len() > self.groups {
            let newest = moves.len() - 1;
            let line = listed(view, &moves)
                .iter()
                .position(|&place| place == newest);
            self.line = line.unwrap_or_default();
        }
        self.groups = moves.len();
        changed
    }

    /// Shows the page of `line`.
    pub(super) fn turn(&mut self, line: usize) {
        self.line = line;
    }
}

/// A planned group on its line.
#[derive(Debug)]
pub(super) struct PlannedGroup<'a> {
    /// The choice that removes it.
    pub choice: &'a Choice,
    pub origin: &'a str,
    pub destination: &'a str,
    pub pieces: Vec<(Piece, u8)>,
}

impl PlannedGroup<'_> {
    /// Each piece's left, from the pieces' left, with the left of its count.
    fn placed(&self) -> impl Iterator<Item = ((Piece, u8), [f32; 2])> + '_ {
        let [count_gap, kind_gap, _] = at::GAPS;
        self.pieces.iter().scan(0., move |x, &(piece, count)| {
            let counted = *x + piece.size(at::PIECE[1])[0] + count_gap;
            let left = std::mem::replace(
                x,
                counted + line_width(Face::Bold, at::SIZE, &count.to_string()) + kind_gap,
            );
            Some(((piece, count), [left, counted]))
        })
    }

    /// How wide its pieces and their counts are.
    fn pieces_width(&self) -> f32 {
        self.placed()
            .last()
            .map_or(0., |((_, count), [_, counted])| {
                counted + line_width(Face::Bold, at::SIZE, &count.to_string())
            })
    }

    fn compact_space(name: &str) -> &str {
        match name {
            "Pinar del Río–La Habana EC" => "Pinar–La Habana EC",
            "Las Villas–Camagüey EC" => "Villas–Camagüey EC",
            "Oriente–Sierra Maestra EC" => "Oriente–Sierra EC",
            other => other,
        }
    }

    /// Its origin with the arrow, and destination, as drawn on one line within `routes..fig::ROW_W`.
    /// Uses full space names whenever they fit, shortening long Economic Center names only when
    /// carried Cash icons alongside both cube kinds would otherwise overflow the panel column.
    fn route(&self, routes: f32) -> (String, &str) {
        let fits = |from: &str, to: &str| {
            routes
                + line_width(Face::Regular, at::SIZE, from)
                + line_width(Face::Bold, at::SIZE, to)
                <= fig::ROW_W
        };
        let full_from = format!("{} → ", self.origin);
        if fits(&full_from, self.destination) {
            return (full_from, self.destination);
        }
        (
            format!("{} → ", Self::compact_space(self.origin)),
            Self::compact_space(self.destination),
        )
    }
}

/// The PLANNED list as the panel draws it.
#[derive(Debug)]
pub(super) struct List<'a> {
    /// The whole plan, in the order listed.
    pub groups: Vec<PlannedGroup<'a>>,
    /// The heading's top.
    top: f32,
    /// How many groups a page holds; all of them where the plan needs one page.
    per_page: usize,
    /// The first line shown.
    first: usize,
}

/// The choices that the authority offers to remove a planned group, one for each that the panel
/// lists.
pub(super) fn removals<'a>(
    view: &'a Observation,
    ui: &Interface,
) -> impl Iterator<Item = &'a Choice> + use<'a> {
    choice::panel_options(view, ui).filter(|choice| removes(choice.action()))
}

/// How many lines the list has room for beneath a column that ends at `above`, where the panel's
/// first option row stands no lower than `first_row` (frame units).
pub(super) fn lines_below(above: f32, first_row: f32) -> usize {
    let items = above + fig::LIST_GAP + fig::LIST_ITEMS;
    ((first_row - fig::ROWS_GAP - items) / at::LINE).max(0.) as usize
}

/// The plan that the panel lists at `view`: the groups that the authority offers to remove, or
/// `None` where it offers none.
pub(super) fn list<'a>(view: &'a Observation, ui: &Interface) -> Option<List<'a>> {
    let offered: Vec<&Choice> = removals(view, ui).collect();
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
    let groups: Vec<PlannedGroup> = listed(view, &moves)
        .into_iter()
        .filter_map(|place| {
            let planned = &moves[place];
            Some(PlannedGroup {
                choice: choice_of(place)?,
                origin: name(planned.origin),
                destination: name(planned.destination),
                pieces: planned.pieces.clone(),
            })
        })
        .collect();
    let above = choice::column(view, ui).bottom;
    let above = above.expect("a plan stands below the Operation's instruction");
    // How many lines leave the panel's end above the seat cards. Where the plan needs pages, the
    // last of them is the page line's.
    let first_row = choice::lowest_first_row(view, ui, pages::SEAT_CARDS);
    let fits = lines_below(above, first_row);
    let per_page = if groups.len() <= fits.min(pages::MOST + 1) {
        groups.len()
    } else {
        fits.saturating_sub(1).clamp(1, pages::MOST)
    };
    let last = groups.len() - 1;
    let first = ui.choice.planned.line.min(last) / per_page * per_page;
    Some(List {
        groups,
        top: above + fig::LIST_GAP,
        per_page,
        first,
    })
}

impl List<'_> {
    /// The lines on the page shown.
    fn lines(&self) -> Range<usize> {
        self.first..(self.first + self.per_page).min(self.groups.len())
    }

    /// The groups on the page shown.
    pub(super) fn shown(&self) -> &[PlannedGroup<'_>] {
        &self.groups[self.lines()]
    }

    fn turns(&self) -> bool {
        self.per_page < self.groups.len()
    }

    fn items_top(&self) -> f32 {
        self.top + fig::LIST_ITEMS
    }

    /// The top of the page line, which every page has at one place, so that turning a page
    /// moves nothing beneath it.
    fn page_line(&self) -> f32 {
        self.items_top() + at::LINE * self.per_page as f32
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
        let widths = self.groups.iter().map(PlannedGroup::pieces_width);
        at::PIECES + widths.fold(0., f32::max) + at::GAPS[2]
    }

    /// The groups whose line is wider than the panel's column.
    #[cfg(test)]
    pub(super) fn too_wide(&self) -> Vec<String> {
        let routes = self.routes();
        let right = |group: &PlannedGroup| {
            let (from, destination) = group.route(routes);
            routes
                + line_width(Face::Regular, at::SIZE, &from)
                + line_width(Face::Bold, at::SIZE, destination)
        };
        let wide = self.groups.iter().filter(|g| right(g) > fig::ROW_W);
        wide.map(|g| format!("`{}` ends at {:.1}", g.choice.label, right(g)))
            .collect()
    }

    /// The page controls shown.
    pub(super) fn turns_to(&self) -> Vec<Turn> {
        let mut controls = vec![];
        if let Some(before) = self.first.checked_sub(self.per_page) {
            let page = Page::Planned(before);
            controls.push(pages::previous(PREVIOUS, self.per_page, page));
        }
        let after = self.first + self.per_page;
        if after < self.groups.len() {
            let count = (self.groups.len() - after).min(self.per_page);
            controls.push(pages::next(NEXT, count, Page::Planned(after)));
        }
        controls
    }

    /// The list's stops for Tab, in the order drawn: the groups shown, then the page controls.
    pub(super) fn focusable(&self) -> Vec<(String, Action)> {
        let groups = self.shown().iter().map(|group| {
            let action = group.choice.action();
            (format!("option:{action}"), Action::Pin(action.into()))
        });
        let turns = self.turns_to().into_iter();
        groups
            .chain(turns.map(|(name, _, page)| (name.to_owned(), Action::Page(page))))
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

/// One line of `content` in the panel's list type: its left from the rows' left, its top and its
/// size (frame units).
#[allow(clippy::too_many_arguments)] // Content, place, type and the shared layout.
pub(super) fn words(
    commands: &mut Commands,
    art: &Art,
    content: &str,
    [x, y, size]: [f32; 3],
    (face, ink): (Face, Color),
    part: String,
    s: f32,
    o: Vec2,
) -> Entity {
    let [left, top, width, size] = [rx(fig::ROW_X + x), ry(y), rs(fig::ROW_W), rs(size)];
    let content = Prose::named(content);
    let entity = text(commands, art, content, left, top, width, size, s, o, 5);
    commands
        .entity(entity)
        .insert((TextColor(ink), TextLayout::no_wrap(), Part(part)));
    let bold = face == Face::Bold;
    style(commands, entity, art, bold, size * s, 0., None);
    entity
}

/// The part of the panel at `place` (frame units) that does `action` when it is clicked, with no
/// look of its own.
pub(super) fn area(
    commands: &mut Commands,
    place: [f32; 4],
    name: &str,
    action: Action,
    s: f32,
    o: Vec2,
) -> Entity {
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
        .observe(super::click)
        .id()
}

/// Draws the list in the panel of `faction`. While an agent plays it, the lines have no remove
/// mark, as its options have no plates; they still open their briefings and turn pages.
pub(super) fn draw(
    commands: &mut Commands,
    art: &Art,
    list: &List,
    ui: &Interface,
    faction: Faction,
    s: f32,
    o: Vec2,
) {
    let words = |commands: &mut Commands, content: &str, at, kind, part| {
        words(commands, art, content, at, kind, part, s, o)
    };
    let kind = LineKind::Planned;
    let groups = list.groups.len();
    let (Some(heading), Some(slug)) = (kind.heading(), kind.slug()) else {
        return;
    };
    let counted = if groups == 1 { "GROUP" } else { "GROUPS" };
    let name = format!("results-label:{slug}");
    let label = words(
        commands,
        &format!("{heading} · {groups} {counted}"),
        [0., list.top, fig::CAPS_SIZE],
        (Face::Bold, QUIET),
        name.clone(),
    );
    commands.entity(label).insert((
        LetterSpacing::Px(rs(fig::CAPS_SPACING) * s),
        results::Listed {
            part: name,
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
        .insert((GlobalZIndex(5), Part(format!("results-rule:{slug}"))));

    let area = |commands: &mut Commands, place: [f32; 4], name: &str, action: Action| {
        area(commands, place, name, action, s, o);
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
            let [w, h] = piece.size(height);
            let place = [x, top + below + (height - h) / 2., w, h];
            piece.draw(commands, art, place, format!("{name}-piece:{n}"), s, o);
            words(
                commands,
                &count.to_string(),
                [at::PIECES + counted, top + at::WORDS, at::SIZE],
                (Face::Bold, INK),
                format!("{name}-count:{n}"),
            );
        }
        let (from, destination) = group.route(routes);
        words(
            commands,
            &from,
            [routes, top + at::WORDS, at::SIZE],
            (Face::Regular, INK),
            format!("{name}-label"),
        );
        let x = routes + line_width(Face::Regular, at::SIZE, &from);
        words(
            commands,
            destination,
            [x, top + at::WORDS, at::SIZE],
            (Face::Bold, INK),
            format!("{name}-destination"),
        );
    }
    if list.turns() {
        let place = [at::PIECES, list.page_line()];
        let shown = (list.lines(), groups);
        pages::draw(commands, art, shown, list.turns_to(), place, slug, s, o);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{Group, Kind, Start, faction_seats::SeatState};
    use bevy::input::mouse::AccumulatedMouseScroll;

    /// `card` dealt on the standard set-up, with `faction`'s pieces of `kinds` replaced by one of
    /// each in every space and three in La Habana, which adjoins three Cities and Provinces: 15
    /// of each.
    pub(in crate::tabletop) fn position(card: u8, faction: Faction, kinds: &[Kind]) -> Start {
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
    pub(in crate::tabletop) fn stepped(game: &Game, steps: &[&str]) -> Option<Game> {
        offered(game, steps).map(|choice| submitted(game.clone(), &[&choice]))
    }

    /// Plans groups of one piece until the rules offer no other, `most` at the most.
    pub(in crate::tabletop) fn with_plan(mut game: Game, operation: &str, most: usize) -> Game {
        let [first, second] = match operation {
            "sweep" => ["sweep:move:", "sweep:origin:"],
            "garrison" => ["garrison:origin:", "garrison:destination:"],
            _ => ["march:origin:", "march:destination:"],
        };
        for _ in 0..most {
            if operation == "march" {
                let origins: Vec<String> = game
                    .observe()
                    .choices
                    .into_iter()
                    .filter(|c| c.supported && c.action().starts_with(first))
                    .map(|c| c.action().to_owned())
                    .collect();
                if origins.is_empty() {
                    break;
                }
                let mut fallback = None;
                let mut chosen = None;
                for origin in &origins {
                    let mut next = submitted(game.clone(), &[origin]);
                    next = stepped(&next, &[second]).expect("the place has another end");
                    while offered(&next, &["march:group:1:0", "march:group:0:1"]).is_none() {
                        let choices = next.observe().choices;
                        let is_fewer = |c: &&crate::Choice| {
                            c.supported
                                && c.action().starts_with("march:quantity:")
                                && c.label.starts_with("Select one fewer")
                        };
                        let fewer = choices
                            .iter()
                            .filter(is_fewer)
                            .find(|c| c.action().contains(":cash:"))
                            .or_else(|| {
                                choices
                                    .iter()
                                    .filter(is_fewer)
                                    .find(|c| c.action().starts_with("march:quantity:1:"))
                            })
                            .or_else(|| choices.iter().find(is_fewer))
                            .map(|c| c.action().to_owned())
                            .expect("a quantity row to trim");
                        next = submitted(next, &[&fewer]);
                    }
                    let group = offered(&next, &["march:group:1:0", "march:group:0:1"])
                        .expect("one Guerrilla to plan");
                    let planned = submitted(next, &[&group]);
                    if !group.contains(":cash:") {
                        chosen = Some(planned);
                        break;
                    }
                    fallback.get_or_insert(planned);
                }
                game = chosen.or(fallback).expect("one Guerrilla to plan");
            } else {
                let Some(mut next) = stepped(&game, &[first]) else {
                    break;
                };
                next = stepped(&next, &[second]).expect("the place has another end");
                let adds = [
                    format!("{operation}:quantity:troops:add"),
                    format!("{operation}:quantity:police:add"),
                    format!("{operation}:quantity:troops:cash:"),
                    format!("{operation}:quantity:police:cash:"),
                ];
                let refs: Vec<&str> = adds.iter().map(String::as_str).collect();
                next = stepped(&next, &refs).expect("a cube to add");
                game = submitted(next, &[&format!("{operation}:plan-move")]);
            }
        }
        game
    }

    const PASSES: [&str; 3] = ["government:pass", "directorio:pass", "syndicate:pass"];

    /// 26July's March open, with 15 Guerrillas on the map.
    pub(in crate::tabletop) fn m26_march() -> Game {
        marching(position(7, Faction::M26, &[Kind::Guerrilla]), Faction::M26)
    }

    /// Directorio's March open, with 15 Guerrillas on the map.
    fn directorio_march() -> Game {
        let start = position(7, Faction::Directorio, &[Kind::Guerrilla]);
        marching(start, Faction::Directorio)
    }

    /// All 6 Syndicate Guerrillas on the map, on card 7.
    pub(in crate::tabletop) fn syndicate_start() -> Start {
        let mut start = Start {
            current_card: 7,
            draw_deck: vec![45],
            resources: [40; 4],
            ..Start::standard(1)
        };
        for id in [
            "havana",
            "la-habana",
            "matanzas",
            "las-villas",
            "camaguey-province",
            "oriente",
        ] {
            start
                .spaces
                .iter_mut()
                .find(|s| s.id == id)
                .unwrap()
                .pieces
                .push(Group {
                    faction: Faction::Syndicate,
                    kind: Kind::Guerrilla,
                    state: crate::State::Underground,
                    count: 1,
                });
        }
        start
    }

    /// `faction`'s March open at `start`, on card 7.
    pub(in crate::tabletop) fn marching(start: Start, faction: Faction) -> Game {
        let open: &[&str] = match faction {
            Faction::Directorio => &["government:pass", "directorio:march"],
            Faction::Syndicate => &["government:pass", "directorio:pass", "syndicate:march"],
            _ => &[PASSES[0], PASSES[1], PASSES[2], "march"],
        };
        submitted(start.game().unwrap(), open)
    }

    /// Syndicate's March open, with all 6 Syndicate Guerrillas on the map.
    fn syndicate_march() -> Game {
        marching(syndicate_start(), Faction::Syndicate)
    }

    /// Government's Operation `open`, with 15 Troops and 15 Police on the map.
    pub(in crate::tabletop) fn government(open: &str) -> Game {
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
    pub(in crate::tabletop) fn sweep() -> Game {
        let mut game = government("government:sweep");
        while let Some(next) = stepped(&game, &["sweep:dest:add:"]) {
            game = next;
        }
        game
    }

    /// The first use that the rules offer of a Special Activity, `activity`.
    pub(in crate::tabletop) fn used(game: Game, activity: &str) -> Game {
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
    pub(in crate::tabletop) fn seatings(view: &Observation) -> [(&'static str, Interface); 2] {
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
            ("26July's March", with_plan(m26_march(), "march", 15), 15),
            (
                "26July's March after Infiltrate",
                with_plan(used(m26_march(), "infiltrate"), "march", 16),
                15,
            ),
            (
                "Directorio's March",
                with_plan(directorio_march(), "march", 15),
                15,
            ),
            (
                "Directorio's March after Subvert",
                with_plan(used(directorio_march(), "subvert"), "march", 15),
                15,
            ),
            (
                "Syndicate's March",
                with_plan(syndicate_march(), "march", 6),
                6,
            ),
            (
                "Garrison",
                with_plan(government("government:garrison"), "garrison", 30),
                30,
            ),
            (
                "Garrison after Transport",
                with_plan(
                    used(government("government:garrison"), "transport"),
                    "garrison",
                    30,
                ),
                30,
            ),
            (
                "Limited Garrison",
                with_plan(limited_garrison(), "garrison", 30),
                12,
            ),
            ("Sweep", with_plan(sweep(), "sweep", 15), 15),
        ] {
            let view = game.observe();
            if removable(&view) != groups {
                wrong.push(format!("{plan}: {} groups, not {groups}", removable(&view)));
            }
            for (who, ui) in seatings(&view) {
                let crowded = choice::over_the_seat_cards(&view, &ui);
                wrong.extend(crowded.map(|extents| format!("{plan}, {who}: {extents}")));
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
                (&[(underground, 1)][..], "Sierra Maestra", "Oriente"),
                (&[(underground, 1)], "Oriente", "Sierra Maestra"),
                (
                    &[(underground, 1), (active, 1)],
                    "Santiago de Cuba",
                    "Sierra Maestra"
                ),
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
            ("March", with_plan(m26_march(), "march", 15), vec![15]),
            (
                "Garrison",
                with_plan(government("government:garrison"), "garrison", 30),
                vec![15, 15],
            ),
            ("Sweep", with_plan(sweep(), "sweep", 15), vec![15]),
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
        let game = with_plan(government("government:garrison"), "garrison", 30);
        let view = game.observe();
        let mut ui = Interface::default();
        choice::activate(&mut ui, &Action::Page(Page::Planned(pages::MOST)));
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

        choice::activate(&mut ui, &Action::Page(Page::Planned(0)));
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
            game = with_plan(game, "garrison", 1);
            let view = game.observe();
            ui.choice.decided(&view);
            let newest = view.choices.iter().rfind(|c| removes(c.action())).unwrap();
            assert!(shown(&game, &ui).contains(&newest.label), "group {groups}");
        }
        choice::activate(&mut ui, &Action::Page(Page::Planned(pages::MOST)));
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

    /// Taking out the first group bound for a space leaves the others in their places.
    #[test]
    fn a_removed_group_leaves_the_others_in_order() {
        let mut game = government("government:garrison");
        for (origin, destination) in [
            ("matanzas", "havana"),
            ("las-villas", "camaguey-city"),
            ("santiago", "havana"),
        ] {
            let origin = format!("garrison:origin:{origin}");
            let destination = format!("garrison:destination:{destination}");
            let steps = [
                &*origin,
                &*destination,
                "garrison:quantity:troops:add",
                "garrison:plan-move",
            ];
            game = submitted(game, &steps);
        }
        let origins = |game: &Game| -> Vec<String> {
            let view = game.observe();
            let list = list(&view, &Interface::default()).expect("a plan");
            list.groups.iter().map(|g| g.origin.to_owned()).collect()
        };
        assert_eq!(
            origins(&game),
            ["Matanzas", "Santiago de Cuba", "Las Villas"]
        );
        let game = submitted(game, &["garrison:undo:0"]);
        assert_eq!(origins(&game), ["Santiago de Cuba", "Las Villas"]);
    }

    /// A save that holds a long plan opens on its first page. The first group removed after that,
    /// on the second page, leaves that page in view.
    #[test]
    fn a_reopened_plan_keeps_its_page_when_a_group_goes() {
        let dir = tempfile::tempdir().unwrap();
        let save = dir.path().join("plan.json");
        let start = position(7, Faction::Government, &[Kind::Troops, Kind::Police]);
        let mut session = Session::create_from(&save, start).unwrap();
        let mut submit = |step: &str| {
            let action = offered(session.game(), &[step]).unwrap_or_else(|| panic!("{step}"));
            let view = session.observe();
            let id = format!("{}:{action}", view.revision);
            session.submit(view.owner, view.revision, &id).unwrap();
        };
        submit("government:garrison");
        for _ in 0..25 {
            submit("garrison:origin:");
            submit("garrison:destination:");
            submit("garrison:quantity:");
            submit("garrison:plan-move");
        }
        drop(session);

        let mut play = super::super::test_play(dir.path().join("other.json"));
        play.options.save = save;
        let mut ui = Interface::default();
        super::super::admit_session(Path::new("art/atlas"), &mut play, &mut ui);
        let game = play.session.unwrap().game().clone();
        let view = game.observe();
        assert_eq!(list(&view, &ui).unwrap().lines(), 0..15);
        turn(&mut ui, pages::MOST);
        let page = list(&view, &ui).unwrap();
        let gone = page.shown()[0].choice.action();
        let view = submitted(game, &[gone]).observe();
        ui.choice.decided(&view);
        assert_eq!(list(&view, &ui).unwrap().lines(), 15..24);
    }

    /// The human's pin on a planned group goes when the agent that decides changes the plan:
    /// its page may have turned, and its place may be another group's.
    #[test]
    fn an_agent_s_change_of_plan_lets_go_of_a_pinned_group() {
        let game = with_plan(government("government:garrison"), "garrison", 16);
        let mut ui = Interface::default();
        let before = game.observe();
        ui.choice.decided(&before);
        choice::activate(&mut ui, &Action::Pin("garrison:undo:2".into()));

        let selecting = stepped(&game, &["garrison:origin:"]).unwrap();
        let selecting_view = selecting.observe();
        ui.choice.agent_decided(&before, &selecting_view, false);
        assert!(ui.choice.pinned.is_some(), "the plan is the same");
        let removed = submitted(game, &["garrison:undo:0"]);
        ui.choice
            .agent_decided(&selecting_view, &removed.observe(), false);
        assert_eq!(ui.choice.pinned, None);
    }

    /// Turning a page redraws the panel, which takes the line under the pointer away before the
    /// camera looks for it. The list claims the wheel first, so the map keeps its distance.
    #[test]
    fn the_wheel_turns_the_page_and_leaves_the_map_alone() {
        use bevy::{ecs::system::RunSystemOnce, picking::backend::HitData};

        let start = position(7, Faction::Government, &[Kind::Troops, Kind::Police]);
        let game = submitted(start.game().unwrap(), &["government:garrison"]);
        let game = with_plan(game, "garrison", 30);
        let view = game.observe();
        let mut ui = Interface::default();
        turn(&mut ui, pages::MOST);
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
        app.insert_resource(play).insert_resource(ui);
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
        app.insert_resource(AccumulatedMouseScroll {
            unit: bevy::input::mouse::MouseScrollUnit::Line,
            delta: Vec2::Y,
        });
        app.world_mut().run_system_once(pages::wheel).unwrap();
        let ui = app.world().resource::<Interface>();
        assert_ne!(first(ui), last_page, "the page turned");
        let play = app.world().resource::<Play>();
        let facts = super::super::camera_facts(play, ui, &die::Roll::default());
        assert!(facts.takes_wheel);

        app.insert_resource(HoverMap::default());
        app.world_mut().run_system_once(pages::wheel).unwrap();
        let world = app.world();
        let facts = super::super::camera_facts(
            world.resource::<Play>(),
            world.resource::<Interface>(),
            &die::Roll::default(),
        );
        assert!(!facts.takes_wheel, "away from the list the wheel zooms");
    }

    /// A piece that holds Cash: its faction, kind and face.
    pub(in crate::tabletop) type Holder = (Faction, Kind, crate::State);

    /// `piece` with 1 Cash.
    pub(in crate::tabletop) fn holding((faction, kind, state): Holder) -> crate::CashHolder {
        crate::CashHolder {
            faction,
            kind,
            state,
            cash: 1,
        }
    }

    /// The two Economic Centers with long names, where Cash transfers stand tallest.
    pub(in crate::tabletop) const CENTERS: [&str; 2] = ["ec-pinar-la-habana", "ec-oriente-sierra"];

    /// Puts a piece of every kind and face in each of [`CENTERS`], and `held`'s pieces beside
    /// them, each with 1 Cash.
    pub(in crate::tabletop) fn hold_cash_in_centers(start: &mut Start, held: [&[Holder]; 2]) {
        use crate::State::{Active, Ordinary, Underground};
        let mut every = vec![
            (Faction::Government, Kind::Troops, Ordinary),
            (Faction::Government, Kind::Police, Ordinary),
        ];
        for faction in [Faction::M26, Faction::Directorio, Faction::Syndicate] {
            every.extend([Underground, Active].map(|face| (faction, Kind::Guerrilla, face)));
        }
        for (center, holders) in CENTERS.into_iter().zip(held) {
            let mut spaces = start.spaces.iter_mut();
            let space = spaces.find(|space| space.id == center).unwrap();
            let group = |&(faction, kind, state): &Holder| Group {
                faction,
                kind,
                state,
                count: 1 + u8::from(holders.contains(&(faction, kind, state))),
            };
            space.pieces = every.iter().map(group).collect();
            space.cash = holders.iter().copied().map(holding).collect();
        }
    }

    /// Beside the tallest lines of Cash transfers a page keeps 5 groups, or 4 in Syndicate's March
    /// and 3 in Garrison and Sweep, which list 8 rows, and the panel still ends above the seat
    /// cards (#821). A person has the most below the plan where both the faction
    /// that decides and another one hold Cash, and an agent where only other factions do.
    /// From the first heading, those lines are as tall as the design's calculation, 227.4 and
    /// 178.5 px, less the 8.9 px between it and the last row. While Government decides, an agent's
    /// panel lists only Guerrillas' lines. Those are narrower, so that a name stands above them
    /// (14.8 px) only in a space with three of the holders.
    #[test]
    fn a_page_keeps_its_groups_beside_the_cash_transfers() {
        use crate::State::{Ordinary, Underground};
        use Faction::{Directorio, Government, M26, Syndicate};
        let troops = (Government, Kind::Troops, Ordinary);
        let police = (Government, Kind::Police, Ordinary);
        let guerrilla = |faction, face| (faction, Kind::Guerrilla, face);
        let [m26, directorio, syndicate] =
            [M26, Directorio, Syndicate].map(|faction| guerrilla(faction, Underground));
        let (person, agent) = (0, 1);
        let both = &[troops, directorio][..];
        let both_syn = &[troops, syndicate][..];
        let others = [&[m26, directorio, syndicate][..], &[directorio]];
        let cubes = &[troops, police][..];
        let mut wrong = vec![];
        for (operation, held, seating, tall, min_shown) in [
            // Garrison and Sweep fold their 3 Special Activities + Launder into Layout E's
            // sectioned cards (#807), leaving at least 3–4 planned groups beside Cash transfers.
            ("garrison", [both, both], person, 218.5, 3),
            ("garrison", others, agent, 154.8, 4),
            ("sweep", [both, both], person, 218.5, 3),
            ("sweep", others, agent, 154.8, 4),
            ("march", [both, both], person, 218.5, 5),
            ("march", [cubes, cubes], agent, 169.6, 5),
            // Syndicate holds 6 Guerrillas total (R 1.4.1); under Layout E (#807), ordinary March
            // groups Profit/Muscle/Bribe + Launder into the sectioned cards above Table Actions.
            // Beside the tallest Cash transfers every layout still ends above the seat cards: 4 of
            // 4 bare groups with 2 Syndicate Cash holders (person), 4 of 5 with 1 Syndicate Cash
            // holder (person), and 4 of 6 on page 1 when an agent decides.
            ("syndicate:march", [both_syn, both_syn], person, 218.5, 4),
            ("syndicate:march", [both_syn, cubes], person, 203.7, 4),
            ("syndicate:march", [cubes, cubes], agent, 169.6, 4),
        ] {
            let march = operation == "march";
            let syn_march = operation == "syndicate:march";
            let mut start = if march {
                position(7, Directorio, &[Kind::Guerrilla])
            } else {
                position(7, Government, &[Kind::Troops, Kind::Police])
            };
            // The other spaces have fewer pieces, for the game's limits.
            hold_cash_in_centers(&mut start, held);
            let syn_cash_holders: usize = held
                .iter()
                .flat_map(|h| h.iter())
                .filter(|h| **h == syndicate)
                .count();
            for space in &mut start.spaces {
                if CENTERS.contains(&space.id.as_str()) {
                    continue;
                }
                let few = ["matanzas", "pinar-del-rio"].contains(&space.id.as_str());
                let extra_syn = syn_march
                    && ((syn_cash_holders == 0 && few)
                        || (syn_cash_holders == 1 && space.id == "matanzas"));
                space.pieces.retain(|group| match group.faction {
                    Government => true,
                    Directorio => march && !few,
                    M26 | Syndicate => group.kind != Kind::Guerrilla,
                });
                space.pieces.iter_mut().for_each(|group| group.count = 1);
                if extra_syn {
                    space.pieces.push(Group {
                        faction: Syndicate,
                        kind: Kind::Guerrilla,
                        state: Underground,
                        count: 1,
                    });
                }
            }
            let mut game = start.game().unwrap();
            let open = match operation {
                "march" => &["government:pass", "directorio:march"][..],
                "syndicate:march" => &["government:pass", "directorio:pass", "syndicate:march"],
                "garrison" => &["government:garrison"],
                _ => &["government:sweep"],
            };
            game = submitted(game, open);
            while let Some(next) = stepped(&game, &["sweep:dest:add:"]) {
                game = next;
            }
            let plan_op = if syn_march { "march" } else { operation };
            let view = with_plan(game, plan_op, 12).observe();
            let (who, ui) = &seatings(&view)[seating];
            let transfers = choice::transfers(&view, ui).expect("Cash to transfer");
            let height = rs(transfers.bottom() - transfers.top());
            assert!(
                (height - tall).abs() < 1.5,
                "{operation}, {who}: {height} for {tall}"
            );
            let list = list(&view, ui).expect("a plan");
            let (shown, planned) = (list.shown().len(), list.groups.len());
            if shown < min_shown {
                wrong.push(format!("{operation}, {who}: {shown} of {planned} groups"));
            }
            let crowded = choice::over_the_seat_cards(&view, ui);
            wrong.extend(crowded.map(|extents| format!("{operation}, {who}: {extents}")));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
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

    /// A planned March group carrying Cash on both faces on the widest route draws Cash beside
    /// each face and still fits one line.
    #[test]
    fn a_widest_march_group_with_cash_draws_cash_and_fits_one_line() {
        use crate::State::{Active, Underground};
        let mut start = position(7, Faction::M26, &[Kind::Guerrilla]);
        for space in &mut start.spaces {
            space
                .pieces
                .retain(|g| g.faction != Faction::M26 || g.kind != Kind::Guerrilla);
            if space.id == "ec-las-villas-camaguey" {
                space.pieces.extend([
                    Group {
                        faction: Faction::M26,
                        kind: Kind::Guerrilla,
                        state: Underground,
                        count: 5,
                    },
                    Group {
                        faction: Faction::M26,
                        kind: Kind::Guerrilla,
                        state: Active,
                        count: 10,
                    },
                ]);
                space.cash.extend([
                    crate::CashHolder {
                        faction: Faction::M26,
                        kind: Kind::Guerrilla,
                        state: Underground,
                        cash: 2,
                    },
                    crate::CashHolder {
                        faction: Faction::M26,
                        kind: Kind::Guerrilla,
                        state: Active,
                        cash: 2,
                    },
                ]);
            }
        }
        let march = submitted(
            submitted(start.game().unwrap(), &PASSES),
            &[
                "march",
                "march:origin:ec-las-villas-camaguey",
                "march:destination:camaguey-province",
                "march:group:5:10:cash:2:2",
            ],
        );
        let view = march.observe();
        let list = list(&view, &Interface::default()).expect("a plan");
        assert_eq!(
            list.groups[0].pieces,
            vec![
                (Piece::Underground(Faction::M26), 5),
                (Piece::Cash, 2),
                (Piece::Active(Faction::M26), 10),
                (Piece::Cash, 2),
            ]
        );
        assert_eq!(list.too_wide(), Vec::<String>::new());
    }

    /// Widest planned Garrison (15T + 2 Cash, 15P + 2 Cash) and Sweep (15T + 4 Cash) groups draw
    /// Cash beside their cubes and still fit one line (#803).
    #[test]
    fn widest_garrison_and_sweep_groups_with_cash_draw_cash_and_fit_one_line() {
        use crate::State::Ordinary;

        let mut g_start = position(7, Faction::Government, &[Kind::Troops, Kind::Police]);
        for space in &mut g_start.spaces {
            space.pieces.retain(|g| {
                g.faction != Faction::Government || !matches!(g.kind, Kind::Troops | Kind::Police)
            });
            if space.id == "ec-pinar-la-habana" {
                space.pieces.extend([
                    Group {
                        faction: Faction::Government,
                        kind: Kind::Troops,
                        state: Ordinary,
                        count: 15,
                    },
                    Group {
                        faction: Faction::Government,
                        kind: Kind::Police,
                        state: Ordinary,
                        count: 15,
                    },
                ]);
                space.cash.extend([
                    crate::CashHolder {
                        faction: Faction::Government,
                        kind: Kind::Troops,
                        state: Ordinary,
                        cash: 2,
                    },
                    crate::CashHolder {
                        faction: Faction::Government,
                        kind: Kind::Police,
                        state: Ordinary,
                        cash: 2,
                    },
                ]);
            }
        }
        let mut garrison = submitted(
            g_start.game().unwrap(),
            &[
                "government:garrison",
                "garrison:origin:ec-pinar-la-habana",
                "garrison:destination:ec-oriente-sierra",
                "garrison:quantity:troops:cash:2:add",
                "garrison:quantity:police:cash:2:add",
            ],
        );
        for kind in ["troops", "police"] {
            for _ in 0..14 {
                garrison = submitted(garrison, &[&format!("garrison:quantity:{kind}:add")]);
            }
        }
        let garrison = submitted(garrison, &["garrison:plan-move"]);
        let g_view = garrison.observe();
        let g_list = list(&g_view, &Interface::default()).expect("garrison plan");
        assert_eq!(
            g_list.groups[0].pieces,
            vec![
                (Piece::Troops, 15),
                (Piece::Cash, 2),
                (Piece::Police, 15),
                (Piece::Cash, 2),
            ]
        );
        assert_eq!(g_list.too_wide(), Vec::<String>::new());

        // Check every distinct (origin, destination) pair on the map at the widest Garrison
        // payload (15T + 2 Cash, 15P + 2 Cash) so no legal pair can overflow `fig::ROW_W`.
        let routes = g_list.routes();
        let pieces = g_list.groups[0].pieces.clone();
        let sample_choice = g_list.groups[0].choice;
        for origin in &g_view.spaces {
            for dest in &g_view.spaces {
                if origin.id == dest.id {
                    continue;
                }
                let group = PlannedGroup {
                    choice: sample_choice,
                    origin: &origin.name,
                    destination: &dest.name,
                    pieces: pieces.clone(),
                };
                let (from, to) = group.route(routes);
                let right = routes
                    + line_width(Face::Regular, at::SIZE, &from)
                    + line_width(Face::Bold, at::SIZE, to);
                assert!(
                    right <= fig::ROW_W,
                    "route `{from}{to}` ({} -> {}) ends at {right:.1} > {:.1}",
                    origin.id,
                    dest.id,
                    fig::ROW_W
                );
            }
        }

        let mut s_start = position(7, Faction::Government, &[Kind::Troops]);
        for space in &mut s_start.spaces {
            space
                .pieces
                .retain(|g| g.faction != Faction::Government || g.kind != Kind::Troops);
            if space.id == "ec-las-villas-camaguey" {
                space.pieces.push(Group {
                    faction: Faction::Government,
                    kind: Kind::Troops,
                    state: Ordinary,
                    count: 15,
                });
                space.cash.push(crate::CashHolder {
                    faction: Faction::Government,
                    kind: Kind::Troops,
                    state: Ordinary,
                    cash: 4,
                });
            }
        }
        let mut sweep = submitted(
            s_start.game().unwrap(),
            &[
                "government:sweep",
                "sweep:dest:add:camaguey-province",
                "sweep:move:camaguey-province",
                "sweep:origin:ec-las-villas-camaguey",
                "sweep:quantity:troops:cash:4:add",
            ],
        );
        for _ in 0..14 {
            sweep = submitted(sweep, &["sweep:quantity:troops:add"]);
        }
        let sweep = submitted(sweep, &["sweep:plan-move"]);
        let s_view = sweep.observe();
        let s_list = list(&s_view, &Interface::default()).expect("sweep plan");
        assert_eq!(
            s_list.groups[0].pieces,
            vec![(Piece::Troops, 15), (Piece::Cash, 4)]
        );
        assert_eq!(s_list.too_wide(), Vec::<String>::new());
    }
}
