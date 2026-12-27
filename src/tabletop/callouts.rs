//! Map callouts: ruled boxes of words that stand at a space's Atlas label.
//!
//! - **The Twelve** (design A, #303): while 26July chooses a space for the shaded
//!   Event, each space tied for the most Guerrillas carries "<space>   ·   <count>" above
//!   its label, the one whose popover is open in the selected (ink) style, as frame
//!   "Map A" draws them (`art/atlas/the-twelve/`).
//! - **Profit's reasons** (B+, #346): on Profit's Place side, each other open-Casino
//!   space carries, below its label, why Profit cannot place Cash there ("Pinar del Río:
//!   no Guerrilla or cube").
//!
//! The shared `LabelAnchor` keeps each over its space as the camera moves. Where on the
//! screen they fall follows the table's camera: the frames' map crops are placement
//! context only. The anchor centres a node by its measured width, and each callout holds
//! the table unsettled until that width is unchanged over a layout ([`Measured`]).
use super::palette::{INK, PAPER};
use super::*;
use bevy::ui::LayoutConfig;
use highlights::Targeting;

/// Frame "Map A"'s callout, in its 1920 × 1080 units: 37 high, a one-unit rule, the
/// words 10 in from the left and 6 down, Lato Bold 18. The export sizes each box by
/// hand; Havana's, the selected one in the worked position, ends 20.5 units after
/// its words, and every callout takes that.
const HEIGHT: f32 = 37.;
const RULE: f32 = 1.;
const INSET: f32 = 10.;
const END: f32 = 20.5;
const DOWN: f32 = 6.;
const FONT: f32 = 18.;
/// The gap between a callout and its space's label.
const GAP: f32 = 6.;

/// Which callouts a callout belongs to: how it is sized and where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    /// A tie of The Twelve: Map A's size, above its space's label.
    Twelve,
    /// A Profit reason: smaller, below its space's near edge.
    ProfitReason,
}

impl Style {
    /// Its size against Map A's callout: frame "B+ Profit mode merged" sets its
    /// reasons at about 28 px type at 4K against 36.
    pub(super) fn scale(self) -> f32 {
        match self {
            Self::Twelve => 1.,
            Self::ProfitReason => PROFIT_SCALE,
        }
    }

    /// Where on its space it stands: the middle of the label's far edge, on the space's
    /// top, for The Twelve; below the space's near edge, under its label, clear of the
    /// space and its neighbours' labels, for a Profit reason.
    pub(super) fn anchor(self, art: &Art, space: &crate::Space) -> Option<Vec3> {
        let near = || {
            let highlights = &art.verified.files["highlights.json"];
            Some(highlights::edges(highlights, &space.id)?[1])
        };
        let edge = match self {
            Self::Twelve => None,
            Self::ProfitReason => near(),
        };
        at_label(&art.labels, space, edge)
    }

    /// Its lift and its gap from the anchor: The Twelve's stands above it, a Profit
    /// reason below.
    fn lift(self) -> (Val, f32) {
        match self {
            Self::Twelve => (percent(-100.), -GAP),
            Self::ProfitReason => (percent(0.), GAP),
        }
    }
}

/// The middle of `space`'s label on the space's top, moved to `edge` (Atlas units from the
/// map's far side), or to the label's own far edge.
pub(super) fn at_label(
    labels: &[LabelSpec],
    space: &crate::Space,
    edge: Option<f32>,
) -> Option<Vec3> {
    let label = labels.iter().find(|l| l.space == space.id)?;
    let [x, z, w, _] = map::label_bounds(label);
    let height = map::top(space.terrain) + 0.004;
    Some(map::at(x + w / 2., edge.unwrap_or(z), height))
}

/// A Profit reason's size against The Twelve's.
const PROFIT_SCALE: f32 = 14. / 18.;

/// A drawn callout, as the seat reports it (`table.twelve_callouts`,
/// `table.profit_callouts`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shown {
    pub space: String,
    pub text: String,
    /// Whether its space's popover is open.
    pub selected: bool,
    pub style: Style,
}

#[derive(Component)]
pub(super) struct Callout(Shown);

/// A node centred on its anchor by its measured width: the width the last layout gave
/// it, and whether that layout left it unchanged. Its layout is unrounded, so moving it to
/// centre it cannot change its width by rounding its edges differently (#409, #817).
#[derive(Component, Default)]
#[require(LayoutConfig { use_rounding: false })]
pub(super) struct Measured {
    width: f32,
    steady: bool,
}

/// After each layout, whether every centred node kept its width: one that did not is
/// placed again by its anchor in the next frame.
pub(super) fn measure(mut nodes: Query<(&mut Measured, &ComputedNode)>) {
    for (mut measured, computed) in &mut nodes {
        let width = computed.size().x;
        measured.steady = width == measured.width;
        measured.width = width;
    }
}

/// Whether a callout has still to stand where its measured width puts it.
pub(super) fn unsettled(world: &mut World) -> Option<String> {
    world
        .query::<&Measured>()
        .iter(world)
        .any(|measured| !measured.steady)
        .then(|| "map callout placement".into())
}

/// The refused-space callouts drawn for shaded Fangio or Profit's Place side.
fn refused_callouts(view: &Observation, refused: &[crate::SpaceReason]) -> Vec<Shown> {
    refused
        .iter()
        .filter_map(|refused| {
            let space = view.spaces.iter().find(|s| s.id == refused.space)?;
            let mut reason = refused.reason.clone();
            if let Some(first) = reason.get(..1) {
                let lower = first.to_lowercase();
                reason.replace_range(..1, &lower);
            }
            Some(Shown {
                space: refused.space.clone(),
                text: format!("{}: {reason}", space.name),
                selected: false,
                style: Style::ProfitReason,
            })
        })
        .collect()
}

/// The callouts the table shows now: one per target while The Twelve awaits its space,
/// one per refused Casino space while shaded Fangio or Profit's Place side is open,
/// none in removal mode or once the Event is resolved.
fn wanted(targeting: &Targeting, pinned: Option<&str>) -> Vec<Shown> {
    let Some(view) = &targeting.view else {
        return vec![];
    };
    if targeting.targets.is_none() || targeting.removal.is_some() {
        return vec![];
    }
    if let Some(fangio) = view.fangio_shaded.as_ref().filter(|event| event.open) {
        return refused_callouts(view, &fangio.refused);
    }
    if let Some(profit) = view.profit.as_ref().filter(|profit| profit.mode) {
        if profit.side == Some(crate::ProfitSide::Close) {
            return vec![];
        }
        return refused_callouts(view, &profit.refused);
    }
    let Some(event) = &view.the_twelve else {
        return vec![];
    };
    event
        .targets
        .iter()
        .filter_map(|target| {
            let space = view.spaces.iter().find(|s| s.id == target.space)?;
            Some(Shown {
                space: target.space.clone(),
                text: format!("{}   ·   {}", space.name, target.guerrillas),
                selected: pinned == Some(target.space.as_str()),
                style: Style::Twelve,
            })
        })
        .collect()
}

pub(super) fn draw(
    mut commands: Commands,
    art: Res<Art>,
    targeting: Res<Targeting>,
    popover: Res<popover::Popover>,
    window: Single<&Window, With<PrimaryWindow>>,
    drawn: Query<Entity, With<Callout>>,
    mut previous: Local<Option<(Vec<Shown>, f32)>>,
) {
    let shown = wanted(&targeting, popover.pinned_space());
    // The Twelve's frame unit, as its popover takes it.
    let s = (window.width() / 1920.).min(window.height() / 1080.);
    if previous
        .as_ref()
        .is_some_and(|(was, at)| *was == shown && *at == s)
    {
        return;
    }
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    let Some(view) = &targeting.view else {
        *previous = Some((shown, s));
        return;
    };
    let frame = s;
    for callout in &shown {
        let s = s * callout.style.scale();
        let Some(at) = view
            .spaces
            .iter()
            .find(|space| space.id == callout.space)
            .and_then(|space| callout.style.anchor(&art, space))
        else {
            continue;
        };
        let (lift, gap) = callout.style.lift();
        let (node, border, fill) = ruled_box(s, END, callout.selected);
        commands
            .spawn((
                Callout(callout.clone()),
                Measured::default(),
                InScene,
                LabelAnchor::point(at).within_viewport(),
                Node {
                    position_type: PositionType::Absolute,
                    margin: UiRect::top(px(gap * s)),
                    ..node
                },
                border,
                fill,
                UiTransform::from_xy(px(0.), lift),
                GlobalZIndex(-1),
                Pickable::IGNORE,
            ))
            .with_children(|children| {
                children.spawn(ruled_words(&art, &callout.text, s, callout.selected));
            });
    }
    *previous = Some((shown, frame));
}

/// A callout's ruled box at scale `s`, with `end` points of
/// padding after the words: its node, its rule and its fill, inked when `selected`.
fn ruled_box(s: f32, end: f32, selected: bool) -> (Node, BorderColor, BackgroundColor) {
    let node = Node {
        height: px(HEIGHT * s),
        border: UiRect::all(px(RULE * s)),
        padding: UiRect {
            left: px((INSET - RULE) * s),
            right: px((end - RULE) * s),
            top: px((DOWN - RULE) * s),
            bottom: px(0.),
        },
        ..default()
    };
    let fill = if selected { INK } else { PAPER };
    (node, BorderColor::all(INK), BackgroundColor(fill))
}

/// The words in a [`ruled_box`]: bold, one line, paper on ink when `selected`.
fn ruled_words(art: &Art, text: &str, s: f32, selected: bool) -> impl Bundle {
    (
        Text::new(text),
        TextLayout::no_wrap(),
        TextFont {
            font: art.bold.clone().into(),
            font_size: FontSize::Px(FONT * s),
            ..default()
        },
        TextColor(if selected { PAPER } else { INK }),
        Pickable::IGNORE,
    )
}

/// The drawn callouts of one style and their bounds in logical window pixels, for the
/// seat.
pub(super) fn observe(world: &mut World, style: Style) -> serde_json::Value {
    let mut callouts = world
        .query::<(&Callout, &ComputedNode, &UiGlobalTransform, &Visibility)>()
        .iter(world)
        .filter(|(callout, ..)| callout.0.style == style)
        .map(|(callout, node, at, visibility)| {
            serde_json::json!({
                "space": callout.0.space,
                "text": callout.0.text,
                "selected": callout.0.selected,
                "visible": *visibility != Visibility::Hidden,
                "bounds": seat::logical_bounds(node, at),
            })
        })
        .collect::<Vec<_>>();
    callouts.sort_by_key(|c| c["space"].as_str().map(str::to_owned));
    serde_json::Value::Array(callouts)
}
