//! A positive Assassinate in the existing in-process, non-persisted rule fixture seam.
use super::{the_twelve::act, *};
use crate::{game::prepare_cash_and_casinos, save::Session};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

fn request(seat: &mut shared::Seat<Table>, app: &mut App, path: &Path, body: Value) -> Value {
    let path = path.to_owned();
    let reader = thread::spawn(move || {
        let mut socket = UnixStream::connect(path).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(15)))
            .unwrap();
        writeln!(socket, "{body}").unwrap();
        let mut reply = String::new();
        BufReader::new(socket).read_line(&mut reply).unwrap();
        serde_json::from_str::<Value>(&reply).unwrap()
    });
    let deadline = Instant::now() + Duration::from_secs(15);
    while !reader.is_finished() {
        assert!(Instant::now() < deadline, "the faction seat did not answer");
        ask(seat, app, json!({"op":"advance","steps":1}));
    }
    reader.join().unwrap()
}

fn component(seat: &mut shared::Seat<Table>, app: &mut App, id: &str) -> Value {
    let at = settled(seat, app)["observation"]["revision"]
        .as_u64()
        .unwrap();
    act(
        seat,
        app,
        json!({"op":"activate","revision":at,"component":id}),
    )
}

fn option(seat: &mut shared::Seat<Table>, app: &mut App, action: &str) -> Value {
    let pinned = component(seat, app, &format!("option:{action}"));
    let at = pinned["observation"]["revision"].as_u64().unwrap();
    act(
        seat,
        app,
        json!({"op":"activate","revision":at,"choice":format!("{at}:{action}")}),
    )
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; positive Assassinate rule fixture at 4K"]
fn native_prepared_assassinate_moves_cash_through_both_faction_seats() {
    let run = tempfile::tempdir().unwrap();
    let save = run.path().join("played.json");
    let socket = save.with_extension("sock");
    drop(Session::create_seeded(&save, 5).unwrap());
    let played = fs::read(&save).unwrap();
    let cards = PathBuf::from(std::env::var_os("CUBA_TEST_CARDS").unwrap());
    let (mut app, mut seat) = table(&cards, &save, UVec2::new(3840, 2160));
    app.world_mut()
        .resource_mut::<Play>()
        .session
        .as_mut()
        .unwrap()
        .prepare_rule_fixture(prepare_cash_and_casinos);
    table_changed(&mut app);
    ask(&mut seat, &mut app, json!({"op":"advance","steps":2}));
    // Pass begins Directorio's report on the prepared board.
    option(&mut seat, &mut app, "pass");
    option(&mut seat, &mut app, "directorio:terror");
    component(&mut seat, &mut app, "space:camaguey-province");
    component(&mut seat, &mut app, "popover:commit");
    option(&mut seat, &mut app, "directorio:assassinate");
    component(&mut seat, &mut app, "space:camaguey-province");
    component(&mut seat, &mut app, "popover:commit");
    let target = option(
        &mut seat,
        &mut app,
        "directorio:assassinate:target:government:troops:1",
    );
    assert_eq!(target["observation"]["owner"], "Government");
    let at = target["observation"]["revision"].as_u64().unwrap();
    act(
        &mut seat,
        &mut app,
        json!({"op":"key","revision":at,"key":"F1"}),
    );
    let government = request(
        &mut seat,
        &mut app,
        &socket,
        json!({"op":"join","faction":"government"}),
    );
    assert_eq!(government["status"], "joined", "{government}");
    let remove = request(
        &mut seat,
        &mut app,
        &socket,
        json!({"op":"choose","player":government["player"],
        "revision":at,"id":format!("{at}:directorio:assassinate:cash:remove")}),
    );
    assert_eq!(remove["status"], "applied", "{remove}");
    let pending = settled(&mut seat, &mut app);
    assert_eq!(pending["observation"]["owner"], "Directorio");
    let at = pending["observation"]["revision"].as_u64().unwrap();
    act(
        &mut seat,
        &mut app,
        json!({"op":"key","revision":at,"key":"F3"}),
    );
    let directorio = request(
        &mut seat,
        &mut app,
        &socket,
        json!({"op":"join","faction":"directorio"}),
    );
    assert_eq!(directorio["status"], "joined", "{directorio}");
    let committed = request(
        &mut seat,
        &mut app,
        &socket,
        json!({"op":"choose","player":directorio["player"],
        "revision":at,"id":format!("{at}:directorio:assassinate:commandeer:directorio:active")}),
    );
    assert_eq!(committed["status"], "applied", "{committed}");
    let result = settled(&mut seat, &mut app);
    assert_eq!(result["observation"]["special_activity"], "Assassinate");
    let space = result["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["id"] == "camaguey-province")
        .unwrap();
    assert_eq!(space["cash"][0]["faction"], "Directorio");
    assert_eq!(space["cash"][0]["cash"], 2);
    let at = result["observation"]["revision"].as_u64().unwrap();
    let finish = request(
        &mut seat,
        &mut app,
        &socket,
        json!({"op":"choose","player":directorio["player"],
        "revision":at,"id":format!("{at}:directorio:terror:finish")}),
    );
    assert_eq!(finish["status"], "applied", "{finish}");
    let edition = settled(&mut seat, &mut app);
    let report = &edition["table"]["newspaper"]["open"]["report"];
    let article = report["articles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|article| article["title"] == "Assassinate in Camagüey Province")
        .unwrap();
    assert!(article["lines"].to_string().contains("2 Cash"), "{article}");
    assert!(
        article["lines"]
            .to_string()
            .contains("Directorio owns 2 Cash"),
        "{article}"
    );
    assert_eq!(fs::read(&save).unwrap(), played);
    // The variable may be unset: `scripts/native` exports a default only from a worktree,
    // so README's `scripts/native` from a clone runs this without it (#605).
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-549".into());
    fs::create_dir_all(&evidence).unwrap();
    let capture = tempfile::Builder::new()
        .prefix("prepared-assassinate-")
        .tempdir_in(evidence)
        .unwrap()
        .keep();
    ask(
        &mut seat,
        &mut app,
        json!({"op":"capture","path":capture.join("assassinate-edition.png")}),
    );
}
