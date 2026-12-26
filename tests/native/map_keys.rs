//! #168: the keyboard reaches the spaces the open decision offers. Tab goes from the
//! panel's controls to the selectable spaces, then the blocked ones; a focused space
//! shows its tag; Enter or Space opens and closes its popover as a click does; the
//! popover's rows and button take the keyboard; Escape closes it and returns focus to
//! the space. Played at the owner's display, through the development seat's own keys.
use super::*;

/// Presses Tab at `revision` and returns the table once settled. The settle reply is the
/// settled table's observation, so a second observe would read the same state; a Tab
/// keeps the match revision, so one revision serves a whole run of Tabs.
pub(super) fn tab_at(app: &mut Native, revision: u64) -> Value {
    app.request(json!({"op":"key","revision":revision,"key":"Tab"}), true);
    app.request(json!({"op":"settle"}), true)
}

/// The keyboard focus outside the transfer modal.
fn choice_focus(view: &Value) -> String {
    view["table"]["choice"]["focus"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

/// Presses Tab until `stop` has keyboard focus, letting each focused tag's dwell end,
/// and returns every stop focus passed through, `stop` last.
pub(super) fn tab_to(app: &mut Native, stop: &str) -> Vec<String> {
    let mut passed = vec![];
    let revision = app.table()["observation"]["revision"].as_u64().unwrap();
    for _ in 0..40 {
        let focus = choice_focus(&tab_at(app, revision));
        passed.push(focus.clone());
        if focus == stop {
            return passed;
        }
    }
    panic!("Tab never reached {stop}: {passed:?}");
}

/// Presses `key` (Enter or Space) on the focused control `focused`, as a player does,
/// and returns the settled table.
pub(super) fn press(app: &mut Native, key: &str, focused: &str) -> Value {
    let revision = app.table()["observation"]["revision"].as_u64().unwrap();
    app.request(
        json!({"op":"key","revision":revision,"key":key,"focused":focused}),
        true,
    );
    app.request(json!({"op":"settle"}), true)
}
