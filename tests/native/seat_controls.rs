//! #206: the seat controls in the window, through the development seat: the cards, the
//! line sheet and the strip against their layout record, each state a seat shows, and
//! handing over and taking back by pointer and keyboard at any time. The sessions are the
//! real client's and run no model (`faction_seats`).
use super::{available_forces::start, faction_seats::seat, *};

const FACTIONS: [(&str, &str); 4] = [
    ("government", "Government"),
    ("26july", "M26"),
    ("directorio", "Directorio"),
    ("syndicate", "Syndicate"),
];

/// The drawn seat parts by name: each one's words and its rectangle.
fn parts(view: &Value) -> std::collections::BTreeMap<String, (Value, [f64; 4])> {
    view["table"]["seat_cards"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|part| {
            (
                part["part"].as_str().unwrap().to_owned(),
                (part["text"].clone(), rect_of(&part["bounds"])),
            )
        })
        .collect()
}

/// What `name` says, when it is drawn.
fn says(view: &Value, name: &str) -> Option<String> {
    parts(view)
        .get(name)
        .map(|(text, _)| text.as_str().unwrap().to_owned())
}

/// The shown controls whose names start with `prefix`.
fn controls(view: &Value, prefix: &str) -> Vec<String> {
    let mut names: Vec<String> = view["table"]["controls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|control| control["name"].as_str().unwrap().to_owned())
        .filter(|name| name.starts_with(prefix))
        .collect();
    names.sort();
    names
}

impl Native {
    /// Presses a seat control with the pointer, at whatever the table is doing.
    fn press(&mut self, control: &str) -> Value {
        let revision = self.revision();
        self.request(
            json!({"op":"activate","revision":revision,"component":control}),
            true,
        );
        self.settled_table()
    }
    /// Tabs to `control` and presses Enter on it.
    pub(super) fn press_by_keyboard(&mut self, control: &str) -> Value {
        let revision = self.revision();
        for _ in 0..60 {
            let view = self.table();
            let table = &view["table"];
            let focus = if table["transfer"]["state"]["shown"] == true {
                &table["transfer"]["state"]["focus"]
            } else {
                &table["choice"]["focus"]
            };
            if focus == control {
                self.request(
                    json!({"op":"key","revision":revision,"key":"Enter","focused":control}),
                    true,
                );
                return self.settled_table();
            }
            self.request(json!({"op":"key","revision":revision,"key":"Tab"}), true);
            self.settled_table();
        }
        panic!("Tab does not reach {control}");
    }
}

fn disjoint(a: [f64; 4], b: [f64; 4]) -> bool {
    a[2] <= b[0] || a[0] >= b[2] || a[3] <= b[1] || a[1] >= b[3]
}

/// `open`, where the slip or Save · quit's tag is drawn, covers no drawn part of a seat
/// card, no other area, the decision panel's and Save · quit's included, and no control
/// the pointer could press: the owner's ruling of 2026-11-25.
fn clear_of_the_cards(view: &Value, what: &str, open: [f64; 4]) {
    let cards = parts(view);
    for (slug, _) in FACTIONS {
        assert!(cards.contains_key(&format!("seat:{slug}")), "{slug}");
    }
    for (name, (_, at)) in &cards {
        assert!(
            disjoint(open, *at),
            "the {what} {open:?} covers {name} {at:?}"
        );
    }
    let areas = view["table"]["main_view"]["areas"].as_object().unwrap();
    for (name, at) in areas {
        let at = rect_of(at);
        assert!(
            disjoint(open, at),
            "the {what} {open:?} covers {name} {at:?}"
        );
    }
    for control in view["table"]["controls"].as_array().unwrap() {
        let name = control["name"].as_str().unwrap();
        let [x, y]: [f64; 2] = serde_json::from_value(control["position"].clone()).unwrap();
        assert!(
            name == "notice-slip" || disjoint(open, [x, y, x, y]),
            "the {what} {open:?} covers {name} at {x}, {y}"
        );
    }
}

/// The notice slip and Save · quit's tag stand above the seat cards in every window the
/// regressions use, with Syndicate's card, the nearest, forward and not (the owner's
/// ruling of 2026-11-25).
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan"]
fn native_the_slip_and_save_quits_tag_clear_the_seat_cards() {
    use cuba_libre_unfolded::save::Session;
    let mut app = super::available_forces::unlaunched("slip-clear-", "issue-206");
    let opening = app.save.clone();
    let forward = app.root.join("syndicate-decides.json");
    drop(Session::create_seeded(&opening, Session::KIDNAP_ROLLS_1).unwrap());
    let mut session = Session::create_seeded(&forward, Session::KIDNAP_ROLLS_1).unwrap();
    for action in [
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "end-terror",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
        "government:assault",
        // Finish needs a paid space (#563): Syndicate funds a Havana space that removes
        // nothing.
        "transfer",
        "ask:3:1",
        "authorize:1",
        "assault:havana:none",
        "end-assault",
    ] {
        let view = session.observe();
        let choice = view.choices.iter().find(|c| c.action() == action);
        let choice = choice.unwrap_or_else(|| panic!("{action} is not offered"));
        session
            .submit(choice.owner, view.revision, &choice.id)
            .unwrap();
    }
    drop(session);
    for size in ["3840x2160", "1440x960"] {
        for (save, owner) in [(&opening, "M26"), (&forward, "Syndicate")] {
            if owner == "M26" && size != "3840x2160" {
                continue;
            }
            app.save = save.clone();
            app.launch_as_is(size);
            let view = app.settled_table();
            assert_eq!(view["observation"]["owner"], owner);
            assert_eq!(
                parts(&view).contains_key("seat:syndicate-edge"),
                owner == "Syndicate",
                "{size}: which card stands forward"
            );
            // A socket where another table answers refuses the hand-over, as an error.
            let other = std::os::unix::net::UnixListener::bind(app.player_socket()).unwrap();
            let view = app.press("seat:government:hand-over");
            assert_eq!(view["table"]["slip"]["kind"], "error", "{size}");
            let slip = rect_of(&view["table"]["slip"]["bounds"]);
            clear_of_the_cards(&view, "slip", slip);
            app.capture(&format!("slip-{owner}-{size}"));
            drop(other);
            std::fs::remove_file(app.player_socket()).unwrap();
            app.activate(
                "notice-slip",
                view["observation"]["revision"].as_u64().unwrap(),
            );

            // Directorio's and Syndicate's line sheets reach past the slip's left edge, and
            // the slip stands in front of them, so its words are read.
            for seat in ["directorio", "syndicate"] {
                if owner == "Syndicate" {
                    break;
                }
                app.press(&format!("seat:{seat}:hand-over"));
                app.press(&format!("seat:{seat}:copy"));
                super::activate_inspection_only(&mut app);
                app.activate("choice-commit", 0);
                let view = app.settled_table();
                let [left, _, _, foot] = rect_of(&view["table"]["slip"]["bounds"]);
                let sheet = parts(&view)["seat-line"].1;
                assert!(sheet[0] < left && left < sheet[2] && foot < sheet[3]);
                let name = format!("slip-before-the-sheet-of-{seat}");
                app.capture(&name);
                let capture = image::open(app.root.join(format!("{name}.png"))).unwrap();
                let capture = capture.to_rgb8();
                let edge = (0..3).any(|x| {
                    let pixel = capture.get_pixel(left as u32 + x, foot as u32 - 60);
                    pixel.0.iter().map(|&c| u32::from(c)).sum::<u32>() < 560
                });
                assert!(edge, "{seat}'s sheet covers the slip's left edge");
                app.activate("notice-slip", 0);
                app.press(&format!("seat:{seat}:take-back"));
            }

            let view = app.point("quit");
            assert_eq!(view["table"]["top"]["item"], "save-quit", "{size}");
            let tag = rect_of(&view["table"]["top"]["bounds"]);
            clear_of_the_cards(&view, "tag", tag);
            app.capture(&format!("tag-{owner}-{size}"));
            // Both keep Save · quit's right edge, above it.
            let plate = rect_of(&view["table"]["main_view"]["areas"]["save-quit"]);
            for (what, open) in [("slip", slip), ("tag", tag)] {
                assert!((open[2] - plate[2]).abs() <= 1., "{size}: {what} {open:?}");
                assert!(open[3] < plate[1], "{size}: {what} {open:?}");
            }
            app.quit();
        }
    }
}

#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan"]
fn native_terror_withdrawal_follows_its_choice_owner() {
    let mut app = start("terror-withdrawal-", "issue-250", "3840x2160");
    for action in ["terror", "transfer", "ask:0:1", "wait"] {
        app.choose(action);
    }
    let revision = app.revision();
    assert_eq!(revision, 4);
    let before = app.save_bytes();

    app.press("seat:26july:hand-over");
    // Going back withdraws; End Terror is refused before a resolved space (#563).
    {
        let action = "back-to-choice";
        let pinned = app.press_by_keyboard(&format!("step:{action}"));
        assert_eq!(pinned["observation"]["owner"], "Government");
        assert_eq!(pinned["table"]["choice"]["pinned"], action);
        assert_eq!(
            choice_part(&pinned, &format!("step:{action}-note"))["text"],
            "26July's seat"
        );
        assert_eq!(
            choice_part(&pinned, "execution-commit-label")["text"],
            "26July's seat chooses"
        );
        assert!(controls(&pinned, &format!("{revision}:{action}")).is_empty());
        assert!(
            pinned["table"]["controls"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["name"] == "execution-commit" && c["choice"] == false)
        );
        assert_eq!(app.save_bytes(), before);
        app.capture(&format!("held-{action}"));
        let pointer = app.press("execution-commit");
        assert_eq!(pointer["observation"], pinned["observation"]);
        assert_eq!(app.save_bytes(), before);
        let keyboard = app.press_by_keyboard("execution-commit");
        assert_eq!(
            keyboard["table"]["notice"],
            "Only 26July's seat can choose this option."
        );
        assert_eq!(keyboard["observation"], pinned["observation"]);
        assert_eq!(app.save_bytes(), before);
    }

    app.choose("reopen");
    assert_eq!(app.table()["table"]["transfer"]["state"]["shown"], true);
    app.choose("wait");
    app.press("step:back-to-choice");
    let restored = app.press("seat:26july:take-back");
    let revision = app.revision();
    assert_eq!(restored["table"]["choice"]["pinned"], "back-to-choice");
    let end = app.press_by_keyboard(&format!("{revision}:back-to-choice"));
    assert_eq!(end["observation"]["revision"], revision + 1);
    assert_eq!(end["observation"]["action"], "Open");
    assert_eq!(end["observation"]["transfer"], Value::Null);

    // Government can still answer with 26July's seat handed over.
    for action in ["terror", "transfer", "ask:0:1", "wait"] {
        app.choose(action);
    }
    app.press("seat:26july:hand-over");
    app.choose("reopen");
    app.choose("decline");
    let declined = app.table();
    assert_eq!(declined["observation"]["transfer"], Value::Null);
    assert_eq!(seat(&declined, "M26")["state"], "awaiting");

    // In the reverse assignment, 26July can end Terror while Government waits, once
    // Terror has resolved a space (#563): Syndicate funds Oriente's first.
    app.press("seat:26july:take-back");
    for action in ["transfer", "ask:3:1", "authorize:1", "terror:oriente"] {
        app.choose(action);
    }
    app.choose("transfer");
    app.press("seat:government:hand-over");
    app.choose("ask:0:1");
    let pinned = app.press_by_keyboard("step:end-terror");
    assert_eq!(pinned["observation"]["owner"], "Government");
    assert_eq!(says(&pinned, "seat-strip-title"), None);
    app.capture("human-end-terror");
    let revision = app.revision();
    let ended = app.press_by_keyboard(&format!("{revision}:end-terror"));
    assert_eq!(ended["observation"]["revision"], revision + 1);
    assert_eq!(ended["observation"]["finished"], true);
    assert_eq!(ended["observation"]["transfer"], Value::Null);
    app.quit();
}
