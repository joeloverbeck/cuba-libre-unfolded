//! The Twelve's rule fixtures on the rendered table (#301). Each starts from the
//! played Havana tie at card 20 and prepares a position in memory only:
//! `Session::prepare_rule_fixture` never writes it, so no save holds it and the
//! played save stays as it was. The six-group list does not occur in play, since only
//! 26July's Guerrillas turn Active in this build. No Guerrilla on the map does: the
//! fixture is a quicker copy of a case `persistence::` plays at the selection and after
//! 26July's own removals. Positions reached by play are the integration and
//! `tests/native` regressions'.
use super::*;
use crate::game::the_twelve::HAVANA_TIE_ACTIONS;
use crate::game::the_twelve::fixture::{clear_guerrillas, deploy};
use crate::{Game, Kind, State};
use std::fs;
use std::path::Path;

fn evidence(prefix: &str) -> PathBuf {
    let evidence = std::env::var_os("CUBA_NATIVE_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "local/verification/issue-301".into());
    fs::create_dir_all(&evidence).unwrap();
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(evidence)
        .unwrap()
        .keep()
        .canonicalize()
        .unwrap()
}

/// The played save at card 20, then the table on it with `edit` prepared in memory.
pub(super) fn prepared(
    root: &Path,
    edit: impl FnOnce(&mut Game),
) -> (App, shared::Seat<Table>, Vec<u8>) {
    let save = root.join("played.json");
    let mut played = Session::create_seeded(&save, Session::KIDNAP_ROLLS_1).unwrap();
    for action in HAVANA_TIE_ACTIONS {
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

pub(super) fn act(seat: &mut shared::Seat<Table>, app: &mut App, request: Value) -> Value {
    ask(seat, app, request);
    ask(seat, app, json!({"op":"settle"}))
}

/// A commit's report may open as the newspaper; Escape puts it away.
fn put_away_report(seat: &mut shared::Seat<Table>, app: &mut App, view: Value) -> Value {
    if view["table"]["newspaper"]["open"].is_null() {
        return view;
    }
    let at = view["observation"]["revision"].as_u64().unwrap();
    act(seat, app, json!({"op":"key","revision":at,"key":"Escape"}))
}

/// 26July pins the shaded Event and commits it at the panel's foot, as a player does.
fn open_event(seat: &mut shared::Seat<Table>, app: &mut App) -> Value {
    let view = ask(seat, app, json!({"op":"settle"}));
    let at = view["observation"]["revision"].as_u64().unwrap();
    let action = |component: &str| json!({"op":"activate","revision":at,"component":component});
    act(seat, app, action("option:event:shaded"));
    act(
        seat,
        app,
        json!({"op":"activate","revision":at,"choice":format!("{at}:event:shaded")}),
    )
}

fn rect(value: &Value) -> [f64; 4] {
    let v: Vec<f64> = value
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_f64().unwrap())
        .collect();
    [v[0], v[1], v[2], v[3]]
}

fn part(view: &Value, name: &str) -> [f64; 4] {
    let parts = view["table"]["popover"]["parts"].as_array().unwrap();
    let part = parts
        .iter()
        .find(|part| part["part"] == name)
        .unwrap_or_else(|| panic!("{name} missing in {parts:?}"));
    rect(&part["bounds"])
}

/// The lines a popover part draws.
fn drawn_lines(view: &Value, name: &str) -> Vec<String> {
    let parts = view["table"]["popover"]["parts"].as_array().unwrap();
    let part = parts.iter().find(|part| part["part"] == name).unwrap();
    let text = part["text"].as_str().unwrap();
    text.split('\n').map(str::to_owned).collect()
}

/// A crowded list: one Guerrilla of each faction and face in Matanzas, six groups,
/// quota three. The card shrinks to stay in the map's clear area; the incomplete and
/// full states and Remove are reached by pointer and keyboard; Remove commits once.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; a prepared crowded Twelve popover at 4K"]
fn native_prepared_crowded_twelve_keeps_remove_reachable() {
    use crate::Faction::{Directorio, M26, Syndicate};
    const SPACE: &str = "space:matanzas";
    let root = evidence("twelve-crowded-");
    let (mut app, mut seat, saved) = prepared(&root, |game| {
        clear_guerrillas(game);
        for faction in [M26, Directorio, Syndicate] {
            for state in [State::Underground, State::Active] {
                deploy(game, "matanzas", faction, Kind::Guerrilla, state, 1);
            }
        }
    });
    let open = open_event(&mut seat, &mut app);
    let at = open["observation"]["revision"].as_u64().unwrap();
    let target = &open["observation"]["the_twelve"]["targets"];
    assert_eq!(target.as_array().unwrap().len(), 1);
    assert_eq!(
        (
            &target[0]["space"],
            &target[0]["guerrillas"],
            &target[0]["quota"]
        ),
        (&json!("matanzas"), &json!(6), &json!(3))
    );
    let activate = |component: &str| json!({"op":"activate","revision":at,"component":component});
    let empty = act(&mut seat, &mut app, activate(SPACE));
    let card = &empty["table"]["popover"]["card"];
    assert_eq!(card["kind"], "the-twelve", "{card}");
    assert_eq!(card["twelve"]["groups"].as_array().unwrap().len(), 6);
    // The card lies inside the clear area, the whole of it on screen.
    let [left, top, right, bottom] = rect(&empty["table"]["popover"]["bounds"]);
    let [_, clear_top, _, clear_bottom] = rect(&empty["table"]["main_view"]["clear"]);
    assert!(
        top >= clear_top && bottom <= clear_bottom + 1.,
        "{top} {bottom}"
    );
    // Evenly scaled: the frame's 2 × 834 would not fit.
    let scale = (right - left) / 478.;
    assert!(
        scale < 2. && bottom - top >= 834. * scale - 1.,
        "{scale} {top} {bottom}"
    );
    let remove = part(&empty, "popover-commit");
    assert!(remove[1] > top && remove[3] <= bottom, "{remove:?}");
    ask(
        &mut seat,
        &mut app,
        json!({"op":"capture","path":root.join("crowded-empty.png")}),
    );
    // Pointer: an incomplete selection is refused, and the refusal goes once the
    // selection changes.
    let refused = act(&mut seat, &mut app, activate("popover:commit"));
    assert_eq!(
        refused["table"]["notice"],
        "Select 3 Guerrillas to return: 0 of 3 selected."
    );
    assert_eq!(refused["table"]["slip"]["shown"], true);
    assert_eq!(refused["observation"], open["observation"]);
    act(
        &mut seat,
        &mut app,
        activate("popover:group:26july-active:plus"),
    );
    let one = act(
        &mut seat,
        &mut app,
        activate("popover:group:syndicate-active:plus"),
    );
    assert_eq!(one["table"]["slip"]["shown"], false);
    assert_eq!(one["table"]["popover"]["card"]["twelve"]["selected"], 2);
    // Keyboard: the last group, then the full quota refuses another.
    let key = |name: &str| json!({"op":"key","revision":at,"key":"Enter","focused":name});
    for _ in 0..40 {
        let view = ask(&mut seat, &mut app, json!({"op":"observe"}));
        if view["table"]["choice"]["focus"] == "popover:group:directorio-underground:plus" {
            break;
        }
        act(
            &mut seat,
            &mut app,
            json!({"op":"key","revision":at,"key":"Tab"}),
        );
    }
    let full = act(
        &mut seat,
        &mut app,
        key("popover:group:directorio-underground:plus"),
    );
    let quantities = &full["table"]["popover"]["card"]["twelve"];
    assert_eq!(quantities["selected"], 3);
    // The result is the authority's ON COMMIT list (#362), drawn from the row's own
    // `on-commit-result` lines: each returned group is an item, then what stays is a
    // rule note.
    let rows = full["table"]["popover"]["card"]["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "The Twelve's popover has one row");
    let items: Vec<String> = rows[0]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|line| line[0] == "on-commit-result")
        .map(|line| line[1].as_str().unwrap().to_owned())
        .collect();
    assert!(!items.is_empty(), "the complete mix lists ON COMMIT items");
    for returned in [
        "Matanzas: 1 Active 26July Guerrilla returns to Available",
        "Matanzas: 1 Underground Directorio Guerrilla returns to Available",
        "Matanzas: 1 Active Syndicate Guerrilla returns to Available",
    ] {
        assert!(items.iter().any(|i| i == returned), "{returned}: {items:?}");
    }
    assert_eq!(
        quantities["stays"],
        "1 of each stays here. It stays Uncontrolled."
    );
    // Each item draws on its measured lines, which read as the item; the note follows
    // the list on one line, and Remove follows the note; the card stays inside the
    // clear area.
    for (n, item) in items.iter().enumerate() {
        let drawn = drawn_lines(&full, &format!("popover-result:on-commit:{n}"));
        let read: Vec<&str> = drawn.iter().flat_map(|l| l.split_whitespace()).collect();
        assert_eq!(read, item.split_whitespace().collect::<Vec<_>>());
    }
    assert_eq!(
        drawn_lines(&full, "popover-note:0"),
        ["1 of each stays here. It stays Uncontrolled."]
    );
    let last = part(
        &full,
        &format!("popover-result:on-commit:{}", items.len() - 1),
    );
    let stays = part(&full, "popover-note:0");
    let remove = part(&full, "popover-commit");
    assert!(
        last[3] <= stays[1] && stays[3] <= remove[1],
        "{last:?} {stays:?} {remove:?}"
    );
    let [_, top, _, bottom] = rect(&full["table"]["popover"]["bounds"]);
    assert!(
        top >= clear_top && bottom <= clear_bottom + 1.,
        "{top} {bottom}"
    );
    // A pointer on another group's + at the full quota is refused, and says why.
    let refused = act(
        &mut seat,
        &mut app,
        activate("popover:group:directorio-active:plus"),
    );
    assert_eq!(
        refused["table"]["notice"],
        "3 of 3 already selected. Lower another group first."
    );
    assert_eq!(refused["table"]["slip"]["shown"], true);
    assert_eq!(refused["table"]["popover"]["card"]["twelve"]["selected"], 3);
    ask(
        &mut seat,
        &mut app,
        json!({"op":"capture","path":root.join("crowded-full.png")}),
    );
    // Remove by pointer commits the mix once.
    let done = act(&mut seat, &mut app, activate("popover:commit"));
    let done = put_away_report(&mut seat, &mut app, done);
    let after = &done["observation"];
    assert_eq!(after["revision"], at + 1);
    assert_eq!(after["owner"], "Syndicate");
    assert_eq!(
        after["the_twelve"]["removal"]["pieces"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    let matanzas = after["spaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "matanzas")
        .unwrap();
    let left: u64 = matanzas["pieces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["count"].as_u64().unwrap())
        .sum();
    assert_eq!(left, 3);
    // The fixture is never written: the played save is unchanged.
    assert_eq!(fs::read(root.join("played.json")).unwrap(), saved);
}

/// No Guerrilla on the map (R 5.1.3): the Event names no space, its one row resolves
/// it, and Syndicate is then 2nd Eligible.
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan; a prepared Twelve with no Guerrilla at 4K"]
fn native_prepared_twelve_with_no_guerrilla_resolves_without_a_space() {
    let root = evidence("twelve-none-");
    let (mut app, mut seat, saved) = prepared(&root, clear_guerrillas);
    let open = open_event(&mut seat, &mut app);
    let at = open["observation"]["revision"].as_u64().unwrap();
    assert_eq!(open["observation"]["the_twelve"]["targets"], json!([]));
    let choices = open["observation"]["choices"].as_array().unwrap();
    // Remove no Guerrillas, then 26July's side decisions (#302); none names a space.
    let actions: Vec<&str> = choices
        .iter()
        .map(|c| c["id"].as_str().unwrap().split_once(':').unwrap().1)
        .collect();
    assert_eq!(actions, ["the-twelve:remove-none", "transfer", "remove"]);
    assert!(choices.iter().all(|c| c["site"].is_null()));
    let lines = open["table"]["choice_parts"].as_array().unwrap();
    let text = |name: &str| {
        lines
            .iter()
            .find(|p| p["part"] == name)
            .unwrap_or_else(|| panic!("{name} missing"))["text"]
            .clone()
    };
    // Nothing changes, so the line is a rule note (#360), broken by its measured
    // column with its closing citation whole.
    assert_eq!(
        text("twelve-map-line").as_str().unwrap().replace('\n', " "),
        "No Guerrilla is on the map, so the Event removes none (local policy, #301; R 5.1.3)."
    );
    let note = lines
        .iter()
        .find(|p| p["part"] == "twelve-map-line")
        .unwrap();
    assert_eq!(note["line_kind"], "rule-note");
    assert!(
        note["text"]
            .as_str()
            .unwrap()
            .lines()
            .any(|l| l.ends_with("(local policy, #301; R 5.1.3).")),
        "{note}"
    );
    ask(
        &mut seat,
        &mut app,
        json!({"op":"capture","path":root.join("none-open.png")}),
    );
    act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":at,"component":"option:the-twelve:remove-none"}),
    );
    let done = act(
        &mut seat,
        &mut app,
        json!({"op":"activate","revision":at,"choice":format!("{at}:the-twelve:remove-none")}),
    );
    let done = put_away_report(&mut seat, &mut app, done);
    let after = &done["observation"];
    assert_eq!(after["revision"], at + 1);
    assert_eq!(
        after["the_twelve"]["removal"],
        json!({"space": null, "pieces": []})
    );
    assert_eq!(after["spaces"], open["observation"]["spaces"]);
    assert_eq!(after["owner"], "Syndicate");
    let lines = done["table"]["choice_parts"].as_array().unwrap();
    assert!(lines.iter().any(|p| p["part"] == "twelve-record"
        && p["line_kind"] == "rule-note"
        && p["text"] == "26July · The Twelve · no Guerrilla on the map · none returned"));
    ask(
        &mut seat,
        &mut app,
        json!({"op":"capture","path":root.join("none-resolved.png")}),
    );
    assert_eq!(fs::read(root.join("played.json")).unwrap(), saved);
}
