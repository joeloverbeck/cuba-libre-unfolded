//! The three shipped Sabotage ruins (#863), one for each economic center: each a still
//! building under smoke and fire that loop without a jump, small enough for its gold disc.
use crate::{
    gltf::{chunks, floats, index},
    terror_token::{assert_never_binds_as_a_map_space, moved_by_one_seamless_loop},
};

/// Each ruin's file, and the name of the building in it.
const RUINS: [(&[u8], &str); 3] = [
    (
        include_bytes!("../../art/atlas/atlas-sabotage-barn.glb"),
        "Barn",
    ),
    (
        include_bytes!("../../art/atlas/atlas-sabotage-factory.glb"),
        "Factory",
    ),
    (
        include_bytes!("../../art/atlas/atlas-sabotage-mill.glb"),
        "Mill",
    ),
];

#[test]
fn a_ruin_burns_in_one_clip_whose_last_key_repeats_its_first() {
    for (glb, building) in RUINS {
        let (gltf, _) = chunks(glb);
        // The table lets the pointer through smoke and fire, which it knows by their meshes'
        // names, so everything that moves must have such a mesh and the building must not.
        let burning = |node: &str| {
            let nodes = gltf["nodes"].as_array().unwrap();
            let node = nodes.iter().find(|other| other["name"] == node).unwrap();
            let mesh = &gltf["meshes"][index(&node["mesh"])]["name"];
            ["Smoke ", "Flame", "Glow "]
                .iter()
                .any(|part| mesh.as_str().unwrap().starts_with(part))
        };
        for moved in moved_by_one_seamless_loop(glb, 3.6) {
            assert!(burning(&moved), "the {building}'s {moved} moves");
        }
        assert!(!burning(building), "{building}");
        for absent in ["cameras", "images", "extensionsUsed"] {
            assert!(gltf.get(absent).is_none(), "{building} has {absent}");
        }
    }
}

#[test]
fn a_ruins_names_never_bind_as_map_spaces() {
    for (glb, _) in RUINS {
        assert_never_binds_as_a_map_space(glb);
    }
}

/// The building stands on the top of a disc of radius 0.28, as the map file has it, and leaves
/// its rim bare. The table widens the map and the ruin alike.
#[test]
fn a_ruins_building_stands_within_the_gold_discs_rim() {
    for (glb, building) in RUINS {
        let (gltf, bin) = chunks(glb);
        let nodes = gltf["nodes"].as_array().unwrap();
        let node = nodes.iter().find(|node| node["name"] == building).unwrap();
        assert!(node.get("scale").is_none(), "{building} is at its own size");
        let part = |key: &str, i: usize| node[key][i].as_f64().unwrap() as f32;
        // It is turned about the vertical alone.
        let (sin, cos) = (2. * part("rotation", 1).atan2(part("rotation", 3))).sin_cos();
        let (dx, dz) = (part("translation", 0), part("translation", 2));
        let (mut reach, mut lowest) = (0_f32, f32::MAX);
        let mesh = &gltf["meshes"][index(&node["mesh"])];
        for part in mesh["primitives"].as_array().unwrap() {
            let points = floats(&gltf, bin, &part["attributes"]["POSITION"], 3);
            for [x, y, z] in points.as_chunks::<3>().0 {
                let [x, z] = [x * cos + z * sin + dx, z * cos - x * sin + dz];
                reach = reach.max(x.hypot(z));
                lowest = lowest.min(*y);
            }
        }
        assert!((0.2..0.27).contains(&reach), "{building} reaches {reach}");
        assert!(lowest.abs() < 0.004, "{building} starts at {lowest}");
    }
}
