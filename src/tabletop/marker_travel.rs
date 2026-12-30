//! The Terror and Sabotage markers on the map, and the flight of each between its space
//! and the marker supply after a successful decision.
use super::*;
use bevy::{light::NotShadowCaster, world_serialization::WorldInstanceReady};
use serde_json::{Value, json};
use std::collections::VecDeque;

// Horizontal clearance for the bell through its full animated swing.
const BADGE_OFFSET: Vec3 = Vec3::new(0.110, 0.025, 0.);

/// How many markers `space` has: its Terror, or the one Sabotage marker that an economic
/// center can have instead (R 3.3.4).
fn markers(space: &crate::Space) -> u8 {
    space.terror + u8::from(space.sabotage)
}

/// The marker that `space` can have, in the seat's and the entities' names.
fn marker_name(space: &crate::Space) -> &'static str {
    if space.terrain == Terrain::EconomicCenter {
        "Sabotage"
    } else {
        "Terror"
    }
}

/// The place of `space`'s marker in its loop, as a fraction. Neighbours in the list of
/// spaces come out of step.
fn phase(game: &Game, space: &crate::Space) -> f64 {
    let index = game.spaces.iter().position(|other| other.id == space.id);
    (index.unwrap_or_default() as f64 * 0.618_033_988_75).fract()
}

#[derive(Clone, Copy)]
struct Change {
    before: u8,
    after: u8,
}

impl Change {
    fn entering(self) -> bool {
        self.before < self.after
    }

    fn resident(self) -> u8 {
        self.before.min(self.after)
    }

    fn quantity(self) -> u8 {
        self.before.abs_diff(self.after)
    }
}

struct Trip {
    change: Change,
    running: Option<(Entity, f64)>,
}

#[derive(Default)]
pub(super) struct Travel(BTreeMap<String, VecDeque<Trip>>);

impl Travel {
    /// Record differences in saved facts, independently of the kind of decision.
    pub(super) fn committed(&mut self, before: &Observation, after: &Observation) {
        for space in &after.spaces {
            if let Some(was) = before.spaces.iter().find(|was| was.id == space.id)
                && markers(was) != markers(space)
            {
                self.0.entry(space.id.clone()).or_default().push_back(Trip {
                    change: Change {
                        before: markers(was),
                        after: markers(space),
                    },
                    running: None,
                });
            }
        }
    }

    pub(super) fn moving(&self) -> bool {
        !self.0.is_empty()
    }

    fn resident(&self, space: &crate::Space) -> u8 {
        self.0
            .get(&space.id)
            .and_then(VecDeque::front)
            .map_or_else(|| markers(space), |trip| trip.change.resident())
    }
}

/// The in-flight copy owns each fading material. The original glTF material is
/// still used by every resident marker.
#[derive(Component)]
pub(super) struct InFlight {
    space: String,
    marker: &'static str,
    change: Change,
    alpha: f32,
    fades: Vec<(Handle<StandardMaterial>, f32)>,
    badge: Option<Entity>,
}

fn bind_fades(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    parents: Query<&Children>,
    meshes: Query<&MeshMaterial3d<StandardMaterial>>,
    mut flying: Query<(&mut InFlight, Has<sabotage::Ruin>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok((mut visual, ruin)) = flying.get_mut(ready.entity) else {
        return;
    };
    // Blending writes no depth, so a building's far walls would show through its near ones,
    // and it would change its look as it lands. Coverage fades in coarser steps and keeps it.
    let fading = if ruin {
        AlphaMode::AlphaToCoverage
    } else {
        AlphaMode::Blend
    };
    for child in parents.iter_descendants(ready.entity) {
        let Ok(mesh) = meshes.get(child) else {
            continue;
        };
        let Some(mut material) = materials.get(&mesh.0).cloned() else {
            continue;
        };
        let original = material.base_color.alpha();
        material.base_color = material.base_color.with_alpha(original * visual.alpha);
        material.alpha_mode = fading;
        let fade = materials.add(material);
        commands.entity(child).insert((
            MeshMaterial3d(fade.clone()),
            Pickable::IGNORE,
            NotShadowCaster,
        ));
        visual.fades.push((fade, original));
    }
}

fn rest(space: &crate::Space) -> Transform {
    let [x, z] = map::marker(&space.id);
    let scale = if space.terrain == Terrain::EconomicCenter {
        // A ruin fills its disc in the authored map, which the table widens.
        map::scale()
    } else {
        map::PIECE_SCALE
    };
    Transform::from_translation(map::at(x, z, map::top(space.terrain)))
        .with_scale(Vec3::splat(scale))
}

pub(super) struct Resident {
    quantity: u8,
    marker: Entity,
    /// The count beside a bell. A ruin is always one marker and has none.
    badge: Option<Entity>,
}

fn resident(
    commands: &mut Commands,
    art: &Art,
    space: &crate::Space,
    phase: f64,
    n: u8,
) -> Resident {
    let marker = commands
        .spawn((
            Name::new(format!("{} {}", space.id, marker_name(space))),
            rest(space),
            PieceVisual,
            status::SpaceTarget(space.id.clone()),
        ))
        .id();
    let badge = if space.terrain == Terrain::EconomicCenter {
        let ruin = sabotage::Ruin::of(&space.id, phase);
        commands
            .entity(marker)
            .insert((WorldAssetRoot(ruin.scene(art)), ruin))
            .observe(sabotage::let_the_pointer_through)
            .observe(sabotage::click_the_disc);
        None
    } else {
        // One authored bell per space. Its glTF meshes stay pickable and the
        // roundel carries the quantity.
        commands
            .entity(marker)
            .insert((WorldAssetRoot(art.terror.clone()), TerrorToken { phase }));
        let n = n.to_string();
        Some(roundel::spawn(
            commands,
            art,
            &space.id,
            n,
            marker,
            BADGE_OFFSET,
        ))
    };
    Resident {
        quantity: n,
        marker,
        badge,
    }
}

#[allow(clippy::too_many_arguments)] // Bevy inputs to the presentation system.
pub(super) fn present(
    mut commands: Commands,
    play: Res<Play>,
    mut ui: ResMut<Interface>,
    art: Res<Art>,
    layout: Res<areas::Layout>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &Transform), With<TableCamera>>,
    time: Res<Time>,
    mut flying: Query<(&mut Transform, &mut InFlight), Without<TableCamera>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut appearance: roundel::Appearance,
    children: Query<&Children>,
    mut counts: ResMut<Counts>,
    mut residents: Local<BTreeMap<String, Resident>>,
) {
    let game = play.session.as_ref().map(Session::game);
    #[cfg(feature = "occupancy-review")]
    let game = play
        .options
        .occupancy_review
        .as_ref()
        .map(|review| &review.position)
        .or(game);
    let Some(game) = game else {
        return;
    };
    let travel = &mut ui.marker_travel;
    let now = time.elapsed_secs_f64();
    let (camera, camera_at) = *camera;
    // The camera driver has moved the root this frame. Transform propagation
    // will update its GlobalTransform later, after this projection is sampled.
    let camera_at = GlobalTransform::from(*camera_at);
    let supply = supply::endpoint(&layout, &window);

    for (id, queue) in &mut travel.0 {
        if let Some((entity, start)) = queue.front().and_then(|trip| trip.running)
            && now - start >= f64::from(flight::DURATION)
        {
            commands.entity(entity).despawn();
            queue.pop_front();
        }
        let Some(trip) = queue.front_mut() else {
            continue;
        };
        let space = game
            .spaces
            .iter()
            .find(|space| &space.id == id)
            .expect("a marker change names a map space");
        let rest = rest(space);
        let Some(supply) = flight::screen_point_at(camera, &camera_at, supply, rest.translation)
        else {
            // A minimized window can lose its projection. Release the
            // presentation so the saved decision can settle.
            if let Some((entity, _)) = trip.running {
                commands.entity(entity).despawn();
            }
            queue.clear();
            continue;
        };
        let age = trip.running.map_or(0., |(_, start)| (now - start) as f32);
        let (pose, alpha) = flight::sample(supply, rest, trip.change.entering(), age);
        if let Some((entity, _)) = trip.running {
            let Ok((mut current, mut visual)) = flying.get_mut(entity) else {
                continue;
            };
            *current = pose;
            visual.alpha = alpha;
            for (handle, original) in &visual.fades {
                if let Some(mut material) = materials.get_mut(handle) {
                    material.base_color = material.base_color.with_alpha(original * alpha);
                }
            }
            if let Some(badge) = visual.badge {
                appearance.opacity(badge, alpha);
            }
        } else {
            let entity = commands
                .spawn((
                    Name::new(format!("{} marker in flight", marker_name(space))),
                    pose,
                    Pickable::IGNORE,
                ))
                .observe(bind_fades)
                .id();
            if space.terrain == Terrain::EconomicCenter {
                // It burns on the way, in step with the ruin at rest.
                let ruin = sabotage::Ruin::of(id, phase(game, space));
                commands
                    .entity(entity)
                    .insert((WorldAssetRoot(ruin.scene(&art)), ruin));
            } else {
                commands
                    .entity(entity)
                    .insert(WorldAssetRoot(art.terror.clone()));
            }
            let quantity = trip.change.quantity();
            let badge = (quantity > 1)
                .then(|| roundel::moving(&mut commands, &art, quantity, entity, BADGE_OFFSET));
            commands.entity(entity).insert(InFlight {
                space: id.clone(),
                marker: marker_name(space),
                change: trip.change,
                alpha,
                fades: Vec::new(),
                badge,
            });
            trip.running = Some((entity, now));
        }
    }
    travel.0.retain(|_, queue| !queue.is_empty());

    for space in &game.spaces {
        let n = travel.resident(space);
        let previous = residents
            .get(&space.id)
            .map_or(0, |resident| resident.quantity);
        if n == previous {
            continue;
        }
        if n == 0 {
            let resident = residents
                .remove(&space.id)
                .expect("a previous marker quantity had a marker");
            commands.entity(resident.marker).despawn();
            if let Some(badge) = resident.badge {
                commands.entity(badge).despawn();
            }
        } else if let Some(resident) = residents.get_mut(&space.id) {
            if let Some(digits) = resident.badge.and_then(|badge| children.get(badge).ok()) {
                for digit in digits.iter() {
                    commands.entity(digit).insert(Text::new(n.to_string()));
                }
            }
            resident.quantity = n;
        } else {
            residents.insert(
                space.id.clone(),
                resident(&mut commands, &art, space, phase(game, space), n),
            );
        }
        counts.unsettle();
    }
}

/// The projected position and sampled material fade multiplier of each copy.
/// The position uses the supply's logical pixels. The multiplier also exists
/// before the glTF instance binds the materials it will be applied to.
pub(super) fn observe(world: &mut World) -> Value {
    let camera = world
        .query_filtered::<(&Camera, &GlobalTransform), With<TableCamera>>()
        .single(world)
        .ok()
        .map(|(camera, at)| (camera.clone(), *at));
    let mut trips = world.query::<(&InFlight, &GlobalTransform)>().iter(world)
        .map(|(visual, at)| {
            let point = camera.as_ref().and_then(|(camera, camera_at)| {
                camera.world_to_viewport(camera_at, at.translation()).ok()
            });
            let direction = if visual.change.entering() { "placement" } else { "return" };
            json!({"space":visual.space,"marker":visual.marker,"direction":direction,"quantity":visual.change.quantity(),"at":point.map(|p| [p.x,p.y]),"alpha":visual.alpha})
        }).collect::<Vec<_>>();
    trips.sort_by_key(|trip| trip["space"].to_string());
    json!(trips)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, State};

    const CENTER: &str = "ec-oriente-sierra";

    fn center(view: &Observation) -> &crate::Space {
        view.spaces.iter().find(|space| space.id == CENTER).unwrap()
    }

    /// Directorio about to choose where its Terror goes, with a Guerrilla in the Sugar Cane
    /// center, which has a Sabotage marker or not.
    fn terror_open(sabotaged: bool) -> Game {
        let hidden = |group: &&mut crate::Group| {
            group.faction == Faction::Directorio && group.kind == Kind::Guerrilla
        };
        let mut game = Game::opening();
        game.available.iter_mut().find(hidden).unwrap().count -= 1;
        let mut spaces = game.spaces.iter_mut();
        let space = spaces.find(|space| space.id == CENTER).unwrap();
        space.sabotage = sabotaged;
        space.pieces.push(crate::Group {
            faction: Faction::Directorio,
            kind: Kind::Guerrilla,
            state: State::Underground,
            count: 1,
        });
        super::super::submitted(game, &["pass", "directorio:terror"])
    }

    /// Each flight that a decision starts: where, whether it arrives, and how many markers.
    fn started(before: &Observation, after: &Observation) -> (Travel, Vec<(String, bool, u8)>) {
        let mut travel = Travel::default();
        travel.committed(before, after);
        let flights = travel.0.iter().flat_map(|(space, trips)| {
            trips.iter().map(|trip| {
                let change = trip.change;
                (space.clone(), change.entering(), change.quantity())
            })
        });
        let flights = flights.collect();
        (travel, flights)
    }

    /// #863: Terror in an economic center sends its one Sabotage marker there (R 3.3.4). Its
    /// disc stays bare until the marker lands.
    #[test]
    fn terror_in_an_economic_center_sends_one_sabotage_marker() {
        let open = terror_open(false);
        let before = open.observe();
        let after = super::super::submitted(open, &[&format!("terror:{CENTER}")]).observe();
        assert!(center(&after).sabotage);
        let (travel, flights) = started(&before, &after);
        assert_eq!(flights, [(CENTER.to_owned(), true, 1)]);
        assert_eq!(travel.resident(center(&after)), 0);

        // The Reset Phase will take it back (R 6.5).
        let (travel, flights) = started(&after, &before);
        assert_eq!(flights, [(CENTER.to_owned(), false, 1)]);
        assert_eq!(travel.resident(center(&before)), 0);
    }

    /// #863: a center's popover previews its Sabotage and moves nothing. The decision alone
    /// sends the marker, and the save that then holds it opens with the marker at rest.
    #[test]
    fn a_preview_and_a_reopened_save_move_no_marker() {
        let dir = tempfile::tempdir().unwrap();
        let save = dir.path().join("sabotage.json");
        let mut start = crate::Start::prepared(5);
        let mut spaces = start.spaces.iter_mut();
        let space = spaces.find(|space| space.id == CENTER).unwrap();
        space.pieces.push(crate::Group {
            faction: Faction::M26,
            kind: Kind::Guerrilla,
            state: State::Underground,
            count: 1,
        });
        let mut session = Session::create_from(&save, start).unwrap();
        session.submit(Faction::M26, 0, "0:terror").unwrap();
        drop(session);
        let open = |unused: &str| {
            let mut play = super::super::test_play(dir.path().join(unused));
            play.options.save = save.clone();
            let mut ui = Interface::default();
            super::super::admit_session(Path::new("art/atlas"), &mut play, &mut ui);
            (play, ui)
        };

        let (play, ui) = open("first.json");
        let view = play.game().observe();
        assert!(!center(&view).sabotage);
        let mut targeting = highlights::Targeting::default();
        targeting.targets = crate::targets::space_targets(&view);
        targeting.view = Some(view.clone());
        // The table's own click, on the center's disc and then on its popover's button.
        let mut app = App::new();
        app.insert_resource(play)
            .insert_resource(ui)
            .insert_resource(targeting)
            .init_resource::<die::Roll>()
            .init_resource::<popover::Popover>()
            .init_resource::<Time>()
            .init_resource::<bevy::diagnostic::FrameCount>()
            .init_resource::<piles::Advance>()
            .add_message::<AppExit>();
        let mut press = |action: Action| {
            let control = Control {
                name: String::new(),
                choice: false,
                action,
            };
            let world = app.world_mut();
            let entity = world.spawn(control).observe(click).id();
            world.trigger(super::super::primary_click(entity, Vec2::ZERO));
            world.despawn(entity);
            let pinned = world.resource::<popover::Popover>().pinned_space();
            let pinned = pinned.map(str::to_owned);
            let ui = world.resource::<Interface>();
            let after = world.resource::<Play>().game().observe();
            let resting = ui.marker_travel.resident(center(&after));
            (pinned, ui.marker_travel.moving(), resting)
        };
        let previewed = press(Action::Space(CENTER.into()));
        assert_eq!(previewed, (Some(CENTER.to_owned()), false, 0));
        let choice = format!("{}:terror:{CENTER}", view.revision);
        let (_, moving, resting) = press(Action::Submit(Faction::M26, view.revision, choice));
        assert_eq!((moving, resting), (true, 0));
        drop(app);

        let (play, ui) = open("second.json");
        let view = play.game().observe();
        assert!(center(&view).sabotage);
        assert!(!ui.marker_travel.moving());
        assert_eq!(ui.marker_travel.resident(center(&view)), 1);
    }

    /// A center that is Sabotaged already gets no second marker (R 3.3.4).
    #[test]
    fn a_sabotaged_economic_center_keeps_its_marker_at_rest() {
        let open = terror_open(true);
        let before = open.observe();
        let choice = format!("terror:{CENTER}");
        let after = super::super::submitted(open, &[&choice]).observe();
        let (travel, flights) = started(&before, &after);
        assert_eq!(flights, []);
        assert_eq!(travel.resident(center(&after)), 1);
    }
}
