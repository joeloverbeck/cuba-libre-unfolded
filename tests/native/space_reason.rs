//! #170: a space's hover tag says why the space is in its state for the open
//! decision, in one line of the tag's text style, in the rules authority's words. One
//! space of each state is hovered during Terror and during Assault, at the owner's
//! display, and each tag is captured.
//!
//! Expected lines are worked from the rules on the accepted tactical handoff's position
//! (`docs/research/tactical-slice-handoff.md`), not read from the implementation:
//! - **Terror** (R 3.3.4: 1 Resource and an Underground Guerrilla a space; R 4.3.3:
//!   Kidnap in a space selected for Terror). 26July starts with 0, so Oriente waits
//!   for a transfer; Santiago may open Kidnap (2 Guerrillas outnumber 1 Police) and is
//!   selectable. Only Santiago and Oriente hold Underground 26July Guerrillas. Seed 2's
//!   Kidnap roll is 5, which owes Santiago's Terror; it then pays 1.
//! - **Assault** (R 3.2.4, 6.3.1: 2 Resources a space at Firm). Government has 1
//!   Resource after the roll: Havana (6 Troops, 4 Police; Syndicate's open Casino) is
//!   blocked until a transfer. Matanzas holds no piece. Sierra Maestra, Mountain, holds
//!   no Troops. After a 3-Resource transfer Government has 4 and Havana is selectable;
//!   Santiago (2 Troops, 1 Police; 2 Active 26July Guerrillas) is then paid for.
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
        // `Native::received` already checked single-line `reason_bounds` fit on settle.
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
