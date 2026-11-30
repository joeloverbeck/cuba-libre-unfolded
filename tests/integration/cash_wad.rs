//! The shipped Cash wad (#345, D · Floating brick): one seamless 4.8 s clip that bobs
//! and sways the whole stack, the node names the table binds, and launch admission.
//! The GLB is read here independently of Bevy's loader.
use crate::terror_token::{chunks, floats, index};
use cuba_libre_unfolded::{Game, assets};
use serde_json::Value;
use sha2::{Digest, Sha256};

const GLB: &[u8] = include_bytes!("../../art/atlas/atlas-cash-wad.glb");
/// The authored loop length, in seconds.
const LOOP_SECONDS: f32 = 4.8;
/// Brick thickness (map units, y-up): the underside is 0.170 above the holder's top at
/// mid-bob, so the bottom brick's centre rests this high.
const REST: f32 = 0.170 + 0.045 / 2.;
const BOB: f32 = 0.04;
const SWAY_DEGREES: f32 = 6.;

fn node_names(gltf: &Value) -> Vec<&str> {
    gltf["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| node["name"].as_str().unwrap())
        .collect()
}

/// The one clip's keys for `path` on the float node: times and values.
fn keys(gltf: &Value, bin: &[u8], path: &str, width: usize) -> (Vec<f32>, Vec<f32>) {
    let clip = &gltf["animations"][0];
    let channel = clip["channels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|channel| channel["target"]["path"] == path)
        .unwrap_or_else(|| panic!("no {path} channel"));
    let sampler = &clip["samplers"][index(&channel["sampler"])];
    (
        floats(gltf, bin, &sampler["input"], 1),
        floats(gltf, bin, &sampler["output"], width),
    )
}

#[test]
fn cash_wad_is_one_clip_on_its_float_whose_last_key_repeats_its_first() {
    let (gltf, bin) = chunks(GLB);
    let animations = gltf["animations"].as_array().unwrap();
    assert_eq!(animations.len(), 1, "every wad plays one clip");
    let clip = &animations[0];
    let channels = clip["channels"].as_array().unwrap();
    assert_eq!(channels.len(), 2, "translation and rotation");
    for channel in channels {
        let target = &channel["target"];
        let node = &gltf["nodes"][index(&target["node"])]["name"];
        assert_eq!(
            node, "Cash wad float",
            "only the float moves, so stacks move as one"
        );
        let sampler = &clip["samplers"][index(&channel["sampler"])];
        assert_eq!(sampler["interpolation"], "LINEAR");
        let times = floats(&gltf, bin, &sampler["input"], 1);
        assert_eq!(times.first(), Some(&0.0));
        let end = *times.last().unwrap();
        assert!(
            (end - LOOP_SECONDS).abs() < 1e-6,
            "one loop later, with the wrap key: {end}"
        );
        let width = match target["path"].as_str().unwrap() {
            "rotation" => 4,
            "translation" => 3,
            other => panic!("unexpected {other}"),
        };
        let values = floats(&gltf, bin, &sampler["output"], width);
        assert_eq!(values.len(), times.len() * width);
        assert_eq!(
            values[..width],
            values[values.len() - width..],
            "{} wraps without a jump",
            target["path"]
        );
    }
}

/// Bob ±0.04 twice a loop about the rest height; sway ±6° about the depth axis once.
#[test]
fn cash_wad_bobs_twice_and_sways_once_from_mid_bob() {
    let (gltf, bin) = chunks(GLB);
    let (times, moves) = keys(&gltf, bin, "translation", 3);
    let heights: Vec<f32> = moves.chunks(3).map(|t| t[1]).collect();
    assert!(
        (heights[0] - REST).abs() < 1e-6,
        "the loop starts at mid-bob"
    );
    let at = |seconds: f32| {
        times
            .iter()
            .position(|t| (t - seconds).abs() < 1e-4)
            .unwrap_or_else(|| panic!("no key at {seconds} s"))
    };
    // Two cycles: highest at 1/8 and 5/8 of the loop, lowest at 3/8 and 7/8.
    for (seconds, height) in [
        (0.6, REST + BOB),
        (1.8, REST - BOB),
        (3.0, REST + BOB),
        (4.2, REST - BOB),
        (2.4, REST),
    ] {
        assert!(
            (heights[at(seconds)] - height).abs() < 1e-5,
            "{seconds} s: {}",
            heights[at(seconds)]
        );
    }
    let span = heights
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), h| (lo.min(*h), hi.max(*h)));
    assert!((span.0 - (REST - BOB)).abs() < 1e-5 && (span.1 - (REST + BOB)).abs() < 1e-5);
    assert!(
        moves.chunks(3).all(|t| t[0] == 0. && t[2] == 0.),
        "it only bobs"
    );

    let (_, turns) = keys(&gltf, bin, "rotation", 4);
    let degrees: Vec<f32> = turns
        .chunks(4)
        .map(|q| {
            assert!(
                q[0].abs() < 1e-6 && q[1].abs() < 1e-6,
                "about the depth axis only"
            );
            2. * q[2].atan2(q[3]).to_degrees()
        })
        .collect();
    assert!(degrees[0].abs() < 1e-4, "level at the start");
    assert!((degrees[at(1.2)].abs() - SWAY_DEGREES).abs() < 1e-3);
    assert!((degrees[at(3.6)].abs() - SWAY_DEGREES).abs() < 1e-3);
    assert!(
        degrees[at(1.2)].signum() != degrees[at(3.6)].signum(),
        "one cycle"
    );
    let widest = degrees.iter().fold(0f32, |m, d| m.max(d.abs()));
    assert!((widest - SWAY_DEGREES).abs() < 1e-3, "{widest}");
}

/// The table binds these names: the root it spawns, the float, and the four bricks it
/// shows one per Cash held. None of them may be claimed as a map space.
#[test]
fn cash_wad_names_its_four_bricks_and_never_a_map_space() {
    let (gltf, _) = chunks(GLB);
    let mut names = node_names(&gltf);
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "Cash brick 1",
            "Cash brick 2",
            "Cash brick 3",
            "Cash brick 4",
            "Cash wad",
            "Cash wad float"
        ]
    );
    let roots = gltf["scenes"][0]["nodes"].as_array().unwrap();
    assert_eq!(roots.len(), 1);
    assert_eq!(gltf["nodes"][index(&roots[0])]["name"], "Cash wad");
    for key in ["cameras", "lights"] {
        assert!(gltf.get(key).is_none(), "no {key}");
    }
    let spaces: Vec<_> = Game::opening()
        .observe()
        .spaces
        .into_iter()
        .map(|s| s.id)
        .collect();
    let named = |key: &str| {
        gltf[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| item["name"].as_str())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let meshes = named("meshes");
    let mut all = [named("scenes"), named("nodes"), meshes.clone()].concat();
    for mesh in &meshes {
        all.extend(named("materials").iter().map(|m| format!("{mesh}.{m}")));
    }
    for name in &all {
        assert!(!spaces.contains(name), "region binding would claim {name}");
    }
}

/// A missing or changed wad refuses at launch like the bell: its manifest lists the
/// shipped bytes and is admitted with every other.
#[test]
fn cash_wad_is_admitted_at_launch() {
    let line = format!("{:x}  art/atlas/atlas-cash-wad.glb", Sha256::digest(GLB));
    assert_eq!(assets::CASH_MANIFEST.lines().collect::<Vec<_>>(), [line]);
    assert!(assets::MANIFESTS.contains(&assets::CASH_MANIFEST));
}
