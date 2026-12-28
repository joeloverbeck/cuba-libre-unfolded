//! The pages of a list that is longer than the panel has room for: PLANNED's (#816) and DONE's
//! (#822). Each list says which of its lines a page shows; both have the page line drawn here,
//! and both leave the panel's end above the seat cards.
use super::choice::fig;
use super::lettering::{Face, line_width};
use super::palette::{PRIMARY, QUIET};
use super::planned::{area, words};
use super::*;
use bevy::input::mouse::AccumulatedMouseScroll;
use std::ops::Range;
use unfolded_tabletop::camera::wheel_steps;

/// The most lines on a page.
pub(super) const MOST: usize = 15;
/// The top of the seat cards and Save · quit on a 16:9 window, in reference px
/// (`atlas-main-view.layout.json`). A wider or taller window leaves the panel more room.
pub(super) const SEAT_CARDS: f32 = 1896. * HEIGHT / 2160.;
/// The page line, from the nodes `D · Moves as pieces` (`long-plans.figcraft`) and `D · Pieces
/// first` (`drawn-results.figcraft`), in frame units: its words' place below its top, their
/// size, the space between its two controls and how far a control reaches past its words.
const LINE: [f32; 4] = [6., 35.1, 48., 12.];

/// A list that turns pages, with what its page control shows next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    /// PLANNED's page that holds this line.
    Planned(usize),
    /// DONE's page, counted back from the newest.
    Done(usize),
}

/// A page control: its seat name, its words and the page that it shows.
pub(super) type Turn = (&'static str, String, Page);

/// Cuts lines that take `rows` rows each into pages of at most `room` rows, filled from the
/// newest line and listed from the newest page.
pub(super) fn from_newest(rows: &[usize], room: usize) -> Vec<Range<usize>> {
    let mut pages = vec![];
    let (mut end, mut taken) = (rows.len(), 0);
    for (line, &height) in rows.iter().enumerate().rev() {
        if taken > 0 && taken + height > room {
            pages.push(line + 1..end);
            (end, taken) = (line + 1, 0);
        }
        taken += height;
    }
    pages.push(0..end);
    pages
}

/// Draws the page line at `top` (frame units): which `shown` lines of `total` stand above it,
/// from `left`, then `turns` at the rows' right.
#[allow(clippy::too_many_arguments)] // The line, its place and the shared layout.
pub(super) fn draw(
    commands: &mut Commands,
    art: &Art,
    (shown, total): (Range<usize>, usize),
    turns: Vec<Turn>,
    [left, top]: [f32; 2],
    part: &str,
    s: f32,
    o: Vec2,
) {
    let [below, size, apart, past] = LINE;
    words(
        commands,
        art,
        &format!("{}–{} of {total}", shown.start + 1, shown.end),
        [left, top + below, size],
        (Face::Regular, QUIET),
        format!("{part}-range"),
        s,
        o,
    );
    let mut right = fig::ROW_W;
    for (name, label, page) in turns.into_iter().rev() {
        let wide = line_width(Face::Bold, size, &label);
        let x = right - wide;
        let height = fig::ASSAULT_RECORD[1];
        let place = [fig::ROW_X + x - past, top, wide + 2. * past, height];
        area(commands, place, name, Action::Page(page), s, o);
        words(
            commands,
            art,
            &label,
            [x, top + below, size],
            (Face::Bold, PRIMARY),
            format!("{name}-label"),
            s,
            o,
        );
        right = x - apart;
    }
}

/// Shows `page`. A pin or a focus on a planned group leaves with its page, so the commit never
/// reads a group out of sight.
pub(super) fn turn(ui: &mut Interface, page: Page) {
    match page {
        Page::Planned(line) => planned::turn(ui, line),
        Page::Done(back) => ui.choice.done = back,
    }
    ui.dirty = true;
}

/// After Enter turned a page from its control: the focus stays on it, or goes to the same list's
/// other one where the page it turned to has none of that name.
pub(super) fn refocus(view: &Observation, ui: &mut Interface) {
    let Some(focus) = ui.choice.focus.clone() else {
        return;
    };
    let list = |name: &str| name.split(':').next().map(str::to_owned);
    let turns = choice::turns(view, ui);
    let kept = turns.iter().find(|(name, ..)| *name == focus);
    let kept = kept.or_else(|| turns.iter().find(|(name, ..)| list(name) == list(&focus)));
    ui.choice.focus = kept.map(|(name, ..)| (*name).to_owned());
}

/// The lines of a DONE list that turns pages, which take the pointer so that the wheel can turn
/// them. They do nothing when they are clicked.
#[derive(Component)]
pub(super) struct DoneLines;

/// The mouse wheel over a list that turns pages turns its page, one page to a notch. This runs
/// before the panel is redrawn, which takes away the line that the pointer is on: the camera,
/// which looks for that line later in the frame, reads `choice::State::takes_wheel` instead.
pub(super) fn wheel(
    scroll: Res<AccumulatedMouseScroll>,
    mut turned: Local<f32>,
    hover: Res<HoverMap>,
    controls: Query<&Control>,
    done: Query<&DoneLines>,
    play: Res<Play>,
    mut ui: ResMut<Interface>,
) {
    let notches = wheel_steps(&scroll);
    let list = |entity: Entity| {
        if done.contains(entity) {
            return Some("done");
        }
        let name = &*controls.get(entity).ok()?.name;
        let planned = name.strip_prefix("option:").is_some_and(planned::removes);
        match name.split(':').next() {
            _ if planned => Some("planned"),
            Some("planned") => Some("planned"),
            Some("done") => Some("done"),
            _ => None,
        }
    };
    let hits = hover.get(&PointerId::Mouse);
    let over = hits.and_then(|hits| hits.keys().find_map(|&entity| list(entity)));
    if ui.choice.takes_wheel != over.is_some() {
        ui.choice.takes_wheel = over.is_some();
    }
    let Some(over) = over else {
        *turned = 0.;
        return;
    };
    if notches == 0. {
        return;
    }
    *turned += notches;
    if turned.abs() < 1. {
        return;
    }
    let way = if *turned > 0. { "previous" } else { "next" };
    *turned = 0.;
    let Some(session) = &play.session else { return };
    let turns = choice::turns(&session.observe(), &ui);
    let page = turns
        .into_iter()
        .find_map(|(name, _, page)| (name.split_once(':') == Some((over, way))).then_some(page));
    if let Some(page) = page {
        turn(&mut ui, page);
    }
}
