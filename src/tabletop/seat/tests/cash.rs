//! Cash wads on the rendered table (#345). Each case is a rule fixture: the played
//! Havana tie at card 20 with holders prepared in memory by
//! `Session::prepare_rule_fixture`, never saved. (`tests/native/cash_transfer.rs` has
//! wads that checked decisions move.) A prepared position is first shown as a reopened
//! one is, with every wad at rest. The arrival and departure are the presentation of a
//! committed change, given to the table here as `submit` gives it.
use super::the_twelve::{act, prepared};
use super::*;
use crate::game::cash::fixture::hold;
use crate::{Faction, Game, Kind, State};
use bevy::{picking::pointer::PointerButton, time::TimeUpdateStrategy};
use std::fs;
use std::path::Path;

/// One manual-clock step, as `advance` takes it.
const STEP: f64 = 1. / 60.;
/// The authored loop: 4.8 s, 288 steps.
const LOOP_STEPS: usize = 288;

const TROOPS: (Faction, Kind, State) = (Faction::Government, Kind::Troops, State::Ordinary);
const SYNDICATE: (Faction, Kind, State) = (Faction::Syndicate, Kind::Guerrilla, State::Underground);
const POLICE: (Faction, Kind, State) = (Faction::Government, Kind::Police, State::Ordinary);
const TROOP_HOLDER: &str = "havana Government Troops Ordinary holder 1";
const SYNDICATE_HOLDER: &str = "havana Syndicate Guerrilla Underground holder 1";
const POLICE_HOLDER: &str = "havana Government Police Ordinary holder 1";
/// The tag's Cash line for the Syndicate holder of 1.
const GUERRILLA_LINE: &str = "Syndicate owns 1 Cash · Guerrilla";

/// The spaces whose map control received a click, in order.
#[derive(Resource, Default)]
struct ClickedSpaces(Vec<String>);

fn evidence(prefix: &str) -> PathBuf {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-345".into());
    fs::create_dir_all(&evidence).unwrap();
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap()
}

fn wads(view: &Value) -> Vec<Value> {
    view["table"]["wads"].as_array().unwrap().clone()
}

fn wad(view: &Value, key: &str) -> Value {
    wads(view)
        .into_iter()
        .find(|w| w["key"] == key)
        .unwrap_or_else(|| panic!("no wad {key}: {}", view["table"]["wads"]))
}

/// Advances the manual clock until the Troop holder's wad is at `frame` of its loop.
fn to_frame(seat: &mut shared::Seat<Table>, app: &mut App, view: Value, frame: usize) -> Value {
    let seek = wad(&view, TROOP_HOLDER)["seek"].as_f64().unwrap();
    let now = (seek / STEP).floor() as usize % LOOP_STEPS;
    let view = match (frame + LOOP_STEPS - now) % LOOP_STEPS {
        0 => view,
        steps => advance(seat, app, steps),
    };
    let reached = wad(&view, TROOP_HOLDER)["seek"].as_f64().unwrap() / STEP;
    assert_eq!(reached.floor() as usize, frame, "at frame {reached}");
    view
}

/// Leaves the pointer still over the Syndicate holder's wad for one loop. At every update,
/// each of 4 frames' time since an open tag makes one slow, the pointer has the wad or
/// its holder and the tag is open; at every third, the seat reads Havana and the wad's line on it. Gives
/// the last reply and the box round the wad's drawn bounds in those replies.
fn stays(seat: &mut shared::Seat<Table>, app: &mut App, what: &str) -> (Value, [f64; 4]) {
    let mut view = Value::Null;
    let mut reach = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for look in 1..=LOOP_STEPS / 12 {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            4. * STEP,
        )));
        for update in 1..=3 {
            app.update();
            let ui = app.world().resource::<Interface>();
            assert_eq!(
                (
                    ui.status.visible().map(String::as_str),
                    ui.cash_hover.as_deref()
                ),
                (Some("havana"), Some(SYNDICATE_HOLDER)),
                "{what}, {look} × 12 frames, update {update}"
            );
        }
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        view = ask(seat, app, json!({"op":"observe"}));
        let status = &view["table"]["status"];
        assert_eq!(status["space"], "havana", "{what}, {look} × 12: {status}");
        assert_eq!(
            status["cash"], GUERRILLA_LINE,
            "{what}, {look} × 12: {status}"
        );
        let [left, top, right, bottom]: [f64; 4] =
            serde_json::from_value(wad(&view, SYNDICATE_HOLDER)["bounds"].clone()).unwrap();
        reach = [
            reach[0].min(left),
            reach[1].min(top),
            reach[2].max(right),
            reach[3].max(bottom),
        ];
    }
    (view, reach)
}

/// The tag's Cash row draws `line` on one line, inside the tag and below its other rows.
fn cash_row_fits(view: &Value, line: &str) {
    let status = &view["table"]["status"];
    let row: Vec<f64> = serde_json::from_value(status["cash_bounds"].clone()).unwrap();
    let tag: Vec<f64> = serde_json::from_value(status["bounds"].clone()).unwrap();
    assert!(
        row[3] <= tag[3] + 0.5 && row[1] >= tag[1],
        "{row:?} in {tag:?}"
    );
    let scale = (row[3] - row[1]) / 36.;
    let drawn = view["table"]["status_text"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["text"] == line)
        .unwrap_or_else(|| panic!("{}", view["table"]["status_text"]))
        .clone();
    let text: Vec<f64> = serde_json::from_value(drawn["bounds"].clone()).unwrap();
    assert!(
        text[0] >= row[0] && text[2] <= row[2] && text[1] >= row[1] && text[3] <= row[3],
        "{text:?} in {row:?}"
    );
    assert!(
        text[3] - text[1] <= 17. * 1.2 * scale + 1.,
        "one line: {text:?}"
    );
}

fn rect(value: &Value) -> [u32; 4] {
    let v: Vec<f64> = value
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_f64().unwrap())
        .collect();
    [
        (v[0] - 3.).floor() as u32,
        (v[1] - 3.).floor() as u32,
        (v[2] + 3.).ceil() as u32,
        (v[3] + 3.).ceil() as u32,
    ]
}

/// Pixels that differ between two captures inside `crop`.
fn changed(first: &Path, second: &Path, crop: [u32; 4]) -> usize {
    let a = image::open(first).unwrap().to_rgb8();
    let b = image::open(second).unwrap().to_rgb8();
    assert_eq!(a.dimensions(), b.dimensions());
    let [x0, y0, x1, y1] = crop;
    (x0..x1.min(a.width()))
        .flat_map(|x| (y0..y1.min(a.height())).map(move |y| (x, y)))
        .filter(|&(x, y)| a.get_pixel(x, y) != b.get_pixel(x, y))
        .count()
}

fn advance(seat: &mut shared::Seat<Table>, app: &mut App, steps: usize) -> Value {
    assert!(steps > 0, "advance at least one step");
    let mut left = steps;
    let mut advanced = Value::Null;
    while left > 0 {
        let now = left.min(32);
        advanced = ask(seat, app, json!({"op":"advance","steps":now}));
        left -= now;
    }
    // The last advance's reply carries the whole table (#314).
    advanced
}

fn capture(seat: &mut shared::Seat<Table>, app: &mut App, root: &Path, name: &str) -> PathBuf {
    let path = root.join(format!("{name}.png"));
    ask(seat, app, json!({"op":"capture","path":path}));
    path
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; 26July Cash holder rule fixture at 4K"]
fn native_raul_cash_holder_exchange_keeps_26july_controls() {
    use crate::faction_seats::{Player, View};
    use crate::game::paid_rally::tests::raul_cash_holder_fixture;

    let root = evidence("raul-cash-holder-exchange-");
    let (fixture, _) = raul_cash_holder_fixture();
    let (mut app, mut seat, saved) = prepared(&root, |game| *game = fixture);
    let open = settled(&mut seat, &mut app);
    let click = |reply: &Value, component: &str| json!({"op":"activate", "revision":reply["observation"]["revision"], "component":component});
    let begin = |seat: &mut shared::Seat<Table>, app: &mut App, before: &Value| {
        let opened = act(seat, app, click(before, "space:sierra-maestra"));
        let exchange = act(seat, app, click(&opened, "popover:row:exchange"));
        assert!(
            exchange["table"]["popover"]["card"]["rally"]["options"]
                .as_array()
                .unwrap()
                .iter()
                .any(|option| option["summary"] == "Underground (1 Cash) + Active (1 Cash).")
        );
        let pending = act(seat, app, click(&exchange, "popover:commit"));
        assert_eq!(
            pending["table"]["popover"]["kind"], "holder-return",
            "{pending}"
        );
        assert!(
            pending["table"]["popover"]["card"]["rows"][0]["lines"]
                .to_string()
                .contains("No 26July Guerrilla stays")
        );
        pending
    };
    let choose_destinations = |seat: &mut shared::Seat<Table>, app: &mut App, pending: &Value| {
        let first = act(
            seat,
            app,
            click(
                pending,
                "popover:row:paid-rally:exchange:cash:1:government:troops",
            ),
        );
        let second = act(seat, app, click(&first, "popover:commit"));
        let to_available = act(
            seat,
            app,
            click(&second, "popover:row:paid-rally:exchange:cash:2:available"),
        );
        let ready = act(seat, app, click(&to_available, "popover:commit"));
        let card = &ready["table"]["popover"]["card"];
        assert!(
            card["subtitle"]
                .as_str()
                .unwrap()
                .starts_with("26July Rally")
        );
        let preview = &card["rally"]["preview"];
        assert_eq!(preview["resources"], json!([3, 2]));
        assert!(
            preview["cash_lines"]
                .to_string()
                .contains("Government owns it")
        );
        assert!(
            preview["cash_lines"]
                .to_string()
                .contains("Cash Available 2 → 3")
        );
        ready
    };

    let pending = begin(&mut seat, &mut app, &open);
    assert!(
        pending["table"]["choice_parts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|part| part["part"] == "pill:cash-transfer-label" && part["text"] == "INSPECT")
    );
    let view = app
        .world()
        .resource::<Play>()
        .session
        .as_ref()
        .unwrap()
        .observe();
    let m26 = View::of(&view, vec![], &[], Faction::M26, [Player::Human; 4]);
    assert!(
        m26.choices
            .iter()
            .any(|offer| offer.id.ends_with(":cash-transfer") && !offer.supported)
    );
    let pinned = act(&mut seat, &mut app, click(&pending, "option:cash-transfer"));
    let refused = act(&mut seat, &mut app, click(&pinned, "choice-commit"));
    assert_eq!(refused["observation"], pending["observation"]);
    assert_eq!(refused["table"]["slip"]["kind"], "refusal");

    // The pinned map popover may be reopened after inspecting a panel option.
    let pending = if refused["table"]["popover"]["kind"] == "holder-return" {
        refused
    } else {
        act(&mut seat, &mut app, click(&refused, "space:sierra-maestra"))
    };
    let ready = choose_destinations(&mut seat, &mut app, &pending);
    capture(&mut seat, &mut app, &root, "raul-cash-exchange-payment");
    let again = act(
        &mut seat,
        &mut app,
        click(&ready, "popover:exchange:rechoose"),
    );
    assert_eq!(again["table"]["popover"]["kind"], "holder-return");
    let mut ready = choose_destinations(&mut seat, &mut app, &again);
    let revision = ready["observation"]["revision"].as_u64().unwrap();
    for _ in 0..40 {
        if ready["table"]["choice"]["focus"] == "popover:cancel" {
            break;
        }
        ready = act(
            &mut seat,
            &mut app,
            json!({"op":"key", "revision":revision, "key":"Tab"}),
        );
    }
    assert_eq!(ready["table"]["choice"]["focus"], "popover:cancel");
    let cancelled = act(
        &mut seat,
        &mut app,
        json!({"op":"key", "revision":revision, "key":"Enter", "focused":"popover:cancel"}),
    );
    assert!(cancelled["observation"]["paid_rally"]["pending_exchange"].is_null());
    for field in ["spaces", "available", "resources"] {
        assert_eq!(cancelled["observation"][field], open["observation"][field]);
    }

    let pending = begin(&mut seat, &mut app, &cancelled);
    let ready = choose_destinations(&mut seat, &mut app, &pending);
    let committed = act(&mut seat, &mut app, click(&ready, "popover:commit"));
    assert_eq!(committed["observation"]["resources"][1], 2);
    assert_eq!(committed["observation"]["cash_available"], 3);
    let sierra = committed["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["id"] == "sierra-maestra")
        .unwrap();
    assert_eq!(sierra["cash"][0]["faction"], "Government");
    assert_eq!(sierra["cash"][0]["cash"], 1);
    assert_eq!(fs::read(root.join("played.json")).unwrap(), saved);
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; 26July Cash holder rule fixture at 4K"]
fn native_raul_own_cash_launder_is_inspection_only() {
    use crate::faction_seats::{Player, View};
    use crate::game::paid_rally::{LAUNDER_OWN, tests::raul_cash_holder_fixture};

    let root = evidence("raul-own-cash-launder-");
    let (fixture, _) = raul_cash_holder_fixture();
    let (mut app, mut seat, saved) = prepared(&root, |game| {
        *game = fixture;
        game.apply("paid-rally:sierra-maestra:flip:1").unwrap();
        game.apply("paid-rally:finish").unwrap();
    });
    let open = settled(&mut seat, &mut app);
    let revision = open["observation"]["revision"].as_u64().unwrap();
    let choices = open["table"]["choice_parts"].as_array().unwrap();
    assert!(choices.iter().any(
        |part| part["part"] == "pill:paid-rally:launder:own-label" && part["text"] == "INSPECT"
    ));
    assert!(
        !choices
            .iter()
            .any(|part| part["part"] == "option:paid-rally:launder:other-label")
    );

    let view = app
        .world()
        .resource::<Play>()
        .session
        .as_ref()
        .unwrap()
        .observe();
    let m26 = View::of(&view, vec![], &[], Faction::M26, [Player::Human; 4]);
    let offer = m26
        .choices
        .iter()
        .find(|offer| offer.id == format!("{revision}:{LAUNDER_OWN}"))
        .unwrap();
    assert!(!offer.supported);
    assert!(
        offer
            .explanation
            .contains("26July holds 2 Cash in Sierra Maestra")
    );
    let pin = act(
        &mut seat,
        &mut app,
        json!({"op":"activate", "revision":revision, "component":format!("option:{LAUNDER_OWN}")}),
    );
    assert_eq!(pin["table"]["briefing"]["title"], "Launder · 26July Cash");
    capture(&mut seat, &mut app, &root, "raul-own-cash-launder");
    let refusal = act(
        &mut seat,
        &mut app,
        json!({"op":"activate", "revision":revision, "component":"choice-commit"}),
    );
    assert_eq!(refusal["table"]["slip"]["kind"], "refusal");
    assert_eq!(refusal["observation"], open["observation"]);
    assert_eq!(fs::read(root.join("played.json")).unwrap(), saved);
}

/// The holders split from their groups and carry their wads at rest, stacked one brick
/// per Cash; one loop through the manual clock draws each wad identically, other
/// phases do not; hovering a wad or its holder names its Cash, owner and space, and a
/// still pointer keeps a wad for a whole loop without hiding what is beside it; a new
/// holder splits, then its wad fades in from above and settles; an emptied holder's
/// wad rises away as it fades.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; prepared Cash wads at 4K"]
fn native_prepared_cash_wads_split_stack_loop_and_hover() {
    let root = evidence("cash-wads-");
    eprintln!("Cash wad native evidence: {}", root.display());
    let (mut app, mut seat, saved) = prepared(&root, |game: &mut Game| {
        hold(game, "havana", TROOPS, 2);
        hold(game, "havana", SYNDICATE, 1);
    });
    let rest = settled(&mut seat, &mut app);
    assert_eq!(
        rest["table"]["settled"], true,
        "{}",
        rest["table"]["pending"]
    );
    assert_eq!(rest["observation"]["cash_available"], 1);

    // At rest, as a reopened position shows them: two wads, one brick per Cash.
    let troops = wad(&rest, TROOP_HOLDER);
    let syndicate = wad(&rest, SYNDICATE_HOLDER);
    for (w, owner, cash) in [(&troops, "Government", 2), (&syndicate, "Syndicate", 1)] {
        assert_eq!(w["motion"], "resting", "{w}");
        assert_eq!(w["opacity"], 1.);
        assert_eq!(w["owner"], owner);
        assert_eq!(w["cash"], cash);
        assert_eq!(w["bricks"], cash, "{w}");
        assert_eq!(w["root"], w["rest"]);
        assert!(w["seek"].as_f64().is_some(), "plays the loop: {w}");
    }
    // At this card 20 position Havana has 6 Troops, 4 Police, and 2 Underground
    // Guerrillas each of Directorio and the Syndicate. Each holder is its own group of
    // 1 beside the rest of its group.
    let drawn = |view: &Value, name: &str| {
        view["table"]["counts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["name"] == name)
            .map(|row| row["text"].as_str().unwrap().to_owned())
    };
    for (name, count) in [
        ("count:havana Government Troops Ordinary".to_owned(), "5"),
        (format!("count:{TROOP_HOLDER}"), "1"),
        (format!("count:{SYNDICATE_HOLDER}"), "1"),
        ("count:havana Government Police Ordinary".to_owned(), "4"),
        (
            "count:havana Syndicate Guerrilla Underground".to_owned(),
            "1",
        ),
    ] {
        assert_eq!(drawn(&rest, &name).as_deref(), Some(count), "{name}");
    }
    // The wad's root stands on its holder's top, above the remaining Troops' slot level.
    let troop_root: Vec<f64> = serde_json::from_value(troops["root"].clone()).unwrap();
    assert!(troop_root[1] > 0.3, "{troop_root:?}");
    capture(&mut seat, &mut app, &root, "at-rest");

    // One loop through the manual clock: the wad's crop is identical; a quarter and a
    // half loop on, it is not.
    let start = capture(&mut seat, &mut app, &root, "loop-start");
    let crop = rect(&troops["bounds"]);
    let seek0 = troops["seek"].as_f64().unwrap();
    let quarter = advance(&mut seat, &mut app, LOOP_STEPS / 4);
    let quarter_shot = capture(&mut seat, &mut app, &root, "loop-quarter");
    let half = advance(&mut seat, &mut app, LOOP_STEPS / 4);
    let half_shot = capture(&mut seat, &mut app, &root, "loop-half");
    let whole = advance(&mut seat, &mut app, LOOP_STEPS / 2);
    let whole_shot = capture(&mut seat, &mut app, &root, "loop-whole");
    let seek = |v: &Value| wad(v, TROOP_HOLDER)["seek"].as_f64().unwrap();
    assert!(((seek(&quarter) - seek0).rem_euclid(4.8) - 1.2).abs() < STEP);
    assert!(((seek(&half) - seek0).rem_euclid(4.8) - 2.4).abs() < STEP);
    let back = (seek(&whole) - seek0).rem_euclid(4.8);
    assert!(back.min(4.8 - back) < 1e-4, "{seek0} {}", seek(&whole));
    let seam = changed(&start, &whole_shot, crop);
    let quarter_changes = changed(&start, &quarter_shot, crop);
    let half_changes = changed(&start, &half_shot, crop);
    fs::write(
        root.join("loop.txt"),
        format!(
            "crop {crop:?}\nseek start {seek0}\nseek quarter {}\nseek half {}\nseek whole {}\nchanged pixels: whole {seam}, quarter {quarter_changes}, half {half_changes}\n",
            seek(&quarter),
            seek(&half),
            seek(&whole)
        ),
    )
    .unwrap();
    assert_eq!(seam, 0, "one loop draws the wad identically");
    assert!(
        quarter_changes > 20 && half_changes > 20,
        "{quarter_changes} {half_changes}"
    );

    // The still area that answers for a wad lets the pointer through: where the Troop
    // holder's bricks reach only at their highest, the pointer finds the wad while they
    // are at their lowest, and a click there reaches Havana on the map.
    let troop = "Government owns 2 Cash · Troop";
    let mut view = to_frame(&mut seat, &mut app, whole, 36);
    let at = view["observation"]["revision"].as_u64().unwrap();
    let bounds = |view: &Value, key: &str| -> [f64; 4] {
        serde_json::from_value(wad(view, key)["bounds"].clone()).unwrap()
    };
    let [left, highest, right, _] = bounds(&view, TROOP_HOLDER);
    let above = Vec2::new(((left + right) / 2.) as f32, (highest + 1.) as f32);
    view = to_frame(&mut seat, &mut app, view, 108);
    let [_, lowest, ..] = bounds(&view, TROOP_HOLDER);
    assert!(lowest > f64::from(above.y) + 1., "{lowest} below {above}");
    pointer(&mut app, above, PointerAction::Move { delta: Vec2::ZERO });
    advance(&mut seat, &mut app, 1);
    view = settled(&mut seat, &mut app);
    let status = &view["table"]["status"];
    assert_eq!(status["space"], "havana", "{above}: {status}");
    assert_eq!(status["cash"], troop, "{above}: {status}");
    app.insert_resource(ClickedSpaces::default());
    app.add_observer(
        |event: On<PointerClick>, controls: Query<&Control>, mut spaces: ResMut<ClickedSpaces>| {
            if let Ok(Control {
                action: Action::Space(space),
                ..
            }) = controls.get(event.entity)
            {
                spaces.0.push(space.clone());
            }
        },
    );
    for action in [
        PointerAction::Press(PointerButton::Primary),
        PointerAction::Release(PointerButton::Primary),
    ] {
        pointer(&mut app, above, action);
        advance(&mut seat, &mut app, 1);
    }
    assert_eq!(app.world().resource::<ClickedSpaces>().0, ["havana"]);
    // Off the map's pieces, the tag closes; an open one makes each frame slow.
    let [left, top, ..] = bounds(&view, SYNDICATE_HOLDER);
    let sea = Vec2::new(left as f32, top as f32 - 40.);
    pointer(&mut app, sea, PointerAction::Move { delta: Vec2::ZERO });
    view = advance(&mut seat, &mut app, 1);
    assert!(
        view["table"]["status"].is_null(),
        "{sea}: {}",
        view["table"]["status"]
    );

    // Hovering a wad or its holder: the space's tag adds the holder's Cash line. Loading
    // takes a varying number of frames, so the hovers start from set frames of the loop
    // (#707). Frame 39 is where a complete suite failed; from 185 too, the bobbing bricks
    // left the pointer before the tag opened.
    let mut reach = [0.; 4];
    for start in [39, 185] {
        view = to_frame(&mut seat, &mut app, view, start);
        for (name, line) in [
            (format!("piece:{TROOP_HOLDER} Cash"), troop),
            (format!("piece:{TROOP_HOLDER}"), troop),
            (format!("piece:{SYNDICATE_HOLDER} Cash"), GUERRILLA_LINE),
        ] {
            if start == 39 && line == GUERRILLA_LINE {
                capture(&mut seat, &mut app, &root, "hover-wad");
            }
            let pointed = ask(
                &mut seat,
                &mut app,
                json!({"op":"point","revision":at,"component":name}),
            );
            assert_eq!(
                pointed["status"], "pointed",
                "{name} from {start}: {pointed}"
            );
            view = ask(&mut seat, &mut app, json!({"op":"settle"}));
            let status = &view["table"]["status"];
            assert_eq!(status["space"], "havana", "{name} from {start}: {status}");
            assert_eq!(status["cash"], line, "{name} from {start}: {status}");
            cash_row_fits(&view, line);
        }
        // The pointer stays there for one loop, which also shows how far the wad's drawn
        // bricks reach.
        if start == 39 {
            (view, reach) = stays(&mut seat, &mut app, "where a suite failed");
        }
    }

    // A still pointer keeps the wad wherever its bricks are drawn at some frame of the
    // loop: here the highest and the lowest place they reach, a pixel inside.
    let [left, top, right, bottom] = reach;
    for (edge, y) in [("top", top + 1.), ("bottom", bottom - 1.)] {
        let position = Vec2::new(((left + right) / 2.) as f32, y as f32);
        pointer(
            &mut app,
            position,
            PointerAction::Move { delta: Vec2::ZERO },
        );
        advance(&mut seat, &mut app, 1);
        settled(&mut seat, &mut app);
        (view, _) = stays(&mut seat, &mut app, &format!("{edge} at {position}"));
    }

    // The still areas hide nothing beside them: every piece and count in Havana can
    // still be pointed at, and only a holder and its wad show a Cash line, not its count.
    let shown: Vec<String> = view["table"]["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|control| control["name"].as_str())
        .filter(|name| name.starts_with("piece:havana ") || name.starts_with("count:havana "))
        .map(str::to_owned)
        .collect();
    assert!(shown.len() >= 14, "{shown:?}");
    for name in shown {
        settled(&mut seat, &mut app);
        let pointed = ask(
            &mut seat,
            &mut app,
            json!({"op":"point","revision":at,"component":name}),
        );
        assert_eq!(pointed["status"], "pointed", "{name}: {pointed}");
        let view = ask(&mut seat, &mut app, json!({"op":"settle"}));
        let status = &view["table"]["status"];
        let line = [(TROOP_HOLDER, troop), (SYNDICATE_HOLDER, GUERRILLA_LINE)]
            .into_iter()
            .find(|(holder, _)| name.starts_with(&format!("piece:{holder}")))
            .map(|(_, line)| line);
        assert_eq!(status["space"], "havana", "{name}: {status}");
        assert_eq!(status["cash"].as_str(), line, "{name}: {status}");
    }

    // A committed change gives a Police piece 1 Cash: it splits from the 4 Police, then
    // its wad fades in from above and settles.
    let before = app
        .world()
        .resource::<Play>()
        .session
        .as_ref()
        .unwrap()
        .game()
        .clone();
    app.world_mut()
        .resource_mut::<Play>()
        .session
        .as_mut()
        .unwrap()
        .prepare_rule_fixture(|game| hold(game, "havana", POLICE, 1));
    let after = app.world().resource::<Play>().game();
    app.world_mut()
        .resource_mut::<Interface>()
        .cash
        .committed(&before, &after);
    table_changed(&mut app);
    let first = ask(&mut seat, &mut app, json!({"op":"settle","steps":1}));
    assert_eq!(first["status"], "unsettled", "{first}");
    let begun = ask(&mut seat, &mut app, json!({"op":"observe"}));
    let arriving = wad(&begun, POLICE_HOLDER);
    assert_eq!(arriving["motion"], "arriving", "{arriving}");
    assert_eq!(arriving["opacity"], 0.);
    let splitting = advance(&mut seat, &mut app, 20);
    assert_eq!(
        wad(&splitting, POLICE_HOLDER)["opacity"],
        0.,
        "waits for the split"
    );
    capture(&mut seat, &mut app, &root, "arrival-split");
    // The split takes 0.73 s; half the 0.5 s fade later the wad is half in, above.
    let fading = advance(&mut seat, &mut app, 44 + 15 - 20);
    let mid = wad(&fading, POLICE_HOLDER);
    let opacity = mid["opacity"].as_f64().unwrap();
    assert!(opacity > 0.2 && opacity < 0.8, "{mid}");
    let (y, rest_y) = (
        mid["root"][1].as_f64().unwrap(),
        mid["rest"][1].as_f64().unwrap(),
    );
    assert!(y > rest_y && y < rest_y + 0.06, "{mid}");
    capture(&mut seat, &mut app, &root, "arrival-fade");
    let landed = advance(&mut seat, &mut app, 30);
    let landed_wad = wad(&landed, POLICE_HOLDER);
    assert_eq!(landed_wad["motion"], "resting", "{landed_wad}");
    assert_eq!(landed_wad["opacity"], 1.);
    assert_eq!(landed_wad["root"], landed_wad["rest"]);
    let at_rest = settled(&mut seat, &mut app);
    assert_eq!(
        at_rest["table"]["settled"], true,
        "{}",
        at_rest["table"]["pending"]
    );
    assert_eq!(at_rest["observation"]["cash_available"], 0);
    capture(&mut seat, &mut app, &root, "arrival-landed");

    // The Syndicate holder's Cash is gone: its wad rises away as it fades.
    let before = app.world().resource::<Play>().game();
    app.world_mut()
        .resource_mut::<Play>()
        .session
        .as_mut()
        .unwrap()
        .prepare_rule_fixture(|game| {
            game.spaces
                .iter_mut()
                .find(|s| s.id == "havana")
                .unwrap()
                .cash
                .retain(|held| held.faction != Faction::Syndicate);
        });
    let after = app.world().resource::<Play>().game();
    app.world_mut()
        .resource_mut::<Interface>()
        .cash
        .committed(&before, &after);
    table_changed(&mut app);
    ask(&mut seat, &mut app, json!({"op":"settle","steps":1}));
    let rising = advance(&mut seat, &mut app, 15);
    let leaving = wad(&rising, SYNDICATE_HOLDER);
    assert_eq!(leaving["motion"], "departing", "{leaving}");
    let opacity = leaving["opacity"].as_f64().unwrap();
    assert!(opacity > 0.2 && opacity < 0.8, "{leaving}");
    let (y, rest_y) = (
        leaving["root"][1].as_f64().unwrap(),
        leaving["rest"][1].as_f64().unwrap(),
    );
    assert!(y > rest_y, "{leaving}");
    capture(&mut seat, &mut app, &root, "departure");
    let gone = advance(&mut seat, &mut app, 30);
    assert!(wads(&gone).iter().all(|w| w["key"] != SYNDICATE_HOLDER));
    let departed = settled(&mut seat, &mut app);
    assert_eq!(
        departed["table"]["settled"], true,
        "{}",
        departed["table"]["pending"]
    );
    capture(&mut seat, &mut app, &root, "departed");

    // The fixture never reached the played save.
    assert_eq!(fs::read(root.join("played.json")).unwrap(), saved);
}
