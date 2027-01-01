//! The selected design A, "Quantities by group", for The Twelve's shaded Event:
//! `art/atlas/the-twelve/the-twelve.figcraft`, frame "Havana A" (478 × 566 in the
//! 1920 × 1080 map frame). The popover names the space, its count, the tie and the
//! quota, gives one quantity control per faction/face group present, and one more for
//! those of it that hold each amount of Cash, previews the complete mix and commits it
//! only through Remove.
//!
//! The quantities are local: each stepper is a `Row` whose key is the next set of
//! quantities, so it decides nothing. Every fact (the count, the tie, the quota, the
//! groups and the mixes) is the authority's, read from `Observation::the_twelve` and
//! from the offered choices; a complete set of quantities is a choice only when the
//! authority offers that mix. That choice's preview gives what returns, any change of
//! Control and any change in standing. The popover works out what stays, the space's
//! groups less the selection, and, when the preview changes no Control, names the
//! space's current controller.
use super::super::emblems::Naming;
use super::super::lettering::{Column, Face};
use super::super::palette::DESK;
use super::*;
use crate::{Space, State, TwelveGroup, TwelveTarget};
use bevy::text::LineHeight;

pub(super) const WIDTH: f32 = 478.;
/// The frame's height with two groups; each further group adds one row's pitch.
const HEIGHT: f32 = 566.;
const ROW_TOP: f32 = 247.;
const ROW_PITCH: f32 = 67.;
/// The Cash that each Guerrilla of a row holds: the last marker's left and top in the row, how far
/// each other one stands before the next, and a marker's size.
const HELD: [f32; 4] = [232., 7., 11., 28.];
const KEY: &str = "twelve:";
/// The top of the quota field, where the card's middle block starts.
const MIDDLE: f32 = 145.;

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Quantities {
    pub guerrillas: u8,
    pub quota: u8,
    /// The other spaces tied for the most, by name.
    pub tied_with: Vec<String>,
    pub groups: Vec<GroupRow>,
    pub selected: u8,
    /// What stays once the complete mix is removed, a rule note; none while the
    /// selection is incomplete. What committing it does is the row's ON COMMIT lines
    /// ([`on_commit_lines`]).
    pub stays: Option<String>,
    /// Whom the complete mix asks about its Cash first, in the authority's words. What the mix does
    /// waits for the answer, so this stands in its place (#805).
    pub asks: Option<String>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct GroupRow {
    pub faction: Faction,
    pub state: State,
    /// The Cash that each of them holds.
    pub cash: u8,
    pub here: u8,
    pub chosen: u8,
    /// The seat name's stem, `popover:group:<faction>-<face>`, and `-cash<n>` for those that hold Cash.
    pub control: String,
    /// The key one fewer or one more selects, when the step is allowed.
    pub minus: Option<String>,
    pub plus: Option<String>,
}

impl GroupRow {
    /// "2 Underground here", "2 Underground, 1 Cash each".
    fn words(&self) -> String {
        let (here, face) = (self.here, face(self.state));
        match (self.cash, here) {
            (0, _) => format!("{here} {face} here"),
            (cash, 1) => format!("{here} {face}, {cash} Cash"),
            (cash, _) => format!("{here} {face}, {cash} Cash each"),
        }
    }
}

/// The chosen mix's ON COMMIT lines, as `OnCommit` made them for the row's commit
/// (spec #353): what the card draws under ON COMMIT, whole and in order. None while
/// the selection is incomplete.
fn on_commit_lines(card: &Card) -> Vec<&Line> {
    card.rows.first().map_or(vec![], |row| {
        row.lines
            .iter()
            .filter(|(kind, _)| kind.is_on_commit())
            .collect()
    })
}

/// The items of [`on_commit_lines`].
fn on_commit_items(card: &Card) -> Vec<ResultItem> {
    let lines = on_commit_lines(card).into_iter();
    lines.map(|(_, item)| item.clone()).collect()
}

/// How an item is set: the space popover's, in this card's type and line. A faction's first mention
/// keeps its name, followed by its emblem, and later ones are emblems (#60), as in every result
/// list.
pub(super) fn setting() -> Setting {
    let larger = ITEM.column.size / frame::LINE_SIZE;
    Setting {
        column: Column {
            naming: Naming::FirstMention,
            ..ITEM.column
        },
        line: RESULT_LINE,
        words: (RESULT_LINE - 1.2 * ITEM.column.size) / 2.,
        piece: frame::PIECE.map(|n| n * larger),
        unit: frame::UNIT * larger,
    }
}

/// The lines that draw them.
fn drawn(card: &Card, items: &[ResultItem]) -> Vec<Drawn> {
    let kind = on_commit_lines(card).first().map(|(kind, _)| *kind);
    kind.map_or(vec![], |kind| {
        pieces::drawn(kind, items, &setting(), Some(&card.here), &mut [false; 4])
    })
}

/// The card's height: the frame's with two groups, one row's pitch more for each
/// further group or less for a single group, and one line's height for each line a
/// wrapped sentence adds.
pub(super) fn height(card: &Card) -> f32 {
    let Some(quantities) = &card.twelve else {
        return HEIGHT;
    };
    let wraps = Wraps::of(quantities, &drawn(card, &on_commit_items(card)));
    HEIGHT + ROW_PITCH * (quantities.groups.len() as f32 - 2.) + wraps.count + wraps.result()
}

/// The card's scale: the 1920 × 1080 frame's `s`, or less when the card's `height`,
/// with its rows and wrapped lines, would not fit the `room`, in window pixels, that
/// the map's clear area leaves. The whole card then shrinks evenly, so its layout and
/// its Remove stay as drawn and in view. At 3840 × 2160 the room is 1371 pixels,
/// 685.5 frame units at scale 2: two groups (566 units) fit unless wrapped lines add
/// more than 119 units, three (633) unless they add more than 52, and four or more
/// (700 and up) always shrink.
pub(super) fn fit(card: &Card, s: f32, room: f32) -> f32 {
    s.min(room / height(card))
}

/// A line's column, design A's text area, and the Lato face it is set in: the count
/// is Lato 17; an ON COMMIT item is Lato 16 after its mark, and what stays a rule
/// note in Lato Italic 16 (#362). Faction names are written out, as the frame words
/// them.
#[derive(Clone, Copy)]
struct ColumnAndFace {
    column: Column,
    face: Face,
}

const fn column_and_face(face: Face, size: f32, width: f32) -> ColumnAndFace {
    ColumnAndFace {
        column: Column {
            size,
            width,
            naming: Naming::Names,
        },
        face,
    }
}

const COUNT: ColumnAndFace = column_and_face(Face::Regular, 17., TEXT_WIDTH);
const ITEM: ColumnAndFace = column_and_face(Face::Regular, 16., ITEM_WIDTH);
const STAYS: ColumnAndFace = column_and_face(Face::Italic, 16., TEXT_WIDTH);

/// D · Ruled headings in design A (#362, the frame "Havana A · ON COMMIT (#362)" of
/// `the-twelve.figcraft`), in frame units: the rule's left and width, each item's
/// mark (left, top below the item's, size), its words' left and width, the line
/// height of items and the note, the gap between items and before the note, and the
/// dash's period, which the 189-pixel export draws.
const RULE_X: f32 = 21.;
const RULE_W: f32 = 2.;
const MARK: [f32; 3] = [29., 2., 16.];
const ITEM_X: f32 = 53.;
const ITEM_WIDTH: f32 = 405.;
const RESULT_LINE: f32 = 20.;
const ITEM_GAP: f32 = 4.;
const NOTE_GAP: f32 = 6.;
const DASH_PERIOD: f32 = 6.;
/// The height design A gave the result, from its first line to the gap above Back:
/// what returns and what stays, 22 + 6 + 20 units.
const RESULT: f32 = 48.;

/// The height that wrapped and listed lines add to the frame: the count's broken
/// lines, and the result's height past design A's (the ON COMMIT items, each broken
/// in its column, and the note). The breaks are made here and drawn as they are, so
/// the drawn lines are these and nothing below them is covered.
struct Wraps {
    count: f32,
    /// Each item's top below the first's, and the note's.
    items: Vec<f32>,
    note: f32,
    end: f32,
}

impl Wraps {
    fn of(quantities: &Quantities, on_commit: &[Drawn]) -> Self {
        let count = 22. * (lines(&count_words(quantities), COUNT).len() as f32 - 1.);
        let mut y = 0.;
        let mut items = vec![];
        for drawn in on_commit {
            items.push(y);
            y += RESULT_LINE * drawn.rows() as f32 + ITEM_GAP;
        }
        let note = y - ITEM_GAP + NOTE_GAP;
        let height = |words: &str| RESULT_LINE * lines(words, STAYS).len() as f32;
        let end = match (&quantities.stays, &quantities.asks) {
            (Some(stays), _) => note + height(stays),
            (None, Some(asks)) => height(asks).max(RESULT),
            (None, None) => RESULT,
        };
        Self {
            count,
            items,
            note,
            end,
        }
    }

    /// How much taller than design A's the result is.
    fn result(&self) -> f32 {
        self.end - RESULT
    }
}

/// The width of design A's text area, in frame units, which every result line keeps
/// within.
const TEXT_WIDTH: f32 = 440.;

/// `words` in lines no wider than the text area, measured in their face and size and
/// broken as every measured text is ([`Column::lines`]): with the spacing within a
/// line kept and two words on a broken sentence's last line where they fit. The
/// lines are drawn as broken, so the card's height counts the drawn lines.
fn lines(words: &str, column_and_face: ColumnAndFace) -> Vec<String> {
    column_and_face
        .column
        .lines_in(column_and_face.face, words, &[false; 4])
}

/// "4 Guerrillas here  ·  Tied with Camagüey Province", as the frame words it.
fn count_words(quantities: &Quantities) -> String {
    let tie = match quantities.tied_with.as_slice() {
        [] => "The most on the map".to_owned(),
        names => format!("Tied with {}", join(names)),
    };
    format!("{} Guerrillas here  ·  {tie}", quantities.guerrillas)
}

fn face(state: State) -> &'static str {
    if state == State::Active {
        "Active"
    } else {
        "Underground"
    }
}

fn key(quantities: &[u8]) -> String {
    let parts: Vec<String> = quantities.iter().map(u8::to_string).collect();
    format!("{KEY}{}", parts.join(","))
}

/// The selection that completes the mix `choice` removes, as the popover keys it: for
/// a test to draw that choice's row.
#[cfg(test)]
pub(super) fn selected_for(view: &Observation, choice: &Choice) -> Option<String> {
    let (space, mix) = crate::game::the_twelve::mix(choice.action())?;
    let target = view
        .the_twelve
        .as_ref()?
        .targets
        .iter()
        .find(|t| t.space == space)?;
    let counts: Vec<u8> = target
        .groups
        .iter()
        .map(|g| {
            mix.iter()
                .find(|m| (m.piece(), m.cash) == (g.piece(), g.cash))
                .map_or(0, |m| m.count)
        })
        .collect();
    Some(key(&counts))
}

/// The selected quantities, or none of each when the key does not fit these groups.
fn parse(selected: Option<&str>, groups: &[TwelveGroup]) -> Vec<u8> {
    let zero = vec![0; groups.len()];
    let Some(list) = selected.and_then(|s| s.strip_prefix(KEY)) else {
        return zero;
    };
    let parsed: Option<Vec<u8>> = list.split(',').map(|n| n.parse().ok()).collect();
    match parsed {
        Some(q) if q.len() == groups.len() && q.iter().zip(groups).all(|(n, g)| *n <= g.count) => q,
        _ => zero,
    }
}

pub(super) fn content(
    view: &Observation,
    place: &Space,
    here: &[&Choice],
    selected: Option<&str>,
) -> Option<Card> {
    let event = view.the_twelve.as_ref()?;
    let target: &TwelveTarget = event.targets.iter().find(|t| t.space == place.id)?;
    let tied_with = event
        .targets
        .iter()
        .filter(|t| t.space != place.id)
        .filter_map(|t| view.spaces.iter().find(|s| s.id == t.space))
        .map(|s| s.name.clone())
        .collect();
    let chosen = parse(selected, &target.groups);
    let total: u8 = chosen.iter().sum();
    let groups = target
        .groups
        .iter()
        .zip(&chosen)
        .enumerate()
        .map(|(i, (group, &n))| {
            let step = |to: u8| {
                let mut next = chosen.clone();
                next[i] = to;
                key(&next)
            };
            GroupRow {
                faction: group.faction,
                state: group.state,
                cash: group.cash,
                here: group.count,
                chosen: n,
                control: format!(
                    "popover:group:{}-{}{}",
                    group.faction.slug(),
                    face(group.state).to_lowercase(),
                    match group.cash {
                        0 => String::new(),
                        cash => format!("-cash{cash}"),
                    }
                ),
                minus: (n > 0).then(|| step(n - 1)),
                plus: (n < group.count && total < target.quota).then(|| step(n + 1)),
            }
        })
        .collect::<Vec<_>>();
    // The complete mix.
    let mix: Vec<TwelveGroup> = target
        .groups
        .iter()
        .zip(&chosen)
        .filter(|(_, n)| **n > 0)
        .map(|(g, n)| TwelveGroup { count: *n, ..*g })
        .collect();
    let choice = (total == target.quota)
        .then(|| {
            here.iter().find(|c| {
                crate::game::the_twelve::mix(c.action())
                    .is_some_and(|(space, groups)| space == place.id && groups == mix)
            })
        })
        .flatten();
    let previewed = choice.filter(|c| c.preview.is_some());
    let preview = previewed.and_then(|c| c.preview.as_ref());
    let asks = preview.filter(|preview| preview.on_commit.is_empty());
    let asks = asks.and_then(|preview| Some(preview.notes.first()?.text.clone()));
    let stays = preview
        .filter(|_| asks.is_none())
        .map(|preview| stays(place, &target.groups, &chosen, preview));
    // The row's lines carry the kinds the seat reads (spec #353): the commit's whole
    // ON COMMIT list ([`OnCommit`]), then what stays; or whom it asks first.
    let lines: Vec<Line> = previewed
        .into_iter()
        .flat_map(|c| super::on_commit(c))
        .chain((stays.iter().chain(&asks)).map(|words| super::note(words.clone())))
        .collect();
    Some(Card {
        kind: CardKind::TheTwelve,
        space: place.id.clone(),
        here: place.name.clone(),
        piece: None,
        revision: view.revision,
        title: place.name.clone(),
        subtitle: String::new(),
        rows: vec![Row {
            chosen: true,
            lines,
            button: Some(format!("Remove {}", plural(target.quota, "Guerrilla"))),
            choice: choice.map(|c| c.id.clone()),
            // Until the selection meets the quota no choice is named, and the card's
            // controls state what is missing; the row stays selectable.
            ..choice.map_or_else(
                || Row::without_choice(view.owner, Mark::Selectable),
                |c| Row::of(c),
            )
        }],
        stepper: None,
        cancel: true,
        cancel_submit: None,
        footer: String::new(),
        rally: None,
        twelve: Some(Quantities {
            guerrillas: target.guerrillas,
            quota: target.quota,
            tied_with,
            groups,
            selected: total,
            stays,
            asks,
        }),
    })
}

/// What stays after the mix, a rule note (spec #353): the space's groups less
/// `chosen` ("1 of each stays here."), and, when the authority's preview changes no
/// Control there, who keeps it. A change of Control and the standings are the
/// preview's ON COMMIT items.
fn stays(place: &Space, groups: &[TwelveGroup], chosen: &[u8], preview: &crate::Preview) -> String {
    // Those of a faction and face together, whatever Cash they hold.
    let mut alike: Vec<(TwelveGroup, u8)> = vec![];
    for (group, n) in groups.iter().zip(chosen) {
        match alike.iter_mut().find(|(a, _)| a.piece() == group.piece()) {
            Some((all, taken)) => {
                all.count += group.count;
                *taken += n;
            }
            None => alike.push((*group, *n)),
        }
    }
    // A face is named only where its faction has both faces here.
    let both = |faction: Faction| alike.iter().filter(|(g, _)| g.faction == faction).count() > 1;
    let named = |faction: Faction, state: State, n: u8| {
        if both(faction) {
            format!("{n} {} {}", faction.name(), face(state))
        } else {
            format!("{n} {}", faction.name())
        }
    };
    let left: Vec<(&TwelveGroup, u8)> = alike
        .iter()
        .filter(|(g, n)| g.count > *n)
        .map(|(g, n)| (g, g.count - n))
        .collect();
    let remaining: Vec<String> = left
        .iter()
        .map(|(g, n)| named(g.faction, g.state, *n))
        .collect();
    let mut stays = match left.as_slice() {
        [] => "No Guerrillas stay here.".to_owned(),
        // The layout's own words for a remainder of one size per group.
        [(_, n), rest @ ..] if !rest.is_empty() && rest.iter().all(|(_, m)| m == n) => {
            format!(
                "{n} of each {} here.",
                if *n == 1 { "stays" } else { "stay" }
            )
        }
        [(_, 1)] => format!("{} stays here.", join(&remaining)),
        _ => format!("{} stay here.", join(&remaining)),
    };
    if !preview.control.iter().any(|c| c.space == place.id) {
        match place.control() {
            Some(owner) => stays.push_str(&format!(" {} keeps Control.", owner.name())),
            None => stays.push_str(" It stays Uncontrolled."),
        }
    }
    stays
}

fn join(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

fn commit(card: &Card, quantities: &Quantities) -> Option<Action> {
    let row = &card.rows[0];
    row.button.as_ref()?;
    Some(match &row.choice {
        Some(choice) => Action::Submit(row.owner, card.revision, choice.clone()),
        None => Action::Unsupported(format!(
            "Select {} to return: {} of {} selected.",
            plural(quantities.quota, "Guerrilla"),
            quantities.selected,
            quantities.quota
        )),
    })
}

fn step_action(row: &GroupRow, to: &Option<String>, quantities: &Quantities, more: bool) -> Action {
    match to {
        Some(key) => Action::Row(key.clone()),
        None if more && quantities.selected >= quantities.quota => Action::Unsupported(format!(
            "{} of {} already selected. Lower another group first.",
            quantities.selected, quantities.quota
        )),
        None if more => Action::Unsupported(format!(
            "Only {} {} {} here.",
            row.here,
            row.faction.name(),
            face(row.state)
        )),
        None => Action::Unsupported("None of this group is selected.".into()),
    }
}

/// The Tab stops: each group's two steppers, Back and Remove.
pub(super) fn focusable(card: &Card, quantities: &Quantities) -> Vec<(String, Action)> {
    let mut stops = vec![];
    for row in &quantities.groups {
        stops.push((
            format!("{}:minus", row.control),
            step_action(row, &row.minus, quantities, false),
        ));
        stops.push((
            format!("{}:plus", row.control),
            step_action(row, &row.plus, quantities, true),
        ));
    }
    stops.push(("popover:back".into(), Action::Dismiss));
    if let Some(action) = commit(card, quantities) {
        stops.push(("popover:commit".into(), action));
    }
    stops
}

fn plural(n: u8, one: &str) -> String {
    if n == 1 {
        format!("{n} {one}")
    } else {
        format!("{n} {one}s")
    }
}

type Bounds = [f32; 4];

struct Layout<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    art: &'a Art,
    bold: &'a Handle<Font>,
    scale: f32,
}

impl Layout<'_, '_, '_> {
    fn node(&mut self, parent: Entity, bounds: Bounds, part: &str) -> Entity {
        let [x, y, w, h] = bounds.map(|n| px(n * self.scale));
        let mut entity = self.commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: x,
                top: y,
                width: w,
                height: h,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ));
        if !part.is_empty() {
            entity.insert(Part(part.into()));
        }
        entity.id()
    }

    fn solid(&mut self, parent: Entity, bounds: Bounds, part: &str, color: Color) -> Entity {
        let node = self.node(parent, bounds, part);
        self.commands.entity(node).insert(BackgroundColor(color));
        node
    }

    /// A box with a 1 px outline: the outline's colour, then the fill inset by 1.
    fn boxed(&mut self, parent: Entity, bounds: Bounds, part: &str, fill: Color) -> Entity {
        let [_, _, w, h] = bounds;
        let outline = self.solid(parent, bounds, part, RULE);
        self.solid(outline, [1., 1., w - 2., h - 2.], "", fill);
        outline
    }

    fn image(&mut self, parent: Entity, bounds: Bounds, file: &str) {
        let node = self.node(parent, bounds, "");
        self.commands
            .entity(node)
            .insert(ImageNode::new(self.art.images[file].clone()));
    }

    fn control(&mut self, entity: Entity, name: impl Into<String>, action: Action) {
        self.commands
            .entity(entity)
            .remove::<Pickable>()
            .insert(Control {
                name: name.into(),
                choice: false,
                action,
            })
            .observe(click);
    }

    fn text(
        &mut self,
        parent: Entity,
        bounds: Bounds,
        words: impl Into<String>,
        (size, font, color): (f32, &Handle<Font>, Color),
        part: &str,
    ) -> Entity {
        let node = self.node(parent, bounds, part);
        let words = words.into();
        self.commands.entity(node).insert((
            Text::new(words.clone()),
            emblems::Plain(words),
            TextFont {
                font: font.clone().into(),
                font_size: (size * self.scale).into(),
                ..default()
            },
            TextColor(color),
        ));
        node
    }

    /// Words broken by [`lines`] in the face and size they are measured in, and drawn
    /// as broken: Bevy breaks none of them again, so the lines drawn are the lines the
    /// card's height counted.
    fn measured(
        &mut self,
        parent: Entity,
        bounds: Bounds,
        words: &str,
        (column_and_face, font, color): (ColumnAndFace, &Handle<Font>, Color),
        part: &str,
    ) -> Entity {
        let broken = lines(words, column_and_face).join("\n");
        let node = self.text(
            parent,
            bounds,
            broken,
            (column_and_face.column.size, font, color),
            part,
        );
        self.commands.entity(node).insert(TextLayout::no_wrap());
        node
    }
}

pub(super) fn draw(
    commands: &mut Commands,
    art: &Art,
    body: Entity,
    card: &Card,
    quantities: &Quantities,
    bold: &Handle<Font>,
    scale: f32,
) {
    let mut l = Layout {
        commands,
        art,
        bold,
        scale,
    };
    let bold = l.bold.clone();
    let regular = art.font.clone();
    let italic = art.italic.clone();
    let serif = art.headline.clone();
    let extra = ROW_PITCH * (quantities.groups.len() as f32 - 2.);
    let full = height(card);
    // The frame's one-unit ink outer rule, then its paper inside it.
    let rule = l.solid(body, [0., 0., WIDTH, full], "twelve-paper", INK);
    l.solid(rule, [1., 1., WIDTH - 2., full - 2.], "", PAPER);
    let wraps = Wraps::of(quantities, &drawn(card, &on_commit_items(card)));
    let band = l.solid(body, [0., 0., WIDTH, 47.], "twelve-heading", INK);
    l.text(
        band,
        [21., 13., 300., 19.],
        "26JULY    /    THE TWELVE",
        (15., &bold, PAPER),
        "",
    );
    l.text(
        band,
        [341., 13., 120., 18.],
        "SHADED EVENT",
        (14., &bold, RULE),
        "",
    );
    // The frame places the title's text at y = 58; Bevy sets Noto Serif Display's
    // glyphs two units higher in the same box than FigCraft does, so the box sits at 60
    // and the drawn glyphs match the export (#303).
    l.text(
        body,
        [21., 60., 440., 46.],
        &card.title,
        (34., &serif, INK),
        "twelve-title",
    );
    // A wrapped count moves the quota and everything below it down by its lines.
    l.measured(
        body,
        [22., 109., 440., 22. + wraps.count],
        &count_words(quantities),
        (COUNT, &regular, INK),
        "twelve-count",
    );
    // The quota, the rows and the selection, at the frame's places less `MIDDLE`.
    let middle = l.node(
        body,
        [0., MIDDLE + wraps.count, WIDTH, 454. - MIDDLE + extra],
        "",
    );
    let field = l.solid(middle, [20., 0., 438., 44.], "twelve-quota", DESK);
    l.text(
        field,
        [11., 12., 250., 20.],
        "Remove half, rounded up",
        (16., &bold, INK),
        "",
    );
    let arithmetic = if quantities.guerrillas.is_multiple_of(2) {
        format!("{} ÷ 2 = {}", quantities.guerrillas, quantities.quota)
    } else {
        format!("{} ÷ 2 → {}", quantities.guerrillas, quantities.quota)
    };
    // The text keeps the export's insets (#303): the sum ends 18.5 units inside
    // the field, as "4 ÷ 2 = 2" does there. The steppers' marks, the value and the two
    // buttons' words are centred in boxes narrowed so that they fall a few units left
    // of centre, where the export sets them.
    let sum = l.text(
        field,
        [242.5, 10., 178., 26.],
        arithmetic,
        (20., &bold, PRIMARY),
        "twelve-quota-value",
    );
    l.commands
        .entity(sum)
        .insert(TextLayout::justify(Justify::Right));
    l.text(
        middle,
        [21., 204. - MIDDLE, 440., 27.],
        "Set the number to return",
        (21., &bold, INK),
        "",
    );
    for (i, row) in quantities.groups.iter().enumerate() {
        let top = ROW_TOP - MIDDLE + ROW_PITCH * i as f32;
        let plate = l.boxed(middle, [20., top, 438., 59.], &row.control, PAPER);
        let image = format!("atlas-available-{}-guerrilla.png", row.faction.slug());
        l.image(plate, [10., 8., 26.628, 42.], &image);
        l.text(
            plate,
            [49., 6., 220., 22.],
            row.faction.name(),
            (18., &bold, INK),
            "",
        );
        l.text(
            plate,
            [49., 31., 220., 19.],
            row.words(),
            (15., &regular, QUIET),
            "",
        );
        for n in 0..row.cash {
            let x = HELD[0] - HELD[2] * f32::from(row.cash - 1 - n);
            l.image(plate, [x, HELD[1], HELD[3], HELD[3]], "atlas-top-cash.png");
        }
        for (x, glyph, to, more) in [(273., "−", &row.minus, false), (357., "+", &row.plus, true)]
        {
            let name = format!("{}:{}", row.control, if more { "plus" } else { "minus" });
            let enabled = to.is_some();
            let cell = l.boxed(
                plate,
                [x, 12., 36., 34.],
                &name,
                if enabled { PAPER } else { DESK },
            );
            l.control(cell, name, step_action(row, to, quantities, more));
            let mark = l.text(
                cell,
                [0., 5., 30., 22.],
                glyph,
                (17., &bold, if enabled { INK } else { QUIET }),
                "",
            );
            l.commands
                .entity(mark)
                .insert(TextLayout::justify(Justify::Center));
        }
        let value = l.text(
            plate,
            [309., 15., 40., 25.],
            row.chosen.to_string(),
            (20., &bold, INK),
            &format!("{}:value", row.control),
        );
        l.commands
            .entity(value)
            .insert(TextLayout::justify(Justify::Center));
    }
    l.text(
        middle,
        [23., 389. - MIDDLE + extra, 300., 20.],
        format!("{} of {} selected", quantities.selected, quantities.quota),
        (16., &bold, PRIMARY),
        "twelve-selected",
    );
    l.solid(middle, [20., 419. - MIDDLE + extra, 438., 1.], "", RULE);
    // Each wrapped result line moves what follows down by its height.
    let below = 454. + extra + wraps.count;
    match (&quantities.stays, card.rows[0].choice.is_some()) {
        (Some(stays), true) => {
            // D · Ruled headings (#362): ON COMMIT where design A wrote IF YOU REMOVE,
            // the authority's items beside the executor's dashed rule, then what stays.
            let lines = on_commit_lines(card);
            let items = on_commit_items(card);
            let kind = lines
                .first()
                .map(|(kind, _)| *kind)
                .expect("a chosen mix lists its commit's ON COMMIT items");
            let label = l.text(
                middle,
                [21., 431. - MIDDLE + extra, 300., 16.],
                kind.heading().expect("ON COMMIT has a heading"),
                (13., &bold, QUIET),
                "popover-results-label:on-commit",
            );
            l.commands.entity(label).insert(results::Listed {
                part: "popover-results-label:on-commit".into(),
                kind,
                items: said(&items),
            });
            let owner = card.rows[0].owner;
            let rule = l.node(
                body,
                [RULE_X, below, RULE_W, wraps.note - NOTE_GAP],
                "popover-results-rule:on-commit",
            );
            let dash = kind.dash(owner).expect("ON COMMIT has a dash");
            let tile = DASH_PERIOD * l.scale / frame::DASH_IMAGE;
            let image =
                ImageNode::new(l.art.images[&dash].clone()).with_mode(NodeImageMode::Tiled {
                    tile_x: false,
                    tile_y: true,
                    stretch_value: tile,
                });
            l.commands.entity(rule).insert(image);
            for (drawn, top) in drawn(card, &items).iter().zip(&wraps.items) {
                let n = drawn.item;
                let [x, dy, size] = MARK;
                let mark = l.node(
                    body,
                    [x, below + top + dy, size, size],
                    &drawn.part(&format!("popover-results-mark:on-commit:{n}")),
                );
                let file = kind.mark().expect("ON COMMIT has a mark");
                l.commands
                    .entity(mark)
                    .insert(ImageNode::new(l.art.images[file].clone()));
                let height = RESULT_LINE * drawn.rows() as f32;
                let node = l.node(body, [ITEM_X, below + top, ITEM_WIDTH, height], "");
                let scale = l.scale;
                let part = drawn.part(&format!("popover-result:on-commit:{n}"));
                if let Body::Pieces(laid) = &drawn.body {
                    let named = (Some(&*part), kind);
                    let size = ITEM.column.size;
                    laid.draw_in(l.commands, l.art, node, size, named, &bold, scale);
                    continue;
                }
                let words = super::words_after(
                    l.commands,
                    &super::Ink { art: l.art },
                    node,
                    &items[n].text,
                    (Naming::FirstMention, &drawn.before),
                    false,
                    &regular,
                    ITEM.column.size * scale,
                    INK,
                    true,
                    Some(ITEM_WIDTH * scale),
                );
                l.commands.entity(words).insert((
                    kind,
                    LineHeight::Px(RESULT_LINE * scale),
                    Part(part),
                ));
            }
            let note = l.measured(
                body,
                [21., below + wraps.note, 440., wraps.end - wraps.note],
                stays,
                (STAYS, &italic, QUIET),
                "popover-note:0",
            );
            l.commands
                .entity(note)
                .insert((LineKind::RuleNote, LineHeight::Px(RESULT_LINE * l.scale)));
        }
        _ if let Some(asks) = &quantities.asks => {
            // Whom the mix asks about its Cash, a rule note in the result's place.
            let note = l.measured(
                body,
                [21., below, 440., wraps.end],
                asks,
                (STAYS, &italic, QUIET),
                "popover-note:0",
            );
            l.commands
                .entity(note)
                .insert((LineKind::RuleNote, LineHeight::Px(RESULT_LINE * l.scale)));
        }
        _ => {
            // While the selection is incomplete, an instruction in design A's place.
            let left = quantities.quota - quantities.selected;
            let words = l.text(
                body,
                [21., below, 440., 22.],
                format!(
                    "Select {} more to see the result.",
                    plural(left, "Guerrilla")
                ),
                (18., &bold, QUIET),
                "twelve-instruction",
            );
            l.commands.entity(words).insert(LineKind::Instruction);
        }
    }
    let foot = 515. + extra + wraps.count + wraps.result();
    let back = l.boxed(body, [20., foot, 94., 36.], "popover-back", PAPER);
    l.control(back, "popover:back", Action::Dismiss);
    let words = l.text(back, [0., 7., 90., 22.], "Back", (17., &bold, INK), "");
    l.commands
        .entity(words)
        .insert(TextLayout::justify(Justify::Center));
    let row = &card.rows[0];
    match (&row.button, commit(card, quantities)) {
        (Some(label), Some(action)) => {
            let complete = row.choice.is_some();
            let button = l.solid(
                body,
                [124., foot, 334., 36.],
                "popover-commit",
                if complete { INK } else { RULE },
            );
            l.control(button, "popover:commit", action);
            let words = l.text(
                button,
                [0., 7., 327., 22.],
                label,
                (17., &bold, if complete { PAPER } else { QUIET }),
                "",
            );
            l.commands
                .entity(words)
                .insert(TextLayout::justify(Justify::Center));
        }
        _ => {
            let words = l.text(
                body,
                [124., foot + 7., 334., 22.],
                format!("{}'s seat removes", row.owner.name()),
                (17., &bold, QUIET),
                "",
            );
            l.commands
                .entity(words)
                .insert(TextLayout::justify(Justify::Center));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::the_twelve::HAVANA_TIE_ACTIONS;
    use crate::game::the_twelve::fixture::{clear_guerrillas, deploy};
    use crate::{Game, Kind};

    fn stops(card: &Card) -> Vec<(String, Action)> {
        focusable(card, card.twelve.as_ref().unwrap())
    }

    /// Guerrillas of one group that hold different Cash have a row each, which draws that Cash and
    /// steps its own count (#805). The mix is then the one that the authority offers for them.
    #[test]
    fn holders_of_cash_have_their_own_row_in_the_mix() {
        let mut start = crate::Start {
            current_card: 20,
            draw_deck: vec![],
            ..crate::Start::standard(1)
        };
        for space in &mut start.spaces {
            space.pieces.retain(|p| p.kind != Kind::Guerrilla);
        }
        let place = start.spaces.iter_mut().find(|s| s.id == "las-villas");
        let place = place.unwrap();
        for faction in [Faction::Directorio, Faction::Syndicate] {
            place.pieces.push(crate::Group {
                faction,
                kind: Kind::Guerrilla,
                state: State::Underground,
                count: 2,
            });
        }
        place.cash = vec![crate::CashHolder {
            faction: Faction::Directorio,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 2,
        }];
        let mut game = start.game().unwrap();
        game.apply("event:shaded").unwrap();
        let view = game.observe();
        let card =
            |selected: Option<&str>| super::super::content(&view, "las-villas", selected).unwrap();
        let rows = |card: &Card| {
            let groups = card.twelve.as_ref().unwrap().groups.iter();
            groups
                .map(|row| format!("{} {} {}", row.control, row.words(), row.chosen))
                .collect::<Vec<_>>()
        };
        let empty = card(None);
        assert_eq!(
            rows(&empty),
            [
                "popover:group:directorio-underground 1 Underground here 0",
                "popover:group:directorio-underground-cash2 1 Underground, 2 Cash 0",
                "popover:group:syndicate-underground 2 Underground here 0",
            ]
        );
        let mut chosen = empty;
        for control in ["directorio-underground-cash2", "syndicate-underground"] {
            let plus = format!("popover:group:{control}:plus");
            let step = stops(&chosen).into_iter().find(|(name, _)| *name == plus);
            let Some((_, Action::Row(key))) = step else {
                panic!("{plus}");
            };
            chosen = card(Some(&key));
        }
        let id =
            "the-twelve:remove:las-villas:directorio-underground-1-cash2,syndicate-underground-1";
        let offered = view.choices.iter().find(|c| c.action() == id).unwrap();
        assert_eq!(chosen.rows[0].choice.as_ref(), Some(&offered.id));
        // Its owner is asked first, so the card says that where a result would stand (R 4.5.2).
        let quantities = chosen.twelve.as_ref().unwrap();
        let asks = quantities.asks.clone().unwrap();
        assert!(
            asks.starts_with("Before removal, Directorio chooses"),
            "{asks}"
        );
        assert_eq!(quantities.stays, None);
        assert_eq!(chosen.rows[0].lines, [super::super::note(asks)]);
        // Once asked, the answers are the panel's rows: its button sends nobody to the map, and no
        // space opens a mix.
        let mut asked = game.clone();
        asked.apply(offered.action()).unwrap();
        let waiting = asked.observe();
        let button = super::super::super::choice::commit_label(&waiting, &Default::default());
        assert_eq!(button, "Click an option to choose it");
        let open = super::super::content(&waiting, "las-villas", None);
        assert!(open.is_none(), "{open:?}");
        // A mix without the holder has its result. What stays is told by faction, whatever Cash the
        // pieces hold.
        let id = "the-twelve:remove:las-villas:directorio-underground-1,syndicate-underground-1";
        let offered = view.choices.iter().find(|c| c.action() == id).unwrap();
        let plain = card(selected_for(&view, offered).as_deref());
        let quantities = plain.twelve.as_ref().unwrap();
        assert_eq!(quantities.asks, None);
        let stays = quantities.stays.as_deref().unwrap();
        assert!(stays.starts_with("1 of each stays here."), "{stays}");
        assert!(!on_commit_items(&plain).is_empty());
    }

    /// A crowded list, a rule fixture: one Guerrilla of each faction and face in
    /// Matanzas, six groups and a quota of three. The card stays within the map's
    /// clear area, every stepper and Remove are keyboard stops, and the incomplete
    /// and full states say what is selected and what the button does.
    #[test]
    fn a_crowded_list_keeps_remove_reachable_and_both_states_legible() {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in HAVANA_TIE_ACTIONS {
            game.apply(action).unwrap();
        }
        clear_guerrillas(&mut game);
        for faction in [Faction::M26, Faction::Directorio, Faction::Syndicate] {
            for state in [State::Underground, State::Active] {
                deploy(&mut game, "matanzas", faction, Kind::Guerrilla, state, 1);
            }
        }
        game.apply("event:shaded").unwrap();
        let view = game.observe();
        let mut card = super::super::content(&view, "matanzas", None).unwrap();
        // At 16:9 the clear area holds 1398 of 2160 pixels less two 13.5-pixel
        // margins: 1371 of the 1668 that six rows would take at the frame's scale, 2.
        assert_eq!(height(&card), 834.);
        assert!((fit(&card, 2., 1371.) - 1371. / 834.).abs() < 1e-6);
        assert_eq!(fit(&card, 1., 1371.), 1.);
        let names: Vec<String> = stops(&card).into_iter().map(|(n, _)| n).collect();
        assert_eq!(names.len(), 6 * 2 + 2);
        assert_eq!(names[0], "popover:group:26july-underground:minus");
        assert_eq!(names[11], "popover:group:syndicate-active:plus");
        assert_eq!(names[12..], ["popover:back", "popover:commit"]);
        let commit_of = |card: &Card| stops(card).pop().unwrap().1;
        assert!(matches!(
            commit_of(&card),
            Action::Unsupported(words) if words == "Select 3 Guerrillas to return: 0 of 3 selected."
        ));
        for control in [
            "popover:group:26july-underground:plus",
            "popover:group:26july-active:plus",
            "popover:group:directorio-underground:plus",
        ] {
            let Some((_, Action::Row(key))) = stops(&card).into_iter().find(|(n, _)| n == control)
            else {
                panic!("{control} cannot step");
            };
            card = super::super::content(&view, "matanzas", Some(&key)).unwrap();
        }
        let full = card.twelve.as_ref().unwrap();
        assert_eq!(full.selected, 3);
        for (name, action) in stops(&card) {
            if name.ends_with(":plus") {
                assert!(
                    matches!(
                        action,
                        Action::Unsupported(words) if words == "3 of 3 already selected. Lower another group first."
                    ),
                    "{name}"
                );
            }
        }
        let expected = format!(
            "{}:the-twelve:remove:matanzas:26july-underground-1,26july-active-1,directorio-underground-1",
            view.revision
        );
        assert!(matches!(
            commit_of(&card),
            Action::Submit(Faction::M26, revision, id) if revision == view.revision && id == expected
        ));
        // The result is the authority's ON COMMIT list for the mix, and what stays
        // a rule note; the change of Control is an item, so the note does not repeat it.
        let preview = view
            .choices
            .iter()
            .find(|c| c.id == expected)
            .and_then(|c| c.preview.as_ref())
            .unwrap();
        assert_eq!(on_commit_items(&card), preview.on_commit);
        let items: Vec<String> = preview.on_commit.iter().map(|i| i.text.clone()).collect();
        assert!(
            items.contains(&"Matanzas: none → Syndicate Control".to_owned()),
            "{items:?}"
        );
        assert_eq!(full.stays.as_deref(), Some("1 of each stays here."));
        let kinds: Vec<LineKind> = card.rows[0].lines.iter().map(|(k, _)| *k).collect();
        assert_eq!(kinds.last(), Some(&LineKind::RuleNote));
        assert!(
            kinds[..kinds.len() - 1]
                .iter()
                .all(|k| *k == LineKind::ON_COMMIT)
        );
    }

    /// Design A's own sentences, and Havana's two-Syndicate result that the character
    /// budgets broke after "Government" (#303), each keep one line with their spacing.
    #[test]
    fn sentences_that_fit_the_text_width_keep_one_line() {
        for (words, column_and_face) in [
            ("4 Guerrillas here  ·  Tied with Camagüey Province", COUNT),
            ("1 of each stays here. Government keeps Control.", STAYS),
            ("2 Directorio stay here. Government keeps Control.", STAYS),
        ] {
            assert_eq!(lines(words, column_and_face), [words]);
        }
    }

    /// A three-way tie's count, an ON COMMIT item and a long remainder in what stays
    /// are wider than their columns (#301, #302, #362): they break at spaces,
    /// every line within the width, every word kept in order.
    #[test]
    fn sentences_wider_than_the_text_width_break_within_it() {
        for (words, column_and_face) in [
            (
                "4 Guerrillas here  ·  Tied with Havana and Camagüey Province",
                COUNT,
            ),
            (
                "Havana: 1 Underground Directorio Guerrilla returns to Available",
                ITEM,
            ),
            (
                "2 26July Underground and 1 Directorio Active stay here. It stays Uncontrolled.",
                STAYS,
            ),
        ] {
            let column = column_and_face.column;
            let width = |line: &str| column.width_in(column_and_face.face, line, &[false; 4]);
            assert!(width(words) > column.width, "{words}");
            let broken = lines(words, column_and_face);
            assert!(broken.len() > 1, "{broken:?}");
            for line in &broken {
                assert!(width(line) <= column.width, "{line}: {}", width(line));
            }
            let kept: Vec<&str> = broken.iter().flat_map(|l| l.split_whitespace()).collect();
            assert_eq!(kept, words.split_whitespace().collect::<Vec<_>>());
        }
    }
}
