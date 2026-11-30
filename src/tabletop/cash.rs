//! Cash on the map (#345, D · Floating brick, `art/atlas/CASH.md`). A piece holding
//! Cash is drawn as its own counted group beside the rest of its group, and the
//! authored wad hovers over it, one brick per Cash, bobbing in its glTF loop.
//!
//! A committed decision that gives a piece Cash splits the holder from its group: it
//! rises from the group's slot, crosses to its own place and lands, as a split
//! Guerrilla does. The wad then fades in from 0.06 above and settles. A wad whose
//! holder no longer holds Cash rises 0.06 while it fades out. A reopened position
//! shows every wad at rest.
use super::*;
use crate::{CashHolder, Group, HeldCash};
use bevy::{
    camera::primitives::Aabb, light::NotShadowCaster, world_serialization::WorldInstanceReady,
};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use unfolded_tabletop::card_motion::{CardMove, Lift};

/// Between a group and its first holder, and between holders, along the map's x, in
/// world units: a piece and its count roundel with a gap (the storyboard's panel 4).
pub(super) const HOLDER_PITCH: f32 = 0.36;
/// The wad's arrival and departure: rise or fall over this height, in map units of
/// the wad (scaled with the pieces), while fading.
const FADE_HEIGHT: f32 = 0.06;
const FADE: f32 = 0.5;
/// The holder's split, with the split Guerrilla's rise and travel times
/// (`piece_flips`), then a landing.
const RISE: f32 = 0.18;
const TRAVEL: f32 = 0.35;
const LAND: f32 = 0.2;
const SPLIT: f32 = RISE + TRAVEL + LAND;
const LIFT: f32 = 0.24;

/// How one entry of a group stands at its slot: the pieces holding no Cash, or one
/// holder, `offset` pitches along x.
pub(super) struct Shown {
    pub(super) count: u8,
    pub(super) offset: usize,
    /// Which of the group's holders, from 1, and the holder's index in `Space::cash`.
    pub(super) holder: Option<(u8, usize)>,
}

impl Shown {
    pub(super) fn shift(&self) -> Vec3 {
        Vec3::X * HOLDER_PITCH * self.offset as f32
    }

    pub(super) fn suffix(&self) -> String {
        self.holder
            .map_or(String::new(), |(n, _)| format!(" holder {n}"))
    }
}

/// How `group`, drawn with `count` pieces, stands: the pieces holding no Cash at the
/// slot, then each holder as its own group of 1. A group whose every piece holds Cash
/// puts its first holder at the slot. A moving group is drawn whole.
pub(super) fn shown(space: &crate::Space, group: &Group, count: u8, moving: bool) -> Vec<Shown> {
    let holders: Vec<usize> = if moving {
        vec![]
    } else {
        space
            .cash
            .iter()
            .enumerate()
            .filter(|(_, held)| held.of(group))
            .map(|(i, _)| i)
            .take(usize::from(count))
            .collect()
    };
    let rest = count - holders.len() as u8;
    let mut out = vec![];
    if rest > 0 || holders.is_empty() {
        out.push(Shown {
            count: rest,
            offset: 0,
            holder: None,
        });
    }
    for (n, index) in holders.into_iter().enumerate() {
        out.push(Shown {
            count: 1,
            offset: out.len(),
            holder: Some((n as u8 + 1, index)),
        });
    }
    out
}

/// The body name `sync_pieces` gives a group, and so its holders.
fn group_name(space: &str, group: &CashHolder) -> String {
    format!(
        "{} {:?} {:?} {:?}",
        space, group.faction, group.kind, group.state
    )
}

/// A holder's place: its group's slot, where the split starts, and where the wad's
/// root stands, on the holder's top.
struct Place {
    slot: Vec3,
    top: Vec3,
}

fn place(space: &crate::Space, held: &CashHolder, n: u8) -> Option<Place> {
    let group = space.pieces.iter().find(|group| held.of(group))?;
    let shown = shown(space, group, group.count, false);
    let entry = shown
        .iter()
        .find(|s| s.holder.is_some_and(|(k, _)| k == n))?;
    let terrain_top = map::top(space.terrain);
    let [x, z] = map::slot_for(space, group);
    let slot = map::at(x, z, terrain_top);
    let base = slot + entry.shift();
    let height = group_half_height(held.kind) * map::PIECE_SCALE;
    Some(Place {
        slot: slot + Vec3::Y * height,
        top: base + Vec3::Y * 2. * height,
    })
}

/// Every holder on the map: its key (its body's name), how it is told, and its place.
fn holders(game: &crate::Game) -> Vec<(String, HeldCash, Place)> {
    let mut out = vec![];
    for held in HeldCash::on(&game.spaces) {
        let space = game.spaces.iter().find(|s| s.id == held.space).unwrap();
        let holder = CashHolder {
            faction: held.owner,
            kind: held.kind,
            state: held.state,
            cash: held.cash,
        };
        let Some(at) = place(space, &holder, held.holder) else {
            continue;
        };
        let key = format!("{} holder {}", group_name(&space.id, &holder), held.holder);
        out.push((key, held, at));
    }
    out
}

/// What the hover tag says of a holder: whose Cash, how much, on which of its pieces.
/// The tag draws a faction's name as its emblem.
pub(super) fn line(held: &HeldCash, holders_in_group: usize) -> String {
    let kind = match held.kind {
        Kind::Troops => "Troop",
        Kind::Police => "Police",
        _ => "Guerrilla",
    };
    let which = if holders_in_group > 1 {
        format!(" {}", held.holder)
    } else {
        String::new()
    };
    format!(
        "{} owns {} Cash · {kind}{which}",
        held.owner.name(),
        held.cash
    )
}

/// The hover tag's Cash line for the holder named `key`, if it still holds Cash.
pub(super) fn line_of(game: &crate::Game, key: &str) -> Option<(String, String)> {
    let all = holders(game);
    let (_, held, _) = all.iter().find(|(name, _, _)| name == key)?;
    let group = all
        .iter()
        .filter(|(_, h, _)| {
            (&h.space, h.owner, h.kind, h.state) == (&held.space, held.owner, held.kind, held.state)
        })
        .count();
    Some((held.space.clone(), line(held, group)))
}

/// A holder's body or its wad: hovering either names it, and the tag adds its Cash line.
#[derive(Component, Clone)]
pub(super) struct HolderPiece(pub(super) String);

/// Holders whose Cash a committed decision changed, until the map takes them up.
#[derive(Default)]
pub(super) struct Changes {
    arriving: BTreeSet<String>,
    departing: BTreeSet<String>,
}

impl Changes {
    /// Records which holders a committed decision added and which it emptied.
    pub(super) fn committed(&mut self, before: &crate::Game, after: &crate::Game) {
        let was: BTreeSet<String> = holders(before).into_iter().map(|(k, _, _)| k).collect();
        let now: BTreeSet<String> = holders(after).into_iter().map(|(k, _, _)| k).collect();
        self.arriving.extend(now.difference(&was).cloned());
        self.departing.extend(was.difference(&now).cloned());
    }

    pub(super) fn pending(&self) -> bool {
        !self.arriving.is_empty() || !self.departing.is_empty()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Motion {
    Resting,
    Arriving { start: f64 },
    Departing { start: f64 },
}

/// A wad over its holder. `phase` is its fixed place in the loop, as a fraction.
#[derive(Component)]
pub(super) struct Wad {
    key: String,
    held: HeldCash,
    rest: Vec3,
    phase: f64,
    motion: Motion,
    /// The wad's own copies of its materials, with their authored alpha, once spawned.
    fades: Vec<(Handle<StandardMaterial>, f32)>,
    bricks: Vec<(Entity, u8)>,
    alpha: f32,
}

/// The holder body's split from its group.
#[derive(Component)]
pub(super) struct Split {
    start: f64,
    rise: CardMove,
    travel: CardMove,
    land: CardMove,
}

impl Split {
    fn new(from: Vec3, rest: Transform, start: f64) -> Self {
        let above_source = from + Vec3::Y * LIFT;
        let above_rest = rest.translation + Vec3::Y * LIFT;
        let mut lifted = rest;
        lifted.translation = above_source;
        let rise = CardMove::new(from, lifted, RISE);
        lifted.translation = above_rest;
        let travel = CardMove::new(above_source, lifted, TRAVEL).lifted(Lift::arc(0.07));
        let land = CardMove::new(above_rest, rest, LAND);
        Self {
            start,
            rise,
            travel,
            land,
        }
    }

    fn pose(&self, elapsed: f32) -> Transform {
        if elapsed < RISE {
            self.rise.pose(elapsed.max(0.))
        } else if elapsed < RISE + TRAVEL {
            self.travel.pose(elapsed - RISE)
        } else {
            self.land.pose((elapsed - RISE - TRAVEL).min(LAND))
        }
    }
}

/// The authored Cash wad loop, played as one graph node by every wad.
#[derive(Resource)]
pub(super) struct CashLoop {
    pub(super) clip: Handle<AnimationClip>,
    pub(super) graph: Handle<AnimationGraph>,
    pub(super) node: AnimationNodeIndex,
}

/// Marks a wad's glTF animation player once it plays the loop.
#[derive(Component)]
pub(super) struct WadPlayer(String);

/// A stable place in the loop for each holder, so a wad keeps its phase whatever
/// other holders come and go.
fn phase(key: &str) -> f64 {
    let hash = key.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    (hash % 1_000_003) as f64 / 1_000_003.
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Wad {
    /// Where the wad's root stands and how opaque it is, `now`.
    fn pose(&self, now: f64) -> (Vec3, f32) {
        let lift = FADE_HEIGHT * map::PIECE_SCALE;
        match self.motion {
            Motion::Resting => (self.rest, 1.),
            Motion::Arriving { start } => {
                let t = ease(((now - start) / f64::from(FADE)) as f32);
                (self.rest + Vec3::Y * lift * (1. - t), t)
            }
            Motion::Departing { start } => {
                let t = ease(((now - start) / f64::from(FADE)) as f32);
                (self.rest + Vec3::Y * lift * t, 1. - t)
            }
        }
    }

    fn finished(&self, now: f64) -> bool {
        match self.motion {
            Motion::Resting => true,
            Motion::Arriving { start } | Motion::Departing { start } => {
                now - start >= f64::from(FADE)
            }
        }
    }
}

/// Spawns, places and retires wads to match the position, and starts the presentations
/// of a committed change. Runs after `sync_pieces`, which draws the holders' bodies.
#[allow(clippy::too_many_arguments)] // A Bevy system: its parameters are what it reads.
pub(super) fn sync(
    mut commands: Commands,
    play: Res<Play>,
    art: Res<Art>,
    time: Res<Time>,
    mut ui: ResMut<Interface>,
    mut wads: Query<(Entity, &mut Wad, &mut Transform)>,
    bodies: Query<(Entity, &Name, &Transform), Bodies>,
    mut visibility: Query<&mut Visibility>,
) {
    let Some(session) = play.session.as_ref() else {
        return;
    };
    let game = session.game();
    let now = time.elapsed_secs_f64();
    let changes = std::mem::take(&mut ui.cash);
    let wanted = holders(game);
    let mut existing: BTreeMap<String, (Entity, Mut<Wad>, Mut<Transform>)> = BTreeMap::new();
    for (entity, wad, at) in &mut wads {
        existing.insert(wad.key.clone(), (entity, wad, at));
    }
    for (key, held, at) in &wanted {
        let split = changes.arriving.contains(key)
            && game
                .spaces
                .iter()
                .find(|s| s.id == held.space)
                .and_then(|space| {
                    space.pieces.iter().find(|g| {
                        (g.faction, g.kind, g.state) == (held.owner, held.kind, held.state)
                    })
                })
                .is_some_and(|group| group.count as usize > 1);
        if split
            && let Some((body, _, rest)) = bodies.iter().find(|(_, name, _)| name.as_str() == key)
        {
            commands
                .entity(body)
                .insert(Split::new(at.slot, *rest, now));
        }
        if let Some((_, wad, transform)) = existing.get_mut(key) {
            wad.rest = at.top;
            if wad.held.cash != held.cash {
                wad.held = held.clone();
                show_bricks(&wad.bricks, held.cash, &mut visibility);
            }
            wad.held = held.clone();
            if wad.motion == Motion::Resting {
                transform.translation = at.top;
            }
            continue;
        }
        let motion = if changes.arriving.contains(key) {
            Motion::Arriving {
                start: now + if split { f64::from(SPLIT) } else { 0. },
            }
        } else {
            Motion::Resting
        };
        let wad = Wad {
            key: key.clone(),
            held: held.clone(),
            rest: at.top,
            phase: phase(key),
            motion,
            fades: vec![],
            bricks: vec![],
            alpha: if motion == Motion::Resting { 1. } else { 0. },
        };
        let (start, _) = wad.pose(now);
        commands
            .spawn((
                Name::new(format!("{key} Cash")),
                WorldAssetRoot(art.cash.clone()),
                Transform::from_translation(if motion == Motion::Resting {
                    at.top
                } else {
                    start
                })
                .with_scale(Vec3::splat(map::PIECE_SCALE)),
                wad,
                status::SpaceTarget(held.space.clone()),
                HolderPiece(key.clone()),
            ))
            .observe(bind);
    }
    for (key, (entity, mut wad, _)) in existing {
        if wanted.iter().any(|(k, _, _)| *k == key) {
            continue;
        }
        match wad.motion {
            Motion::Departing { .. } => {}
            _ if changes.departing.contains(&key) => {
                wad.motion = Motion::Departing { start: now };
                commands.entity(entity).remove::<HolderPiece>();
            }
            _ => commands.entity(entity).despawn(),
        }
    }
}

fn show_bricks(bricks: &[(Entity, u8)], cash: u8, visibility: &mut Query<&mut Visibility>) {
    for (brick, n) in bricks {
        if let Ok(mut shown) = visibility.get_mut(*brick) {
            *shown = if *n <= cash {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
    }
}

/// Holder bodies at rest, apart from the wads.
type Bodies = (With<HolderPiece>, Without<Wad>, Without<Split>);

/// Once a wad's scene has spawned: it owns copies of its materials, so it can fade,
/// and shows one brick per Cash.
#[allow(clippy::too_many_arguments)] // A Bevy observer: its parameters are what it reads.
fn bind(
    ready: On<WorldInstanceReady>,
    parents: Query<&Children>,
    names: Query<&Name>,
    meshes: Query<&MeshMaterial3d<StandardMaterial>>,
    mut wads: Query<&mut Wad>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut visibility: Query<&mut Visibility>,
    mut commands: Commands,
) {
    let Ok(mut wad) = wads.get_mut(ready.entity) else {
        return;
    };
    let mut copies: BTreeMap<AssetId<StandardMaterial>, Handle<StandardMaterial>> = BTreeMap::new();
    for child in parents.iter_descendants(ready.entity) {
        if let Ok(name) = names.get(child)
            && let Some(n) = name.as_str().strip_prefix("Cash brick ")
            && let Ok(n) = n.parse::<u8>()
        {
            wad.bricks.push((child, n));
        }
        let Ok(mesh) = meshes.get(child) else {
            continue;
        };
        let copy = if let Some(copy) = copies.get(&mesh.0.id()) {
            copy.clone()
        } else {
            let Some(material) = materials.get(&mesh.0).cloned() else {
                continue;
            };
            let original = material.base_color.alpha();
            let copy = materials.add(material);
            wad.fades.push((copy.clone(), original));
            copies.insert(mesh.0.id(), copy.clone());
            copy
        };
        // Its meshes stay pickable; hover and the seat walk up to the wad's root.
        commands.entity(child).insert(MeshMaterial3d(copy));
    }
    let cash = wad.held.cash;
    show_bricks(&wad.bricks, cash, &mut visibility);
    let alpha = wad.alpha;
    apply_alpha(&wad.fades, alpha, &mut materials);
    if alpha < 1. {
        for (brick, _) in &wad.bricks {
            commands.entity(*brick).insert(NotShadowCaster);
        }
    }
}

fn apply_alpha(
    fades: &[(Handle<StandardMaterial>, f32)],
    alpha: f32,
    materials: &mut Assets<StandardMaterial>,
) {
    for (handle, original) in fades {
        if let Some(mut material) = materials.get_mut(handle) {
            material.base_color = material.base_color.with_alpha(original * alpha);
            material.alpha_mode = if alpha >= 1. {
                AlphaMode::Opaque
            } else {
                AlphaMode::Blend
            };
        }
    }
}

/// Moves arriving and departing wads and splitting holders, from the shared clock.
#[allow(clippy::type_complexity)]
pub(super) fn animate(
    mut commands: Commands,
    time: Res<Time>,
    mut wads: Query<(Entity, &mut Wad, &mut Transform), Without<Split>>,
    mut splits: Query<
        (
            Entity,
            &Split,
            &mut Transform,
            &MeshMaterial3d<StandardMaterial>,
            Option<&Children>,
        ),
        Without<Wad>,
    >,
    faces: Query<&MeshMaterial3d<StandardMaterial>, Without<Split>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let now = time.elapsed_secs_f64();
    for (entity, mut wad, mut at) in &mut wads {
        if wad.motion == Motion::Resting {
            continue;
        }
        let (position, alpha) = wad.pose(now);
        at.translation = position;
        if wad.alpha != alpha {
            wad.alpha = alpha;
            apply_alpha(&wad.fades, alpha, &mut materials);
        }
        if wad.finished(now) {
            match wad.motion {
                Motion::Departing { .. } => commands.entity(entity).despawn(),
                _ => {
                    wad.motion = Motion::Resting;
                    wad.alpha = 1.;
                    at.translation = wad.rest;
                    apply_alpha(&wad.fades, 1., &mut materials);
                    for (brick, _) in &wad.bricks {
                        commands.entity(*brick).remove::<NotShadowCaster>();
                    }
                }
            }
        }
    }
    for (entity, split, mut at, body, faces_of) in &mut splits {
        let elapsed = (now - split.start) as f32;
        *at = split.pose(elapsed);
        // It fades in as it rises, as a split Guerrilla does (`piece_flips`).
        let alpha = (elapsed / RISE).clamp(0., 1.);
        if let Some(mut material) = materials.get_mut(&body.0)
            && material.base_color.alpha() != alpha
        {
            material.base_color.set_alpha(alpha);
            material.alpha_mode = if alpha >= 1. {
                AlphaMode::Opaque
            } else {
                AlphaMode::Blend
            };
        }
        for face in faces_of.into_iter().flatten() {
            if let Ok(handle) = faces.get(*face)
                && let Some(mut material) = materials.get_mut(&handle.0)
                && material.base_color.alpha() != alpha
            {
                material.base_color.set_alpha(alpha);
            }
        }
        if elapsed >= SPLIT {
            *at = split.land.rest();
            commands.entity(entity).remove::<Split>();
        }
    }
}

/// Binds each spawned wad's glTF player to the loop and poses it from the shared clock,
/// as the Terror bell's is: a respawned wad keeps its place in the loop.
pub(super) fn play_loop(
    mut commands: Commands,
    time: Res<Time>,
    cash: Res<CashLoop>,
    clips: Res<Assets<AnimationClip>>,
    wads: Query<&Wad>,
    parents: Query<&ChildOf>,
    mut players: Query<(Entity, &mut AnimationPlayer, Has<WadPlayer>)>,
) {
    let Some(length) = clips.get(&cash.clip).map(AnimationClip::duration) else {
        return;
    };
    for (entity, mut player, bound) in &mut players {
        let Some(wad) = parents
            .iter_ancestors(entity)
            .find_map(|ancestor| wads.get(ancestor).ok())
        else {
            continue;
        };
        if !bound {
            commands.entity(entity).insert((
                AnimationGraphHandle(cash.graph.clone()),
                WadPlayer(wad.key.clone()),
            ));
            player.play(cash.node).pause();
        }
        let seek =
            (time.elapsed_secs_f64() + wad.phase * f64::from(length)).rem_euclid(f64::from(length));
        if let Some(active) = player.animation_mut(cash.node) {
            active.set_seek_time(seek as f32);
        }
    }
}

/// What holds the table unsettled: a change not yet taken up, a wad or split in
/// motion, or a wad whose scene has not spawned and played. The loop never does.
pub(super) fn unsettled(world: &mut World) -> Option<String> {
    if world.resource::<Interface>().cash.pending() {
        return Some("Cash change".into());
    }
    let wads = world.query::<&Wad>().iter(world).count();
    let moving = world
        .query::<&Wad>()
        .iter(world)
        .any(|wad| wad.motion != Motion::Resting);
    let splitting = world.query::<&Split>().iter(world).count() > 0;
    let playing = world.query::<&WadPlayer>().iter(world).count();
    if moving || splitting {
        Some("Cash wad motion".into())
    } else if playing < wads {
        Some("Cash wad".into())
    } else {
        None
    }
}

/// Each wad as the development seat reports it: whose and where, the bricks it shows,
/// its root's place, opacity, motion and loop time.
pub(super) fn observe(world: &mut World) -> Vec<Value> {
    let node = world.resource::<CashLoop>().node;
    let camera = world
        .query_filtered::<(&Camera, &GlobalTransform), With<TableCamera>>()
        .single(world)
        .ok()
        .map(|(camera, at)| (camera.clone(), *at));
    // Each shown brick's mesh bounds on screen, by the wad it belongs to.
    let mut screen: BTreeMap<Entity, Rect> = BTreeMap::new();
    let meshes: Vec<(Entity, Aabb, GlobalTransform, bool)> = world
        .query_filtered::<(Entity, &Aabb, &GlobalTransform, &InheritedVisibility), With<Mesh3d>>()
        .iter(world)
        .map(|(entity, bounds, at, shown)| (entity, *bounds, *at, shown.get()))
        .collect();
    for (entity, bounds, at, shown) in meshes {
        let (Some((camera, camera_at)), true) = (&camera, shown) else {
            continue;
        };
        let mut wad = Some(entity);
        while let Some(e) = wad
            && world.get::<Wad>(e).is_none()
        {
            wad = world.get::<ChildOf>(e).map(ChildOf::parent);
        }
        let Some(wad) = wad else {
            continue;
        };
        for corner in [-1., 1.].into_iter().flat_map(|x| {
            [-1., 1.]
                .into_iter()
                .flat_map(move |y| [-1., 1.].into_iter().map(move |z| Vec3::new(x, y, z)))
        }) {
            let local = Vec3::from(bounds.center) + Vec3::from(bounds.half_extents) * corner;
            if let Ok(p) = camera.world_to_viewport(camera_at, at.transform_point(local)) {
                screen
                    .entry(wad)
                    .and_modify(|r| *r = r.union_point(p))
                    .or_insert(Rect::from_corners(p, p));
            }
        }
    }
    let mut players: BTreeMap<String, Option<f32>> = world
        .query::<(&WadPlayer, &AnimationPlayer)>()
        .iter(world)
        .map(|(wad, player)| (wad.0.clone(), player.animation(node).map(|a| a.seek_time())))
        .collect();
    let mut rows: Vec<Value> = world
        .query::<(Entity, &Wad, &GlobalTransform)>()
        .iter(world)
        .map(|(entity, wad, at)| {
            let shown: Vec<u8> = wad
                .bricks
                .iter()
                .filter(|(_, n)| *n <= wad.held.cash)
                .map(|(_, n)| *n)
                .collect();
            json!({
                "key": wad.key,
                "space": wad.held.space,
                "owner": wad.held.owner,
                "kind": wad.held.kind,
                "state": wad.held.state,
                "holder": wad.held.holder,
                "cash": wad.held.cash,
                "bricks": shown.len(),
                "root": at.translation().to_array(),
                "rest": wad.rest.to_array(),
                "opacity": wad.alpha,
                "motion": match wad.motion {
                    Motion::Resting => "resting",
                    Motion::Arriving { .. } => "arriving",
                    Motion::Departing { .. } => "departing",
                },
                "seek": players.remove(&wad.key).flatten(),
                "bounds": screen.get(&entity).map(|r| [r.min.x, r.min.y, r.max.x, r.max.y]),
            })
        })
        .collect();
    rows.sort_by(|a, b| a["key"].as_str().cmp(&b["key"].as_str()));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::cash::fixture::hold;
    use crate::{Faction, Game, State};

    const TROOPS: (Faction, Kind, State) = (Faction::Government, Kind::Troops, State::Ordinary);

    fn havana(game: &Game) -> &crate::Space {
        game.spaces.iter().find(|s| s.id == "havana").unwrap()
    }

    /// 6 Troops with one holder: 5 at the slot, the holder one pitch along as its own 1.
    #[test]
    fn a_holder_is_its_own_group_of_one_beside_the_rest() {
        let mut game = Game::opening();
        hold(&mut game, "havana", TROOPS, 2);
        hold(&mut game, "havana", TROOPS, 1);
        let space = havana(&game);
        let troops = space
            .pieces
            .iter()
            .find(|g| g.kind == Kind::Troops)
            .unwrap();
        let shown = shown(space, troops, troops.count, false);
        assert_eq!(
            shown
                .iter()
                .map(|s| (s.count, s.offset, s.holder.map(|h| h.0)))
                .collect::<Vec<_>>(),
            [(4, 0, None), (1, 1, Some(1)), (1, 2, Some(2))]
        );
        // A moving group is drawn whole; a group of holders only starts at the slot.
        assert_eq!(shown_counts(space, troops, 6, true), [(6, 0)]);
        assert_eq!(shown_counts(space, troops, 2, false), [(1, 0), (1, 1)]);
        assert_eq!(shown[1].suffix(), " holder 1");
    }

    fn shown_counts(
        space: &crate::Space,
        group: &Group,
        count: u8,
        moving: bool,
    ) -> Vec<(u8, usize)> {
        shown(space, group, count, moving)
            .iter()
            .map(|s| (s.count, s.offset))
            .collect()
    }

    /// The tag's line names the Cash, its owner and the holding piece.
    #[test]
    fn the_line_names_cash_owner_and_holder() {
        let mut game = Game::opening();
        hold(&mut game, "havana", TROOPS, 2);
        let key = "havana Government Troops Ordinary holder 1";
        assert_eq!(
            line_of(&game, key),
            Some(("havana".into(), "Government owns 2 Cash · Troop".into()))
        );
        let directorio = (Faction::Directorio, Kind::Guerrilla, State::Underground);
        hold(&mut game, "havana", directorio, 1);
        hold(&mut game, "havana", directorio, 1);
        assert_eq!(
            line_of(&game, "havana Directorio Guerrilla Underground holder 2")
                .unwrap()
                .1,
            "Directorio owns 1 Cash · Guerrilla 2"
        );
        assert_eq!(
            line_of(&game, "havana Directorio Guerrilla Underground holder 3"),
            None
        );
    }

    /// A commit's new holders arrive and its emptied ones depart.
    #[test]
    fn a_commit_names_arrivals_and_departures() {
        let before = Game::opening();
        let mut after = before.clone();
        hold(&mut after, "havana", TROOPS, 1);
        let mut changes = Changes::default();
        changes.committed(&before, &after);
        assert_eq!(
            changes.arriving.iter().collect::<Vec<_>>(),
            ["havana Government Troops Ordinary holder 1"]
        );
        let mut back = Changes::default();
        back.committed(&after, &before);
        assert_eq!(back.departing.len(), 1);
        assert!(back.arriving.is_empty());
    }

    /// Arrival falls 0.06 (scaled) into place while fading in; departure rises while
    /// fading out; both take the fade's time.
    #[test]
    fn arrival_settles_from_above_and_departure_rises_away() {
        let rest = Vec3::new(1., 2., 3.);
        let mut wad = Wad {
            key: "k".into(),
            held: HeldCash {
                space: "havana".into(),
                owner: Faction::Government,
                kind: Kind::Troops,
                state: State::Ordinary,
                holder: 1,
                cash: 1,
            },
            rest,
            phase: 0.,
            motion: Motion::Arriving { start: 10. },
            fades: vec![],
            bricks: vec![],
            alpha: 0.,
        };
        let lift = FADE_HEIGHT * map::PIECE_SCALE;
        assert_eq!(wad.pose(10.), (rest + Vec3::Y * lift, 0.));
        let (mid, alpha) = wad.pose(10.25);
        assert!(mid.y > rest.y && mid.y < rest.y + lift && alpha > 0. && alpha < 1.);
        assert_eq!(wad.pose(10.5), (rest, 1.));
        assert!(wad.finished(10.5) && !wad.finished(10.49));
        wad.motion = Motion::Departing { start: 20. };
        assert_eq!(wad.pose(20.), (rest, 1.));
        assert_eq!(wad.pose(20.5), (rest + Vec3::Y * lift, 0.));
    }

    #[test]
    fn phases_are_stable_fractions() {
        let a = phase("havana Government Troops Ordinary holder 1");
        assert_eq!(a, phase("havana Government Troops Ordinary holder 1"));
        assert!((0. ..1.).contains(&a));
        assert_ne!(a, phase("havana Government Troops Ordinary holder 2"));
    }
}
