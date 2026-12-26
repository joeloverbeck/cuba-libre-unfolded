//! #170: a space's hover tag says why the space is in its state for the open decision.
use super::*;

/// Rests the pointer on `space`, reads its tag and its drawn line, and keeps a 1:1
/// crop of the tag. `reason` is the line expected, or `None` for a tag without one.
pub(super) fn hover(app: &mut Native, space: &str, state: &str, reason: Option<&str>, name: &str) {
    app.point("area:propaganda");
    let view = app.point(&format!("space:{space}"));
    let status = view["table"]["status"].clone();
    assert_eq!(status["space"], space, "{}", view["table"]);
    let target = view["table"]["map_targets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["space"] == space)
        .unwrap()
        .clone();
    assert_eq!(target["state"], state, "{space}");
    assert_eq!(status["reason"].as_str(), reason, "{space}");
    // The authority supplies the line: the seat reads the same words in the
    // observation.
    let supplied = view["observation"]["space_reasons"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["space"] == space)
        .map(|r| r["reason"].as_str().unwrap().to_owned());
    assert_eq!(supplied.as_deref(), reason, "{space}");
    assert_status_geometry(&status);
    let tag = rect_of(&status["bounds"]);
    if reason.is_some() {
        let row = rect_of(&status["reason_bounds"]);
        // The row is the tag's last, and the tag still keeps off every area.
        assert!((row[3] - tag[3]).abs() <= 1., "{space}: {row:?} {tag:?}");
    } else {
        let drawn: Vec<&Value> = view["table"]["status_text"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| t["reason"] == true)
            .collect();
        assert!(drawn.is_empty(), "{}", view["table"]["status_text"]);
        assert!(status["reason_bounds"].is_null());
    }
    app.capture(name);
    let capture = image::open(app.root.join(format!("{name}.png"))).unwrap();
    let x = (tag[0] - 40.).max(0.) as u32;
    let y = (tag[1] - 40.).max(0.) as u32;
    let w = ((tag[2] - tag[0]) + 80.).min(3840. - x as f64) as u32;
    let h = ((tag[3] - tag[1]) + 80.).min(2160. - y as f64) as u32;
    capture
        .crop_imm(x, y, w, h)
        .save(app.root.join(format!("{name}-tag.png")))
        .unwrap();
}
