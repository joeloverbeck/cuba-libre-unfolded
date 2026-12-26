use super::*;

fn manifesto(app: &mut Native) {
    card_advance::finish_event(&app.save, "shaded");
    app.launch_size("3840x2160");
    app.choose("advance-card");
    for action in ["government:pass", "syndicate:pass"] {
        let revision = app.revision();
        app.activate(&format!("option:{action}"), revision);
        app.choose(action);
    }
    app.choose("advance-card");
    for action in ["m26:event", "manifesto:decline"] {
        let revision = app.revision();
        app.activate(&format!("option:{action}"), revision);
        app.choose(action);
    }
}

fn preview(app: &mut Native, action: &str) -> Value {
    let revision = app.revision();
    app.activate("space:havana", revision);
    app.activate(&format!("popover:row:{action}"), revision);
    app.table()
}

fn flights(view: &Value) -> &[Value] {
    view["table"]["force_travel"]
        .as_array()
        .expect("the seat reports the moving forces")
}

fn activate_unsettled(app: &mut Native, component: &str) -> Value {
    let revision = app.revision();
    app.request(
        json!({"op":"activate","revision":revision,"component":component}),
        true,
    );
    app.observe()
}

fn point(value: &Value) -> [f32; 2] {
    let p = value.as_array().unwrap();
    [p[0].as_f64().unwrap() as f32, p[1].as_f64().unwrap() as f32]
}

fn solid_center(view: &Value, name: &str) -> Option<[f32; 2]> {
    view["table"]["controls"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == format!("piece:{name}"))
        .map(|c| point(&c["position"]))
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; follows two Base factions in Havana"]
fn native_manifesto_keeps_the_resident_base_in_place() {
    let mut app = available_forces::unlaunched("manifesto-base-slots-", "issue-273");
    manifesto(&mut app);
    app.pick("havana", "manifesto:place:havana:guerrilla-base");
    app.pick("havana", "manifesto:place:havana:guerrilla-guerrilla");
    let directorio = "havana Directorio Base Ordinary";
    let government = "havana Government Base Ordinary";
    let before = app.table();
    let original = solid_center(&before, directorio).expect("Directorio Base is on the board");
    assert!(solid_center(&before, government).is_none());

    let choice = preview(&mut app, "manifesto:place:havana:troops-base");
    assert_eq!(choice["observation"]["owner"], "Government");
    let committed = activate_unsettled(&mut app, "popover:commit");
    assert_eq!(
        solid_center(&committed, directorio),
        Some(original),
        "the arrival must leave the first Base in its own slot"
    );
    let arrived = app.advance(60);
    assert_eq!(solid_center(&arrived, directorio), Some(original));
    let arrival = solid_center(&arrived, government).expect("Government Base landed");
    assert!(distance(arrival, original) > 10.);
    assert!(flights(&arrived).is_empty());

    app.quit();
    app.launch_size("3840x2160");
    let restored = app.observe();
    assert_eq!(restored["observation"], arrived["observation"]);
    assert_eq!(solid_center(&restored, directorio), Some(original));
    assert_eq!(solid_center(&restored, government), Some(arrival));
    assert!(flights(&restored).is_empty());
    app.quit();
}
