//! Design A's map callouts for The Twelve (#303): while 26July chooses a space for the
//! shaded Event, each space tied for the most Guerrillas carries "<space>   ·   <count>"
//! above its Atlas label, the one whose popover is open in the selected (ink) style, as
//! frame "Map A" draws them (`art/atlas/the-twelve/`). The shared `LabelAnchor` keeps
//! each over its space as the camera moves. Where on the screen they fall follows the
//! table's camera: Map A's map crop is placement context only.
//!
//! Profit mode (B+, #346) uses the same callout to name, beside each open-Casino
//! space, why Profit cannot place Cash there ("Pinar del Río: no Guerrilla or cube").
use super::palette::{INK, PAPER};
use super::*;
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
/// A Profit reason callout's size against The Twelve's.
const PROFIT_SCALE: f32 = 14. / 18.;

/// A drawn callout, as the seat reports it (`table.twelve_callouts`).
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub(super) struct Shown {
    pub space: String,
    pub text: String,
    /// Whether its space's popover is open.
    pub selected: bool,
    /// A Profit mode reason, rather than a tie of The Twelve.
    #[serde(skip)]
    pub profit: bool,
}

#[derive(Component)]
pub(super) struct Callout(Shown);

/// The callouts the table shows now: one per target while the Event awaits its space,
/// none in removal mode or once it is resolved.
fn wanted(targeting: &Targeting, pinned: Option<&str>) -> Vec<Shown> {
    let Some(view) = &targeting.view else {
        return vec![];
    };
    if targeting.targets.is_none() || targeting.removal.is_some() {
        return vec![];
    }
    if let Some(profit) = view.profit.as_ref().filter(|profit| profit.mode) {
        return profit
            .refused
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
                    profit: true,
                })
            })
            .collect();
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
                profit: false,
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
        // Frame "B+ Profit mode merged" sets its reasons smaller than Map A's
        // callouts: about 28 px type at 4K against 36.
        let s = if callout.profit { s * PROFIT_SCALE } else { s };
        let (Some(label), Some(space)) = (
            art.labels.iter().find(|l| l.space == callout.space),
            view.spaces.iter().find(|s| s.id == callout.space),
        ) else {
            continue;
        };
        // The middle of the label's far edge, on the space's top; a Profit reason
        // stands below the space's near edge instead, under its label, as frame
        // "B+ Profit mode merged" draws it, clear of the space and its neighbours'
        // labels.
        let [x, z, w, _] = map::label_bounds(label);
        let edge = if callout.profit {
            highlights::near_edge(&art, &callout.space).unwrap_or(z)
        } else {
            z
        };
        let at = map::at(x + w / 2., edge, map::top(space.terrain) + 0.004);
        let (lift, gap) = if callout.profit {
            (percent(0.), GAP)
        } else {
            (percent(-100.), -GAP)
        };
        let (fill, words) = if callout.selected {
            (INK, PAPER)
        } else {
            (PAPER, INK)
        };
        commands
            .spawn((
                Callout(callout.clone()),
                InScene,
                LabelAnchor::point(at).within_viewport(),
                Node {
                    position_type: PositionType::Absolute,
                    height: px(HEIGHT * s),
                    border: UiRect::all(px(RULE * s)),
                    padding: UiRect {
                        left: px((INSET - RULE) * s),
                        right: px((END - RULE) * s),
                        top: px((DOWN - RULE) * s),
                        bottom: px(0.),
                    },
                    margin: UiRect::top(px(gap * s)),
                    ..default()
                },
                BorderColor::all(INK),
                BackgroundColor(fill),
                // The Twelve's callout stands above its anchor, Profit's below.
                UiTransform::from_xy(px(0.), lift),
                GlobalZIndex(-1),
                Pickable::IGNORE,
            ))
            .with_children(|children| {
                children.spawn((
                    Text::new(callout.text.clone()),
                    TextLayout::no_wrap(),
                    TextFont {
                        font: art.bold.clone().into(),
                        font_size: FontSize::Px(FONT * s),
                        ..default()
                    },
                    TextColor(words),
                    Pickable::IGNORE,
                ));
            });
    }
    *previous = Some((shown, frame));
}

/// The drawn callouts of The Twelve, or of Profit mode when `profit`, and their
/// bounds in logical window pixels, for the seat.
pub(super) fn observe(world: &mut World, profit: bool) -> serde_json::Value {
    let mut callouts = world
        .query::<(&Callout, &ComputedNode, &UiGlobalTransform, &Visibility)>()
        .iter(world)
        .filter(|(callout, ..)| callout.0.profit == profit)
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
