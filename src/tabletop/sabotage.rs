//! The Sabotage marker (#863, art/atlas/SABOTAGE.md): each economic center has its own
//! smoking ruin, which stands on the gold disc and covers the number that it cancels.
use super::*;
use bevy::world_serialization::WorldInstanceReady;

/// Each economic center and the ruin of what it produces.
const RUINS: [(&str, &str); 3] = [
    ("ec-pinar-la-habana", "atlas-sabotage-barn.glb"),
    ("ec-las-villas-camaguey", "atlas-sabotage-factory.glb"),
    ("ec-oriente-sierra", "atlas-sabotage-mill.glb"),
];

/// The ruins' scenes, in the order of [`RUINS`].
pub(super) type Scenes = [Handle<WorldAsset>; RUINS.len()];

/// The scenes of the ruins, and the loop that each plays.
pub(super) fn load(app: &mut App) -> (Scenes, gltf_loop::GltfLoop<Ruin>) {
    gltf_loop::GltfLoop::load(app, RUINS.map(|(_, file)| file))
}

/// A ruin, resting or in flight. `phase` is its center's fixed place in the loop, as a
/// fraction.
#[derive(Component)]
pub(super) struct Ruin {
    center: usize,
    phase: f64,
}

impl Ruin {
    /// The ruin of `space`, which must be an economic center.
    pub(super) fn of(space: &str, phase: f64) -> Self {
        let center = RUINS.iter().position(|(center, _)| *center == space);
        Self {
            center: center.expect("only an economic center is Sabotaged (R 3.3.4)"),
            phase,
        }
    }

    pub(super) fn scene(&self, art: &Art) -> Handle<WorldAsset> {
        art.ruins[self.center].clone()
    }
}

impl gltf_loop::Looped for Ruin {
    type Player = RuinPlayer;
    fn phase(&self) -> f64 {
        self.phase
    }
    fn film(&self) -> usize {
        self.center
    }
    fn player(&self, _: Option<&status::SpaceTarget>) -> Option<RuinPlayer> {
        Some(RuinPlayer)
    }
}

/// Marks a ruin's glTF animation player once it plays the loop.
#[derive(Component)]
pub(super) struct RuinPlayer;

/// Lets the pointer through the smoke and fire of a resting ruin. They keep moving over
/// the land and pieces behind them, so a pointer there would point at the center in one
/// moment and past it in the next. The building takes the pointer.
pub(super) fn let_the_pointer_through(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    meshes: Query<&Name, With<Mesh3d>>,
) {
    let burning = |name: &Name| {
        ["Smoke ", "Flame", "Glow "]
            .iter()
            .any(|of| name.starts_with(of))
    };
    for part in children.iter_descendants(ready.entity) {
        if meshes.get(part).is_ok_and(burning) {
            commands.entity(part).insert(Pickable::IGNORE);
        }
    }
}

/// Whether a ruin's scene has still to appear.
pub(super) fn unsettled(world: &mut World) -> Option<String> {
    let ruins = world.query::<&Ruin>().iter(world).count();
    let playing = world.query::<&RuinPlayer>().iter(world).count();
    (playing < ruins).then(|| "Sabotage marker spawn".into())
}

/// Each resting ruin's economic center and its place in the loop, for the development seat.
pub(super) fn observe(world: &mut World) -> serde_json::Value {
    let mut players = world.query_filtered::<(Entity, &AnimationPlayer), With<RuinPlayer>>();
    let looped = world.resource::<gltf_loop::GltfLoop<Ruin>>();
    let mut ruins: Vec<_> = players
        .iter(world)
        .filter_map(|(entity, player)| {
            let mut above = std::iter::successors(Some(entity), |e| {
                world.get::<ChildOf>(*e).map(ChildOf::parent)
            });
            let space = above.find_map(|e| world.get::<status::SpaceTarget>(e))?;
            Some((space.0.clone(), looped.seek_time(player)))
        })
        .collect();
    ruins.sort_by(|a, b| a.0.cmp(&b.0));
    ruins
        .into_iter()
        .map(|(space, seek)| serde_json::json!({"space": space, "seek": seek}))
        .collect()
}
