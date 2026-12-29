//! A session at the faction seat host, seated the one way there is: the table launches an
//! agent for the faction, its client runs, and its session sits with the launch's key.
use cuba_libre_unfolded::{
    Faction,
    faction_seats::{Host, Table},
};
use serde_json::json;
use std::time::Instant;

/// The key of the launch that [`seat`] makes for `faction`.
pub(super) fn key(faction: Faction) -> String {
    format!("the key of {}'s launch", faction.name())
}

/// Launch an agent for `faction`, whose client keeps the request `runs` open, and let its
/// session sit: the session's identity.
pub(super) fn seat<R: Copy>(
    host: &mut Host<R>,
    faction: Faction,
    runs: R,
    table: &mut impl Table,
    now: Instant,
) -> String {
    let key = key(faction);
    host.launch(faction, &key);
    let mut ask = |op: &str| {
        let request = json!({"op": op, "key": key}).to_string();
        host.receive(&request, runs, table, now)
    };
    assert!(ask("runs").is_empty(), "open while its client runs");
    let mut sat = ask("sit");
    assert_eq!(sat.len(), 1);
    let (_, sat) = sat.remove(0);
    assert_eq!(sat["status"], "joined", "{sat}");
    sat["player"].as_str().unwrap().to_owned()
}
