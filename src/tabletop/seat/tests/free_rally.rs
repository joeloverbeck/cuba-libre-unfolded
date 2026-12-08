//! #504 multi-Base free Rally map selection on the rendered 3840×2160 table.
//!
//! Starts from the untouched prepared opening on card 17 (*Alberto Bayo*) and
//! prepares a second 26July Base + two Active 26July Guerrillas in Havana (Active
//! Support +2, one open Syndicate Casino) from Available Forces in memory only via
//! `Session::prepare_rule_fixture` (never saved). Exercises pointer map selection
//! on Havana (Base exchange keeping Active Support unchanged) and keyboard Tab/Enter
//! map selection on Sierra Maestra (placing 4 Underground Guerrillas), verifying
//! map highlights, zero space rows in the right-hand panel, popover previews, and
//! 2nd Eligible handoff to Directorio.
use super::*;
use crate::{Faction, Game, Group, Kind, State};
use std::fs;
use std::path::Path;

fn evidence(prefix: &str) -> PathBuf {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-504".into());
    fs::create_dir_all(&evidence).unwrap();
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap()
}

fn act(seat: &mut shared::Seat<Table>, app: &mut App, request: Value) -> Value {
    let reply = ask(seat, app, request.clone());
    assert!(
        reply["status"]
            .as_str()
            .is_some_and(|s| matches!(s, "activated" | "pressed" | "pointed" | "ok")),
        "request failed: {request} -> {reply}"
    );
    ask(seat, app, json!({"op":"settle"}))
}

fn tab_to(seat: &mut shared::Seat<Table>, app: &mut App, rev: u64, target: &str) -> Value {
    for _ in 0..48 {
        let view = act(seat, app, json!({"op":"key","revision":rev,"key":"Tab"}));
        if view["table"]["choice"]["focus"].as_str() == Some(target) {
            return view;
        }
    }
    let last = settled(seat, app);
    panic!(
        "Tab never reached `{target}` at rev {rev}; last focus {:?}, controls {:?}",
        last["table"]["choice"]["focus"], last["table"]["controls"]
    );
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and a working Vulkan renderer; inspect retained multi-Base captures"]
fn native_prepared_multi_base_free_rally_selects_spaces_on_map_by_pointer_and_keyboard() {
    let root = evidence("multi-base-free-rally-");
    let save = root.join("opening.json");
    let played = Session::create_seeded(&save, 5).unwrap();
    drop(played);
    let saved_bytes = fs::read(&save).unwrap();
    let cards = PathBuf::from(std::env::var_os("CUBA_TEST_CARDS").expect("Set CUBA_TEST_CARDS"));
    let (mut app, mut seat) = table(&cards, &save, UVec2::new(3840, 2160));
    app.world_mut()
        .resource_mut::<Play>()
        .session
        .as_mut()
        .unwrap()
        .prepare_rule_fixture(|game: &mut Game| {
            let havana = game.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
            havana.pieces.push(Group {
                faction: Faction::M26,
                kind: Kind::Base,
                state: State::Ordinary,
                count: 1,
            });
            havana.pieces.push(Group {
                faction: Faction::M26,
                kind: Kind::Guerrilla,
                state: State::Active,
                count: 2,
            });
            for group in &mut game.available {
                if group.faction == Faction::M26 && group.kind == Kind::Base {
                    group.count -= 1;
                }
                if group.faction == Faction::M26 && group.kind == Kind::Guerrilla {
                    group.count -= 2;
                }
            }
        });
    ask(&mut seat, &mut app, json!({"op":"advance","steps":2}));
    let opening = ask(&mut seat, &mut app, json!({"op":"settle"}));
    let r0 = opening["observation"]["revision"].as_u64().unwrap();

    // Open unshaded Event and grant Rally to 26July (two qualifying Base spaces).
    act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":r0,"component":"option:event:unshaded"}),
    );
    act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":r0,"choice":format!("{r0}:event:unshaded")}),
    );
    let r1 = r0 + 1;
    act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":r1,"component":"option:rally:beneficiary:26july"}),
    );
    let multi = act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":r1,"choice":format!("{r1}:rally:beneficiary:26july")}),
    );
    let r2 = r0 + 2;
    assert_eq!(multi["observation"]["revision"], r2);
    assert_eq!(multi["observation"]["owner"], "M26");
    assert_eq!(multi["observation"]["executing"], "M26");

    // Foundation 2: both qualifying Base spaces are Selectable on the map, and NO space
    // row appears in the right-hand panel (only transfer & remove side options).
    let selectable: Vec<&str> = multi["table"]["map_targets"]
        .as_array()
        .expect("map_targets active")
        .iter()
        .filter(|t| t["state"] == "selectable")
        .map(|t| t["space"].as_str().unwrap())
        .collect();
    assert_eq!(selectable, ["havana", "sierra-maestra"]);
    let panel_controls: Vec<&str> = multi["table"]["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["name"].as_str())
        .filter(|n| n.starts_with("option:"))
        .collect();
    assert_eq!(panel_controls, ["option:transfer", "option:remove"]);

    // 1. Pointer selection: click Havana on the map -> opens Free Rally space popover.
    let havana_pop = act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":r2,"component":"space:havana"}),
    );
    let card = &havana_pop["table"]["popover"]["card"];
    assert_eq!(card["title"], "Havana", "{card}");
    assert!(
        card["subtitle"]
            .as_str()
            .unwrap()
            .contains("26July free Rally · 0 Resources (as if Neutral)"),
        "{card}"
    );
    // Select Base exchange row (`rally:havana:base:0`) by pointer, capture 4K PNG, commit.
    let base_selected = act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":r2,"component":"popover:row:rally:havana:base:0"}),
    );
    let base_id = format!("{r2}:rally:havana:base:0");
    assert!(
        base_selected["table"]["popover"]["card"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["chosen"] == true
                && r["choice"] == base_id
                && r["button"] == "Free · Place a Base"),
        "{}",
        base_selected["table"]["popover"]["card"]
    );
    let havana_png = root.join("multi-base-havana-popover-4k.png");
    ask(
        &mut seat,
        &mut app,
        json!({"op":"capture","path":havana_png.to_string_lossy()}),
    );
    let after_havana = act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":r2,"component":"popover:commit"}),
    );
    let r3 = r0 + 3;
    assert_eq!(after_havana["observation"]["revision"], r3);
    // Havana keeps Active Support (+2), is now NotInvolved, and Sierra Maestra remains Selectable.
    let havana_support = after_havana["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "havana")
        .unwrap()["support"]
        .as_i64()
        .unwrap();
    assert_eq!(havana_support, 2);
    let remaining_selectable: Vec<&str> = after_havana["table"]["map_targets"]
        .as_array()
        .expect("map_targets still active for remaining space")
        .iter()
        .filter(|t| t["state"] == "selectable")
        .map(|t| t["space"].as_str().unwrap())
        .collect();
    assert_eq!(remaining_selectable, ["sierra-maestra"]);

    // 2. Keyboard selection: Tab onto `space:sierra-maestra`, Enter opens its popover,
    // Tab to `popover:row:rally:sierra-maestra:place:4`, Enter selects it, capture 4K PNG,
    // Tab to `popover:commit`, Enter commits!
    tab_to(&mut seat, &mut app, r3, "space:sierra-maestra");
    let sierra_pop = act(
        &mut seat,
        &mut app,
        json!({"op":"key","revision":r3,"key":"Enter","focused":"space:sierra-maestra"}),
    );
    assert_eq!(
        sierra_pop["table"]["popover"]["card"]["title"],
        "Sierra Maestra"
    );
    tab_to(
        &mut seat,
        &mut app,
        r3,
        "popover:row:rally:sierra-maestra:place:4",
    );
    let place4_sel = act(
        &mut seat,
        &mut app,
        json!({
            "op":"key",
            "revision":r3,
            "key":"Enter",
            "focused":"popover:row:rally:sierra-maestra:place:4"
        }),
    );
    let place4_id = format!("{r3}:rally:sierra-maestra:place:4");
    assert!(
        place4_sel["table"]["popover"]["card"]["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["chosen"] == true && r["choice"] == place4_id),
        "{}",
        place4_sel["table"]["popover"]["card"]
    );
    let sierra_png = root.join("multi-base-sierra-keyboard-popover-4k.png");
    ask(
        &mut seat,
        &mut app,
        json!({"op":"capture","path":sierra_png.to_string_lossy()}),
    );
    tab_to(&mut seat, &mut app, r3, "popover:commit");
    let finished = act(
        &mut seat,
        &mut app,
        json!({"op":"key","revision":r3,"key":"Enter","focused":"popover:commit"}),
    );
    assert_eq!(finished["observation"]["revision"], r0 + 4);
    assert_eq!(finished["observation"]["owner"], "Directorio");
    assert_eq!(finished["observation"]["eligibility"]["m26_box"], "Event");
    let sierra_support = finished["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "sierra-maestra")
        .unwrap()["support"]
        .as_i64()
        .unwrap();
    assert_eq!(sierra_support, -2);
    // Rule fixture never mutates the underlying played save on disk.
    assert_eq!(fs::read(&save).unwrap(), saved_bytes);
    let _ = Path::new(&havana_png);
    eprintln!("Multi-Base free Rally evidence: {}", root.display());
}
