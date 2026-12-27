//! Profit's +3 tags (B+, #347): on Profit's Close side, each open Casino and each
//! Syndicate Cash on the map carries a +3 tag that adds it to Profit's selection or
//! drops it. They are drawn as the owner's choice of #825, **D · Tray of pieces**
//! (`art/proposals/profit-tags`, CHOICE.md): each space has one tray, with its name and
//! what its items give, then the Casinos and the Cash themselves as buttons, each Cash
//! beside the Guerrilla that holds it. A chosen button is inked. Under the pointer or
//! the keyboard focus, a button says in words what it takes. A click, or Enter on a
//! focused tag, submits the tag's toggle as the panel's commit does. The tags only show
//! the authority's `ProfitView.tags`: the rules decide what each one takes.
//!
//! Each space's tray has one place ([`home`]): at the space's edge by its label, or by an
//! Economic Center's board. The places are apart enough that no board the rules allow
//! makes two trays, or a tray and a panel, meet at the opening camera. The shared
//! `LabelAnchor` keeps each by its space as the camera moves.
use super::callouts::at_label;
use super::palette::{DESK, INK, PAPER, QUIET};
use super::*;
use crate::{CloseItem, CloseTag, CloseTarget, Observation, Space, State};
use highlights::Targeting;
use lettering::{Face, line_width};

/// Sizes of the node `D · Tray of pieces` in `profit-tags.figcraft`, in the pixels of its
/// 3840 × 2160 frame. Places are from the tray's top left corner.
mod fig {
    pub const FRAME: [f32; 2] = [3840., 2160.];
    pub const HEIGHT: f32 = 104.;
    pub const RULE: f32 = 2.;
    pub const CORNER: f32 = 3.;
    /// From either end of the tray to what it holds.
    pub const SIDE: f32 = 14.;
    /// The name's top and type size, and the least gap between it and the worth.
    pub const NAME: [f32; 2] = [8.6, 24.];
    pub const APART: f32 = 18.;
    /// The worth's top and type size, and its plate's top, height and padding where the
    /// space has a chosen item.
    pub const WORTH: [f32; 2] = [10.4, 21.];
    pub const PLATE: [f32; 3] = [9.4, 27.2, 10.];
    /// The buttons' top and height, and their widths.
    pub const BUTTON: [f32; 2] = [43., 50.];
    pub const CASINO: f32 = 66.;
    pub const CASH: f32 = 54.;
    /// Between two Casinos, a holder and its Cash, two Cash of one holder, and the
    /// Casinos and each holder.
    pub const CASINOS_GAP: f32 = 4.;
    pub const HOLDER_GAP: f32 = 5.;
    pub const CASH_GAP: f32 = 5.;
    pub const GROUP_GAP: f32 = 16.;
    /// The pictures' widths and heights, and the Active star's place on its Guerrilla.
    pub const CASINO_PICTURE: [f32; 2] = [54., 33.];
    pub const CASH_PICTURE: [f32; 2] = [42., 42.];
    pub const GUERRILLA: [f32; 2] = [26., 41.];
    pub const STAR: [f32; 4] = [4., 14., 18., 17.];
    /// The words of the button under the pointer: their type size, their place from their
    /// plate's left and top, the plate's height, and its distance from the tray.
    pub const WORDS: f32 = 21.;
    pub const WORDS_INSET: [f32; 2] = [12., 5.];
    pub const WORDS_HEIGHT: f32 = 36.;
    pub const WORDS_AWAY: f32 = 8.;
}

/// The seat name of every tag's control starts so.
const PREFIX: &str = "profit-tag:";

/// A drawn tag: the toggle it submits, as the seat names it.
#[derive(Component)]
pub(super) struct Tag {
    name: String,
    space: String,
    /// Its space and its words, "Havana · Casino +3", as the seat calls it.
    text: String,
    selected: bool,
    /// What it takes, in words, and their plate's place in its tray (frame pixels).
    words: String,
    words_at: [f32; 4],
}

/// The words of the button under the pointer or the keyboard focus.
#[derive(Component)]
pub(super) struct Words {
    tag: Entity,
}

/// A space's drawn tray: its tags are its children.
#[derive(Component)]
pub(super) struct TrayRoot;

/// The seat name of a tag's control.
pub(super) fn name(tag: &CloseTag) -> String {
    format!("{PREFIX}{}", tag.action)
}

/// Where a space's tray stands.
struct Home {
    /// Whether it stands beyond the space, in the sea above it on the screen, or before it.
    above: bool,
    /// The point of its width that is held there: 0 its left end, 1 its right.
    hold: f32,
    /// The held point from the anchor, on the edge toward the space, in frame pixels.
    from: [f32; 2],
}

/// Each space's place, as the chosen drawing has it, moved apart where two full trays would
/// meet. An Economic Center's tray stands by its board, on the side away from its rope.
fn home(space: &str) -> Home {
    let (above, hold, from) = match space {
        "havana" => (true, 0., [-130., 0.]),
        "camaguey-province" => (true, 0., [-139., 17.]),
        "oriente" => (true, 0., [-250., 0.]),
        "la-habana" => (false, 0.5, [0., 7.]),
        "matanzas" => (false, 0.5, [0., 25.]),
        "las-villas" => (false, 0.5, [0., 42.]),
        "camaguey-city" => (false, 0.4, [0., 9.]),
        "sierra-maestra" => (false, 1., [36., 9.]),
        "santiago" => (false, 0.55, [0., 12.]),
        "ec-pinar-la-habana" => (true, 0.5, [0., -78.]),
        "ec-las-villas-camaguey" => (false, 1., [90., 86.]),
        "ec-oriente-sierra" => (true, 0.5, [0., -82.]),
        // Pinar del Río.
        _ => (false, 0.5, [0., 9.]),
    };
    Home { above, hold, from }
}

/// The point that `space`'s tray follows: the middle of its label, moved to the edge of
/// the space that the tray stands at, or the middle of an Economic Center's board.
fn anchor(labels: &[LabelSpec], highlights: &[u8], space: &Space) -> Option<Vec3> {
    if let Some([x, z]) = offshore::board(&space.id) {
        return Some(map::at(x, z, 0.));
    }
    let [far, near] = highlights::edges(highlights, &space.id)?;
    let edge = if home(&space.id).above { far } else { near };
    at_label(labels, space, Some(edge))
}

/// The top left corner of `space`'s tray from its anchor on the screen, in frame pixels.
fn offset(space: &str, width: f32) -> Vec2 {
    let Home { above, hold, from } = home(space);
    let [x, y] = from;
    Vec2::new(x - hold * width, if above { y - fig::HEIGHT } else { y })
}

/// Where the words of `button` stand from the corner of `space`'s tray, which is `width`
/// wide: on its side away from the space, by the middle of the button, and within the tray's
/// ends where they are no wider than it.
fn words_place(space: &str, width: f32, button: [f32; 2], words: &str) -> [f32; 4] {
    let [left, across] = button;
    let long = line_width(Face::Regular, fig::WORDS, words) + 2. * fig::WORDS_INSET[0];
    let spare = width - long;
    let x = if spare < 0. {
        spare / 2.
    } else {
        (left + (across - long) / 2.).clamp(0., spare)
    };
    let y = if home(space).above {
        -fig::WORDS_AWAY - fig::WORDS_HEIGHT
    } else {
        fig::HEIGHT + fig::WORDS_AWAY
    };
    [x, y, long, fig::WORDS_HEIGHT]
}

/// What a space's `count` items give, with `chosen` of them selected: "+3" for its only
/// item, "+3 each", or the sum of the chosen ones, "+6".
fn worth(count: usize, chosen: usize) -> String {
    match (count, chosen) {
        (1, 0) => format!("+{}", CloseItem::GAIN),
        (_, 0) => format!("+{} each", CloseItem::GAIN),
        _ => format!("+{}", chosen * usize::from(CloseItem::GAIN)),
    }
}

/// How wide the worth is drawn, with its plate where an item is chosen.
fn worth_width(count: usize, chosen: usize) -> f32 {
    let [_, size] = fig::WORTH;
    let words = worth(count, chosen);
    match chosen {
        0 => line_width(Face::Regular, size, &words),
        _ => line_width(Face::Bold, size, &words) + 2. * fig::PLATE[2],
    }
}

/// A space's tray: how wide it is, and where its pieces stand across it.
struct Tray {
    width: f32,
    /// Each tag's button, in the tags' order: its left and its width.
    buttons: Vec<[f32; 2]>,
    /// Each Guerrilla holding the Cash to its right: its left and its face.
    holders: Vec<(f32, State)>,
}

impl Tray {
    /// The tray of `space`, whose `tags` are in the rules' order: its Casinos, then the
    /// Cash of one holder after another. Its width does not depend on what is chosen.
    fn new(space: &Space, tags: &[CloseTag]) -> Self {
        let mut tray = Self {
            width: 0.,
            buttons: vec![],
            holders: vec![],
        };
        let mut end = fig::SIDE;
        let mut before: Option<CloseTarget> = None;
        for tag in tags {
            let target = tag.item.target;
            let first = before != Some(target);
            if first && before.is_some() {
                end += fig::GROUP_GAP;
            }
            let (width, gap) = match target {
                CloseTarget::Casino => (fig::CASINO, fig::CASINOS_GAP),
                CloseTarget::Cash { state, .. } => {
                    if first {
                        tray.holders.push((end, state));
                        end += fig::GUERRILLA[0] + fig::HOLDER_GAP;
                    }
                    (fig::CASH, fig::CASH_GAP)
                }
            };
            if !first {
                end += gap;
            }
            tray.buttons.push([end, width]);
            end += width;
            before = Some(target);
        }
        let count = tags.len();
        let worth = worth_width(count, 0).max(worth_width(count, count));
        let name = line_width(Face::Bold, fig::NAME[1], &space.name);
        tray.width = end.max(fig::SIDE + name + fig::APART + worth) + fig::SIDE;
        tray
    }
}

/// The tags the map shows now: Profit mode on its Close side, outside removal mode and
/// a Resource transfer.
fn wanted(view: &Observation) -> &[CloseTag] {
    match view.profit.as_ref() {
        Some(profit) if profit.mode && view.removal.is_none() && view.transfer.is_none() => {
            &profit.tags
        }
        _ => &[],
    }
}

/// The submission a tag's toggle makes: its owner, the revision and the choice's id.
fn submission(view: &Observation, tag: &CloseTag) -> Option<Action> {
    let choice = view.choices.iter().find(|c| c.action() == tag.action)?;
    Some(Action::Submit(
        choice.owner,
        view.revision,
        choice.id.clone(),
    ))
}

/// Each tag's Tab stop while they show, in map order (#168).
pub(super) fn focusable(view: &Observation) -> Vec<(String, Action)> {
    wanted(view)
        .iter()
        .filter_map(|tag| Some((name(tag), submission(view, tag)?)))
        .collect()
}

pub(super) fn draw(
    mut commands: Commands,
    art: Res<Art>,
    targeting: Res<Targeting>,
    window: Single<&Window, With<PrimaryWindow>>,
    drawn: Query<Entity, With<TrayRoot>>,
    mut previous: Local<Option<(Vec<CloseTag>, u64, f32)>>,
) {
    let Some(view) = &targeting.view else {
        return;
    };
    let u = pixel(&window);
    let now = (wanted(view).to_vec(), view.revision, u);
    if previous.as_ref() == Some(&now) {
        return;
    }
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    let highlights = &art.verified.files["highlights.json"];
    for tags in now.0.chunk_by(|a, b| a.item.space == b.item.space) {
        let id = &tags[0].item.space;
        let Some(space) = view.spaces.iter().find(|space| space.id == *id) else {
            continue;
        };
        if let Some(at) = anchor(&art.labels, highlights, space) {
            spawn(&mut commands, &art, view, space, tags, at, u);
        }
    }
    *previous = Some(now);
}

/// A pixel of the design's frame in this window.
fn pixel(window: &Window) -> f32 {
    let [width, height] = fig::FRAME;
    (window.width() / width).min(window.height() / height)
}

/// A node at `[left, top, width, height]` in its tray, in frame pixels.
fn placed([left, top, width, height]: [f32; 4], u: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(left * u),
        top: px(top * u),
        width: px(width * u),
        height: px(height * u),
        ..default()
    }
}

fn picture(art: &Art, key: &str, place: [f32; 4], u: f32) -> impl Bundle {
    (
        ImageNode::new(art.images[key].clone()).with_mode(bevy::ui::widget::NodeImageMode::Stretch),
        placed(place, u),
        Pickable::IGNORE,
    )
}

/// One line of `text`, at its left, its top and its type size.
fn line(
    art: &Art,
    (face, colour): (Face, Color),
    [left, top, size]: [f32; 3],
    text: &str,
    u: f32,
) -> impl Bundle {
    let font = match face {
        Face::Bold => &art.bold,
        _ => &art.font,
    };
    (
        Text::new(text),
        TextLayout::no_wrap(),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size * u),
            ..default()
        },
        TextColor(colour),
        Node {
            position_type: PositionType::Absolute,
            left: px(left * u),
            top: px(top * u),
            ..default()
        },
        Pickable::IGNORE,
    )
}

/// Draws the tray of `space`, which holds `tags`, by its anchor `at`.
fn spawn(
    commands: &mut Commands,
    art: &Art,
    view: &Observation,
    space: &Space,
    tags: &[CloseTag],
    at: Vec3,
    u: f32,
) {
    let tray = Tray::new(space, tags);
    let corner = offset(&space.id, tray.width) * u;
    let root = commands
        .spawn((
            TrayRoot,
            InScene,
            LabelAnchor::point(at).left_edge().within_viewport(),
            Node {
                position_type: PositionType::Absolute,
                width: px(tray.width * u),
                height: px(fig::HEIGHT * u),
                margin: UiRect {
                    left: px(corner.x),
                    top: px(corner.y),
                    ..default()
                },
                ..default()
            },
            GlobalZIndex(-1),
            Pickable::IGNORE,
        ))
        .id();
    // A child of the tray's own, so that every place in the tray is from its corner.
    commands.spawn((
        Node {
            border: UiRect::all(px(fig::RULE * u)),
            border_radius: BorderRadius::all(px(fig::CORNER * u)),
            ..placed([0., 0., tray.width, fig::HEIGHT], u)
        },
        BorderColor::all(INK),
        BackgroundColor(PAPER),
        Pickable::IGNORE,
        ChildOf(root),
    ));
    let [top, size] = fig::NAME;
    let name_words = line(
        art,
        (Face::Bold, INK),
        [fig::SIDE, top, size],
        &space.name,
        u,
    );
    commands.spawn((name_words, ChildOf(root)));
    let chosen = tags.iter().filter(|tag| tag.selected).count();
    let gives = worth(tags.len(), chosen);
    let left = tray.width - fig::SIDE - worth_width(tags.len(), chosen);
    let [top, size] = fig::WORTH;
    if chosen == 0 {
        let gives = line(art, (Face::Regular, QUIET), [left, top, size], &gives, u);
        commands.spawn((gives, ChildOf(root)));
    } else {
        let [plate_top, height, pad] = fig::PLATE;
        let plate = [left, plate_top, tray.width - fig::SIDE - left, height];
        commands.spawn((
            placed(plate, u),
            BackgroundColor(INK),
            Pickable::IGNORE,
            ChildOf(root),
        ));
        let gives = line(art, (Face::Bold, PAPER), [left + pad, top, size], &gives, u);
        commands.spawn((gives, ChildOf(root)));
    }
    let [top, height] = fig::BUTTON;
    for (left, state) in tray.holders {
        let [w, h] = fig::GUERRILLA;
        let below = top + (height - h) / 2.;
        let file = "atlas-available-syndicate-guerrilla.png";
        commands.spawn((picture(art, file, [left, below, w, h], u), ChildOf(root)));
        if state == State::Active {
            let [x, y, w, h] = fig::STAR;
            let place = [left + x, below + y, w, h];
            commands.spawn((
                picture(art, "atlas-active-star.png", place, u),
                ChildOf(root),
            ));
        }
    }
    for (tag, button) in tags.iter().zip(tray.buttons) {
        let [left, width] = button;
        let Some(action) = submission(view, tag) else {
            continue;
        };
        let (file, [w, h]) = match tag.item.target {
            CloseTarget::Casino => ("atlas-casino-open.png", fig::CASINO_PICTURE),
            CloseTarget::Cash { .. } => ("atlas-top-cash.png", fig::CASH_PICTURE),
        };
        let says = tag.item.tag_words(space);
        let button = commands
            .spawn((
                Tag {
                    name: name(tag),
                    space: space.id.clone(),
                    text: format!("{} · {says}", space.name),
                    selected: tag.selected,
                    words_at: words_place(&space.id, tray.width, button, &says),
                    words: says,
                },
                Control {
                    name: name(tag),
                    choice: false,
                    action,
                },
                Node {
                    border_radius: BorderRadius::all(px(fig::CORNER * u)),
                    ..placed([left, top, width, height], u)
                },
                BackgroundColor(if tag.selected { INK } else { DESK }),
                ChildOf(root),
            ))
            .observe(click)
            .id();
        let place = [(width - w) / 2., (height - h) / 2., w, h];
        commands.spawn((picture(art, file, place, u), ChildOf(button)));
    }
}

/// The tag that has keyboard focus: its words show as under the pointer.
pub(super) fn focused(ui: &Interface) -> Option<Target> {
    let focus = ui.choice.focus.as_ref()?;
    is_tag(focus).then(|| Target::ProfitTag(focus.clone()))
}

/// Whether a control's seat name is a tag's.
pub(super) fn is_tag(name: &str) -> bool {
    name.starts_with(PREFIX)
}

/// Keeps the words of the button that the pointer or the focus is on by its tray, as the
/// table's other hover tags open.
pub(super) fn say(
    mut commands: Commands,
    art: Res<Art>,
    ui: Res<Interface>,
    window: Single<&Window, With<PrimaryWindow>>,
    tags: Query<(Entity, &Tag, &ChildOf)>,
    drawn: Query<(Entity, &Words)>,
) {
    let on = match ui.hover.visible() {
        Some(Target::ProfitTag(name)) => tags.iter().find(|(_, tag, _)| tag.name == *name),
        _ => None,
    };
    let mut shown = false;
    for (entity, words) in &drawn {
        if on.is_some_and(|(tag, ..)| tag == words.tag) {
            shown = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let Some((entity, tag, tray)) = on.filter(|_| !shown) else {
        return;
    };
    let u = pixel(&window);
    let [inset, down] = fig::WORDS_INSET;
    let at = [inset, down, fig::WORDS];
    commands.spawn((
        Words { tag: entity },
        Node {
            border_radius: BorderRadius::all(px(fig::CORNER * u)),
            ..placed(tag.words_at, u)
        },
        BackgroundColor(INK),
        // Over every other tray, and under the panels as the trays are.
        GlobalZIndex(-1),
        ZIndex(1),
        Pickable::IGNORE,
        ChildOf(tray.parent()),
        children![line(&art, (Face::Regular, PAPER), at, &tag.words, u)],
    ));
}

/// The drawn tags and their bounds in logical window pixels, for the seat
/// (`table.profit_tags`).
pub(super) fn observe(world: &mut World) -> serde_json::Value {
    let mut tags = world
        .query::<(&Tag, &ComputedNode, &UiGlobalTransform, &ChildOf)>()
        .iter(world)
        .map(|(tag, node, at, parent)| {
            (
                parent.parent(),
                serde_json::json!({
                    "name": tag.name,
                    "space": tag.space,
                    "text": tag.text,
                    "selected": tag.selected,
                    "bounds": seat::logical_bounds(node, at),
                }),
            )
        })
        .collect::<Vec<_>>();
    // A tray's anchor hides it, with its tags, when its space leaves the view.
    for (tray, tag) in &mut tags {
        let shown = world
            .get::<Visibility>(*tray)
            .is_none_or(|v| *v != Visibility::Hidden);
        tag["visible"] = serde_json::Value::Bool(shown);
    }
    let mut tags: Vec<serde_json::Value> = tags.into_iter().map(|(_, tag)| tag).collect();
    tags.sort_by_key(|t| t["name"].as_str().map(str::to_owned));
    serde_json::Value::Array(tags)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CloseItem, CloseTarget, Game, State};

    /// The map records that a launch admits, read from the checkout.
    fn labels() -> Vec<LabelSpec> {
        #[derive(serde::Deserialize)]
        struct Labels {
            labels: Vec<LabelSpec>,
        }
        let bytes = include_bytes!("../../art/atlas/terrain-labels.json");
        serde_json::from_slice::<Labels>(bytes).unwrap().labels
    }
    const HIGHLIGHTS: &[u8] = include_bytes!("../../art/atlas/highlights.json");

    /// The owner's display and its opening camera, as the seat reports `table.camera`
    /// there. The table fits that camera to the island box of its layout and to the map's
    /// meshes: read it again when either changes.
    const DISPLAY: Vec2 = Vec2::new(3840., 2160.);
    const ISLAND: [f32; 4] = [620., 470., 2850., 1574.];
    fn opening() -> Framing {
        Framing::new(Vec3::new(2.243_048_4, 0., 0.799_357_4), 29.781_81)
    }

    /// The three Economic Centers' boards on that display, as captured there.
    const BOARDS: [(&str, [f32; 4]); 3] = [
        ("ec-pinar-la-habana", [827., 375., 1006., 492.]),
        ("ec-las-villas-camaguey", [1467., 1172., 1667., 1336.]),
        ("ec-oriente-sierra", [2467., 643., 2650., 773.]),
    ];

    /// `casinos` open Casinos and the Cash of each holder of each face, as the rules
    /// list a space's items.
    fn tags(space: &str, casinos: u8, underground: &[u8], active: &[u8]) -> Vec<CloseTag> {
        let casinos = (1..=casinos).map(|n| (CloseTarget::Casino, n));
        let cash = [(State::Underground, underground), (State::Active, active)]
            .into_iter()
            .flat_map(|(state, holders)| (1..).zip(holders).map(move |(n, cash)| (state, n, *cash)))
            .flat_map(|(state, holder, cash)| {
                (1..=cash).map(move |n| (CloseTarget::Cash { state, holder }, n))
            });
        casinos
            .chain(cash)
            .map(|(target, n)| {
                let space = space.to_owned();
                let item = CloseItem { space, target, n };
                CloseTag {
                    action: item.action(),
                    item,
                    selected: false,
                }
            })
            .collect()
    }

    /// Every way to share `cash` among holders of one face, the largest share first.
    fn shares(cash: u8, most: u8) -> Vec<Vec<u8>> {
        if cash == 0 {
            return vec![vec![]];
        }
        (1..=cash.min(most))
            .flat_map(|first| {
                shares(cash - first, first)
                    .into_iter()
                    .map(move |mut rest| {
                        rest.insert(0, first);
                        rest
                    })
            })
            .collect()
    }

    /// Every board that the rules allow in one space, with the Cash that it holds and its
    /// tags: at most 2 Casinos, a third in Havana by the Sinatra Event, and none in an
    /// Economic Center (R 1.4.2), and the 4 Cash of the game (R 4.5.2).
    fn boards(space: &Space) -> Vec<(u8, Space, Vec<CloseTag>)> {
        let most = match space.terrain {
            Terrain::EconomicCenter => 0,
            _ if space.id == "havana" => 3,
            _ => 2,
        };
        let shared = (0..=4).flat_map(|cash| (0..=cash).map(move |hidden| (cash, hidden)));
        let mut boards = vec![];
        for (cash, hidden) in shared {
            for hidden in shares(hidden, 4) {
                let shown = cash - hidden.iter().sum::<u8>();
                for active in shares(shown, 4) {
                    let mut space = space.clone();
                    let holders = [(State::Underground, &hidden), (State::Active, &active)];
                    space.cash = holders
                        .into_iter()
                        .flat_map(|(state, held)| held.iter().map(move |&cash| (state, cash)))
                        .map(|(state, cash)| crate::CashHolder {
                            faction: Faction::Syndicate,
                            kind: crate::Kind::Guerrilla,
                            state,
                            cash,
                        })
                        .collect();
                    for casinos in 0..=most {
                        let tags = tags(&space.id, casinos, &hidden, &active);
                        if !tags.is_empty() {
                            boards.push((cash, space.clone(), tags));
                        }
                    }
                }
            }
        }
        boards
    }

    /// The panels over the map on that display. The decision panel grows
    /// with its rows, so its area here reaches the window's foot.
    fn panels() -> Vec<(String, Rect)> {
        let layout = areas::Layout::read(include_bytes!(
            "../../art/atlas/atlas-main-view.layout.json"
        ))
        .unwrap();
        let window = Window {
            resolution: (DISPLAY.x as u32, DISPLAY.y as u32).into(),
            ..default()
        };
        let island = layout.island(&window);
        assert_eq!(
            [island.min.x, island.min.y, island.max.x, island.max.y],
            ISLAND,
            "the island box moved: read the opening camera from the seat again"
        );
        let panels = layout.areas(&window).map(|(name, mut area)| {
            if name == "decision" {
                area.max.y = DISPLAY.y;
            }
            (name.to_owned(), area)
        });
        panels.collect()
    }

    /// The top left corner of `space`'s tray, `width` wide, at the opening camera.
    fn corner(labels: &[LabelSpec], space: &Space, width: f32) -> Vec2 {
        let at = anchor(labels, HIGHLIGHTS, space).unwrap();
        areas::project(at, opening(), DISPLAY).unwrap() + offset(&space.id, width)
    }

    /// Each button says in words what no other in its space does, and at the opening
    /// camera its words stand in the window, clear of every panel.
    #[test]
    fn every_button_says_what_it_takes_clear_of_the_panels() {
        let panels = panels();
        let labels = labels();
        for space in &Game::opening().spaces {
            for (_, space, tags) in boards(space) {
                let tray = Tray::new(&space, &tags);
                let corner = corner(&labels, &space, tray.width);
                let mut said = std::collections::BTreeSet::new();
                for (tag, button) in tags.iter().zip(&tray.buttons) {
                    let words = tag.item.tag_words(&space);
                    let [x, y, w, h] = words_place(&space.id, tray.width, *button, &words);
                    let [x, y] = [corner.x + x, corner.y + y];
                    let place = Rect::new(x, y, x + w, y + h);
                    assert!(
                        place.min.cmpge(Vec2::ZERO).all() && place.max.cmple(DISPLAY).all(),
                        "{words} in {} leaves the window: {place:?}",
                        space.name
                    );
                    for (name, area) in &panels {
                        assert!(
                            area.intersect(place).is_empty(),
                            "{words} in {} covers the {name} area: {place:?}",
                            space.name
                        );
                    }
                    assert!(said.insert(words), "{said:?} in {}", space.name);
                }
            }
        }
    }

    /// #825: at the opening camera each tray stands wholly in the window and clear of
    /// every panel and board, and any two that the rules allow together stand clear of
    /// each other. So every board's trays do.
    #[test]
    fn every_tray_stands_clear_at_the_opening_camera() {
        let mut fixed = panels();
        for (id, [x, y, right, foot]) in BOARDS {
            let [bx, bz] = offshore::board(id).unwrap();
            let middle = areas::project(map::at(bx, bz, 0.), opening(), DISPLAY).unwrap();
            let board = Rect::new(x, y, right, foot);
            assert!(
                board.center().distance(middle) < 15.,
                "{id}'s board stands at {middle}: capture it again"
            );
            fixed.push((format!("{id}'s board"), board));
        }
        let labels = labels();
        let game = Game::opening();
        let placed: Vec<(&Space, Vec<(u8, Rect)>)> = game
            .spaces
            .iter()
            .map(|space| {
                let trays = boards(space).into_iter().map(|(cash, space, tags)| {
                    let width = Tray::new(&space, &tags).width;
                    let corner = corner(&labels, &space, width);
                    (
                        cash,
                        Rect::from_corners(corner, corner + Vec2::new(width, fig::HEIGHT)),
                    )
                });
                (space, trays.collect())
            })
            .collect();
        assert_eq!(placed.len(), 13);
        let screen = Rect::from_corners(Vec2::ZERO, DISPLAY);
        let clear = |a: &Rect, b: &Rect| a.intersect(*b).is_empty();
        let mut faults = vec![];
        for (i, (space, trays)) in placed.iter().enumerate() {
            for (_, tray) in trays {
                if !(screen.contains(tray.min) && screen.contains(tray.max)) {
                    faults.push(format!("{}'s tray leaves the window: {tray:?}", space.name));
                }
                for (name, area) in &fixed {
                    if !clear(tray, area) {
                        faults.push(format!("{}'s tray covers {name}: {tray:?}", space.name));
                    }
                }
            }
            for (other, others) in &placed[i + 1..] {
                // One fault for each pair of spaces, with how many boards have it.
                let mut meet = trays.iter().flat_map(|(cash, tray)| {
                    let together = others.iter().filter(move |(more, _)| cash + more <= 4);
                    together
                        .filter(|(_, beside)| !clear(tray, beside))
                        .map(move |(_, beside)| (tray, beside))
                });
                if let Some((tray, beside)) = meet.next() {
                    faults.push(format!(
                        "{} and {} meet: {tray:?}, {beside:?}, and in {} more",
                        space.name,
                        other.name,
                        meet.count()
                    ));
                }
            }
        }
        faults.dedup_by_key(|fault| fault.split(':').next().map(str::to_owned));
        assert!(faults.is_empty(), "\n{}", faults.join("\n"));
    }
}
