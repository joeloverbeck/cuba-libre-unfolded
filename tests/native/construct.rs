use super::*;

/// Pins `action`'s row and commits it; returns the reply of the last settle.
pub(super) fn choose_row(app: &mut Native, action: &str) -> Value {
    let revision = app.revision();
    app.activate(&format!("option:{action}"), revision);
    app.choose(action)
}
