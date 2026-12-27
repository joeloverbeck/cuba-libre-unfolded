use super::*;
use cuba_libre_unfolded::save::Session;
use std::fs;
use unfolded_record_replacement::previous_path;

/// Plays the Alberto Bayo Event's `text` to card end from the opening save at `path`,
/// or from a new save there with seed 2. Seed 2 rolls the Kidnap die 5, which leaves
/// Government 1 Resource (R 4.3.3), too few to pay for an Assault space on card 18.
pub(super) fn finish_event(path: &Path, text: &str) {
    let mut session = if path.exists() {
        Session::open(path, None)
    } else {
        Session::create_seeded(path, 2)
    }
    .unwrap();
    let resolution = if text == "shaded" {
        "resolve-shaded"
    } else {
        "rally:beneficiary:directorio"
    };
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        &format!("event:{text}"),
        resolution,
    ] {
        let view = session.observe();
        session
            .submit(
                view.owner,
                view.revision,
                &format!("{}:{action}", view.revision),
            )
            .unwrap();
    }
}

/// A launch probe owns a separate socket, including while the table under test serves.
fn probe_card_admission(cards: &Path, save: &Path) -> std::process::Output {
    let probe = tempfile::tempdir().unwrap();
    let socket = probe.path().join("seat.sock");
    let output = Command::new(env!("CARGO_BIN_EXE_cuba-libre"))
        .arg("--cards")
        .arg(cards)
        .arg("--save")
        .arg(save)
        .arg("--agent-seat")
        .arg("--socket")
        .arg(&socket)
        .output()
        .unwrap();
    if output.status.success() {
        let _ = Command::new(env!("CARGO_BIN_EXE_cuba-tools"))
            .arg("seat")
            .arg(&socket)
            .arg(r#"{"op":"quit"}"#)
            .output();
    }
    output
}

/// One run of the card advance regression: its own copy of the save as it stood on
/// card 17 with its recovery record, launched at the owner's display size.
fn advance_run(root: &Path, name: &str, saved: &[u8], prior: &[u8]) -> NativeRun {
    let socket = tempfile::tempdir().unwrap();
    let app = Native {
        cards: std::env::var_os("CUBA_TEST_CARDS").unwrap().into(),
        save: root.join(format!("{name}.json")),
        socket: socket.path().join("seat.sock"),
        root: root.join(name),
        step: 0,
        live: false,
    };
    fs::create_dir_all(&app.root).unwrap();
    fs::write(&app.save, saved).unwrap();
    fs::write(previous_path(&app.save), prior).unwrap();
    NativeRun {
        app,
        _socket: socket,
    }
}

/// Commits the advance and returns the reply, without waiting for the cards.
fn commit_advance(app: &mut Native, revision: u64) -> Value {
    let done = app.request(
        json!({"op":"activate","revision":revision,"choice":format!("{revision}:advance-card")}),
        true,
    );
    assert_eq!(done["status"], "activated", "{done}");
    done
}

/// Steps the seat's clock until the advance is `seconds` old, to the nearest step,
/// and returns what the table shows then. The table is still unsettled.
pub(super) fn advance_to(app: &mut Native, seconds: f64) -> Value {
    let elapsed = app.observe()["table"]["piles"]["advance"]["elapsed"]
        .as_f64()
        .expect("a card is in the air");
    let steps = ((seconds - elapsed) * 60.).round() as u32;
    assert!(steps > 0, "the advance is already {elapsed} s old");
    let held = app.request(json!({"op":"settle","steps":steps}), true);
    assert_eq!(held["status"], "unsettled", "{held}");
    let view = app.observe();
    let now = view["table"]["piles"]["advance"]["elapsed"]
        .as_f64()
        .unwrap();
    assert!((now - seconds).abs() < 0.009, "{now} s, not {seconds} s");
    assert_eq!(view["table"]["settled"], false);
    assert_eq!(view["table"]["pending"], json!(["card advance"]));
    view
}

/// The piles as the tray draws them and the numbers over them, while a card is in
/// the air: each pile's cards and what lies on top. The count discs are not shown then.
fn assert_cards_shown(view: &Value, played: (u64, Value), deck: (u64, Value), faces: u64) {
    let piles = &view["table"]["piles"];
    let drawn = piles["piles"].as_array().unwrap();
    assert_eq!(drawn.len(), 2, "{piles}");
    for (pile, (cards, top)) in drawn.iter().zip([played, deck]) {
        assert_eq!(pile["cards"], cards, "{pile}");
        assert_eq!(pile["top"], top, "{pile}");
    }
    assert_eq!(piles["faces"], faces, "{piles}");
    assert_eq!(piles["pips"], json!([true, false, false, false]));
    // No count disc is shown while a card is in the air: the cards pass where the discs
    // lie, and looked as if they cut through them (the owner, 2026-11-23, #146).
    let parts = card_piles::parts(view);
    for part in [
        "played-count-disc",
        "played-count",
        "deck-count-disc",
        "deck-count",
    ] {
        assert!(
            !parts.contains_key(part),
            "{part} is shown while a card is in the air"
        );
    }
    assert_eq!(piles["discs"], json!([]), "{piles}");
    assert_eq!(parts["propaganda-caption"].0, "1 of 4 played");
}

/// Where two rectangles overlap, 4 px in from the overlap's edges, if they do.
fn overlap(a: [f64; 4], b: [f64; 4]) -> Option<[f64; 4]> {
    let both = [
        a[0].max(b[0]) + 4.,
        a[1].max(b[1]) + 4.,
        a[2].min(b[2]) - 4.,
        a[3].min(b[3]) - 4.,
    ];
    (both[2] > both[0] && both[3] > both[1]).then_some(both)
}

/// How many 6 px blocks of `region` in a capture differ from the card face drawn at
/// `card` by more than a letter's ink would leave unnoticed: 40 levels in the mean of
/// the block. The face drawn alone stays well within that.
fn inked_blocks(
    capture: &image::RgbImage,
    region: [f64; 4],
    card: [f64; 4],
    face: &image::RgbImage,
) -> usize {
    let (width, height) = (card[2] - card[0], card[3] - card[1]);
    let half = (3. * f64::from(face.width()) / width).max(1.) as u32;
    let mut inked = 0;
    let mut worst: f64 = 0.;
    let mut y = region[1] + 3.;
    while y <= region[3] - 3. {
        let mut x = region[0] + 3.;
        while x <= region[2] - 3. {
            let shown = card_piles::block(capture, [x, y], 3);
            let printed = card_piles::block(
                face,
                [
                    (x - card[0]) / width * f64::from(face.width()),
                    (y - card[1]) / height * f64::from(face.height()),
                ],
                half,
            );
            let apart = shown
                .iter()
                .zip(printed)
                .map(|(s, p)| (s - p).abs())
                .sum::<f64>()
                / 3.;
            worst = worst.max(apart);
            if apart > 40. {
                inked += 1;
            }
            x += 6.;
        }
        y += 6.;
    }
    eprintln!("region {region:?}: {inked} inked blocks, the worst {worst:.1} levels apart");
    inked
}

/// The card advance is saved once and then shown (#145; ADR 0001; R 2.3.8). From the
/// save as it stands on card 17, with 18 cards played and 34 in the deck:
///
/// - the commit writes the save before a card has moved, and nothing writes it again;
/// - the preview, card 18, lifts off the deck and crosses to the played pile while
///   the deck shows the original back; the deck lies at 33 cards from the moment it
///   leaves, and at 32 under the card that then turns over, and the played pile at 19
///   from the moment it lands; neither count disc is shown until the cards are at rest;
/// - card 19 then turns over where it lies, its back showing until it is on edge;
/// - settled, the piles are 19 with card 18 and 33 with card 19, in every run;
/// - a click, Space and Enter each land that state at once and do nothing else;
/// - a restart during the motion shows the cards at rest with the advance made once,
///   and the recovery record is the exact save from before it;
/// - a missing or altered card back refuses launch, naming the file, and changes
///   neither the save nor its recovery record.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; inspect the retained frames of the four steps"]
fn native_card_advance_moves_the_cards_and_lands_saved() {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("local/verification/issue-145"));
    fs::create_dir_all(&evidence).unwrap();
    let root = tempfile::Builder::new()
        .prefix("card-advance-")
        .tempdir_in(evidence.canonicalize().unwrap())
        .unwrap()
        .keep();
    eprintln!("card advance evidence: {}", root.display());
    // The position: the shaded Event played to card end.
    let source = root.join("card-17.json");
    finish_event(&source, "shaded");
    let saved = fs::read(&source).unwrap();
    let prior = fs::read(previous_path(&source)).unwrap();
    let back = image::open(
        PathBuf::from(std::env::var_os("CUBA_TEST_CARDS").unwrap())
            .join("cuba-libre-card-back.png"),
    )
    .unwrap()
    .to_rgb8();

    let mut app = advance_run(&root, "shown", &saved, &prior);
    assert_missing_or_changed_back_refuses(&app, &saved, &prior);

    // Step 1: at rest on card 17.
    app.launch_size("3840x2160");
    app.request(json!({"op":"settle"}), true);
    let before = app.table();
    let revision = before["observation"]["revision"].as_u64().unwrap();
    card_piles::assert_piles(&before, 18, 34, 17, 18);
    assert_eq!(before["table"]["piles"]["advance"], Value::Null);
    app.capture("1-rest-card-17");
    card_piles::assert_piles_drawn(&app, "1-rest-card-17", &before);
    let faces: Vec<[f64; 4]> = before["table"]["piles"]["piles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pile| rect_of(&pile["face"]))
        .collect();
    let (played_face, deck_face) = (faces[0], faces[1]);

    // The commit: saved before anything has moved.
    commit_advance(&mut app, revision);
    let advanced = fs::read(&app.save).unwrap();
    assert_ne!(advanced, saved, "the advance is saved as it is applied");
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    let committed = Session::open(&app.save, None).unwrap().observe();
    assert_eq!(committed.revision, revision + 1);
    assert_eq!(
        (committed.current_card, committed.preview_card),
        (18, Some(19))
    );
    let leaving = app.observe();
    let after = leaving["observation"].clone();
    assert_eq!(after, serde_json::to_value(&committed).unwrap());
    let flying = &leaving["table"]["piles"]["advance"];
    assert_eq!(flying["card"], 18, "{flying}");
    assert_eq!(flying["step"], "crossing", "{flying}");
    assert_eq!(flying["showing"], "face", "{flying}");
    let started = flying["elapsed"].as_f64().unwrap();
    assert!(started < 0.1, "the motion starts at the commit: {flying}");
    // Still over the deck: it has moved less than a tenth of the way in that time.
    let at = rect_of(&flying["bounds"]);
    assert!(
        at[0] <= deck_face[0] + 1. && at[0] > deck_face[0] - 36. && at[2] > deck_face[2] - 36.,
        "{at:?}"
    );
    assert_eq!(leaving["table"]["pending"], json!(["card advance"]));
    // The deck is a card thinner as the card leaves it; the played pile waits.
    assert_cards_shown(&leaving, (18, json!(17)), (33, json!("back")), 1);
    // A seat that connects now finds the same moment, not a new start: every request
    // here is its own connection, and only the seat's steps move the clock.
    let again = app.observe();
    assert_eq!(again["table"]["piles"], leaving["table"]["piles"]);
    // Anything but the landing is refused while the card is in the air.
    let tab = app.request(json!({"op":"key","revision":revision+1,"key":"Tab"}), false);
    assert!(
        tab["error"]
            .as_str()
            .unwrap()
            .starts_with("The table is busy (card advance)"),
        "{tab}"
    );
    let choice = format!("{}:government:pass", revision + 1);
    let early = app.request(
        json!({"op":"activate","revision":revision+1,"choice":choice}),
        false,
    );
    assert!(
        early["error"].as_str().unwrap().contains("card advance"),
        "{early}"
    );

    // Step 2, halfway: the card is between the piles and 30 mm up, which the tray's
    // view shows 73.6 px toward the top of the screen and 0.76% larger (#145's
    // worked view: 4 m above the cards, the lens 2 m in front of their near edge).
    let crossing = advance_to(&mut app, 0.4);
    let flying = &crossing["table"]["piles"]["advance"];
    assert_eq!(flying["card"], 18, "{flying}");
    assert_eq!(flying["step"], "crossing", "{flying}");
    let at = rect_of(&flying["bounds"]);
    let middle = (played_face[0] + deck_face[2]) / 2.;
    assert!(((at[0] + at[2]) / 2. - middle).abs() < 3., "{at:?}");
    let rise = (played_face[1] + played_face[3]) / 2. - (at[1] + at[3]) / 2.;
    assert!((rise - 73.6).abs() < 3., "the card shows {rise} px up");
    assert!((at[2] - at[0] - 300. * 1.0076).abs() < 2.5, "{at:?}");
    assert_cards_shown(&crossing, (18, json!(17)), (33, json!("back")), 1);
    app.capture("2-crossing-halfway");
    // The card in the air is above the table, so it draws over the labels it passes,
    // as the advance sheet draws it: where it covers "CURRENT CARD" and "PREVIEW" the
    // frame shows card 18's face and no letter (#137's review).
    let shot = image::open(app.root.join("2-crossing-halfway.png"))
        .unwrap()
        .to_rgb8();
    let face_18 = image::open(app.cards.join("card-18.png"))
        .unwrap()
        .to_rgb8();
    let parts = card_piles::parts(&crossing);
    let mut covered = 0;
    for label in ["played-label", "deck-label"] {
        let under = overlap(parts[label].1, at);
        if let Some(under) = under {
            covered += 1;
            let inked = inked_blocks(&shot, under, at, &face_18);
            assert_eq!(
                inked, 0,
                "{label} shows over the card in the air ({under:?})"
            );
        }
    }
    assert_eq!(covered, 2, "the card at halfway covers both labels: {at:?}");
    // Step 2, nearly there: the card is clear of the deck, which shows the back.
    let arriving = advance_to(&mut app, 0.7);
    app.capture("2-crossing-arriving");
    let shot = image::open(app.root.join("2-crossing-arriving.png"))
        .unwrap()
        .to_rgb8();
    let own = card_piles::face_distance(&shot, deck_face, &back);
    assert!(own < 8., "the deck is {own} levels from the card back");
    assert_eq!(arriving["table"]["piles"]["advance"]["card"], 18);

    // Step 3: card 18 has landed and counts; card 19 turns over, back first.
    let turning = advance_to(&mut app, 1.0);
    let flying = &turning["table"]["piles"]["advance"];
    assert_eq!(flying["card"], 19, "{flying}");
    assert_eq!(flying["step"], "turning", "{flying}");
    assert_eq!(flying["showing"], "back", "{flying}");
    assert_cards_shown(&turning, (19, json!(18)), (32, json!("back")), 1);
    // It turns where it lies: its middle is the deck's, and it is narrower than a
    // card lying flat.
    let at = rect_of(&flying["bounds"]);
    assert!(
        ((at[0] + at[2]) / 2. - (deck_face[0] + deck_face[2]) / 2.).abs() < 4.,
        "{at:?}"
    );
    assert!(at[2] - at[0] < 290., "{at:?}");
    let tray = rect_of(&turning["table"]["piles"]["tray"]);
    app.capture("3-turning-back");
    let shot = image::open(app.root.join("3-turning-back.png"))
        .unwrap()
        .to_rgb8();
    let own = card_piles::face_distance(&shot, played_face, &{
        image::open(app.cards.join("card-18.png"))
            .unwrap()
            .to_rgb8()
    });
    assert!(own < 8., "the played pile is {own} levels from card 18");
    // On its edge, and then past it with the face showing; never outside the tray.
    let upright = advance_to(&mut app, 0.8 + 0.35);
    let at = rect_of(&upright["table"]["piles"]["advance"]["bounds"]);
    assert!(
        at[1] > tray[1] + 8. && at[3] < tray[3],
        "{at:?} in {tray:?}"
    );
    app.capture("3-turning-on-edge");
    let facing = advance_to(&mut app, 1.3);
    let flying = &facing["table"]["piles"]["advance"];
    assert_eq!(flying["card"], 19, "{flying}");
    assert_eq!(flying["showing"], "face", "{flying}");
    app.capture("3-turning-face");

    // Step 4: at rest on card 18. Nothing was saved after the commit.
    app.request(json!({"op":"settle"}), true);
    let rest = app.table();
    card_piles::assert_piles(&rest, 19, 33, 18, 19);
    assert_eq!(rest["table"]["piles"]["advance"], Value::Null);
    assert_eq!(rest["observation"], after);
    app.capture("4-rest-card-18");
    card_piles::assert_piles_drawn(&app, "4-rest-card-18", &rest);
    assert_eq!(fs::read(&app.save).unwrap(), advanced);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    app.quit();

    // A click, Space and Enter each land the same state at once and act on nothing.
    // The owner's click lands the cards wherever it falls: on the card area, on a
    // space of the map, which it does not pick, and on a decision's control, which it
    // does not pin.
    for (by, at) in [
        ("click", 0.3),
        ("map", 0.5),
        ("decision", 1.2),
        ("space", 1.1),
        ("enter", 0.3),
    ] {
        let mut app = advance_run(&root, &format!("skip-{by}"), &saved, &prior);
        app.launch_size("3840x2160");
        app.request(json!({"op":"settle"}), true);
        commit_advance(&mut app, revision);
        let held = advance_to(&mut app, at);
        assert!(held["table"]["piles"]["advance"].is_object());
        app.capture("in-the-air");
        let click = |component: &str| {
            (
                json!({"op":"activate","revision":revision+1,"component":component}),
                "activated",
            )
        };
        let (skip, status) = match by {
            "click" => click("area:cards"),
            "map" => click("space:havana"),
            "decision" => click("option:government:pass"),
            "space" => (
                json!({"op":"key","revision":revision+1,"key":"Space","focused":"card-advance"}),
                "pressed",
            ),
            _ => (
                json!({"op":"key","revision":revision+1,"key":"Enter","focused":"card-advance"}),
                "pressed",
            ),
        };
        let skipped = app.request(skip, true);
        assert_eq!(skipped["status"], status, "{by}: {skipped}");
        // At once: the reply's own table has the cards down, before any settling.
        let landed = app.observe();
        assert_eq!(landed["table"]["piles"]["advance"], Value::Null, "{by}");
        assert_eq!(
            landed["table"]["piles"]["piles"], rest["table"]["piles"]["piles"],
            "{by}"
        );
        // And nothing else: no space picked, no option pinned, no tag opened or closed.
        for what in ["choice", "popover", "briefing", "card", "pile_tag"] {
            assert_eq!(
                landed["table"][what], held["table"][what],
                "{by} changed table.{what}"
            );
        }
        assert_eq!(landed["observation"], after, "{by}");
        app.request(json!({"op":"settle"}), true);
        let landed = app.table();
        card_piles::assert_piles(&landed, 19, 33, 18, 19);
        assert_eq!(landed["table"]["piles"], rest["table"]["piles"], "{by}");
        assert_eq!(landed["observation"], after, "{by}: a skip decides nothing");
        assert_eq!(landed["table"]["choice"]["pinned"], Value::Null, "{by}");
        assert_eq!(landed["table"]["card"]["shown"], Value::Null, "{by}");
        assert_eq!(fs::read(&app.save).unwrap(), advanced, "{by}");
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved, "{by}");
        app.capture("landed");
        card_piles::assert_piles_drawn(&app, "landed", &landed);
        app.quit();
    }

    // A card's tag follows the cards as the pile tags do (#137's review): the model is
    // on card 18 from the commit, while the table shows card 17 current and the
    // deck's back until card 19 has turned. A tag pinned before the advance closes for
    // the motion and is back, still pinned, once the cards have landed, on the card
    // that then lies there.
    let mut app = advance_run(&root, "card-tags", &saved, &prior);
    app.launch_size("3840x2160");
    app.request(json!({"op":"settle"}), true);
    app.activate("card:preview", revision);
    app.point("area:propaganda");
    let pinned = app.table();
    let tag = &pinned["table"]["card"]["shown"];
    assert_eq!(
        (tag["card"].clone(), tag["pinned"].clone()),
        (json!("card:preview"), json!(true)),
        "{tag}"
    );
    assert_eq!(tag["number"], 18, "{tag}");
    commit_advance(&mut app, revision);
    assert_eq!(app.observe()["table"]["card"]["shown"], Value::Null);
    for at in [0.4, 1.0, 1.3] {
        let held = advance_to(&mut app, at);
        assert_eq!(held["table"]["card"]["shown"], Value::Null, "at {at} s");
    }
    app.capture("no-card-tag-in-the-air");
    app.request(json!({"op":"settle"}), true);
    let landed = app.table();
    card_piles::assert_piles(&landed, 19, 33, 18, 19);
    let tag = &landed["table"]["card"]["shown"];
    assert_eq!(
        (tag["card"].clone(), tag["pinned"].clone()),
        (json!("card:preview"), json!(true)),
        "{tag}"
    );
    assert_eq!(tag["number"], 19, "{tag}");
    assert_eq!(tag["title"], "19 · Sierra Maestra Manifesto", "{tag}");
    app.capture("card-tag-landed");
    assert_eq!(fs::read(&app.save).unwrap(), advanced);
    app.quit();

    // A pile's tag states the model's piles, which are a card ahead of the piles on
    // the table while a card is in the air. An open tag closes for the motion and is
    // back as the cards land, with the numbers their discs and the pips then read.
    let mut app = advance_run(&root, "pile-tags", &saved, &prior);
    app.launch_size("3840x2160");
    app.request(json!({"op":"settle"}), true);
    app.point("pile:deck");
    let open = app.table();
    let tag = &open["table"]["pile_tag"]["shown"];
    assert_eq!(tag["pile"], "pile:deck", "{tag}");
    assert_eq!(
        tag["ledger"][0][1],
        open["observation"]["deck"]["words"]["cards"]
    );
    assert!(
        tag["ledger"][0][1].as_str().unwrap().starts_with("34"),
        "{tag}"
    );
    // The keyboard commits the advance while the pointer stays on the deck's disc.
    let advance = format!("{revision}:advance-card");
    app.request(json!({"op":"key","revision":revision,"key":"Tab"}), true);
    app.request(json!({"op":"settle"}), true);
    assert_eq!(app.table()["table"]["choice"]["focus"], advance);
    let pressed = app.request(
        json!({"op":"key","revision":revision,"key":"Enter","focused":advance}),
        true,
    );
    assert_eq!(pressed["status"], "pressed", "{pressed}");
    let flying = app.observe();
    assert_eq!(flying["observation"], after);
    assert_eq!(flying["table"]["piles"]["advance"]["card"], 18);
    assert_eq!(flying["table"]["pile_tag"]["shown"], Value::Null);
    let held = advance_to(&mut app, 0.5);
    assert_eq!(held["table"]["pile_tag"]["shown"], Value::Null);
    app.capture("no-tag-in-the-air");
    // Landed by Space: the deck's tag is back in the reply, counting 33.
    app.request(
        json!({"op":"key","revision":revision+1,"key":"Space","focused":"card-advance"}),
        true,
    );
    let landed = app.observe();
    let tag = &landed["table"]["pile_tag"]["shown"];
    assert_eq!(tag["pile"], "pile:deck", "{tag}");
    assert_eq!(tag["ledger"][0][1], after["deck"]["words"]["cards"]);
    assert!(
        tag["ledger"][0][1].as_str().unwrap().starts_with("33"),
        "{tag}"
    );
    app.request(json!({"op":"settle"}), true);
    let landed = app.table();
    card_piles::assert_piles(&landed, 19, 33, 18, 19);
    assert_eq!(landed["observation"], after);
    app.capture("deck-tag-landed");
    // And the played pile's: 19 cards and one of four Propaganda cards played.
    app.point("pile:played");
    let shown = app.table();
    let tag = &shown["table"]["pile_tag"]["shown"];
    assert_eq!(tag["pile"], "pile:played", "{tag}");
    assert!(
        tag["ledger"][0][1].as_str().unwrap().starts_with("19"),
        "{tag}"
    );
    assert_eq!(tag["ledger"][1][1], "1 of 4 played", "{tag}");
    assert_eq!(fs::read(&app.save).unwrap(), advanced);
    app.quit();

    // A restart while the card is in the air: the cards at rest, one advance, and
    // the exact save from before it as the recovery record.
    let mut app = advance_run(&root, "restart", &saved, &prior);
    app.launch_size("3840x2160");
    app.request(json!({"op":"settle"}), true);
    commit_advance(&mut app, revision);
    advance_to(&mut app, 0.35);
    app.capture("in-the-air");
    app.quit();
    assert_eq!(fs::read(&app.save).unwrap(), advanced);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    app.launch_size("3840x2160");
    let resumed = app.observe();
    assert_eq!(resumed["observation"], after);
    assert_eq!(resumed["table"]["piles"]["advance"], Value::Null);
    assert!(
        !resumed["table"]["pending"]
            .as_array()
            .unwrap()
            .contains(&json!("card advance")),
        "{}",
        resumed["table"]["pending"]
    );
    app.request(json!({"op":"settle"}), true);
    let resumed = app.table();
    card_piles::assert_piles(&resumed, 19, 33, 18, 19);
    assert_eq!(resumed["table"]["piles"], rest["table"]["piles"]);
    assert!(
        resumed["observation"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|choice| !choice["id"].as_str().unwrap().ends_with(":advance-card")),
        "no second advance is offered"
    );
    for request in [
        json!({"op":"activate","revision":revision,"choice":format!("{revision}:advance-card")}),
        json!({"op":"activate","revision":revision+1,"choice":format!("{}:advance-card", revision+1)}),
    ] {
        app.request(request, false);
    }
    assert_eq!(app.observe()["observation"], after);
    assert_eq!(fs::read(&app.save).unwrap(), advanced);
    assert_eq!(fs::read(previous_path(&app.save)).unwrap(), saved);
    app.capture("resumed-at-rest");
    card_piles::assert_piles_drawn(&app, "resumed-at-rest", &resumed);
    app.quit();
}

/// A card directory with every face but no card back, and then with a back one bit
/// off, refuses launch. The refusal names the file and how to supply it; no save is
/// created, and an existing save and its recovery record keep their bytes.
fn assert_missing_or_changed_back_refuses(app: &Native, saved: &[u8], prior: &[u8]) {
    const BACK: &str = "cuba-libre-card-back.png";
    let wrong_cards = tempfile::tempdir().unwrap();
    for card in 1..=48 {
        let name = format!("card-{card:02}.png");
        fs::copy(app.cards.join(&name), wrong_cards.path().join(&name)).unwrap();
    }
    let fresh = app.root.join("never-created.json");
    for problem in ["missing", "changed"] {
        if problem == "changed" {
            let mut bytes = fs::read(app.cards.join(BACK)).unwrap();
            bytes[100] ^= 1;
            fs::write(wrong_cards.path().join(BACK), bytes).unwrap();
        }
        for save in [&app.save, &fresh] {
            let output = probe_card_admission(wrong_cards.path(), save);
            fs::write(
                app.root.join(format!("{problem}-back.stderr")),
                &output.stderr,
            )
            .unwrap();
            let reason = String::from_utf8_lossy(&output.stderr);
            assert!(
                !output.status.success(),
                "a {problem} card back was accepted"
            );
            assert!(
                reason.contains(BACK) && reason.contains("--cards"),
                "{reason}"
            );
            // Only a wrong file is measured against the pinned one.
            assert_eq!(
                reason.contains("c905d7a7"),
                problem == "changed",
                "{reason}"
            );
            assert!(
                !reason.contains("  card-"),
                "a face is refused too: {reason}"
            );
        }
        assert_eq!(fs::read(&app.save).unwrap(), saved);
        assert_eq!(fs::read(previous_path(&app.save)).unwrap(), prior);
        assert!(!fresh.exists() && !previous_path(&fresh).exists());
    }
}

fn reach_manifesto_after_two_passes(path: &Path) {
    finish_event(path, "shaded");
    let mut session = Session::open(path, None).unwrap();
    for action in [
        "advance-card",
        "government:pass",
        "syndicate:pass",
        "advance-card",
    ] {
        let seen = session.observe();
        session
            .submit(
                seen.owner,
                seen.revision,
                &format!("{}:{action}", seen.revision),
            )
            .unwrap();
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan for the 4K paid Rally popover"]
fn native_paid_rally_exchanges_and_recovers_in_camaguey() {
    use super::construct::choose_row;
    use super::map_keys::{press, tab_to};

    const SPACE: &str = "space:camaguey-province";
    const EXCHANGE: &str = "paid-rally:camaguey-province:base:2";
    const RECOVER: &str = "paid-rally:camaguey-province:flip:0";
    let mut app = available_forces::unlaunched("camaguey-exchange-", "issue-283");
    reach_manifesto_after_two_passes(&app.save);
    app.launch_size("3840x2160");
    choose_row(&mut app, "m26:event");
    choose_row(&mut app, "manifesto:decline");
    app.pick(
        "camaguey-province",
        "manifesto:place:camaguey-province:guerrilla-base",
    );
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "manifesto:decline");
    choose_row(&mut app, "directorio:rally");
    let before = app.table()["observation"].clone();
    let revision = app.revision();
    let checkpoint = app.save_bytes();

    app.activate(SPACE, revision);
    let recruit_pay = rally_popover_part(&app.table(), "popover-commit");
    tab_to(&mut app, "popover:row:recover");
    press(&mut app, "Enter", "popover:row:recover");
    let recovery = app.table();
    assert_eq!(
        recovery["table"]["popover"]["card"]["rows"][0]["choice"],
        format!("{revision}:{RECOVER}")
    );
    assert_eq!(rally_popover_part(&recovery, "popover-commit"), recruit_pay);
    app.capture("rally-recovery-preview-no-flip");

    app.activate("popover:row:exchange", revision);
    let exchange = app.table();
    let card = &exchange["table"]["popover"]["card"];
    assert_eq!(card["rows"][0]["choice"], format!("{revision}:{EXCHANGE}"));
    let preview = &card["rally"]["preview"];
    assert_eq!(preview["here"], json!([2, 0]));
    assert_eq!(preview["available"], json!([11, 13]));
    assert_eq!(preview["bases_here"], json!([1, 2]));
    assert_eq!(preview["bases_available"], json!([3, 2]));
    assert_eq!(preview["resources"], json!([5, 4]));
    assert!(preview.get("recovery_faces").is_none());
    assert_eq!(rally_popover_part(&exchange, "popover-commit"), recruit_pay);
    assert_rally_popover_geometry(&exchange);
    let [left, top, ..] = rect_of(&exchange["table"]["popover"]["bounds"]);
    let [row_x, row_y, row_right, row_bottom] = rally_popover_part(&exchange, "rally-selected-row");
    for (actual, expected) in [
        (row_x - left, 24.),
        (row_y - top, 268.),
        (row_right - row_x, 812.),
        (row_bottom - row_y, 208.),
    ] {
        assert!(
            (actual - expected).abs() <= 2.,
            "{actual} differs from {expected}"
        );
    }
    assert_eq!(exchange["observation"], before);
    assert_eq!(app.save_bytes(), checkpoint);
    assert_eq!(exchange["table"]["force_travel"], json!([]));
    app.capture("rally-exchange-preview");
    let frame = image::open(app.root.join("rally-exchange-preview.png"))
        .unwrap()
        .to_rgb8();
    let x = left.round() as u32 + 64;
    let top = top.round() as u32;
    // The exchange study places a one-unit divider at y=133, above the shaded row.
    let divider_at = |y| {
        frame
            .get_pixel(x, top + y)
            .0
            .iter()
            .zip([211, 219, 215])
            .all(|(drawn, authored)| drawn.abs_diff(authored) <= 5)
    };
    assert!(
        (264..=268).any(|y| divider_at(y) && divider_at(y + 1)),
        "the exchange preview must draw the divider two display pixels tall near y=266"
    );

    app.request(
        json!({"op":"activate","revision":revision,"component":"popover:commit"}),
        true,
    );
    let moving = app.observe();
    let trips = moving["table"]["force_travel"].as_array().unwrap();
    assert_eq!(trips.len(), 2);
    assert!(trips.iter().any(|trip| {
        trip["from"] == "camaguey-province"
            && trip["to"] == "directorio-guerrilla-count"
            && trip["group"]
                == json!({
                    "faction":"Directorio","kind":"Guerrilla","state":"Underground","count":2
                })
    }));
    assert!(trips.iter().any(|trip| {
        trip["from"] == "directorio-base-count"
            && trip["to"] == "camaguey-province"
            && trip["group"]
                == json!({
                    "faction":"Directorio","kind":"Base","state":"Ordinary","count":1
                })
    }));
    let midflight = app.request(json!({"op":"advance","steps":15}), true);
    let in_transit = midflight["table"]["force_travel"].as_array().unwrap();
    assert_eq!(in_transit.len(), 2);
    for trip in in_transit {
        assert_ne!(trip["position"], trip["start"]);
        assert_ne!(trip["position"], trip["end"]);
    }
    app.capture("rally-exchange-in-flight");
    let settled = app.advance(60);
    assert_eq!(settled["table"]["force_travel"], json!([]));
    let after = &settled["observation"];
    assert_eq!(after["resources"][2], 4);
    assert_eq!(
        after["paid_rally"]["resolutions"],
        json!([{"space":"camaguey-province","action":{"ReplaceWithBase":{"underground":2,"active":0}},"carried_cash":0,"cash_moves":[]}])
    );
    assert_eq!(
        available_forces::drawn_count(&settled, "directorio-guerrilla"),
        "13"
    );
    assert_eq!(
        available_forces::drawn_count(&settled, "directorio-base"),
        "2"
    );
    app.capture("rally-exchange-committed");
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(&app.observe()["observation"], after);
    app.quit();

    app.save = app.root.join("held-exchange.json");
    fs::write(&app.save, &checkpoint).unwrap();
    app.launch_size("3840x2160");
    let directorio = app.seat_agent("F3", "directorio");
    let (status, seen) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0);
    let exchange_id = format!("{revision}:{EXCHANGE}");
    let offer = |seen: &Value| {
        seen["choices"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == exchange_id)
            .unwrap()["preview"]
            .clone()
    };
    assert_eq!(offer(&seen["view"]), offer(&before));
    app.decide(&directorio, EXCHANGE, "applied");
    assert_eq!(&app.table()["observation"], after);
    let (status, told) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0);
    for field in ["paid_rally", "available", "resources", "standings"] {
        assert_eq!(told["view"]["state"][field], after[field], "{field}");
    }
    let camaguey = |view: &Value| {
        view["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == "camaguey-province")
            .unwrap()["pieces"]
            .clone()
    };
    assert_eq!(camaguey(&told["view"]["state"]), camaguey(after));
    assert!(
        told["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["site"]["space"] != "camaguey-province")
    );
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(&app.observe()["observation"], after);
    app.quit();

    app.save = app.root.join("recover.json");
    fs::write(&app.save, &checkpoint).unwrap();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], before);
    let directorio = app.seat_agent("F3", "directorio");
    let (status, seen) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0);
    for action in [EXCHANGE, RECOVER] {
        let offers = seen["view"]["choices"].as_array().unwrap();
        let choice = offers
            .iter()
            .find(|c| c["id"] == format!("{revision}:{action}"))
            .unwrap();
        assert_eq!(choice["supported"], true);
        assert_eq!(choice["preview"]["resources"][0]["from"], 5);
        assert_eq!(choice["preview"]["resources"][0]["to"], 4);
    }
    app.decide(&directorio, RECOVER, "applied");
    let recovered = app.table()["observation"].clone();
    assert_eq!(recovered["spaces"], before["spaces"]);
    assert_eq!(recovered["available"], before["available"]);
    assert_eq!(recovered["resources"][2], 4);
    assert_eq!(
        recovered["paid_rally"]["resolutions"],
        json!([{"space":"camaguey-province","action":{"FlipUnderground":0},"carried_cash":0,"cash_moves":[]}])
    );
    let (status, told) = app.ask(&["observe", &directorio]);
    assert_eq!(status, 0);
    assert_eq!(told["view"]["state"]["paid_rally"], recovered["paid_rally"]);
    assert!(
        told["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .all(|choice| { choice["site"]["space"] != "camaguey-province" })
    );
    assert!(
        told["view"]["choices"]
            .as_array()
            .unwrap()
            .iter()
            .any(|choice| { choice["supported"] == true && choice["site"]["space"].is_string() })
    );
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.observe()["observation"], recovered);
    app.quit();
}

fn rally_popover_part(view: &Value, name: &str) -> [f64; 4] {
    let parts = view["table"]["popover"]["parts"].as_array().unwrap();
    let part = parts
        .iter()
        .find(|part| part["part"] == name)
        .unwrap_or_else(|| panic!("{name} missing in {parts:?}"));
    rect_of(&part["bounds"])
}

/// The lines a popover part draws.
fn popover_lines(view: &Value, name: &str) -> Vec<String> {
    let parts = view["table"]["popover"]["parts"].as_array().unwrap();
    let part = parts
        .iter()
        .find(|part| part["part"] == name)
        .unwrap_or_else(|| panic!("{name} missing in {parts:?}"));
    let text = part["text"]
        .as_str()
        .unwrap_or_else(|| panic!("{name} draws no text"));
    text.split('\n').map(str::to_owned).collect()
}

/// A Twelve result or count part draws `words` whole: on one line when `one_line`,
/// otherwise broken at spaces into several lines that read as `words` again.
fn assert_twelve_drawn(view: &Value, name: &str, words: &str, one_line: bool) {
    let lines = popover_lines(view, name);
    if one_line {
        assert_eq!(lines, [words], "{name}");
    } else {
        assert!(lines.len() > 1, "{name}: {lines:?}");
        let read: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
        assert_eq!(read, words.split_whitespace().collect::<Vec<_>>(), "{name}");
    }
}

fn assert_rally_popover_geometry(view: &Value) {
    let [left, top, right, bottom] = rect_of(&view["table"]["popover"]["bounds"]);
    let [x, y, right_pay, bottom_pay] = rally_popover_part(view, "popover-commit");
    // The 1920×1080 FigCraft map frame is shown on the 3840×2160 native viewport.
    for (actual, expected) in [
        (right - left, 860.),
        (bottom - top, 1078.),
        (x - left, 40.),
        (y - top, 958.),
        (right_pay - x, 780.),
        (bottom_pay - y, 88.),
    ] {
        assert!(
            (actual - expected).abs() <= 2.,
            "{actual} differs from {expected}"
        );
    }
}

/// The played Havana tie on card 20 (#300), reached by the same checked decisions the
/// table makes: the Manifesto's Directorio Base and Guerrilla in Camagüey Province and
/// Syndicate's two Guerrillas in Havana, then two recruited in the province.
pub(super) fn reach_the_twelve(path: &Path) {
    reach_manifesto_after_two_passes(path);
    let mut session = Session::open(path, None).unwrap();
    for action in [
        "m26:event",
        "manifesto:decline",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:place:havana:guerrilla-guerrilla",
        "manifesto:decline",
        "directorio:rally",
        "paid-rally:camaguey-province:place:2",
        "paid-rally:finish",
        "advance-card",
    ] {
        let seen = session.observe();
        let id = format!("{}:{action}", seen.revision);
        let owner = seen
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(seen.owner, |c| c.owner);
        session.submit(owner, seen.revision, &id).unwrap();
    }
}

/// Syndicate's options as 2nd Eligible after The Twelve (#344), with Construct with
/// Profit in Profit's place (#346).
const SYNDICATE_CARD_20: [&str; 8] = [
    "syndicate:pass",
    "syndicate:rally",
    "syndicate:march",
    "syndicate:terror",
    "syndicate:construct",
    "syndicate:construct-profit",
    "syndicate:muscle",
    "syndicate:bribe",
];

fn twelve_card(view: &Value) -> &Value {
    &view["table"]["popover"]["card"]
}

/// The chosen mix's ON COMMIT items: its row's on-commit-result lines (spec #353).
fn twelve_items(card: &Value) -> Vec<String> {
    card["rows"][0]["lines"].as_array().map_or(vec![], |lines| {
        lines
            .iter()
            .filter(|line| line[0] == "on-commit-result")
            .map(|line| line[1].as_str().unwrap().to_owned())
            .collect()
    })
}

/// Map A's callouts (#303): each tied target carries "<space>   ·   <count>", the one
/// whose popover is open in the selected style, 37 units high, scaled to the display
/// with a two-pixel tolerance. Havana's is the export's 132 units. The export sizes each
/// box by hand, so Camagüey Province's takes its words' width in the export (397
/// pixels of ink) with Havana's insets (64 pixels around its 200), 461 pixels.
fn assert_twelve_callouts(view: &Value, selected: Option<&str>, scale: f64) {
    let callouts = view["table"]["twelve_callouts"]
        .as_array()
        .unwrap_or_else(|| panic!("no callouts: {}", view["table"]["twelve_callouts"]));
    assert_eq!(callouts.len(), 2, "{callouts:?}");
    for (space, text, width) in [
        ("havana", "Havana   ·   4", 132.),
        ("camaguey-province", "Camagüey Province   ·   4", 230.5),
    ] {
        let callout = callouts
            .iter()
            .find(|c| c["space"] == space)
            .unwrap_or_else(|| panic!("no {space} callout: {callouts:?}"));
        assert_eq!(callout["text"], text);
        assert_eq!(callout["selected"], selected == Some(space), "{callout}");
        let [left, top, right, bottom] = rect_of(&callout["bounds"]);
        let height = 37. * scale;
        let width = width * scale;
        assert!(
            (bottom - top - height).abs() <= 2. && (right - left - width).abs() <= 2.,
            "{callout} is not {width} × {height}"
        );
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; The Twelve's callouts at 1920 × 1280"]
fn native_the_twelve_callouts_settle_at_default_seat_size() {
    let mut app = available_forces::unlaunched("the-twelve-callouts-", "issue-409");
    reach_the_twelve(&app.save);
    app.launch();
    let landed = app.settled_table();
    assert_eq!(landed["observation"]["current_card"], 20);
    let revision = landed["observation"]["revision"].as_u64().unwrap();
    app.activate("option:event:shaded", revision);
    app.request(
        json!({"op":"activate","revision":revision,"choice":format!("{revision}:event:shaded")}),
        true,
    );
    let open = app.request(json!({"op":"settle","steps":16}), true);
    assert_eq!(open["status"], "settled", "{}", open["error"]);
    assert_twelve_callouts(&open, None, 1.);
    for _ in 0..4 {
        let frame = app.advance(1);
        assert_eq!(
            frame["table"]["twelve_callouts"],
            open["table"]["twelve_callouts"]
        );
    }

    let revision = open["observation"]["revision"].as_u64().unwrap();
    let selected = app.activate("space:havana", revision);
    assert_eq!(selected["table"]["popover"]["space"], "havana");
    assert_twelve_callouts(&selected, Some("havana"), 1.);
    for _ in 0..4 {
        let frame = app.advance(1);
        assert_eq!(
            frame["table"]["twelve_callouts"],
            selected["table"]["twelve_callouts"]
        );
    }
    app.quit();
}

/// The callouts of `spaces` as drawn (#303): the selected one ink with paper words, the
/// other paper inside a one-unit ink rule with ink words. An open popover may cover a
/// callout: the table keeps its usual popover place, Map A's being placement context.
fn assert_twelve_callouts_drawn(app: &Native, capture: &str, view: &Value, spaces: &[&str]) {
    let frame = image::open(app.root.join(format!("{capture}.png")))
        .unwrap()
        .to_rgb8();
    let near = |x: f64, y: f64, rgb: [u8; 3]| {
        frame
            .get_pixel(x.round() as u32, y.round() as u32)
            .0
            .iter()
            .zip(rgb)
            .all(|(drawn, authored)| drawn.abs_diff(authored) <= 12)
    };
    const INK: [u8; 3] = [33, 50, 57];
    const PAPER: [u8; 3] = [248, 244, 232];
    let callouts = view["table"]["twelve_callouts"].as_array().unwrap();
    for callout in callouts
        .iter()
        .filter(|c| spaces.iter().any(|s| c["space"] == *s))
    {
        let [left, top, _, bottom] = rect_of(&callout["bounds"]);
        let middle = (top + bottom) / 2.;
        let fill = if callout["selected"] == true {
            INK
        } else {
            PAPER
        };
        // The rule can cross fractional pixels. Sample near the reported left edge.
        assert!(
            (0..4).any(|dx| near(left + f64::from(dx), middle, INK)),
            "{callout}: no ink rule"
        );
        assert!(near(left + 8., middle, fill), "{callout}: fill");
    }
}

/// Design A's drawn frame (#303): frame "Havana A" has a one-unit ink outer rule
/// (`#213239`), two display pixels at 3840 × 2160, inside its edges below the heading
/// band, and the title, quota value, stepper, value and button glyphs fall where the
/// export draws them, ±2.
fn assert_twelve_frame_drawn(app: &Native, capture: &str, [left, top, right, bottom]: [f64; 4]) {
    let frame = image::open(app.root.join(format!("{capture}.png")))
        .unwrap()
        .to_rgb8();
    let (left, top) = (left.round() as u32, top.round() as u32);
    let (right, bottom) = (right.round() as u32, bottom.round() as u32);
    let ink = |x: u32, y: u32| {
        frame
            .get_pixel(x, y)
            .0
            .iter()
            .zip([33, 50, 57])
            .all(|(drawn, authored)| drawn.abs_diff(authored) <= 12)
    };
    let middle = top + 600;
    let mut missing = vec![];
    for (edge, x, y) in [
        ("left", left, middle),
        ("left", left + 1, middle),
        ("right", right - 1, middle),
        ("right", right - 2, middle),
        ("bottom", left + 400, bottom - 1),
        ("bottom", left + 400, bottom - 2),
    ] {
        if !ink(x, y) {
            missing.push(format!("the {edge} outer rule at ({x}, {y})"));
        }
    }
    // Glyph extents, from the export at the owner's display (the split, one of each):
    // each part's pixels whose luma differs from its region's top-left pixel by more
    // than 40, relative to the card, within the two-display-pixel tolerance.
    let luma =
        |p: [u8; 3]| (299 * u32::from(p[0]) + 587 * u32::from(p[1]) + 114 * u32::from(p[2])) / 1000;
    let glyphs = |[x, y, w, h]: [u32; 4]| {
        let ground = luma(frame.get_pixel(left + x, top + y).0);
        let mut found: Option<[u32; 4]> = None;
        for py in y..y + h {
            for px in x..x + w {
                if luma(frame.get_pixel(left + px, top + py).0).abs_diff(ground) > 40 {
                    found = Some(found.map_or([px, py, px + 1, py + 1], |[a, b, c, d]| {
                        [a.min(px), b.min(py), c.max(px + 1), d.max(py + 1)]
                    }));
                }
            }
        }
        found
    };
    for (part, region, exported) in [
        ("title", [30, 100, 600, 100], [44, 139, 304, 189]),
        ("quota value", [650, 295, 260, 80], [726, 320, 879, 350]),
        ("Directorio −", [592, 524, 60, 56], [608, 548, 624, 552]),
        ("Directorio value", [662, 520, 88, 64], [689, 534, 707, 564]),
        ("Directorio +", [760, 524, 60, 56], [775, 541, 792, 558]),
        ("Syndicate value", [662, 654, 88, 64], [689, 668, 707, 698]),
        // Back and Remove stand 110 frame units lower in "Havana A · ON COMMIT (#362)",
        // below the result list of four items (26July's Eligibility since the cleanup).
        ("Back", [44, 1254, 180, 64], [96, 1272, 168, 1298]),
        ("Remove", [252, 1254, 660, 64], [426, 1272, 726, 1298]),
    ] {
        let drawn = glyphs(region);
        let close = drawn.is_some_and(|d| d.iter().zip(exported).all(|(a, b)| a.abs_diff(b) <= 2));
        if !close {
            missing.push(format!("{part}'s glyphs at {drawn:?}, not {exported:?}"));
        }
    }
    assert!(missing.is_empty(), "design A's frame differs: {missing:?}");
}

fn havana_guerrillas(view: &Value) -> Vec<(String, String, u64)> {
    view["observation"]["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|space| space["id"] == "havana")
        .unwrap()["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|piece| piece["kind"] == "Guerrilla")
        .map(|piece| {
            (
                piece["faction"].as_str().unwrap().to_owned(),
                piece["state"].as_str().unwrap().to_owned(),
                piece["count"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; The Twelve's Havana tie in design A at 4K"]
fn native_the_twelve_removes_a_chosen_havana_mix_and_hands_play_to_syndicate() {
    use super::construct::choose_row;
    use super::map_keys::{press, tab_to};
    use super::space_reason::hover;

    const HAVANA: &str = "space:havana";
    const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";
    const TWO: &str = "the-twelve:remove:havana:directorio-underground-2";
    const TWO_SYNDICATE: &str = "the-twelve:remove:havana:syndicate-underground-2";
    const DIRECTORIO_MINUS: &str = "popover:group:directorio-underground:minus";
    const DIRECTORIO_PLUS: &str = "popover:group:directorio-underground:plus";
    const SYNDICATE_MINUS: &str = "popover:group:syndicate-underground:minus";
    const SYNDICATE_PLUS: &str = "popover:group:syndicate-underground:plus";

    /// Steps the open popover's quantities by the keyboard and checks the mix reached.
    fn keyed(app: &mut Native, at: u64, steps: &[&str], mix: &str) -> Value {
        for control in steps {
            tab_to(app, control);
            press(app, "Enter", control);
        }
        let seen = app.table();
        assert_eq!(
            twelve_card(&seen)["rows"][0]["choice"],
            format!("{at}:{mix}"),
            "{steps:?}"
        );
        seen
    }

    let mut app = available_forces::unlaunched("the-twelve-tie-", "issue-300");
    reach_the_twelve(&app.save);
    app.launch_size("3840x2160");
    let landed = app.settled_table();
    assert_eq!(landed["observation"]["current_card"], 20);
    choose_row(&mut app, "event:shaded");
    let open = app.settled_table();
    let at = open["observation"]["revision"].as_u64().unwrap();
    assert_eq!(open["observation"]["owner"], "M26");
    assert_eq!(open["observation"]["executing"], "M26");
    assert_twelve_callouts(&open, None, 2.);
    app.capture("the-twelve-callouts");
    assert_twelve_callouts_drawn(
        &app,
        "the-twelve-callouts",
        &open,
        &["havana", "camaguey-province"],
    );
    assert_eq!(
        // Broken by its measured column (#360), so read as one line.
        choice_part(&open, "twelve-map-line")["text"]
            .as_str()
            .unwrap()
            .replace('\n', " "),
        "Havana and Camagüey Province are tied at 4 Guerrillas. Choose one on the map."
    );
    let targets = &open["observation"]["the_twelve"]["targets"];
    assert_eq!(targets.as_array().unwrap().len(), 2);
    assert_eq!(targets[0]["space"], "havana");
    assert_eq!(targets[1]["space"], "camaguey-province");
    assert!(
        targets
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["guerrillas"] == 4 && t["quota"] == 2)
    );
    for (space, state, reason) in [
        ("havana", "selectable", "Tied for most: 4 · remove 2"),
        (
            "camaguey-province",
            "selectable",
            "Tied for most: 4 · remove 2",
        ),
        ("santiago", "not-involved", "2 Guerrillas · fewer than 4"),
    ] {
        hover(
            &mut app,
            space,
            state,
            Some(reason),
            &format!("twelve-{space}-hover"),
        );
    }
    // The open Event is saved: a restart offers the same decision.
    let opened = app.save_bytes();
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settled_table()["observation"], open["observation"]);
    assert_eq!(app.save_bytes(), opened);

    // Pointer: an empty selection cannot commit; one of each previews the split.
    app.activate(HAVANA, at);
    let empty = app.table();
    let card = twelve_card(&empty);
    assert_eq!(card["kind"], "the-twelve", "{card}");
    assert_eq!(card["twelve"]["quota"], 2);
    assert_eq!(card["twelve"]["tied_with"], json!(["Camagüey Province"]));
    assert_eq!(card["twelve"]["selected"], 0);
    assert!(card["rows"][0]["choice"].is_null());
    app.activate("popover:commit", at);
    let refused = app.table();
    assert_eq!(
        refused["table"]["notice"],
        "Select 2 Guerrillas to return: 0 of 2 selected."
    );
    assert_eq!(refused["observation"], open["observation"]);
    app.activate(DIRECTORIO_PLUS, at);
    app.activate(SYNDICATE_PLUS, at);
    let split = app.table();
    // The refusal described the empty selection: a step puts its slip away, so the
    // complete selection is not shown beside "0 of 2 selected" (#301).
    assert_eq!(split["table"]["slip"]["shown"], false);
    assert_eq!(
        split["table"]["notice"],
        "Select 2 Guerrillas to return: 0 of 2 selected."
    );
    let card = twelve_card(&split);
    assert_eq!(card["rows"][0]["choice"], format!("{at}:{SPLIT}"));
    // The result is the authority's ON COMMIT list (#362), then what stays as a rule
    // note.
    let split_items = [
        "Havana: 1 Underground Directorio Guerrilla returns to Available",
        "Havana: 1 Underground Syndicate Guerrilla returns to Available",
        "Records Event (R 2.3.4)",
        // 26July executed the Event, so it is Ineligible for the next card (R 2.3.7;
        // the cleanup's oracle found it missing).
        "26July becomes Ineligible for card 21",
    ];
    assert_eq!(twelve_items(card), split_items);
    assert_eq!(
        card["twelve"]["stays"],
        "1 of each stays here. Government keeps Control."
    );
    assert_eq!(
        split["table"]["result_lists"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["part"] == "popover-results-label:on-commit")
            .unwrap()["items"],
        json!(split_items)
    );
    // The count and the note each draw on one line (#335); each item on its measured
    // lines, which read as the item.
    for (part, words) in [
        (
            "twelve-count",
            "4 Guerrillas here  ·  Tied with Camagüey Province",
        ),
        (
            "popover-note:0",
            "1 of each stays here. Government keeps Control.",
        ),
    ] {
        assert_twelve_drawn(&split, part, words, true);
    }
    for (n, item) in split_items.iter().enumerate() {
        let lines = popover_lines(&split, &format!("popover-result:on-commit:{n}"));
        let read: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
        assert_eq!(read, item.split_whitespace().collect::<Vec<_>>());
    }
    // The frame "Havana A · ON COMMIT (#362)" of `the-twelve.figcraft`, at 2 window
    // pixels per frame unit, within 2 px: the card, Remove, and the list's heading,
    // rule, marks, items and note (text on its left and top).
    let [left, top, right, bottom] = rect_of(&split["table"]["popover"]["bounds"]);
    for (actual, expected) in [(right - left, 956.), (bottom - top, 1352.)] {
        assert!((actual - expected).abs() <= 2., "{actual} {expected}");
    }
    let remove = rally_popover_part(&split, "popover-commit");
    for (actual, expected) in [
        (remove[0] - left, 248.),
        (remove[1] - top, 1250.),
        (remove[2] - remove[0], 668.),
        (remove[3] - remove[1], 72.),
    ] {
        assert!((actual - expected).abs() <= 2., "{actual} {expected}");
    }
    let mut measured = vec![];
    for (part, frame, edges) in [
        (
            "popover-results-label:on-commit",
            [21., 431., 0., 0.],
            &[0, 1][..],
        ),
        (
            "popover-results-rule:on-commit",
            [21., 454., 2., 132.],
            &[0, 1, 2, 3][..],
        ),
        (
            "popover-results-mark:on-commit:0",
            [29., 456., 16., 16.],
            &[0, 1, 2, 3][..],
        ),
        (
            "popover-results-mark:on-commit:1",
            [29., 500., 16., 16.],
            &[0, 1, 2, 3][..],
        ),
        (
            "popover-results-mark:on-commit:2",
            [29., 544., 16., 16.],
            &[0, 1, 2, 3][..],
        ),
        (
            "popover-result:on-commit:0",
            [53., 454., 0., 0.],
            &[0, 1][..],
        ),
        (
            "popover-result:on-commit:1",
            [53., 498., 0., 0.],
            &[0, 1][..],
        ),
        (
            "popover-results-mark:on-commit:3",
            [29., 568., 16., 16.],
            &[0, 1, 2, 3][..],
        ),
        (
            "popover-result:on-commit:2",
            [53., 542., 0., 0.],
            &[0, 1][..],
        ),
        (
            "popover-result:on-commit:3",
            [53., 566., 0., 0.],
            &[0, 1][..],
        ),
        ("popover-note:0", [21., 592., 0., 0.], &[0, 1][..]),
    ] {
        let [x, y, w, h] = frame.map(|v| v * 2.);
        let expected = [left + x, top + y, left + x + w, top + y + h];
        let native = rally_popover_part(&split, part);
        measured.push(json!({"part": part, "native": native, "layout": expected}));
        for &edge in edges {
            assert!(
                (native[edge] - expected[edge]).abs() <= 2.,
                "{part} edge {edge}: {native:?} vs {expected:?}"
            );
        }
    }
    std::fs::write(
        app.root.join("the-twelve-on-commit-bounds.json"),
        serde_json::to_vec_pretty(&measured).unwrap(),
    )
    .unwrap();
    assert_twelve_callouts(&split, Some("havana"), 2.);
    app.capture("the-twelve-havana-split");
    assert_twelve_callouts_drawn(&app, "the-twelve-havana-split", &split, &["havana"]);
    assert_twelve_frame_drawn(&app, "the-twelve-havana-split", [left, top, right, bottom]);
    // The quota is full: no group can rise.
    app.activate(DIRECTORIO_PLUS, at);
    let full = app.table();
    assert_eq!(
        full["table"]["notice"],
        "2 of 2 already selected. Lower another group first."
    );
    assert_eq!(twelve_card(&full)["twelve"]["selected"], 2);
    app.activate("popover:group:syndicate-underground:minus", at);
    app.activate(DIRECTORIO_PLUS, at);
    let two = app.table();
    assert_eq!(
        twelve_card(&two)["rows"][0]["choice"],
        format!("{at}:{TWO}")
    );
    assert_eq!(
        twelve_items(twelve_card(&two))[0],
        "Havana: 2 Underground Directorio Guerrillas return to Available"
    );
    assert_eq!(
        twelve_card(&two)["twelve"]["stays"],
        "2 Syndicate stay here. Government keeps Control."
    );
    app.capture("the-twelve-havana-two-directorio");
    // And the third mix, two Syndicate.
    for control in [
        DIRECTORIO_MINUS,
        DIRECTORIO_MINUS,
        SYNDICATE_PLUS,
        SYNDICATE_PLUS,
    ] {
        app.activate(control, at);
    }
    let two_syndicate = app.table();
    let card = twelve_card(&two_syndicate);
    assert_eq!(card["rows"][0]["choice"], format!("{at}:{TWO_SYNDICATE}"));
    assert_eq!(
        twelve_items(card)[0],
        "Havana: 2 Underground Syndicate Guerrillas return to Available"
    );
    assert_eq!(
        card["twelve"]["stays"],
        "2 Directorio stay here. Government keeps Control."
    );
    // The character budgets broke this after "Government"; it fits the text area
    // and draws on one line (#335).
    assert_twelve_drawn(
        &two_syndicate,
        "popover-note:0",
        "2 Directorio stay here. Government keeps Control.",
        true,
    );
    app.capture("the-twelve-havana-two-syndicate");
    // Back discards the selection and decides nothing.
    app.activate("popover:back", at);
    let back = app.table();
    assert!(back["table"]["popover"].is_null());
    assert_eq!(back["observation"], open["observation"]);
    assert_eq!(app.save_bytes(), opened);

    // The held faction choices offer the same mixes; a wrong seat, an incomplete mix
    // and a mix from a space below the maximum are refused without effect.
    let player = app.seat_agent("F2", "26july");
    let syndicate = app.seat_agent("F4", "syndicate");
    let (_, seen) = app.ask(&["observe", &player]);
    let view = &seen["view"];
    assert_eq!(view["decision"]["stands"], "open");
    assert_eq!(view["decision"]["yours"], true);
    assert_eq!(
        view["state"]["the_twelve"],
        open["observation"]["the_twelve"]
    );
    let offered: Vec<&str> = view["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1)
        .collect();
    assert_eq!(
        offered,
        [
            TWO,
            SPLIT,
            "the-twelve:remove:havana:syndicate-underground-2",
            "the-twelve:remove:camaguey-province:directorio-underground-2",
            // 26July's side decisions while it executes the Event (#302).
            "transfer",
            "remove",
        ]
    );
    app.decide(&syndicate, SPLIT, "refused");
    app.decide(
        &player,
        "the-twelve:remove:havana:directorio-underground-1",
        "refused",
    );
    app.decide(
        &player,
        "the-twelve:remove:santiago:26july-active-1",
        "refused",
    );
    assert_eq!(app.table()["observation"], open["observation"]);
    assert_eq!(app.save_bytes(), opened);
    let back = app.revision();
    app.activate("seat:26july:take-back", back);

    // Keyboard: the same space and all three mixes. The split is previewed again and
    // changed to two Directorio, and Remove commits that selection without Back.
    tab_to(&mut app, HAVANA);
    press(&mut app, "Enter", HAVANA);
    assert_eq!(twelve_card(&app.table())["twelve"]["selected"], 0);
    keyed(&mut app, at, &[DIRECTORIO_PLUS, SYNDICATE_PLUS], SPLIT);
    keyed(
        &mut app,
        at,
        &[DIRECTORIO_MINUS, SYNDICATE_PLUS],
        TWO_SYNDICATE,
    );
    keyed(&mut app, at, &[SYNDICATE_MINUS, DIRECTORIO_PLUS], SPLIT);
    let changed = keyed(&mut app, at, &[SYNDICATE_MINUS, DIRECTORIO_PLUS], TWO);
    assert_eq!(
        twelve_card(&changed)["twelve"]["stays"],
        "2 Syndicate stay here. Government keeps Control."
    );
    tab_to(&mut app, "popover:commit");
    press(&mut app, "Enter", "popover:commit");
    let mut done = app.settled_table();
    if !done["table"]["newspaper"]["open"].is_null() {
        assert_eq!(
            done["table"]["newspaper"]["open"]["report"]["faction"],
            "M26"
        );
        done = app.key("Escape");
    }
    let after = &done["observation"];
    assert_eq!(after["revision"], at + 1);
    assert_eq!(
        havana_guerrillas(&done),
        [("Syndicate".to_owned(), "Underground".to_owned(), 2)]
    );
    assert_eq!(after["owner"], "Syndicate");
    assert_eq!(after["executing"], Value::Null);
    assert_eq!(after["eligible"], json!([true, true, false, true]));
    assert_eq!(after["eligibility"]["m26_box"], "Event");
    assert_eq!(after["next"]["faction"], "Syndicate");
    assert_eq!(after["the_twelve"]["removal"]["space"], "havana");
    let ids: Vec<&str> = after["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1)
        .collect();
    assert_eq!(ids, SYNDICATE_CARD_20);
    // Pass and Construct without a Special Activity play (#344), and Construct with
    // Profit (#346).
    for c in after["choices"].as_array().unwrap() {
        let id = c["id"].as_str().unwrap().split_once(':').unwrap().1;
        assert_eq!(
            c["supported"],
            matches!(
                id,
                "syndicate:pass" | "syndicate:construct" | "syndicate:construct-profit"
            ),
            "{id}"
        );
    }
    assert_eq!(
        choice_part(&done, "choice-heading")["text"],
        "Syndicate · 2nd Eligible"
    );
    assert_eq!(
        choice_part(&done, "twelve-record")["text"],
        "26July · The Twelve · Havana · 2 Directorio Underground to Available"
    );
    // The drawn Sequence of Play: refined C lists 26July's shaded The Twelve Event as
    // action 0; card 20's cylinders stay until adjustment, 26July drops its 1st ribbon
    // and Syndicate holds the 2nd.
    let track = &done["table"]["eligibility"]["track"];
    assert_eq!(track["adjusted"], false);
    assert_eq!(track["actions"].as_array().unwrap().len(), 1);
    assert_eq!(track["actions"][0]["faction"], "M26");
    assert_eq!(track["actions"][0]["label"], "The Twelve");
    assert_eq!(track["actions"][0]["sublabel"], "Shaded Event");
    assert_eq!(track["ineligible"], json!(["Directorio"]));
    let rows: Vec<_> = track["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["faction"].as_str().unwrap(),
                row["eligible"].as_bool().unwrap(),
                row["role"].as_str(),
                row["acted"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("M26", true, None, true),
            ("Directorio", false, None, false),
            ("Syndicate", true, Some("2nd"), false),
            ("Government", true, None, false),
        ]
    );
    // Syndicate's agent now holds a decision this build plays (#344).
    let strip = done["table"]["seat_cards"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|part| part["part"] == "seat-strip-title")
        .unwrap();
    assert_eq!(strip["text"], "Syndicate: Thinking");
    app.capture("the-twelve-syndicate-handoff");
    let (_, told) = app.ask(&["observe", &syndicate]);
    let view = &told["view"];
    assert_eq!(view["decision"]["stands"], "open");
    assert_eq!(view["decision"]["yours"], true);
    let last = view["results"].as_array().unwrap().last().unwrap();
    assert_eq!(last["faction"], "M26");
    assert_eq!(last["action"], "event-shaded");
    assert_eq!(last["articles"][0]["title"], "The Twelve in Havana");
    assert_eq!(
        last["articles"][0]["lines"],
        json!(["Directorio: 2 Underground Guerrillas return to Available Forces."])
    );
    let committed = app.save_bytes();
    // A repeated commit is stale and changes nothing.
    app.request(
        json!({"op":"activate","revision":at,"choice":format!("{at}:{TWO}")}),
        false,
    );
    assert_eq!(app.save_bytes(), committed);
    app.quit();
    app.launch_size("3840x2160");
    assert_eq!(app.settled_table()["observation"], *after);
    app.quit();

    // Pointer, from the same open Event: the split is previewed, changed to two
    // Directorio, and Remove commits the changed selection without Back.
    app.save = app.root.join("pointer-commit.json");
    fs::write(&app.save, &opened).unwrap();
    app.launch_size("3840x2160");
    assert_eq!(app.settled_table()["observation"], open["observation"]);
    app.activate(HAVANA, at);
    app.activate(DIRECTORIO_PLUS, at);
    app.activate(SYNDICATE_PLUS, at);
    assert_eq!(
        twelve_card(&app.table())["rows"][0]["choice"],
        format!("{at}:{SPLIT}")
    );
    app.activate(SYNDICATE_MINUS, at);
    app.activate(DIRECTORIO_PLUS, at);
    assert_eq!(
        twelve_card(&app.table())["rows"][0]["choice"],
        format!("{at}:{TWO}")
    );
    app.activate("popover:commit", at);
    let mut pointed = app.settled_table();
    if !pointed["table"]["newspaper"]["open"].is_null() {
        pointed = app.key("Escape");
    }
    let by_pointer = &pointed["observation"];
    for field in [
        "revision",
        "spaces",
        "available",
        "standings",
        "the_twelve",
        "owner",
        "eligible",
        "eligibility",
        "choices",
    ] {
        assert_eq!(by_pointer[field], after[field], "{field}");
    }
    app.quit();
}
