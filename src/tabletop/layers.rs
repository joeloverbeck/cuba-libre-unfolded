//! One global layer per hover tag and popover (#354).
//!
//! Bevy orders the UI by stack roots: each node with a `GlobalZIndex` starts one, and a
//! root's descendants are drawn together, in their `ZIndex` order. A tag drawn as
//! several roots (a plate on 7, its text on 9) lets any other root between those
//! values, such as a space popover on 8, draw between its plate and its text. So each
//! hover tag draws its plate and text as children of one [`layer`], and the seat
//! reports the layers each open tag and popover is drawn on (`table.layers`).

use super::{UiRoot, cards, choice, eligibility, pile_tags, popover, status, top, victory};
use bevy::prelude::*;
use serde_json::{Value, json};

/// A window-sized root that draws nothing and takes no pointer, whose `GlobalZIndex`
/// places a whole tag. Its parts keep their window positions as its children.
pub(super) fn layer(commands: &mut Commands, z: i32, marker: impl Bundle) -> Entity {
    commands
        .spawn((
            marker,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.),
                top: px(0.),
                width: percent(100.),
                height: percent(100.),
                ..default()
            },
            GlobalZIndex(z),
            Pickable::IGNORE,
        ))
        .id()
}

/// Moves a part drawn as a root of its own (`text`, `picture`) onto `layer`, where
/// `order` places it among the layer's parts as its own global z did.
pub(super) fn onto(commands: &mut Commands, layer: Entity, part: Entity, order: i32) {
    commands
        .entity(part)
        .remove::<(UiRoot, GlobalZIndex)>()
        .insert((ChildOf(layer), ZIndex(order)));
}

/// The stack root `entity` is drawn in: itself or its nearest ancestor with a
/// `GlobalZIndex`, or its topmost ancestor.
fn stack_root(world: &World, mut entity: Entity) -> Entity {
    loop {
        if world.get::<GlobalZIndex>(entity).is_some() {
            return entity;
        }
        match world.get::<ChildOf>(entity) {
            Some(parent) => entity = parent.parent(),
            None => return entity,
        }
    }
}

/// Whether `entity` or one of its ancestors carries `M`.
fn within<M: Component>(world: &World, mut entity: Entity) -> bool {
    loop {
        if world.get::<M>(entity).is_some() {
            return true;
        }
        match world.get::<ChildOf>(entity) {
            Some(parent) => entity = parent.parent(),
            None => return false,
        }
    }
}

/// An open surface's layers: the `GlobalZIndex` of each stack root its plate (the
/// node holding its `Shown`) and its text lines are drawn in, plate first. One entry
/// means one layer. None while the surface is closed.
fn surface<M: Component, S: Component>(world: &mut World, name: &str) -> Option<Value> {
    let plates: Vec<Entity> = world
        .query_filtered::<Entity, With<S>>()
        .iter(world)
        .collect();
    if plates.is_empty() {
        return None;
    }
    let texts: Vec<Entity> = world
        .query_filtered::<Entity, With<Text>>()
        .iter(world)
        .filter(|e| within::<M>(world, *e))
        .collect();
    let mut roots: Vec<Entity> = vec![];
    for entity in plates.iter().chain(&texts) {
        let root = stack_root(world, *entity);
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    let layers: Vec<i32> = roots
        .iter()
        .map(|r| world.get::<GlobalZIndex>(*r).map_or(0, |z| z.0))
        .collect();
    Some(json!({"surface": name, "layers": layers, "texts": texts.len()}))
}

/// `table.layers`: each open hover tag's and popover's layers.
pub(super) fn observe(world: &mut World) -> Value {
    [
        surface::<victory::Tag, victory::Shown>(world, "victory"),
        surface::<top::Tag, top::Shown>(world, "top"),
        surface::<status::Tag, status::Shown>(world, "status"),
        surface::<eligibility::Tag, eligibility::Shown>(world, "eligibility"),
        surface::<cards::Tag, cards::Shown>(world, "card"),
        surface::<pile_tags::Tag, pile_tags::Shown>(world, "pile"),
        surface::<choice::Tag, choice::Shown>(world, "briefing"),
        surface::<popover::Root, popover::Shown>(world, "popover"),
    ]
    .into_iter()
    .flatten()
    .collect()
}
