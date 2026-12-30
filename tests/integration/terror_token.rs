//! The shipped Terror bell: one seamless clip, and no glTF name that region binding
//! could claim as a map space.
use crate::gltf::{assert_never_binds_as_a_map_space, moved_by_one_seamless_loop};

const GLB: &[u8] = include_bytes!("../../art/atlas/atlas-terror-token.glb");

#[test]
fn terror_bell_is_one_clip_whose_last_key_repeats_its_first() {
    let mut moved = moved_by_one_seamless_loop(GLB, 3.6);
    moved.sort();
    assert_eq!(moved, ["Bell pivot", "Clapper pivot"]);
}

#[test]
fn terror_bell_names_never_bind_as_map_spaces() {
    assert_never_binds_as_a_map_space(GLB);
}
