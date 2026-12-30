//! An authored glTF loop shown by many models at once: the Terror bell, the Sabotage
//! ruins (#863) and the Cash wad (#345). Models of one kind share an animation graph with
//! a node for each file's loop, and a model plays its own file's. Its glTF player stays
//! paused and is seeked each frame to (clock + phase × length) modulo the clip's length. A
//! respawned model therefore keeps its place in the loop, and the development seat's manual
//! clock drives it exactly as desktop time does.
use super::*;
use std::marker::PhantomData;

/// A model that shows an authored loop beneath it.
pub(super) trait Looped: Component {
    /// Marks the model's glTF player once it plays the loop.
    type Player: Component;
    /// The model's fixed place in the loop, as a fraction.
    fn phase(&self) -> f64;
    /// Which of the loaded files shows the model.
    fn file(&self) -> usize {
        0
    }
    /// The marker for its player, from the model and the space its entity targets;
    /// none leaves the model unplayed.
    fn player(&self, space: Option<&status::SpaceTarget>) -> Option<Self::Player>;
}

/// The loops that `T`s play, one for each file, as nodes of one graph.
#[derive(Resource)]
pub(super) struct GltfLoop<T> {
    loops: Vec<(Handle<AnimationClip>, AnimationNodeIndex)>,
    graph: Handle<AnimationGraph>,
    owner: PhantomData<fn() -> T>,
}

impl<T> GltfLoop<T> {
    /// Loads each file's first scene and its loop, the first animation, and adds the
    /// loops' graph.
    pub(super) fn load<const N: usize>(
        app: &mut App,
        files: [&str; N],
    ) -> ([Handle<WorldAsset>; N], Self) {
        let server = app.world().resource::<AssetServer>();
        let scenes = files.map(|file| model_part(server, format!("{file}#Scene0")));
        let clips = files.map(|file| model_part(server, format!("{file}#Animation0")));
        let (graph, nodes) = AnimationGraph::from_clips(clips.clone());
        let graph = app
            .world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .add(graph);
        let looped = Self {
            loops: clips.into_iter().zip(nodes).collect(),
            graph,
            owner: PhantomData,
        };
        (scenes, looped)
    }

    /// The loops' clips, for admission.
    pub(super) fn clips(&self) -> impl Iterator<Item = &Handle<AnimationClip>> {
        self.loops.iter().map(|(clip, _)| clip)
    }

    /// How far `player` is into the loop that it plays, in seconds.
    pub(super) fn seek_time(&self, player: &AnimationPlayer) -> Option<f32> {
        let mut playing = self.loops.iter().map(|(_, node)| player.animation(*node));
        playing.find_map(|active| active.map(|active| active.seek_time()))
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
    for (entity, mut player, bound) in &mut players {
        let Some((model, space)) = parents
            .iter_ancestors(entity)
            .find_map(|ancestor| models.get(ancestor).ok())
        else {
            continue;
        };
        let (clip, node) = &looped.loops[model.file()];
        let Some(length) = clips.get(clip).map(AnimationClip::duration) else {
            continue;
        };
        if !bound {
            let Some(marker) = model.player(space) else {
                continue;
            };
            commands
                .entity(entity)
                .insert((AnimationGraphHandle(looped.graph.clone()), marker));
            player.play(*node).pause();
        }
        let seek = (time.elapsed_secs_f64() + model.phase() * f64::from(length))
            .rem_euclid(f64::from(length));
        if let Some(active) = player.animation_mut(*node) {
            active.set_seek_time(seek as f32);
        }
    }
}
