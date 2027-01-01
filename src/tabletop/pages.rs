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

/// How many of the `room` lines that DONE and PLANNED share are the plan's (#844), where DONE has
/// `done` lines and the plan `groups`: all that it needs while DONE leaves them, and otherwise
/// half, so that neither list crowds the other out. A list that has to turn pages gives one of
/// its lines to its page line.
pub(super) fn left_for_plan(room: usize, done: usize, groups: usize) -> usize {
    let left = room.saturating_sub(done);
    groups.min(left.max(room - room / 2))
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

    /// Fails with every fault that `look` finds in `positions`, which are looked at together.
    fn none_wrong<T: Sync>(positions: &[T], look: impl Fn(&T) -> Vec<String> + Sync) {
        let look = &look;
        let wrong: Vec<String> = std::thread::scope(|scope| {
            let looks: Vec<_> = positions
                .iter()
                .map(|position| scope.spawn(move || look(position)))
                .collect();
            looks
                .into_iter()
                .flat_map(|look| look.join().unwrap())
                .collect()
        });
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Fails with every fault that the DONE lists of `positions` have.
    fn sound(positions: &[Position]) {
        let positions = positions.iter();
        let games: Vec<(&str, Game, &[usize])> = positions
            .map(|&(what, game, pages)| (what, game(), pages))
            .collect();
        none_wrong(&games, |(what, game, pages)| faults(what, game, pages));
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
                &[20],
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
            ("4 holders", &|| with_cash(4), &[15, 15, 1]),
            ("the longest list, with 4 holders", &longest, &[14, 14, 8]),
            ("the fullest panel, with 4 holders", &fullest, &[13, 13, 9]),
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

    /// The Cash beside a March: cubes that hold 1 each in two Cities, or the holders of the
    /// tallest lines, with those Guerrillas in the two Economic Centers.
    #[derive(Clone, Copy, Debug)]
    enum Cash {
        Cubes(usize),
        Tallest(Faction),
    }

    /// `faction`'s March open beside `cash`, with all its Guerrillas on the map, or 13 of
    /// 26July's or Directorio's 15 beside the tallest lines of another faction.
    fn march_beside(faction: Faction, cash: Cash) -> Game {
        let mut start = match faction {
            Faction::Syndicate => syndicate_start(),
            _ => position(7, faction, &[Kind::Guerrilla]),
        };
        let cube = |kind| (Faction::Government, kind, State::Ordinary);
        match cash {
            Cash::Cubes(holders) => {
                let cubes = [Kind::Troops, Kind::Police].map(cube);
                let places = ["havana", "santiago"];
                let all = cubes
                    .into_iter()
                    .flat_map(|cube| places.map(|id| (id, cube)));
                for (id, cube) in all.take(holders) {
                    let mut spaces = start.spaces.iter_mut();
                    let space = spaces.find(|space| space.id == id).unwrap();
                    space.cash.push(holding(cube));
                }
            }
            Cash::Tallest(of) => {
                let held = [
                    cube(Kind::Troops),
                    (of, Kind::Guerrilla, State::Underground),
                ];
                hold_cash_in_centers(&mut start, [&held, &held]);
                for space in &mut start.spaces {
                    let id = space.id.as_str();
                    if CENTERS.contains(&id) {
                        continue;
                    }
                    // The two Centers have 3 of its Guerrillas each where it holds the Cash, and
                    // otherwise 2 each, so that the others have room for 9 of 15, or 2 of 6.
                    let marches = match faction {
                        Faction::Syndicate => {
                            of != faction && ["havana", "la-habana"].contains(&id)
                        }
                        _ => !["matanzas", "pinar-del-rio"].contains(&id),
                    };
                    space.pieces.retain(|group| {
                        group.kind != Kind::Guerrilla || marches && group.faction == faction
                    });
                    space.pieces.iter_mut().for_each(|group| group.count = 1);
                }
            }
        }
        marching(start, faction)
    }

    /// `march` with `moved` groups moved, each of one Guerrilla.
    fn partly_moved(march: Game, moved: usize) -> Game {
        let game = with_plan(march, "march", moved);
        submitted(game, &["march:resolve-plan"])
    }

    /// 26July's March beside 4 Cash holders, with 7 groups moved and 8 planned: DONE and PLANNED
    /// both turn pages.
    fn both_turning() -> Game {
        let game = partly_moved(march_beside(Faction::M26, Cash::Cubes(4)), 7);
        with_plan(game, "march", 8)
    }

    /// The planned groups that the panel draws, by the choice that removes each.
    fn plan(view: &Observation, ui: &Interface) -> Vec<String> {
        let list = planned::list(view, ui);
        let shown = list.iter().flat_map(planned::List::shown);
        shown
            .map(|group| group.choice.action().to_owned())
            .collect()
    }

    /// Turns `ui` with the control `name`, if Tab reaches it.
    fn turned(view: &Observation, ui: &mut Interface, name: &str) -> bool {
        let turn = control(view, ui, name);
        turn.map(|turn| choice::activate(ui, &turn)).is_some()
    }

    /// What is wrong with DONE and PLANNED together at `game`, on any page of one beside any
    /// page of the other and whoever plays: the panel's end, a row or a list that moves when the
    /// other one turns, or an item that stands on no page or on two. With how many items each
    /// page of DONE holds, the newest first, and each page of PLANNED.
    fn faults_together(what: &str, game: &Game) -> (Vec<String>, [[Vec<usize>; 2]; 2]) {
        let view = game.observe();
        let mut wrong = vec![];
        let lengths = seatings(&view).map(|(who, mut ui)| {
            let rows = choice::first_row_top(&view, &ui);
            let (mut done_pages, mut plan_pages) = (vec![], vec![]);
            loop {
                let shown = done(&view, &ui)[0].clone();
                let mut pages = vec![];
                loop {
                    let page = format!("{what}, {who}, page {} of DONE", done_pages.len());
                    let crowded = choice::over_the_seat_cards(&view, &ui);
                    wrong.extend(crowded.map(|extents| format!("{page}: {extents}")));
                    if choice::first_row_top(&view, &ui) != rows || done(&view, &ui)[0] != shown {
                        wrong.push(format!("{page}: page {} of PLANNED moves it", pages.len()));
                    }
                    pages.push(plan(&view, &ui));
                    if !turned(&view, &mut ui, "planned:next") {
                        break;
                    }
                }
                while turned(&view, &mut ui, "planned:previous") {}
                if done_pages.is_empty() {
                    plan_pages.clone_from(&pages);
                } else if plan_pages != pages {
                    wrong.push(format!("{what}, {who}: PLANNED turns with DONE"));
                }
                done_pages.push(shown);
                if !turned(&view, &mut ui, PREVIOUS) {
                    break;
                }
            }
            if !done_pages.iter().rev().flatten().eq(&done(&view, &ui)[1]) {
                wrong.push(format!("{what}, {who}: DONE's pages hold {done_pages:?}"));
            }
            let mut groups: Vec<String> = plan_pages.iter().flatten().cloned().collect();
            let offered = view.choices.iter().map(crate::Choice::action);
            let mut offered: Vec<&str> = offered.filter(|act| planned::removes(act)).collect();
            groups.sort();
            offered.sort_unstable();
            if groups != offered {
                wrong.push(format!(
                    "{what}, {who}: PLANNED's pages hold {plan_pages:?}"
                ));
            }
            [done_pages, plan_pages].map(|pages| pages.iter().map(Vec::len).collect())
        });
        (wrong, lengths)
    }

    /// A partly moved March: its faction, the Cash beside it, how many groups have moved, a
    /// Special Activity used after them, if any, and how many groups are planned.
    type Split = (Faction, Cash, usize, Option<&'static str>, usize);
    /// How many items each page of DONE holds, the newest first, and each page of PLANNED.
    type Pages<'a> = [&'a [usize]; 2];

    /// #844: while a March that has moved some groups plans others, DONE and PLANNED share the
    /// room above the option rows, so the panel ends above the seat cards on every page of both,
    /// and every item stands on one that Tab reaches. Both are whole where they fit. Otherwise
    /// each may have half of the lines, and what one does not need is the other's.
    ///
    /// The lines there are with a person and with an agent deciding, from
    /// `planned::lines_below` in a throwaway test for #844 on 2026-12-31: 14 and 11 beside 4
    /// cubes, 17 and 14 beside 2, and 10 and 14 beside the marching faction's tallest lines (12
    /// and 9 beside another's). Syndicate, with two more option rows, has 9 and 6 beside the
    /// cubes, 5 and 10 beside its own tallest lines, and 8 and 5 beside another's. The two rows
    /// that go once 26July has used Infiltrate, or Directorio Subvert, make 4 more lines. Beside
    /// another's tallest lines there is most of a line more from the 9th group moved, or
    /// Syndicate's 3rd: 26July then has 14 after Infiltrate, with an agent deciding.
    #[test]
    fn a_march_partly_moved_beside_cash_divides_the_room_between_its_lists() {
        use Faction::{Directorio, M26, Syndicate};
        // Profit closes three Casinos, each of which DONE lists.
        let after = |game, activity| match activity {
            None => game,
            Some("profit") => {
                let close = |space| format!("profit:close:{space}:casino:1");
                let [havana, pinar, habana] = ["havana", "pinar-del-rio", "la-habana"].map(close);
                submitted(game, &["profit", &havana, &pinar, &habana, "profit:commit"])
            }
            Some(activity) => used(game, activity),
        };
        let whole = |pages: Pages<'static>| [pages, pages];
        let positions: &[(Split, [Pages; 2])] = &[
            (
                (M26, Cash::Cubes(4), 1, None, 14),
                [[&[2], &[8, 6]], [&[2], &[5, 5, 4]]],
            ),
            (
                (M26, Cash::Cubes(4), 7, None, 8),
                [[&[4, 4], &[5, 3]], [&[3, 3, 2], &[3, 3, 2]]],
            ),
            (
                (M26, Cash::Cubes(4), 9, None, 2),
                [[&[8, 2], &[2]], [&[5, 5], &[2]]],
            ),
            (
                (M26, Cash::Cubes(4), 13, None, 2),
                [[&[8, 6], &[2]], [&[5, 5, 4], &[2]]],
            ),
            (
                (Directorio, Cash::Cubes(4), 12, None, 2),
                [[&[8, 5], &[2]], [&[5, 5, 3], &[2]]],
            ),
            (
                (Directorio, Cash::Cubes(2), 12, None, 2),
                [[&[13], &[2]], [&[9, 4], &[2]]],
            ),
            (
                (M26, Cash::Tallest(M26), 8, None, 2),
                [[&[4, 4, 1], &[2]], [&[9], &[2]]],
            ),
            (
                (Directorio, Cash::Tallest(Directorio), 9, None, 2),
                [[&[4, 4, 2], &[2]], [&[10], &[2]]],
            ),
            (
                (M26, Cash::Tallest(Directorio), 7, None, 2),
                [[&[8], &[2]], [&[4, 4], &[2]]],
            ),
            ((Syndicate, Cash::Cubes(4), 4, None, 2), whole([&[5], &[2]])),
            ((Syndicate, Cash::Cubes(4), 1, None, 5), whole([&[2], &[5]])),
            (
                (Syndicate, Cash::Tallest(Syndicate), 1, None, 3),
                whole([&[2], &[3]]),
            ),
            (
                (Directorio, Cash::Tallest(M26), 7, None, 2),
                [[&[8], &[2]], [&[4, 4], &[2]]],
            ),
            (
                (Syndicate, Cash::Tallest(Directorio), 2, None, 4),
                [[&[3], &[4]], [&[3], &[2, 2]]],
            ),
            (
                (Syndicate, Cash::Tallest(Directorio), 4, None, 2),
                whole([&[5], &[2]]),
            ),
            (
                (M26, Cash::Cubes(4), 13, Some("infiltrate"), 2),
                [[&[11, 4], &[2]], [&[8, 7], &[2]]],
            ),
            (
                (Directorio, Cash::Cubes(4), 13, Some("subvert"), 2),
                [[&[11, 4], &[2]], [&[8, 7], &[2]]],
            ),
            (
                (M26, Cash::Tallest(Directorio), 10, Some("infiltrate"), 3),
                [[&[9, 3], &[3]], [&[6, 6], &[3]]],
            ),
            (
                (Syndicate, Cash::Tallest(Directorio), 4, Some("profit"), 2),
                whole([&[8], &[2]]),
            ),
        ];
        none_wrong(positions, |&(split, pages)| {
            let (faction, cash, moved, activity, planned) = split;
            let what =
                format!("{faction:?}, {cash:?}, {moved} moved, {activity:?}, {planned} planned");
            let game = partly_moved(march_beside(faction, cash), moved);
            let game = with_plan(after(game, activity), "march", planned);
            let (mut wrong, found) = faults_together(&what, &game);
            if found != pages.map(|lists| lists.map(<[usize]>::to_vec)) {
                wrong.push(format!("{what}: pages of {found:?}, not {pages:?}"));
            }
            wrong
        });
    }

    /// #806: Government's first Operation stays in DONE while it Launders, above the free Garrison's
    /// plan, and a Garrison that has paid lists that above its own. Beside the tallest Cash lines
    /// that the spent marker leaves, the two lists still share the room as a March's do (#844).
    #[test]
    fn a_launder_divides_the_room_between_what_is_done_and_a_garrisons_plan() {
        let troops = (Faction::Government, Kind::Troops, State::Ordinary);
        let guerrilla = |faction| (faction, Kind::Guerrilla, State::Underground);
        let directorio = guerrilla(Faction::Directorio);
        let m26 = guerrilla(Faction::M26);
        let beside = |held: [&[Holder]; 2]| {
            let mut start = position(7, Faction::Government, &[Kind::Troops, Kind::Police]);
            hold_cash_in_centers(&mut start, held);
            // One cube of each kind in every other space, for the game's limits.
            for space in &mut start.spaces {
                if !CENTERS.contains(&space.id.as_str()) {
                    space.pieces.iter_mut().for_each(|group| group.count = 1);
                }
            }
            start.game().unwrap()
        };
        let trained = |mut game: Game, spaces: usize| {
            for _ in 0..spaces {
                game = stepped(&game, &["train:select:"]).unwrap();
                game = submitted(game, &["train:place:confirm"]);
            }
            game
        };
        let laundering = |game: Game| {
            let game = submitted(game, &["launder"]);
            stepped(&game, &["launder:cash:ec-pinar"]).unwrap_or(game)
        };
        let mut positions = vec![];
        for held in [
            [&[troops][..], &[troops, directorio][..]],
            [&[troops], &[troops, directorio, m26]],
            [&[troops], &[directorio, m26]],
            [&[troops, directorio], &[troops, directorio]],
        ] {
            for spaces in [1, 4, 9] {
                let game = submitted(beside(held), &["government:train"]);
                let game = laundering(trained(game, spaces));
                positions.push(("a free Garrison", submitted(game, &["government:garrison"])));
            }
            let paid = laundering(submitted(beside(held), &["government:garrison"]));
            let free = trained(submitted(paid.clone(), &["government:train"]), 1);
            let resumed = submitted(free, &["train:finish"]);
            positions.push(("a Garrison after a Launder", resumed));
        }
        none_wrong(&positions, |(what, game)| {
            let planned = with_plan(game.clone(), "garrison", 10);
            let (mut wrong, found) = faults_together(what, &planned);
            for [done, plan] in &found {
                let few = |pages: &[usize]| pages.len() > 1 && pages[0] < 2;
                if few(done) || few(plan) {
                    wrong.push(format!("{what}: pages of {found:?}"));
                }
            }
            wrong
        });
    }

    /// #807 (Layout E): Syndicate's worst-case March (4 Cash holders + moved + planned + 3
    /// Special Activities + Launder) fits strictly above the seat cards for both person and agent
    /// in the main panel and inside the Special Activity submenu.
    #[test]
    fn layout_e_syndicate_march_with_launder_and_submenu_fits_above_seat_cards() {
        let game = partly_moved(
            march_beside(Faction::Syndicate, Cash::Tallest(Faction::Directorio)),
            2,
        );
        let game = with_plan(game, "march", 4);
        let view = game.observe();
        let mut wrong = vec![];
        for (who, mut ui) in seatings(&view) {
            if let Some(extents) = choice::over_the_seat_cards(&view, &ui) {
                wrong.push(format!("{who} main: {extents}"));
            }
            ui.choice.activity_menu = true;
            if let Some(extents) = choice::over_the_seat_cards(&view, &ui) {
                wrong.push(format!("{who} activity_menu: {extents}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// While both lists turn pages, each keeps its page when the other one turns, and a planned
    /// group its pin and its focus until PLANNED turns. A group just planned is in view, and what
    /// was done last is again.
    #[test]
    fn each_list_keeps_its_page_while_the_other_turns() {
        let mut game = partly_moved(march_beside(Faction::M26, Cash::Cubes(4)), 7);
        let mut ui = Interface::default();
        for groups in 1..=8 {
            choice::activate(&mut ui, &Action::Page(Page::Done(1)));
            game = with_plan(game, "march", 1);
            let view = game.observe();
            ui.choice.decided(&view);
            let newest = format!("march:undo:{}", groups - 1);
            assert!(plan(&view, &ui).contains(&newest), "group {groups}");
            let [shown, all] = done(&view, &ui);
            assert!(all.ends_with(&shown), "group {groups}: {shown:?}");
        }
        let view = game.observe();
        while turned(&view, &mut ui, "planned:previous") {}
        let (groups, newest) = (plan(&view, &ui), done(&view, &ui)[0].clone());
        choice::activate(&mut ui, &Action::Pin(groups[0].as_str().into()));
        let focus = Some(format!("option:{}", groups[0]));
        ui.choice.focus.clone_from(&focus);

        assert!(turned(&view, &mut ui, PREVIOUS));
        assert_ne!(done(&view, &ui)[0], newest);
        assert_eq!(plan(&view, &ui), groups);
        assert_eq!(ui.choice.pinned.as_ref(), Some(&groups[0]));
        assert_eq!(ui.choice.focus, focus);

        let older = done(&view, &ui)[0].clone();
        assert!(turned(&view, &mut ui, "planned:next"));
        assert_ne!(plan(&view, &ui), groups);
        assert_eq!(done(&view, &ui)[0], older);
        assert_eq!((ui.choice.pinned, ui.choice.focus), (None, None));
    }

    /// Enter on a page control keeps the focus on its own list where the other one turns too.
    #[test]
    fn a_turned_page_keeps_the_focus_on_its_own_list() {
        let game = both_turning();
        let view = game.observe();
        let mut ui = Interface::default();
        // Each has two pages, so the control pressed gives way to its list's other one.
        for (pressed, focused) in [("planned:next", "planned:previous"), (PREVIOUS, NEXT)] {
            let Some(Action::Page(page)) = control(&view, &ui, pressed) else {
                panic!("{pressed}");
            };
            ui.choice.focus = Some(pressed.to_owned());
            turn(&mut ui, page);
            refocus(&view, &mut ui, page);
            assert_eq!(ui.choice.focus.as_deref(), Some(focused));
        }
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

    /// A table at `game`, for the wheel.
    fn table(game: Game) -> App {
        let dir = tempfile::tempdir().unwrap();
        let mut play = super::super::test_play(dir.path().join("task.json"));
        let session = play.session.as_mut().unwrap();
        session.prepare_rule_fixture(|prepared| *prepared = game);
        let mut app = App::new();
        app.insert_resource(play).init_resource::<Interface>();
        app
    }

    /// Turns the wheel by `notch` with the pointer on `entity`.
    fn wheel_over(app: &mut App, entity: Entity, notch: f32) -> &Interface {
        use bevy::{ecs::system::RunSystemOnce, picking::backend::HitData};

        let mut hover = HoverMap::default();
        let hit = HitData::new(Entity::PLACEHOLDER, 0., None, None);
        let hits = hover.entry(PointerId::Mouse).or_default();
        hits.insert(entity, hit);
        app.insert_resource(hover);
        app.insert_resource(AccumulatedMouseScroll {
            unit: bevy::input::mouse::MouseScrollUnit::Line,
            delta: Vec2::Y * notch,
        });
        app.world_mut().run_system_once(wheel).unwrap();
        app.world().resource::<Interface>()
    }

    /// While both lists turn pages, the wheel turns the one that the pointer is on, and the map
    /// keeps its distance.
    #[test]
    fn the_wheel_turns_the_list_under_the_pointer_and_not_the_other() {
        let game = both_turning();
        let view = game.observe();
        let mut app = table(game);
        let group = plan(&view, app.world().resource::<Interface>())[0].clone();
        let line = Control {
            name: format!("option:{group}"),
            choice: false,
            action: Action::Pin(group),
        };
        let planned = app.world_mut().spawn(line).id();
        let drawn = app.world_mut().spawn(DoneLines).id();
        let newest_done = done(&view, app.world().resource::<Interface>())[0].clone();
        let first_plan = plan(&view, app.world().resource::<Interface>());
        let mut states = vec![];
        for (over, notch) in [(planned, -1.), (drawn, 1.), (planned, 1.), (drawn, -1.)] {
            let ui = wheel_over(&mut app, over, notch);
            assert!(ui.choice.takes_wheel);
            let done_now = done(&view, ui)[0].clone();
            let plan_now = plan(&view, ui);
            states.push((
                done_now == newest_done,
                plan_now == first_plan,
                done_now.len(),
                plan_now.len(),
            ));
        }
        assert_eq!(
            states,
            [
                (true, false, 4, 3),
                (false, false, 4, 3),
                (false, true, 4, 5),
                (true, true, 4, 5),
            ]
        );
    }

    /// The wheel turns DONE's pages where the pointer is on its lines, one page to a notch, and a
    /// decision shows the newest again.
    #[test]
    fn the_wheel_turns_a_done_list_and_a_decision_shows_the_newest() {
        let game = garrison(cubes_alone(), false, 30);
        let view = game.observe();
        let mut app = table(game);
        let line = app.world_mut().spawn(DoneLines).id();
        let mut lengths = vec![];
        for notch in [1., 1., 1., -1.] {
            let ui = wheel_over(&mut app, line, notch);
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
