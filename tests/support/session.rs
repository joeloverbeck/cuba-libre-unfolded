//! Successful decisions in save-backed integration tests.
use cuba_libre_unfolded::{Choice, Faction, save::Session};

/// A submitted decision, as the session received it.
pub(super) struct Submitted {
    pub(super) owner: Faction,
    pub(super) revision: u64,
    pub(super) id: String,
}

/// Submits an offered action as the faction that owns its choice.
#[track_caller]
pub(super) fn act(session: &mut Session, action: &str) -> Submitted {
    match try_act(session, action) {
        Ok(submitted) => submitted,
        Err(error) => panic!("{error}"),
    }
}

/// Allows a played-route test to add its route and step to the failure diagnostic.
pub(super) fn try_act(session: &mut Session, action: &str) -> Result<Submitted, String> {
    let view = session.observe();
    let diagnostic = |reason: &str| {
        let offered: Vec<_> = view.choices.iter().map(Choice::action).collect();
        format!(
            "choice `{action}` at rev {}: {reason}; offered: {offered:?}",
            view.revision
        )
    };
    let choice = view
        .choices
        .iter()
        .find(|choice| choice.action() == action)
        .ok_or_else(|| diagnostic("not offered"))?;
    session
        .submit(choice.owner, view.revision, &choice.id)
        .map_err(|error| diagnostic(&error.to_string()))?;
    Ok(Submitted {
        owner: choice.owner,
        revision: view.revision,
        id: choice.id.clone(),
    })
}

#[test]
fn submission_diagnostics_include_context_and_reason() {
    use super::inspection_only::INSPECTION_ONLY;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut session = Session::open(&path, None).unwrap();
    let mut stale = Session::open(&path, None).unwrap();

    let missing = try_act(&mut session, "missing-action")
        .err()
        .expect("an absent action is refused");
    assert!(missing.contains("choice `missing-action` at rev 0: not offered"));
    assert!(missing.contains("offered:") && missing.contains("\"terror\""));

    let refusal = session
        .submit(Faction::M26, 0, &format!("0:{INSPECTION_ONLY}"))
        .unwrap_err()
        .to_string();
    let unsupported = try_act(&mut session, INSPECTION_ONLY)
        .err()
        .expect("the inspection-only action is refused");
    assert!(unsupported.contains(&format!("choice `{INSPECTION_ONLY}` at rev 0:")));
    assert!(unsupported.contains(&refusal));
    assert!(unsupported.contains("offered:") && unsupported.contains("\"terror\""));

    act(&mut session, "terror");
    let save_error = try_act(&mut stale, "pass")
        .err()
        .expect("the stale session cannot replace the save");
    assert!(save_error.contains("choice `pass` at rev 0:"));
    assert!(save_error.contains("Save changed in another session; reload before continuing"));
    assert!(save_error.contains("offered:") && save_error.contains("\"terror\""));
}
