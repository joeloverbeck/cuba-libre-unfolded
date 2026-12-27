//! An Operation's record ends with its card on every played route, except the two that card 18
//! still reads (#666, #788). In #656,
//! card 18's Government Assault wrote card 17's finished-Operation record, and every later
//! observation and save kept it. This test plays each route in `routes::ROUTES` one decision at
//! a time through a `Session` and, after each decision that leaves the match off card 17, reads
//! the record of Operations from the saved position as the save file holds it (ADR 0003), and
//! what the published `Observation` says of a finished one.
use crate::routes::{self, Route};
use cuba_libre_unfolded::save::Session;
use std::path::Path;

/// Plays a route decision, adding the route and step to the shared submission diagnostic.
fn submit(session: &mut Session, route: &Route, step: usize, action: &str) {
    super::session::try_act(session, action)
        .unwrap_or_else(|error| panic!("{} decision {step}: {error}", route.name));
}

/// The position the save at `path` holds, as written.
fn saved_position(path: &Path) -> serde_json::Value {
    let record: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    record["payload"]["position"].clone()
}

#[test]
fn only_what_card_18_reads_outlasts_its_card_on_any_played_route() {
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
            assert_eq!(view.finished_operation, None, "{at}");
            let operations = position["operations"].as_array().unwrap();
            // Transport, Air Strike and Reprisal are offered on card 17 only.
            for operation in operations {
                assert!(operation["activity_after"].is_null(), "{at}: {operation}");
            }
            // Pact of Caracas reads 26July's Terror and the Event's Rally on Alberto Bayo.
            if *action == "advance-card" {
                let kept = |operation: &serde_json::Value| {
                    view.current_card == 18
                        && ["M26Terror", "EventRally"]
                            .iter()
                            .any(|steps| operation["steps"].get(steps).is_some())
                };
                assert!(operations.iter().all(kept), "{at}: {operations:?}");
            }
        }
        assert!(off_card_17 > 0, "{} never leaves card 17", route.name);
    }
}
