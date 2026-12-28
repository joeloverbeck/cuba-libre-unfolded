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

impl Page {
    /// Whether `other` is a page of the same list.
    fn same_list(self, other: Self) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }
}

/// A page control: its seat name, its words and the page that it shows.
pub(super) type Turn = (&'static str, String, Page);

/// The control `name` that goes back to the `count` lines of `page`.
pub(super) fn previous(name: &'static str, count: usize, page: Page) -> Turn {
    (name, format!("‹ Previous {count}"), page)
}

/// The control `name` that goes on to the `count` lines of `page`.
pub(super) fn next(name: &'static str, count: usize, page: Page) -> Turn {
    (name, format!("Next {count} ›"), page)
}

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

/// After Enter turned to `page` from its control: the focus stays on it, or goes to the same
/// list's other one where the page it turned to has none of that name.
pub(super) fn refocus(view: &Observation, ui: &mut Interface, page: Page) {
    let Some(focus) = ui.choice.focus.clone() else {
        return;
    };
    let turns = choice::turns(view, ui);
    let kept = turns.iter().find(|(name, ..)| *name == focus);
    let kept = kept.or_else(|| turns.iter().find(|(.., to)| to.same_list(page)));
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
            return Some(Page::Done(0));
        }
        let control = controls.get(entity).ok()?;
        match control.action {
            Action::Page(page) => Some(page),
            _ => (control.name.strip_prefix("option:"))
                .is_some_and(planned::removes)
                .then_some(Page::Planned(0)),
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
        .find_map(|(name, _, page)| (page.same_list(over) && name.ends_with(way)).then_some(page));
    if let Some(page) = page {
        turn(&mut ui, page);
    }
}

#[cfg(test)]
mod tests {
    use super::super::execution;
    use super::super::planned::tests::*;
    use super::*;
    use crate::{CashHolder, Group, Kind, State};

    /// `card` with 15 Troops and 15 Police on the map, 49 Resources for Government, and one
    /// Underground Guerrilla of each of `factions` in every space: the most that Government's
    /// Operations can move and Activate.
    fn crowded(card: u8, factions: &[Faction]) -> crate::Start {
        let mut start = position(card, Faction::Government, &[Kind::Troops, Kind::Police]);
        start.resources[Faction::Government.index()] = 49;
        for space in &mut start.spaces {
            space
                .pieces
                .retain(|g| g.faction == Faction::Government || g.kind != Kind::Guerrilla);
            for &faction in factions {
                space.pieces.push(Group {
                    faction,
                    kind: Kind::Guerrilla,
                    state: State::Underground,
                    count: 1,
                });
            }
        }
        start
    }

    const PREVIOUS: &str = "done:previous";
    const NEXT: &str = "done:next";
    const BOTH: [Faction; 2] = [Faction::M26, Faction::Directorio];

    /// Every choice that begins with `step`, until the rules offer no other.
    fn each(mut game: Game, step: &str) -> Game {
        while let Some(next) = stepped(&game, &[step]) {
            game = next;
        }
        game
    }

    /// A Garrison of `groups`, its Transport first where `transport` says so, moved.
    fn garrison(game: Game, transport: bool, groups: usize) -> Game {
        let mut game = submitted(game, &["government:garrison"]);
        if transport {
            game = used(game, "transport");
        }
        let game = with_plan(game, "garrison", groups);
        submitted(game, &["garrison:commit-moves"])
    }

    /// A Sweep of `groups` into every City and Province, moved.
    fn swept(game: Game, groups: usize) -> Game {
        let game = each(submitted(game, &["government:sweep"]), "sweep:dest:add:");
        submitted(with_plan(game, "sweep", groups), &["sweep:commit"])
    }

    /// `start`, on card 17, after its shaded Event, with the turn passed on to Government.
    fn after_event(start: crate::Start) -> Game {
        let game = start.game().unwrap();
        let mut game = submitted(game, &["event:shaded", "resolve-shaded"]);
        while game.observe().owner != Faction::Government {
            let pass = format!("{}:pass", game.observe().owner.slug());
            game = submitted(game, &[&pass]);
        }
        game
    }

    /// The names of the DONE items that the panel draws, and of all that the authority lists.
    fn done(view: &Observation, ui: &Interface) -> [Vec<String>; 2] {
        let names = |column: choice::PanelText| -> Vec<String> {
            let done = column
                .lists
                .into_iter()
                .filter(|list| list.commit.is_none());
            let items = done.flat_map(|list| list.items);
            items.map(|item| item.name).collect()
        };
        match execution::ended_shown(view, ui) {
            Some(ended) => [
                names(ended.column),
                names(execution::ending(view).unwrap().column),
            ],
            None => [
                names(choice::column(view, ui)),
                names(choice::panel_lines(view)),
            ],
        }
    }

    /// The page control `name`, as Tab finds it.
    fn control(view: &Observation, ui: &Interface, name: &str) -> Option<Action> {
        let mut stops = choice::panel_focusable(view, ui).into_iter();
        stops.find_map(|(stop, action)| (stop == name).then_some(action))
    }

    /// What is wrong with the DONE list at `game`, whose pages should hold `pages` items, the
    /// newest first: the panel's end or its last row, on any page and whoever plays, a page
    /// that Tab cannot turn to, or an item that stands on no page or on two.
    fn faults(what: &str, game: &Game, pages: &[usize]) -> Vec<String> {
        let view = game.observe();
        let mut wrong = vec![];
        for (who, mut ui) in seatings(&view) {
            let mut turned: Vec<Vec<String>> = vec![];
            loop {
                let crowded = match execution::ended_bottom(&view, &ui) {
                    Some(bottom) => {
                        (bottom > choice::seat_cards_top()).then(|| format!("ends at {bottom}"))
                    }
                    None => choice::over_the_seat_cards(&view, &ui),
                };
                wrong.extend(crowded.map(|crowded| format!("{what}, {who}: {crowded}")));
                turned.push(done(&view, &ui)[0].clone());
                let Some(older) = control(&view, &ui, PREVIOUS) else {
                    break;
                };
                choice::activate(&mut ui, &older);
            }
            // An agent's strip takes more room, so its pages may be shorter.
            let lengths: Vec<usize> = turned.iter().map(Vec::len).collect();
            if who == "a person" && lengths != pages
                || lengths.iter().any(|n| *n > MOST.max(pages[0]))
            {
                wrong.push(format!(
                    "{what}, {who}: pages of {lengths:?}, not {pages:?}"
                ));
            }
            let all = turned.iter().rev().flatten();
            if !all.eq(&done(&view, &ui)[1]) {
                wrong.push(format!("{what}, {who}: the pages hold {turned:?}"));
            }
            for _ in 1..turned.len() {
                let newer = control(&view, &ui, NEXT).expect("a newer page");
                choice::activate(&mut ui, &newer);
            }
            if done(&view, &ui)[0] != turned[0] || control(&view, &ui, NEXT).is_some() {
                wrong.push(format!("{what}, {who}: Next does not lead back"));
            }
        }
        wrong
    }

    /// A position's name, how it is reached and how many items each of its pages holds.
    type Position<'a> = (&'a str, &'a dyn Fn() -> Game, &'a [usize]);

    /// Fails with every fault that `positions` have, which are looked at together.
    fn sound(positions: &[Position]) {
        let wrong: Vec<String> = std::thread::scope(|scope| {
            let looks: Vec<_> = positions
                .iter()
                .map(|&(what, game, pages)| (what, game(), pages))
                .map(|(what, game, pages)| scope.spawn(move || faults(what, &game, pages)))
                .collect();
            looks
                .into_iter()
                .flat_map(|look| look.join().unwrap())
                .collect()
        });
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    fn cubes_alone() -> Game {
        let start = position(7, Faction::Government, &[Kind::Troops, Kind::Police]);
        start.game().unwrap()
    }

    fn opening() -> Game {
        crowded(7, &BOTH).game().unwrap()
    }

    fn activated_garrison(game: Game) -> Game {
        each(garrison(game, true, 30), "garrison:activate:")
    }

    /// #822: with the longest lists of what Government's Operations did, the panel ends above the
    /// seat cards on every page, and every item is on one page that Tab reaches. A list that
    /// fits is whole.
    #[test]
    fn long_done_lists_end_above_the_seat_cards_with_every_item_on_a_page() {
        sound(&[
            (
                "Garrison of 10",
                &|| garrison(cubes_alone(), false, 10),
                &[11],
            ),
            (
                "Garrison of 28",
                &|| garrison(cubes_alone(), false, 28),
                &[15, 14],
            ),
            (
                "Garrison of 29",
                &|| garrison(cubes_alone(), false, 29),
                &[15, 15],
            ),
            (
                "Garrison of 30",
                &|| garrison(cubes_alone(), false, 30),
                &[15, 15, 1],
            ),
            (
                "Garrison, Activations",
                &|| activated_garrison(opening()),
                &[15, 15, 5],
            ),
            (
                "Garrison, free Assault",
                &|| each(activated_garrison(opening()), "garrison:assault:"),
                &[15, 15, 6],
            ),
            (
                "Sweep of 10",
                &|| each(swept(opening(), 10), "sweep:activate:"),
                &[15, 5],
            ),
            (
                "Sweep of 15",
                &|| each(swept(opening(), 15), "sweep:activate:"),
                &[15, 11],
            ),
        ]);
    }

    /// Cash transfers stand below the list with a line for each holder, which all stay in view.
    #[test]
    fn a_done_list_beside_cash_transfers_ends_above_the_seat_cards() {
        let start = |holders: usize| {
            let mut start = crowded(7, &[Faction::M26]);
            let spaces = &["havana", "santiago", "oriente", "las-villas"][..holders];
            let of_these = |space: &&mut crate::Space| spaces.contains(&space.id.as_str());
            for space in start.spaces.iter_mut().filter(of_these) {
                space.cash.push(CashHolder {
                    faction: Faction::M26,
                    kind: Kind::Guerrilla,
                    state: State::Underground,
                    cash: 1,
                });
            }
            start
        };
        let with_cash = |holders| garrison(start(holders).game().unwrap(), false, 30);
        // The longest list that this build plays: 30 cubes with a Transport, three Activations and
        // a free Assault. Without the Transport the list is an item shorter and the panel fuller,
        // since it still offers the Special Activities.
        let longest = || {
            let game = activated_garrison(start(4).game().unwrap());
            each(game, "garrison:assault:")
        };
        let fullest = || {
            each(
                each(with_cash(4), "garrison:activate:"),
                "garrison:assault:",
            )
        };
        sound(&[
            ("1 holder", &|| with_cash(1), &[15, 15, 1]),
            ("2 holders", &|| with_cash(2), &[15, 15, 1]),
            ("3 holders", &|| with_cash(3), &[15, 15, 1]),
            ("4 holders", &|| with_cash(4), &[13, 13, 5]),
            ("the longest list, with 4 holders", &longest, &[15, 15, 6]),
            (
                "the fullest panel, with 4 holders",
                &fullest,
                &[11, 11, 11, 2],
            ),
        ]);
    }

    /// The ended panel turns pages too, after the last card as well, when nothing but the
    /// pages is left to choose. It has more room, so a Sweep's 31 items stay whole.
    #[test]
    fn a_long_ended_list_ends_above_the_seat_cards() {
        let finished_garrison = |game: Game| {
            let game = each(activated_garrison(game), "garrison:assault:");
            submitted(game, &["garrison:finish"])
        };
        let last_card = || {
            let mut start = crowded(17, &BOTH);
            start.draw_deck = vec![];
            let game = finished_garrison(after_event(start));
            assert!(stepped(&game, &["advance-card"]).is_none());
            game
        };
        let sweep = || {
            let game = swept(after_event(crowded(17, &BOTH)), 15);
            submitted(each(game, "sweep:activate:"), &["sweep:finish"])
        };
        sound(&[
            (
                "Garrison",
                &|| finished_garrison(after_event(crowded(17, &BOTH))),
                &[15, 15, 11],
            ),
            ("Garrison on the last card", &last_card, &[15, 15, 7]),
            ("Sweep", &sweep, &[31]),
        ]);
    }

    /// A March moves some groups while others are still planned: what it did and PLANNED stand
    /// together, however the 15 groups are divided.
    #[test]
    fn a_march_partly_moved_ends_above_the_seat_cards() {
        let marched = |moved: usize| {
            let game = with_plan(m26_march(), "march", moved);
            let game = submitted(game, &["march:resolve-plan"]);
            with_plan(game, "march", 15 - moved)
        };
        let mut wrong = vec![];
        for moved in 1..15 {
            wrong.extend(faults(
                &format!("{moved} moved"),
                &marched(moved),
                &[moved + 1],
            ));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The briefings that list what an Operation did or would do: whole where they then end above
    /// the seat cards, and otherwise with a note of how many the panel has.
    #[test]
    fn the_longest_briefings_end_above_the_seat_cards() {
        let plan = |game: Game| {
            let game = submitted(game, &["government:garrison"]);
            with_plan(game, "garrison", 30)
        };
        // Government Controls every space, and loses it where its cubes leave.
        let losing = crowded(7, &[Faction::M26]).game().unwrap();
        let mut active = crowded(7, &BOTH);
        for group in active.spaces.iter_mut().flat_map(|space| &mut space.pieces) {
            if group.kind == Kind::Guerrilla {
                group.state = State::Active;
            }
        }
        let assault = submitted(active.game().unwrap(), &["government:assault"]);
        let whole = |lines: usize| (lines, None);
        let newest = |note: &str| (MOST, Some(format!("newest {note} are in the panel")));
        // Each Finish has a second list, of what it does itself.
        for (game, option, lists) in [
            (plan(opening()), "garrison:commit-moves", vec![whole(36)]),
            (
                plan(losing),
                "garrison:commit-moves",
                vec![newest("7 moves · all 30")],
            ),
            (
                garrison(cubes_alone(), false, 30),
                "garrison:finish",
                vec![whole(31), whole(2)],
            ),
            (
                activated_garrison(opening()),
                "garrison:finish",
                vec![newest("15 · all 35"), whole(2)],
            ),
            (
                each(swept(opening(), 15), "sweep:activate:"),
                "sweep:finish",
                vec![whole(26), whole(2)],
            ),
            (
                each(used(assault, "air-strike"), "assault:"),
                "end-assault",
                vec![whole(14), whole(2)],
            ),
        ] {
            let view = game.observe();
            assert_eq!(choice::briefing_lists(&view, option), lists, "{option}");
            let bottom = choice::briefing_bottom(&view, option).unwrap();
            assert!(
                bottom <= choice::seat_cards_top(),
                "{option} ends at {bottom}"
            );
        }
    }

    #[test]
    fn pages_fill_from_the_newest_line_and_count_a_line_s_rows() {
        assert_eq!(from_newest(&[1, 2, 1, 1], 3), [2..4, 0..2]);
        assert_eq!(from_newest(&[1, 1, 1, 1], 3), [1..4, 0..1]);
        // A line taller than a page still has one.
        assert_eq!(from_newest(&[1, 4, 1], 3), [2..3, 1..2, 0..1]);
    }

    /// The wheel turns DONE's pages where the pointer is on its lines, one page to a notch, and a
    /// decision shows the newest again.
    #[test]
    fn the_wheel_turns_a_done_list_and_a_decision_shows_the_newest() {
        use bevy::{ecs::system::RunSystemOnce, picking::backend::HitData};

        let game = garrison(cubes_alone(), false, 30);
        let view = game.observe();
        let dir = tempfile::tempdir().unwrap();
        let mut play = super::super::test_play(dir.path().join("task.json"));
        let session = play.session.as_mut().unwrap();
        session.prepare_rule_fixture(|prepared| *prepared = game);
        let mut app = App::new();
        app.insert_resource(play).init_resource::<Interface>();
        let line = app.world_mut().spawn(DoneLines).id();
        let mut hover = HoverMap::default();
        let hit = HitData::new(Entity::PLACEHOLDER, 0., None, None);
        hover.entry(PointerId::Mouse).or_default().insert(line, hit);
        app.insert_resource(hover);
        let mut lengths = vec![];
        for notch in [1., 1., 1., -1.] {
            app.insert_resource(AccumulatedMouseScroll {
                unit: bevy::input::mouse::MouseScrollUnit::Line,
                delta: Vec2::Y * notch,
            });
            app.world_mut().run_system_once(wheel).unwrap();
            let ui = app.world().resource::<Interface>();
            assert!(ui.choice.takes_wheel);
            lengths.push(done(&view, ui)[0].len());
        }
        // The oldest page has no older one to turn to.
        assert_eq!(lengths, [15, 1, 1, 15]);
        let mut ui = app.world_mut().resource_mut::<Interface>();
        ui.choice.decided(&view);
        let [shown, all] = done(&view, &ui);
        assert_eq!(shown, all[16..]);
    }
}
