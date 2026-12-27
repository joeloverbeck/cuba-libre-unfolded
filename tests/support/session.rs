//! Successful and refused decisions in save-backed integration tests.
use cuba_libre_unfolded::{Choice, Faction, save::Session};
use std::{fs, io::ErrorKind, path::Path};
use unfolded_record_replacement::previous_path;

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
    let id = format!("{}:{action}", view.revision);
    let choice = view.choices.iter().find(|choice| choice.id == id);
    // For an absent choice, the rules can still explain its refusal.
    let owner = choice.map_or(view.owner, |choice| choice.owner);
    session.submit(owner, view.revision, &id).map_err(|error| {
        let reason = if choice.is_some() {
            error.to_string()
        } else {
            format!("not offered: {error}")
        };
        diagnostic(&reason)
    })?;
    Ok(Submitted {
        owner,
        revision: view.revision,
        id,
    })
}

/// Submits the choice `id` as `owner` at `revision`, expects a refusal and returns it.
/// Fails unless the observation, the save at `path` and its `.previous` record are the
/// same afterwards. `id` is the full choice id, revision included: some callers submit
/// one from another revision.
#[track_caller]
pub(super) fn refused(
    session: &mut Session,
    path: &Path,
    owner: Faction,
    revision: u64,
    id: &str,
) -> String {
    let at = format!("choice `{id}` as {owner:?} at rev {revision}");
    let view = session.observe();
    let save = fs::read(path).unwrap();
    let previous = previous_record(path);
    let refusal = match session.submit(owner, revision, id) {
        Ok(()) => panic!("{at} was accepted, not refused"),
        Err(refusal) => refusal.to_string(),
    };
    assert_eq!(session.observe(), view, "{at} changed the observation");
    assert!(fs::read(path).unwrap() == save, "{at} changed the save");
    let after = previous_record(path);
    assert!(
        after.is_some() == previous.is_some(),
        "{at} made or removed the .previous record"
    );
    assert!(after == previous, "{at} changed the .previous record");
    refusal
}

/// [`refused`] for `action` at the revision it is submitted for.
#[track_caller]
pub(super) fn refused_action(
    session: &mut Session,
    path: &Path,
    owner: Faction,
    revision: u64,
    action: &str,
) -> String {
    refused(
        session,
        path,
        owner,
        revision,
        &format!("{revision}:{action}"),
    )
}

/// The bytes of the save's `.previous` record, or `None` while there is none.
#[track_caller]
fn previous_record(path: &Path) -> Option<Vec<u8>> {
    match fs::read(previous_path(path)) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => panic!("the .previous record cannot be read: {error}"),
    }
}

/// A refusal before the first decision, when the save has no `.previous` record yet, and
/// one after the first decision has made it.
#[test]
fn refusals_leave_the_match_and_its_records_with_and_without_a_previous_record() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
    assert!(!previous_path(&path).exists());
    let wrong_seat = refused(&mut session, &path, Faction::Government, 0, "0:terror");
    assert!(!wrong_seat.is_empty());
    assert!(!previous_path(&path).exists());

    act(&mut session, "terror");
    assert!(previous_path(&path).exists());
    let stale = refused(&mut session, &path, Faction::M26, 0, "0:transfer");
    assert_eq!(
        stale,
        refused_action(&mut session, &path, Faction::M26, 0, "transfer")
    );
}

#[test]
fn submission_diagnostics_include_context_and_reason() {
    use super::inspection_only::INSPECTION_ONLY;

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("task.json");
    let mut session = Session::create_seeded(&path, 5).unwrap();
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

    act(&mut session, "transfer");
    let before = session.observe();
    assert!(!before.choices.iter().any(|c| c.action() == "ask:0:7"));
    let absent = try_act(&mut session, "ask:0:7")
        .err()
        .expect("an amount beyond the offered limit is refused");
    assert!(absent.contains(&format!("choice `ask:0:7` at rev {}:", before.revision)));
    assert!(
        absent.contains("7 is more than 6: Government has 6 Resources."),
        "{absent}"
    );
    assert!(absent.contains("offered:") && absent.contains("\"ask:0:6\""));
    assert_eq!(session.observe(), before);
}
