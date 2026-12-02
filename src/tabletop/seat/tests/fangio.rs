//! Unshaded *Fangio* rule fixture on the rendered 4K table (#400): prepares a City
//! already at Active Opposition (`-2`) in memory (never written to any save), opens
//! unshaded *Fangio*, verifies the already-maximal City stays choosable (`no-effect`)
//! by pointer and keyboard, distinguishes `ON COMMIT` changes from the rule note
//! explaining why no movement occurs (R 1.6.1, 5.1.3), captures the 4K popover, and
//! commits to Directorio's 2nd Eligible handoff.
use super::the_twelve::act;
use super::*;
use crate::Game;
use crate::game::the_twelve::HAVANA_TIE_ACTIONS;
use std::fs;
use std::path::Path;

fn evidence(prefix: &str) -> PathBuf {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-400".into());
    fs::create_dir_all(&evidence).unwrap();
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap()
}

fn prepared_card_21(
    root: &Path,
    edit: impl FnOnce(&mut Game),
) -> (App, shared::Seat<Table>, Vec<u8>) {
    let save = root.join("played-card-21.json");
    let mut played = Session::create_seeded(&save, Session::KIDNAP_ROLLS_1).unwrap();
    for action in HAVANA_TIE_ACTIONS.iter().copied().chain([
        "event:shaded",
        "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1",
        "syndicate:construct",
        "construct:las-villas:place",
        "end-construct",
        "advance-card",
    ]) {
        let seen = played.observe();
        let id = format!("{}:{action}", seen.revision);
        let owner = seen
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(seen.owner, |c| c.owner);
        played.submit(owner, seen.revision, &id).unwrap();
    }
    drop(played);
    let saved = fs::read(&save).unwrap();
    let cards = PathBuf::from(std::env::var_os("CUBA_TEST_CARDS").expect("Set CUBA_TEST_CARDS"));
    let (mut app, mut seat) = table(&cards, &save, UVec2::new(3840, 2160));
    app.world_mut()
        .resource_mut::<Play>()
        .session
        .as_mut()
        .unwrap()
        .prepare_rule_fixture(edit);
    ask(&mut seat, &mut app, json!({"op":"advance","steps":2}));
    ask(&mut seat, &mut app, json!({"op":"settle"}));
    (app, seat, saved)
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; prepared already-maximal City popover for unshaded Fangio at 4K"]
fn native_prepared_fangio_already_active_opposition_city_states_rule_note() {
    let root = evidence("fangio-already-active-opposition-");
    let (mut app, mut seat, saved) = prepared_card_21(&root, |game| {
        game.spaces
            .iter_mut()
            .find(|s| s.id == "santiago")
            .unwrap()
            .support = -2;
    });

    // Open unshaded Fangio via panel pin + commit.
    let opening = settled(&mut seat, &mut app);
    let rev = opening["observation"]["revision"].as_u64().unwrap();
    act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":rev,"component":"option:event:unshaded"}),
    );
    let open = act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":rev,"choice":format!("{rev}:event:unshaded")}),
    );
    let open_rev = open["observation"]["revision"].as_u64().unwrap();
    assert_eq!(open_rev, rev + 1);

    // Map targets: Havana & Camagüey selectable, Santiago no-effect (still choosable!),
    // Provinces & ECs not-involved.
    let targets = open["table"]["map_targets"].as_array().unwrap();
    let state_of = |id: &str| {
        targets.iter().find(|t| t["space"] == id).unwrap()["state"]
            .as_str()
            .unwrap()
    };
    assert_eq!(state_of("havana"), "selectable");
    assert_eq!(state_of("camaguey-city"), "selectable");
    assert_eq!(state_of("santiago"), "no-effect");
    assert_eq!(state_of("la-habana"), "not-involved");
    assert_eq!(state_of("ec-pinar-la-habana"), "not-involved");

    // Verify Santiago's fixed space-tag reason fits strictly on one line inside reason_bounds.
    act(
        &mut seat,
        &mut app,
        json!({"op":"point","revision":open_rev,"component":"area:propaganda"}),
    );
    let hovered = act(
        &mut seat,
        &mut app,
        json!({"op":"point","revision":open_rev,"component":"space:santiago"}),
    );
    let status = &hovered["table"]["status"];
    assert_eq!(status["space"], "santiago");
    assert_eq!(status["reason"], "Active Opposition · no shift");
    let drawn_reasons: Vec<&Value> = hovered["table"]["status_text"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["reason"] == true)
        .collect();
    assert_eq!(
        drawn_reasons.len(),
        1,
        "{}",
        hovered["table"]["status_text"]
    );
    assert_eq!(drawn_reasons[0]["text"], "Active Opposition · no shift");
    let to_rect = |v: &Value| {
        let a = v.as_array().unwrap();
        [
            a[0].as_f64().unwrap(),
            a[1].as_f64().unwrap(),
            a[2].as_f64().unwrap(),
            a[3].as_f64().unwrap(),
        ]
    };
    let row = to_rect(&status["reason_bounds"]);
    let text = to_rect(&drawn_reasons[0]["bounds"]);
    assert!(
        text[1] >= row[1] && text[3] <= row[3] && text[0] >= row[0] && text[2] <= row[2],
        "santiago: text {text:?} outside its row {row:?}"
    );
    ask(
        &mut seat,
        &mut app,
        json!({"op":"capture","path":root.join("fangio-already-active-opposition-tag.png")}),
    );
    act(
        &mut seat,
        &mut app,
        json!({"op":"point","revision":open_rev,"component":"area:propaganda"}),
    );

    // Open Santiago popover by pointer and verify clamped subtitle + ON COMMIT vs rule note.
    let popped = act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":open_rev,"component":"space:santiago"}),
    );
    let popover = &popped["table"]["popover"];
    assert_eq!(popover["space"], "santiago");
    let subtitle = popover["card"]["subtitle"].as_str().unwrap();
    assert!(
        subtitle.contains("0 levels (already Active Opposition)") && !subtitle.contains("2 levels"),
        "unexpected clamped City subtitle: {subtitle}"
    );
    let lists = popped["table"]["result_lists"].as_array().unwrap();
    let on_commit = lists
        .iter()
        .find(|l| l["kind"] == "on-commit-result")
        .expect("popover draws ON COMMIT list");
    assert_eq!(
        on_commit["items"],
        json!([
            "Records Event (R 2.3.4)",
            "Government becomes Ineligible for card 22"
        ])
    );
    let parts = popover["parts"].as_array().unwrap();
    let rule_notes: Vec<&str> = parts
        .iter()
        .filter(|p| p["line_kind"] == "rule-note")
        .filter_map(|p| p["text"].as_str())
        .collect();
    assert!(
        rule_notes
            .iter()
            .any(|t| t.contains("Already at Active Opposition")),
        "missing no-shift rule note: {rule_notes:?}"
    );
    assert!(
        rule_notes
            .iter()
            .any(|t| t.contains("Standings stay as shown")),
        "missing standings rule note: {rule_notes:?}"
    );
    ask(
        &mut seat,
        &mut app,
        json!({"op":"capture","path":root.join("fangio-already-active-opposition-popover.png")}),
    );

    // Keyboard reach: close with Escape, Tab to Santiago, reopen with Enter, Tab to
    // popover:commit, and confirm with Enter -> Directorio handoff shows no-shift record.
    let closed = act(
        &mut seat,
        &mut app,
        json!({"op":"key","revision":open_rev,"key":"Escape"}),
    );
    assert!(closed["table"]["popover"].is_null());
    let mut reached_santiago = false;
    for _ in 0..30 {
        let seen = act(
            &mut seat,
            &mut app,
            json!({"op":"key","revision":open_rev,"key":"Tab"}),
        );
        if seen["table"]["choice"]["focus"] == "space:santiago" {
            reached_santiago = true;
            break;
        }
    }
    assert!(reached_santiago, "Tab did not reach space:santiago");
    let kb_pop = act(
        &mut seat,
        &mut app,
        json!({"op":"key","revision":open_rev,"key":"Enter","focused":"space:santiago"}),
    );
    assert_eq!(kb_pop["table"]["popover"]["space"], "santiago");
    let mut reached_commit = false;
    for _ in 0..20 {
        let seen = act(
            &mut seat,
            &mut app,
            json!({"op":"key","revision":open_rev,"key":"Tab"}),
        );
        if seen["table"]["choice"]["focus"] == "popover:commit" {
            reached_commit = true;
            break;
        }
    }
    assert!(reached_commit, "Tab did not reach popover:commit");
    let handoff = act(
        &mut seat,
        &mut app,
        json!({"op":"key","revision":open_rev,"key":"Enter","focused":"popover:commit"}),
    );
    assert_eq!(handoff["observation"]["owner"], "Directorio");
    assert_eq!(
        handoff["observation"]["eligibility"]["government_box"],
        "Event"
    );
    let panel_parts = handoff["table"]["choice_parts"].as_array().unwrap();
    let panel_text = |name: &str| {
        panel_parts
            .iter()
            .find(|p| p["part"] == name)
            .unwrap_or_else(|| panic!("missing panel part {name} in {panel_parts:?}"))["text"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert!(
        panel_text("fangio-record").contains("already Active Opposition (no shift)"),
        "{}",
        panel_text("fangio-record")
    );
    assert_eq!(panel_text("fangio-standing:none"), "Standings unchanged.");
    ask(
        &mut seat,
        &mut app,
        json!({"op":"capture","path":root.join("fangio-already-active-opposition-handoff.png")}),
    );

    // Rule fixture never mutates the underlying played save.
    assert_eq!(fs::read(root.join("played-card-21.json")).unwrap(), saved);
}
