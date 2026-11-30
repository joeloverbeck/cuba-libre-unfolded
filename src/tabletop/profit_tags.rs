//! Profit's +3 tags (B+, #347): on Profit's Close side, each open Casino and each
//! Syndicate Cash on the map carries a +3 tag that adds it to Profit's selection or
//! drops it (frame "B+ Profit mode merged", its close-mode inset). A space's tags stand
//! in one row below its label, where the Place side's reasons stand, in the callouts'
//! ruled style; a selected tag is inked. A click, or Enter on a focused tag, submits the
//! tag's toggle as the panel's commit does. The tags only show the authority's
//! `ProfitView.tags`: the rules decide what each one takes.
use super::callouts::{DOWN, FONT, GAP, HEIGHT, INSET, Measured, PROFIT_SCALE, RULE};
use super::palette::{INK, PAPER};
use super::*;
use crate::{CloseTag, CloseTarget, Observation};
use highlights::Targeting;

/// The gap between two tags of one space, in The Twelve's frame units.
const BETWEEN: f32 = 6.;

/// A drawn tag: the toggle it submits, as the seat names it.
#[derive(Component)]
pub(super) struct Tag {
    name: String,
    space: String,
    text: String,
    selected: bool,
}

/// A space's row of tags.
#[derive(Component)]
pub(super) struct Row;

/// The seat name of a tag's control.
pub(super) fn name(tag: &CloseTag) -> String {
    format!("profit-tag:{}", tag.action)
}

/// What a tag reads: its space, as a tag below one city can stand over a
/// neighbour's label, and what it takes: "Havana · Casino +3", "Havana · Cash +3".
fn text(view: &Observation, tag: &CloseTag) -> String {
    let space = view
        .spaces
        .iter()
        .find(|space| space.id == tag.item.space)
        .map_or(tag.item.space.as_str(), |space| space.name.as_str());
    match tag.item.target {
        CloseTarget::Casino => format!("{space} · Casino +3"),
        CloseTarget::Cash { .. } => format!("{space} · Cash +3"),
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
    drawn: Query<Entity, With<Row>>,
    mut previous: Local<Option<(Vec<CloseTag>, u64, f32)>>,
) {
    let Some(view) = &targeting.view else {
        return;
    };
    let tags = wanted(view).to_vec();
    let s = (window.width() / 1920.).min(window.height() / 1080.) * PROFIT_SCALE;
    let now = (tags, view.revision, s);
    if previous.as_ref() == Some(&now) {
        return;
    }
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    let (tags, ..) = &now;
    let mut spaces: Vec<&str> = tags.iter().map(|tag| tag.item.space.as_str()).collect();
    spaces.dedup();
    for id in spaces {
        let Some(at) = view
            .spaces
            .iter()
            .find(|space| space.id == id)
            .and_then(|space| super::callouts::profit_anchor(&art, space))
        else {
            continue;
        };
        let row = commands
            .spawn((
                Row,
                Measured::default(),
                InScene,
                LabelAnchor::point(at).within_viewport(),
                Node {
                    position_type: PositionType::Absolute,
                    flex_direction: FlexDirection::Row,
                    column_gap: px(BETWEEN * s),
                    margin: UiRect::top(px(GAP * s)),
                    ..default()
                },
                GlobalZIndex(-1),
                Pickable::IGNORE,
            ))
            .id();
        for tag in tags.iter().filter(|tag| tag.item.space == id) {
            let Some(action) = submission(view, tag) else {
                continue;
            };
            let (fill, words) = if tag.selected {
                (INK, PAPER)
            } else {
                (PAPER, INK)
            };
            commands
                .spawn((
                    Tag {
                        name: name(tag),
                        space: id.to_owned(),
                        text: text(view, tag),
                        selected: tag.selected,
                    },
                    Control {
                        name: name(tag),
                        choice: false,
                        action,
                    },
                    Node {
                        height: px(HEIGHT * s),
                        border: UiRect::all(px(RULE * s)),
                        padding: UiRect {
                            left: px((INSET - RULE) * s),
                            right: px((INSET - RULE) * s),
                            top: px((DOWN - RULE) * s),
                            bottom: px(0.),
                        },
                        ..default()
                    },
                    BorderColor::all(INK),
                    BackgroundColor(fill),
                    ChildOf(row),
                ))
                .observe(click)
                .with_children(|children| {
                    children.spawn((
                        Text::new(text(view, tag)),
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
    }
    *previous = Some(now);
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
    // A row's anchor hides it, with its tags, when its space leaves the view.
    for (row, tag) in &mut tags {
        let shown = world
            .get::<Visibility>(*row)
            .is_none_or(|v| *v != Visibility::Hidden);
        tag["visible"] = serde_json::Value::Bool(shown);
    }
    let mut tags: Vec<serde_json::Value> = tags.into_iter().map(|(_, tag)| tag).collect();
    tags.sort_by_key(|t| t["name"].as_str().map(str::to_owned));
    serde_json::Value::Array(tags)
}
