//! #206: the seat controls in the window. The sessions run no model (`faction_seats`).
use super::{faction_seats::GOVERNMENT, *};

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

impl Native {
    /// Presses a seat control with the pointer, at whatever the table is doing.
    pub(super) fn press(&mut self, control: &str) -> Value {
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
        "terror:santiago:opposition",
        "terror:finish",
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
            app.rooms().make().unwrap();
            let socket = app.rooms().socket();
            let other = std::os::unix::net::UnixListener::bind(&socket).unwrap();
            app.key(GOVERNMENT);
            let view = app.press("seat:government:codex");
            assert_eq!(view["table"]["slip"]["kind"], "error", "{size}");
            let slip = rect_of(&view["table"]["slip"]["bounds"]);
            clear_of_the_cards(&view, "slip", slip);
            app.capture(&format!("slip-{owner}-{size}"));
            drop(other);
            std::fs::remove_file(socket).unwrap();
            app.activate(
                "notice-slip",
                view["observation"]["revision"].as_u64().unwrap(),
            );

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
