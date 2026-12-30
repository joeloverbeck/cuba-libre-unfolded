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

/// A click on a ruin is a click on the disc that it stands on, most of which it covers.
pub(super) fn click_the_disc(
    mut click: On<PointerClick>,
    ruins: Query<&status::SpaceTarget>,
    controls: Query<(Entity, &Control)>,
    mut commands: Commands,
) {
    click.propagate(false);
    let Ok(ruin) = ruins.get(click.entity) else {
        return;
    };
    let disc = controls
        .iter()
        .find(|(_, control)| matches!(&control.action, Action::Space(space) if *space == ruin.0));
    if let Some((disc, _)) = disc {
        commands.trigger(PointerClick {
            entity: disc,
            ..click.clone()
        });
    }
}

/// The words that the map prints at a space. An economic center's are its Economic value.
#[derive(Component)]
pub(super) struct Printed(pub(super) String);

/// Takes the printed value off a disc while a ruin stands there, since the marker cancels it
/// (R 6.2.1) and pieces of the number would show through the mill.
pub(super) fn cover_the_value(
    ruins: Query<&status::SpaceTarget, With<Ruin>>,
    mut printed: Query<(&Printed, &mut Visibility)>,
) {
    for (at, mut shown) in &mut printed {
        shown.set_if_neq(if ruins.iter().any(|ruin| ruin.0 == at.0) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        camera::NormalizedRenderTarget,
        ecs::system::RunSystemOnce,
        picking::{
            backend::HitData,
            events::Pointer,
            pointer::{Location, PointerButton},
        },
    };

    #[derive(Resource, Default)]
    struct Clicked(Vec<(String, PointerButton, Vec2)>);

    /// The number goes when the marker lands, not while it is on its way, and comes back with
    /// the marker's return.
    #[test]
    fn a_standing_ruin_covers_its_own_centers_value() {
        const MILL: &str = "ec-oriente-sierra";
        let mut app = App::new();
        let world = app.world_mut();
        for space in [MILL, "ec-pinar-la-habana", "oriente"] {
            world.spawn((Printed(space.into()), Visibility::default()));
        }
        let mut hidden = |world: &mut World| {
            world.run_system_once(cover_the_value).unwrap();
            let mut printed = world.query::<(&Printed, &Visibility)>();
            let printed = printed.iter(world);
            let hidden = printed.filter(|(_, shown)| **shown == Visibility::Hidden);
            hidden.map(|(at, _)| at.0.clone()).collect::<Vec<_>>()
        };
        let flying = world.spawn(Ruin::of(MILL, 0.)).id();
        world.spawn(status::SpaceTarget("oriente".into()));
        assert_eq!(hidden(world), [""; 0]);
        world.despawn(flying);
        let landed = status::SpaceTarget(MILL.into());
        let landed = world.spawn((Ruin::of(MILL, 0.), landed)).id();
        assert_eq!(hidden(world), [MILL]);
        world.despawn(landed);
        assert_eq!(hidden(world), [""; 0]);
    }

    /// Terror may take a center that is Sabotaged already (R 3.3.4), so its disc must still
    /// take a click where the ruin covers it.
    #[test]
    fn a_click_on_a_ruin_reaches_its_own_disc_and_no_other() {
        let mut app = App::new();
        app.init_resource::<Clicked>();
        let world = app.world_mut();
        // A click climbs to its parent only in a world that knows windows, as the app's does.
        world.register_component::<Window>();
        for (center, _) in RUINS {
            world
                .spawn(Control {
                    name: format!("space:{center}"),
                    choice: false,
                    action: Action::Space(center.into()),
                })
                .observe(
                    |click: On<PointerClick>, on: Query<&Control>, mut to: ResMut<Clicked>| {
                        let name = on.get(click.entity).unwrap().name.clone();
                        to.0.push((name, click.button, click.pointer.position));
                    },
                );
        }
        let mill = world.spawn(status::SpaceTarget("ec-oriente-sierra".into()));
        let mill = mill.id();
        world.entity_mut(mill).observe(click_the_disc);
        let building = world.spawn(ChildOf(mill)).id();
        let position = Vec2::new(2577., 1159.);
        let target = NormalizedRenderTarget::None {
            width: 3840,
            height: 2160,
        };
        world.trigger(PointerClick {
            entity: building,
            pointer: Pointer::new(PointerId::Mouse, Location { target, position }),
            button: PointerButton::Primary,
            hit: HitData::new(Entity::PLACEHOLDER, 0., None, None),
            duration: Duration::ZERO,
            count: 1,
        });
        world.flush();
        assert_eq!(
            world.resource::<Clicked>().0,
            [(
                "space:ec-oriente-sierra".to_owned(),
                PointerButton::Primary,
                position
            )]
        );
    }
}
