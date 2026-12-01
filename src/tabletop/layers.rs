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

/// A mark of a tag drawn outside its layer on purpose, beneath it: the victory tag's
/// hover cue, the status tag's leader and anchor, the eligibility tag's leader and the
/// briefing's active-row outline. `table.layers` does not count it.
#[derive(Component)]
pub(super) struct Beneath;

/// `entity` and its ancestors, nearest first.
fn lineage(world: &World, entity: Entity) -> impl Iterator<Item = Entity> + '_ {
    std::iter::successors(Some(entity), |e| {
        world.get::<ChildOf>(*e).map(ChildOf::parent)
    })
}

/// The stack root `entity` is drawn in: itself or its nearest ancestor with a
/// `GlobalZIndex`, or its topmost ancestor.
fn stack_root(world: &World, entity: Entity) -> Entity {
    let mut topmost = entity;
    for e in lineage(world, entity) {
        if world.get::<GlobalZIndex>(e).is_some() {
            return e;
        }
        topmost = e;
    }
    topmost
}

/// Whether `entity` or one of its ancestors carries `M`.
fn within<M: Component>(world: &World, entity: Entity) -> bool {
    lineage(world, entity).any(|e| world.get::<M>(e).is_some())
}

/// An open surface's layers: the `GlobalZIndex` of each stack root its drawn parts are
/// in, plate (the node holding its `Shown`) first. Its parts are every UI node that
/// carries `M` or lies under one, such as its plates, rules, pictures, tabs, pin and
/// text lines, except the marks [`Beneath`] it. One entry means one layer. None while
/// the surface is closed.
fn surface<M: Component, S: Component>(world: &mut World, name: &str) -> Option<Value> {
    let plates: Vec<Entity> = world
        .query_filtered::<Entity, With<S>>()
        .iter(world)
        .collect();
    if plates.is_empty() {
        return None;
    }
    let parts: Vec<Entity> = world
        .query_filtered::<Entity, With<Node>>()
        .iter(world)
        .filter(|e| within::<M>(world, *e) && !within::<Beneath>(world, *e))
        .collect();
    let texts = parts
        .iter()
        .filter(|e| world.get::<Text>(**e).is_some())
        .count();
    let mut roots: Vec<Entity> = vec![];
    for entity in plates.iter().chain(&parts) {
        let root = stack_root(world, *entity);
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    let layers: Vec<i32> = roots
        .iter()
        .map(|r| world.get::<GlobalZIndex>(*r).map_or(0, |z| z.0))
        .collect();
    Some(json!({"surface": name, "layers": layers, "texts": texts}))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component)]
    struct Tag;
    #[derive(Component)]
    struct Shown;

    fn layers(world: &mut World) -> Value {
        surface::<Tag, Shown>(world, "tag").unwrap()["layers"].clone()
    }

    /// #354 review: every drawn part of a tag counts, not only its plate and text.
    /// A rule left as a root of its own is a second layer; a mark beneath is not.
    #[test]
    fn every_part_of_a_tag_counts_toward_its_layers() {
        let mut world = World::new();
        let layer = world.spawn((Tag, Node::default(), GlobalZIndex(9))).id();
        world.spawn((Shown, Node::default(), ZIndex(7), ChildOf(layer)));
        world.spawn((Text::new("Government"), ZIndex(9), ChildOf(layer)));
        world.spawn((Tag, Node::default(), GlobalZIndex(1), Beneath));
        assert_eq!(layers(&mut world), json!([9]));
        world.spawn((Tag, Node::default(), GlobalZIndex(8)));
        assert_eq!(layers(&mut world), json!([9, 8]));
    }
}
