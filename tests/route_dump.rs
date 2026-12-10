//! The played-route dump (#513): a tool, not a check. It replays each named played route
//! (`tests/support/routes.rs`) through the public `Session` API and writes the full
//! `Observation` at every step as JSON lines, which `cuba-tools surface-diff` compares between
//! two revisions. `scripts/route-diff` runs it at both; docs/agents/native-tests.md, "Before
//! Vulkan", says when. It is its own test target, apart from the integration binary, so the
//! driver can copy it with the routes onto a revision from before either existed.
//!
//! Each line is `{"key", "label", "record"}`, keyed `ROUTE/STEP`. Step 0 is the opening
//! position and step N the position after the route's Nth decision. When a revision refuses a
//! decision, that step's record is `{"refused": {"action", "error"}}` and the route ends
//! there: a difference, not a crash.

#[path = "support/routes.rs"]
mod routes;

use cuba_libre_unfolded::save::{Session, Submit};
use serde_json::{Value, json};
use std::{
    fs::OpenOptions,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

/// The variable that names the dump's new file.
const DUMP: &str = "CUBA_ROUTE_DUMP";

fn line(out: &mut impl Write, key: String, label: String, record: Value) {
    let line = json!({ "key": key, "label": label, "record": record });
    writeln!(out, "{line}").expect("write the dump");
}

/// Replays `route` with its save at `save`, writing one line per step to `out`.
fn dump(route: &routes::Route, save: &Path, out: &mut impl Write) {
    let name = route.name;
    let mut session = Session::create_seeded(save, route.seed)
        .unwrap_or_else(|e| panic!("{name}: create {}: {e:#}", save.display()));
    let observation = serde_json::to_value(session.observe()).expect("serialize");
    line(
        out,
        format!("{name}/0"),
        format!("{name} opening (seed {})", route.seed),
        observation,
    );
    for (i, action) in route.decisions.iter().enumerate() {
        let step = i + 1;
        let key = format!("{name}/{step}");
        let label = format!("{name} decision {step} ({action})");
        let view = session.observe();
        let id = format!("{}:{action}", view.revision);
        let owner = view
            .choices
            .iter()
            .find(|c| c.id == id)
            .map_or(view.owner, |c| c.owner);
        match session.submit(owner, view.revision, &id) {
            Ok(_) => {
                let observation = serde_json::to_value(session.observe()).expect("serialize");
                line(out, key, label, observation);
            }
            Err(Submit::Refused(error)) => {
                let refused = json!({ "refused": { "action": action, "error": error } });
                line(out, key, format!("{label} refused"), refused);
                return;
            }
            Err(error) => panic!("{label}: the save could not be written: {error}"),
        }
    }
}

#[test]
#[ignore = "a tool: scripts/route-diff runs it with CUBA_ROUTE_DUMP set"]
fn dump_played_routes() {
    let path = PathBuf::from(
        std::env::var_os(DUMP)
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| panic!("set {DUMP} to the new file the dump writes")),
    );
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap_or_else(|e| panic!("{DUMP}={}: {e}", path.display()));
    // Every decision writes the route's save; each route keeps its own beside the dump.
    let mut saves = path.clone().into_os_string();
    saves.push(".saves");
    let saves = PathBuf::from(saves);
    std::fs::create_dir(&saves).unwrap_or_else(|e| panic!("{}: {e}", saves.display()));
    let mut out = BufWriter::new(file);
    for route in &routes::ROUTES {
        dump(route, &saves.join(format!("{}.json", route.name)), &mut out);
    }
    out.flush().expect("write the dump");
}
