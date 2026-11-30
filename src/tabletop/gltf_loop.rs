//! An authored glTF loop shown by many models at once: the Terror bell and the
//! Cash wad (#345). Every model plays the loop as one node of one animation graph; its
//! glTF player stays paused and is seeked each frame to (clock + phase × length)
//! modulo the clip's length. A respawned model therefore keeps its place in the loop,
//! and the development seat's manual clock drives it exactly as desktop time does.
use super::*;
use std::marker::PhantomData;

/// A model that shows an authored loop beneath it.
pub(super) trait Looped: Component {
    /// Marks the model's glTF player once it plays the loop.
    type Player: Component;
    /// The model's fixed place in the loop, as a fraction.
    fn phase(&self) -> f64;
    /// The marker for its player, from the model and the space its entity targets;
    /// none leaves the model unplayed.
    fn player(&self, space: Option<&status::SpaceTarget>) -> Option<Self::Player>;
}

/// The loop that every `T` plays, as one graph node.
#[derive(Resource)]
pub(super) struct GltfLoop<T> {
    pub(super) clip: Handle<AnimationClip>,
    graph: Handle<AnimationGraph>,
    pub(super) node: AnimationNodeIndex,
    owner: PhantomData<fn() -> T>,
}

impl<T> GltfLoop<T> {
    /// Loads `file`'s first scene and its loop, the first animation, and adds the
    /// loop's graph.
    pub(super) fn load(app: &mut App, file: &str) -> (Handle<WorldAsset>, Self) {
        let server = app.world().resource::<AssetServer>();
        let scene = model_part(server, format!("{file}#Scene0"));
        let clip = model_part(server, format!("{file}#Animation0"));
        let (graph, node) = AnimationGraph::from_clip(clip.clone());
        let graph = app
            .world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .add(graph);
        let looped = Self {
            clip,
            graph,
            node,
            owner: PhantomData,
        };
        (scene, looped)
    }
}

/// Binds each `T`'s glTF player to the loop and poses it from the shared clock.
pub(super) fn play<T: Looped>(
    mut commands: Commands,
    time: Res<Time>,
    looped: Res<GltfLoop<T>>,
    clips: Res<Assets<AnimationClip>>,
    models: Query<(&T, Option<&status::SpaceTarget>)>,
    parents: Query<&ChildOf>,
    mut players: Query<(Entity, &mut AnimationPlayer, Has<T::Player>)>,
) {
    let Some(length) = clips.get(&looped.clip).map(AnimationClip::duration) else {
        return;
    };
    for (entity, mut player, bound) in &mut players {
        let Some((model, space)) = parents
            .iter_ancestors(entity)
            .find_map(|ancestor| models.get(ancestor).ok())
        else {
            continue;
        };
        if !bound {
            let Some(marker) = model.player(space) else {
                continue;
            };
            commands
                .entity(entity)
                .insert((AnimationGraphHandle(looped.graph.clone()), marker));
            player.play(looped.node).pause();
        }
        let seek = (time.elapsed_secs_f64() + model.phase() * f64::from(length))
            .rem_euclid(f64::from(length));
        if let Some(active) = player.animation_mut(looped.node) {
            active.set_seek_time(seek as f32);
        }
    }
}
