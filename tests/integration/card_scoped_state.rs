//! Card-17-only `Game` state is unset off card 17 on every played route (#666). In #656,
//! `Game::record_with_special_activity` wrote card 17's finished-Operation record, and card
//! 18's Government Assault reaches that function too, so that Assault wrote the record on card
//! 18 and every later observation and save kept it, until a `current_card == 17` check limited
//! the write. This test plays each route in `routes::ROUTES` one decision at a time through a
//! `Session` and, after each decision that leaves the match off card 17, reads every field of
//! [`CARD_17_ONLY`] from the saved position as the save file holds it (ADR 0003), and from the
//! published `Observation` where it publishes the field.
use crate::routes::{self, Route};
use cuba_libre_unfolded::{Observation, save::Session};
use std::path::Path;

/// A `Game` field that holds a value only while card 17 is current.
struct Scoped {
    /// The field's key in the saved position.
    saved: &'static str,
    /// The field's published value as `Debug` text when set, for a field `Observation`
    /// publishes.
    published: Option<fn(&Observation) -> Option<String>>,
}

/// The card-17-only fields, each with what keeps it to card 17. A new card-scoped `Game` field
/// is added here.
const CARD_17_ONLY: [Scoped; 2] = [
    // Written only inside `Game::record_with_special_activity`'s `current_card == 17` check
    // (#656); the turn to card 18 clears it.
    Scoped {
        saved: "finished_operation",
        published: Some(|view| view.finished_operation.as_ref().map(|f| format!("{f:?}"))),
    },
    // Not card-scoped by construction: every Transport, Air Strike or Reprisal commit sets it
    // (`Game::after_government_activity_commit`), and it lasts until the Government Operation
    // finishes or is left. It is card 17's only because `Game::government_activity_phase`
    // offers those Special Activities only on card 17. The ticket that offers one on another
    // card moves this entry out of the list, into a check that it is unset while no Government
    // Operation is open.
    Scoped {
        saved: "activity_after",
        published: None,
    },
];

/// Submits `action` at the session's revision, under the owner of the offered choice when one
/// carries that id, as the played-route dump does.
fn submit(session: &mut Session, route: &Route, step: usize, action: &str) {
    let view = session.observe();
    let id = format!("{}:{action}", view.revision);
    let owner = view
        .choices
        .iter()
        .find(|c| c.id == id)
        .map_or(view.owner, |c| c.owner);
    session
        .submit(owner, view.revision, &id)
        .unwrap_or_else(|e| panic!("{} decision {step} ({action}): {e}", route.name));
}

/// The position the save at `path` holds, as written.
fn saved_position(path: &Path) -> serde_json::Value {
    let record: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    record["payload"]["position"].clone()
}

#[test]
fn card_17_state_is_unset_off_card_17_on_every_played_route() {
    for route in &routes::ROUTES {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(format!("{}.json", route.name));
        let mut session = Session::create_seeded(&path, route.seed).unwrap();
        let mut off_card_17 = 0;
        for (i, action) in route.decisions.iter().enumerate() {
            let step = i + 1;
            submit(&mut session, route, step, action);
            let view = session.observe();
            if view.current_card == 17 {
                continue;
            }
            off_card_17 += 1;
            let at = format!(
                "{} decision {step} ({action}), card {}",
                route.name, view.current_card
            );
            let position = saved_position(&path);
            assert_eq!(position["current_card"], view.current_card, "{at}");
            for field in &CARD_17_ONLY {
                if let Some(published) = field.published {
                    assert_eq!(published(&view), None, "{at}: Observation::{}", field.saved);
                }
                let saved = position
                    .get(field.saved)
                    .unwrap_or_else(|| panic!("{at}: the saved position has no `{}`", field.saved));
                assert!(saved.is_null(), "{at}: saved `{}` is {saved}", field.saved);
            }
        }
        assert!(off_card_17 > 0, "{} never leaves card 17", route.name);
    }
}
