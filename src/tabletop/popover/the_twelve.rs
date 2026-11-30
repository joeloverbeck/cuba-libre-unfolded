//! The selected design A, "Quantities by group", for The Twelve's shaded Event:
//! `art/atlas/the-twelve/the-twelve.figcraft`, frame "Havana A" (478 × 566 in the
//! 1920 × 1080 map frame). The popover names the space, its count, the tie and the
//! quota, gives one quantity control per faction/face group present, previews the
//! complete mix and commits it only through Remove.
//!
//! The quantities are local: each stepper is a `Row` whose key is the next set of
//! quantities, so it decides nothing. Every fact (the count, the tie, the quota, the
//! groups and the mixes) is the authority's, read from `Observation::the_twelve` and
//! from the offered choices; a complete set of quantities is a choice only when the
//! authority offers that mix. That choice's preview gives what returns, any change of
//! Control and any change in standing. The popover works out what stays, the space's
//! groups less the selection, and, when the preview changes no Control, names the
//! space's current controller.
use super::super::palette::DESK;
use super::*;
use crate::{Group, Space, State, TwelveTarget};
use unfolded_lettering::{Setting, broken};

pub(super) const WIDTH: f32 = 478.;
/// The frame's height with two groups; each further group adds one row's pitch.
const HEIGHT: f32 = 566.;
const ROW_TOP: f32 = 247.;
const ROW_PITCH: f32 = 67.;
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
    /// What the complete mix returns and what stays, as its preview states it.
    pub leaves: Option<String>,
    pub stays: Option<String>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct GroupRow {
    pub faction: Faction,
    pub state: State,
    pub here: u8,
    pub chosen: u8,
    /// The seat name's stem, `popover:group:<faction>-<face>`.
    pub control: String,
    /// The key one fewer or one more selects, when the step is allowed.
    pub minus: Option<String>,
    pub plus: Option<String>,
}

/// The card's height: the frame's with two groups, one row's pitch more for each
/// further group or less for a single group, and one line's height for each line a
/// wrapped sentence adds.
pub(super) fn height(card: &Card, faces: Faces) -> f32 {
    let Some(quantities) = &card.twelve else {
        return HEIGHT;
    };
    let wraps = Wraps::of(quantities, faces);
    HEIGHT + ROW_PITCH * (quantities.groups.len() as f32 - 2.) + wraps.count + wraps.result()
}

/// The card's scale: the 1920 × 1080 frame's `s`, or less when the card's `height`,
/// with its rows and wrapped lines, would not fit the `room`, in window pixels, that
/// the map's clear area leaves. The whole card then shrinks evenly, so its layout and
/// its Remove stay as drawn and in view. At 3840 × 2160 the room is 1371 pixels,
/// 685.5 frame units at scale 2: two groups (566 units) fit unless wrapped lines add
/// more than 119 units, three (633) unless they add more than 52, and four or more
/// (700 and up) always shrink.
pub(super) fn fit(card: &Card, faces: Faces, s: f32, room: f32) -> f32 {
    s.min(room / height(card, faces))
}

/// The files of the faces the result lines are set in, Lato Regular and Bold, as the
/// Atlas assets verified them. Each line is measured in its face and size.
#[derive(Clone, Copy)]
pub(super) struct Faces<'a> {
    pub regular: &'a [u8],
    pub bold: &'a [u8],
}

impl<'a> Faces<'a> {
    pub(super) fn of(art: &'a Art) -> Self {
        Self {
            regular: &art.verified.files["Lato-Regular.ttf"],
            bold: &art.verified.files["Lato-Bold.ttf"],
        }
    }

    /// The count and what stays are Lato 17 and 16; what returns is Lato Bold 18.
    fn count_setting(self) -> Setting<'a> {
        lato(self.regular, 400, 17.)
    }

    fn leaves_setting(self) -> Setting<'a> {
        lato(self.bold, 700, 18.)
    }

    fn stays_setting(self) -> Setting<'a> {
        lato(self.regular, 400, 16.)
    }
}

fn lato(file: &[u8], weight: u16, size: f32) -> Setting<'_> {
    Setting { file, weight, size }
}

/// The sentences that can outrun a line, broken before the frame's width ends, and
/// the height each break adds: the count with its tie, what returns and what stays.
/// The breaks are made here and drawn as they are, so the drawn lines are these and
/// nothing below them is covered.
struct Wraps {
    count: f32,
    leaves: f32,
    stays: f32,
}

impl Wraps {
    fn of(quantities: &Quantities, faces: Faces) -> Self {
        let added = |words: Option<&str>, set: Setting, line: f32| {
            words.map_or(0., |w| line * (lines(w, set).len() as f32 - 1.))
        };
        Self {
            count: added(Some(&count_words(quantities)), faces.count_setting(), 22.),
            leaves: added(quantities.leaves.as_deref(), faces.leaves_setting(), 22.),
            stays: added(quantities.stays.as_deref(), faces.stays_setting(), 20.),
        }
    }

    fn result(&self) -> f32 {
        self.leaves + self.stays
    }
}

/// The width of design A's text area, in frame units, which every result line keeps
/// within.
const TEXT_WIDTH: f32 = 440.;

/// `words` in lines no wider than the text area, by their width shaped with this
/// face's kerning at this size ([`Setting::shaped_width`]), with the spacing within a
/// line kept. A broken sentence keeps at least two words on its last line where the
/// two fit together: a single word there reads as a fragment. The lines are drawn
/// as broken, so the card's height counts the drawn lines; the 4K captures of the
/// Twelve regressions show them inside the frame.
fn lines(words: &str, set: Setting) -> Vec<String> {
    let width = |line: &str| set.shaped_width(line, 0.);
    keep_two_last(broken(words, |_| TEXT_WIDTH, width), width)
}

/// `lines` with a last line of one word given the word before it, where the two are
/// no wider than the text area by `width`.
fn keep_two_last(mut lines: Vec<String>, width: impl Fn(&str) -> f32) -> Vec<String> {
    if let [.., previous, last] = lines.as_mut_slice()
        && !last.contains(' ')
        && let Some(cut) = previous.rfind(' ')
    {
        let joined = format!("{} {last}", &previous[cut + 1..]);
        if width(&joined) <= TEXT_WIDTH {
            *last = joined;
            previous.truncate(previous[..cut].trim_end().len());
        }
    }
    lines
}

/// "4 Guerrillas here  ·  Tied with Camagüey Province", as the frame words it.
fn count_words(quantities: &Quantities) -> String {
    let tie = match quantities.tied_with.as_slice() {
        [] => "The most on the map".to_owned(),
        names => format!("Tied with {}", join(names)),
    };
    format!("{} Guerrillas here  ·  {tie}", quantities.guerrillas)
}

fn slug(faction: Faction) -> &'static str {
    match faction {
        Faction::Government => "government",
        Faction::M26 => "26july",
        Faction::Directorio => "directorio",
        Faction::Syndicate => "syndicate",
    }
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

/// The selected quantities, or none of each when the key does not fit these groups.
fn parse(selected: Option<&str>, groups: &[Group]) -> Vec<u8> {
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
                here: group.count,
                chosen: n,
                control: format!(
                    "popover:group:{}-{}",
                    slug(group.faction),
                    face(group.state).to_lowercase()
                ),
                minus: (n > 0).then(|| step(n - 1)),
                plus: (n < group.count && total < target.quota).then(|| step(n + 1)),
            }
        })
        .collect::<Vec<_>>();
    // The complete mix, if the authority offers it.
    let mix: Vec<Group> = target
        .groups
        .iter()
        .zip(&chosen)
        .filter(|(_, n)| **n > 0)
        .map(|(g, n)| Group {
            count: *n,
            ..g.clone()
        })
        .collect();
    let choice = (total == target.quota)
        .then(|| {
            here.iter().find(|c| {
                c.supported
                    && crate::game::the_twelve::mix(c.action())
                        .is_some_and(|(space, groups)| space == place.id && groups == mix)
            })
        })
        .flatten();
    let (leaves, stays) = match choice.and_then(|c| c.preview.as_ref()) {
        Some(preview) => {
            let (leaves, stays) = consequences(place, &target.groups, &chosen, preview);
            (Some(leaves), Some(stays))
        }
        None => (None, None),
    };
    let owner = choice.map_or(view.owner, |c| c.owner);
    Some(Card {
        kind: CardKind::TheTwelve,
        space: place.id.clone(),
        piece: None,
        revision: view.revision,
        title: place.name.clone(),
        subtitle: String::new(),
        rows: vec![Row {
            choice: choice.map(|c| c.id.clone()),
            owner,
            mark: Mark::Selectable,
            chosen: true,
            head: String::new(),
            kind: String::new(),
            lines: Vec::new(),
            remedies: Vec::new(),
            no_remedy: None,
            button: Some(format!("Remove {}", plural(target.quota, "Guerrilla"))),
        }],
        stepper: None,
        cancel: true,
        footer: String::new(),
        rally: None,
        twelve: Some(Quantities {
            guerrillas: target.guerrillas,
            quota: target.quota,
            tied_with,
            groups,
            selected: total,
            leaves,
            stays,
        }),
    })
}

/// "1 Directorio and 1 Syndicate go to Available." and what stays, with Control and
/// any change in standing. What returns, a change of Control and the standings come
/// from the preview the authority computed for the mix. What stays is `groups` less
/// `chosen`, and, with no change of Control, its holder is the space's current one.
fn consequences(
    place: &Space,
    groups: &[Group],
    chosen: &[u8],
    preview: &crate::Preview,
) -> (String, String) {
    // A face is named only where its faction has both faces here.
    let both = |faction: Faction| groups.iter().filter(|g| g.faction == faction).count() > 1;
    let named = |faction: Faction, state: State, n: u8| {
        if both(faction) {
            format!("{n} {} {}", faction.name(), face(state))
        } else {
            format!("{n} {}", faction.name())
        }
    };
    let returned: Vec<String> = preview
        .removed
        .iter()
        .filter(|r| r.space == place.id)
        .map(|r| named(r.faction, r.state, r.count))
        .collect();
    let one = chosen.iter().sum::<u8>() == 1;
    let leaves = format!(
        "{} {} to Available.",
        join(&returned),
        if one { "goes" } else { "go" }
    );
    let left: Vec<(&Group, u8)> = groups
        .iter()
        .zip(chosen)
        .filter(|(g, n)| g.count > **n)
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
    let name = |control: Option<Faction>| control.map_or("No faction", Faction::name);
    match preview.control.iter().find(|c| c.space == place.id) {
        Some(change) => stays.push_str(&format!(
            " Control: {} → {}.",
            name(change.from),
            name(change.to)
        )),
        None => match place.control() {
            Some(owner) => stays.push_str(&format!(" {} keeps Control.", owner.name())),
            None => stays.push_str(" It stays Uncontrolled."),
        },
    }
    for change in &preview.standings {
        stays.push_str(&format!(
            " {} standing {} → {}.",
            change.faction.name(),
            change.score_from,
            change.score_to
        ));
    }
    (leaves, stays)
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
        (set, font, color): (Setting, &Handle<Font>, Color),
        part: &str,
    ) -> Entity {
        let broken = lines(words, set).join("\n");
        let node = self.text(parent, bounds, broken, (set.size, font, color), part);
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
    let serif = art.headline.clone();
    let extra = ROW_PITCH * (quantities.groups.len() as f32 - 2.);
    let faces = Faces::of(art);
    let full = height(card, faces);
    // The frame's one-unit ink outer rule, then its paper inside it.
    let rule = l.solid(body, [0., 0., WIDTH, full], "twelve-paper", INK);
    l.solid(rule, [1., 1., WIDTH - 2., full - 2.], "", PAPER);
    let wraps = Wraps::of(quantities, faces);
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
        (faces.count_setting(), &regular, INK),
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
        let image = format!("atlas-available-{}-guerrilla.png", slug(row.faction));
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
            format!("{} {} here", row.here, face(row.state)),
            (15., &regular, QUIET),
            "",
        );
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
    l.text(
        middle,
        [21., 431. - MIDDLE + extra, 300., 16.],
        "IF YOU REMOVE",
        (13., &bold, QUIET),
        "",
    );
    // Each wrapped result line moves what follows down by its height.
    let below = 454. + extra + wraps.count;
    match (&quantities.leaves, &quantities.stays) {
        (Some(leaves), Some(stays)) => {
            l.measured(
                body,
                [21., below, 440., 22. + wraps.leaves],
                leaves,
                (faces.leaves_setting(), &bold, INK),
                "twelve-leaves",
            );
            l.measured(
                body,
                [21., below + 28. + wraps.leaves, 440., 20. + wraps.stays],
                stays,
                (faces.stays_setting(), &regular, INK),
                "twelve-stays",
            );
        }
        _ => {
            let left = quantities.quota - quantities.selected;
            l.text(
                body,
                [21., below, 440., 22.],
                format!(
                    "Select {} more to see the result.",
                    plural(left, "Guerrilla")
                ),
                (18., &bold, QUIET),
                "twelve-leaves",
            );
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

    /// The Atlas's own Lato files, which the verified assets admit by their hashes.
    const FACES: Faces = Faces {
        regular: include_bytes!("../../../art/atlas/Lato-Regular.ttf"),
        bold: include_bytes!("../../../art/atlas/Lato-Bold.ttf"),
    };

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
        assert_eq!(height(&card, FACES), 834.);
        assert!((fit(&card, FACES, 2., 1371.) - 1371. / 834.).abs() < 1e-6);
        assert_eq!(fit(&card, FACES, 1., 1371.), 1.);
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
        assert_eq!(
            full.leaves.as_deref(),
            Some(
                "1 26July Underground, 1 26July Active and 1 Directorio Underground go to Available."
            )
        );
        assert_eq!(
            full.stays.as_deref(),
            Some("1 of each stays here. Control: No faction → Syndicate.")
        );
    }

    /// Design A's own sentences, and Havana's two-Syndicate result that the character
    /// budgets broke after "Government" (#303), each keep one line with their spacing.
    #[test]
    fn sentences_that_fit_the_text_width_keep_one_line() {
        for (words, set) in [
            (
                "4 Guerrillas here  ·  Tied with Camagüey Province",
                FACES.count_setting(),
            ),
            (
                "1 Directorio and 1 Syndicate go to Available.",
                FACES.leaves_setting(),
            ),
            (
                "1 of each stays here. Government keeps Control.",
                FACES.stays_setting(),
            ),
            (
                "2 Directorio stay here. Government keeps Control.",
                FACES.stays_setting(),
            ),
        ] {
            assert_eq!(lines(words, set), [words]);
        }
    }

    /// A three-way tie's count, the crowded fixture's return and a Control change in
    /// what stays are wider than the text area (#301, #302): they break at spaces,
    /// every line within the width, every word kept in order.
    #[test]
    fn sentences_wider_than_the_text_width_break_within_it() {
        for (words, set) in [
            (
                "4 Guerrillas here  ·  Tied with Havana and Camagüey Province",
                FACES.count_setting(),
            ),
            (
                "1 26July Underground, 1 26July Active and 1 Directorio Underground go to Available.",
                FACES.leaves_setting(),
            ),
            (
                "2 26July Underground stay here. Control: 26July → Government.",
                FACES.stays_setting(),
            ),
        ] {
            let width = |line: &str| set.shaped_width(line, 0.);
            assert!(width(words) > TEXT_WIDTH, "{words}");
            let broken = lines(words, set);
            assert!(broken.len() > 1, "{broken:?}");
            for line in &broken {
                assert!(width(line) <= TEXT_WIDTH, "{line}: {}", width(line));
            }
            let kept: Vec<&str> = broken.iter().flat_map(|l| l.split_whitespace()).collect();
            assert_eq!(kept, words.split_whitespace().collect::<Vec<_>>());
        }
    }

    /// A broken sentence never strands one word on its last line, which a player
    /// reads as a fragment, when the word before it fits there too. Counted by hand
    /// with 10 units a character, so 44 characters fill the 440-unit text area:
    /// nine "abcd" are 44 characters, and a tenth breaks after the ninth.
    #[test]
    fn a_broken_sentence_keeps_two_words_on_its_last_line_where_they_fit() {
        let by_hand = |line: &str| 10. * line.chars().count() as f32;
        let nine = vec!["abcd"; 9].join(" ");
        assert_eq!(
            keep_two_last(broken(&nine, |_| TEXT_WIDTH, by_hand), by_hand),
            [nine.clone()]
        );
        let ten = vec!["abcd"; 10].join(" ");
        assert_eq!(
            keep_two_last(broken(&ten, |_| TEXT_WIDTH, by_hand), by_hand),
            [vec!["abcd"; 8].join(" "), "abcd abcd".to_owned()]
        );
        // "abcd " and a 40-character word are 45 characters: the word stays alone.
        let long = "x".repeat(40);
        let words = format!("{nine} {long}");
        assert_eq!(
            keep_two_last(broken(&words, |_| TEXT_WIDTH, by_hand), by_hand),
            [nine, long]
        );
    }
}
