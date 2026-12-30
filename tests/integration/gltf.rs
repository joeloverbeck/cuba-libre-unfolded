//! Reading a shipped GLB independently of Bevy's loader, for the tests of the Terror
//! bell (`terror_token`), the Sabotage ruins (`sabotage_ruins`) and the Cash wad
//! (`cash_wad`).
use serde_json::Value;

/// glTF accessor component type for 32-bit floats.
const GLTF_FLOAT: u64 = 5126;

fn u32_at(glb: &[u8], at: usize) -> usize {
    let bytes = glb.get(at..at + 4).expect("GLB truncated");
    u32::from_le_bytes(bytes.try_into().unwrap()) as usize
}

pub(super) fn index(value: &Value) -> usize {
    value.as_u64().expect("glTF index") as usize
}

/// The JSON and binary chunks of a GLB container.
pub(super) fn chunks(glb: &'static [u8]) -> (Value, &'static [u8]) {
    assert_eq!(&glb[0..4], b"glTF");
    assert_eq!(u32_at(glb, 4), 2, "glTF 2.0");
    assert_eq!(u32_at(glb, 8), glb.len(), "header length matches the file");
    let json = u32_at(glb, 12);
    assert_eq!(&glb[16..20], b"JSON");
    let gltf = serde_json::from_slice(&glb[20..20 + json]).unwrap();
    let bin = 20 + json;
    assert_eq!(&glb[bin + 4..bin + 8], b"BIN\0");
    let data = glb
        .get(bin + 8..bin + 8 + u32_at(glb, bin))
        .expect("BIN chunk truncated");
    (gltf, data)
}

/// An accessor's float components, which must come `width` to an element.
pub(super) fn floats(gltf: &Value, bin: &[u8], accessor: &Value, width: usize) -> Vec<f32> {
    let accessor = &gltf["accessors"][index(accessor)];
    assert_eq!(accessor["componentType"], GLTF_FLOAT, "float components");
    let actual = match accessor["type"].as_str().unwrap() {
        "SCALAR" => 1,
        "VEC3" => 3,
        "VEC4" => 4,
        other => panic!("unexpected accessor type {other}"),
    };
    assert_eq!(actual, width, "accessor width");
    let view = &gltf["bufferViews"][index(&accessor["bufferView"])];
    assert!(view.get("byteStride").is_none(), "tightly packed");
    let start = (view["byteOffset"].as_u64().unwrap_or(0)
        + accessor["byteOffset"].as_u64().unwrap_or(0)) as usize;
    let length = index(&accessor["count"]) * width * 4;
    bin.get(start..start + length)
        .expect("accessor outside the BIN chunk")
        .as_chunks::<4>()
        .0
        .iter()
        .map(|bytes| f32::from_le_bytes(*bytes))
        .collect()
}
