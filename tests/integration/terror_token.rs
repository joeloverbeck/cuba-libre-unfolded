//! The shipped Terror bell: one seamless clip, and no glTF name that region binding
//! could claim as a map space. The GLB is read here independently of Bevy's loader.
use crate::gltf::{chunks, floats, index};
use cuba_libre_unfolded::Game;

const GLB: &[u8] = include_bytes!("../../art/atlas/atlas-terror-token.glb");
/// The authored loop length, in seconds.
const LOOP_SECONDS: f32 = 3.6;

#[test]
fn terror_bell_is_one_clip_whose_last_key_repeats_its_first() {
    let (gltf, bin) = chunks(GLB);
    let animations = gltf["animations"].as_array().unwrap();
    assert_eq!(animations.len(), 1, "every bell plays one clip");
    let clip = &animations[0];
    let channels = clip["channels"].as_array().unwrap();
    assert!(!channels.is_empty());
    for channel in channels {
        let target = &channel["target"];
        let node = &gltf["nodes"][index(&target["node"])]["name"];
        let sampler = &clip["samplers"][index(&channel["sampler"])];
        assert_eq!(sampler["interpolation"], "LINEAR", "{node}");
        let times = floats(&gltf, bin, &sampler["input"], 1);
        assert_eq!(times.first(), Some(&0.0), "{node} starts the loop");
        let end = *times.last().unwrap();
        assert!(
            (end - LOOP_SECONDS).abs() < 1e-6,
            "{node} ends exactly one loop later, with the wrap key: {end}"
        );
        let width = match target["path"].as_str().unwrap() {
            "rotation" => 4,
            "translation" | "scale" => 3,
            other => panic!("{node} animates unsupported {other}"),
        };
        let values = floats(&gltf, bin, &sampler["output"], width);
        assert_eq!(values.len(), times.len() * width);
        assert_eq!(
            values[..width],
            values[values.len() - width..],
            "{node} {} wraps without a jump",
            target["path"]
        );
    }
}

#[test]
fn terror_bell_names_never_bind_as_map_spaces() {
    let (gltf, _) = chunks(GLB);
    let spaces: Vec<_> = crate::terror_chosen(Game::opening())
        .observe()
        .spaces
        .into_iter()
        .map(|s| s.id)
        .collect();
    // Bevy names spawned entities after scenes, nodes, meshes and
    // `{mesh}.{material}` pairs; the app's region binding matches any Name.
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
    let mut names = [named("scenes"), named("nodes"), meshes.clone()].concat();
    for mesh in &meshes {
        names.extend(named("materials").iter().map(|m| format!("{mesh}.{m}")));
    }
    assert!(!names.is_empty());
    for name in &names {
        assert!(
            !spaces.contains(name),
            "region binding would claim bell entity {name}"
        );
    }
}
