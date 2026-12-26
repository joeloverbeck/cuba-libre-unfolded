//! #208: the newspaper in the window, through the development seat: the page against its
//! layout record and against the report it prints, when an edition opens and for whom,
//! what it holds, every way of putting it away, reopening, and the longest one. The
//! sessions are the real client's and run no model (`faction_seats`).
use super::{
    available_forces::unlaunched,
    faction_seats::{DIRECTORIO, GOVERNMENT, M26, SYNDICATE},
    *,
};
use cuba_libre_unfolded::save::Session;
use std::collections::BTreeMap;

/// A seed whose Kidnap die is a 2, the layout's sample.
const ROLLS_2: u64 = 13;

/// The sessions that play handed-over factions, by the observation's faction name.
#[derive(Default)]
struct Sessions(BTreeMap<String, String>);

const SEATS: [(&str, &str, &str); 4] = [
    ("Government", "government", GOVERNMENT),
    ("M26", "26july", M26),
    ("Directorio", "directorio", DIRECTORIO),
    ("Syndicate", "syndicate", SYNDICATE),
];

/// A run whose new match rolls by `seed`, in which `agents` are handed over and joined.
fn start(prefix: &str, size: &str, seed: u64, agents: &[&str]) -> (NativeRun, Sessions) {
    let app = unlaunched(prefix, "issue-208");
    drop(Session::create_seeded(&app.save, seed).unwrap());
    launch_with_agents(app, size, agents)
}

fn launch_with_agents(mut app: NativeRun, size: &str, agents: &[&str]) -> (NativeRun, Sessions) {
    app.launch_as_is(size);
    let mut sessions = Sessions::default();
    for agent in agents {
        sessions.join(&mut app, agent);
    }
    (app, sessions)
}

impl Sessions {
    fn join(&mut self, app: &mut Native, faction: &str) {
        let (_, name, key) = SEATS.iter().find(|seat| seat.0 == faction).unwrap();
        let player = app.seat_agent(key, name);
        self.0.insert(faction.into(), player);
    }
}

fn paper(view: &Value) -> &Value {
    &view["table"]["newspaper"]
}

/// The open edition's report, with its number.
fn report(view: &Value) -> Value {
    assert!(
        paper(view)["open"].is_object(),
        "an edition is open: {view}"
    );
    paper(view)["open"]["report"].clone()
}

/// An edition opens once the pieces and the die rest: a hover's dwell, the human's looking
/// about, delays it no more than it holds an agent's choice (#197's review).
#[test]
#[ignore = "requires CUBA_TEST_CARDS and Vulkan"]
fn native_an_edition_opens_while_a_hover_dwells() {
    let (mut app, sessions) = start("newspaper-hover-", "1920x1080", ROLLS_2, &["M26"]);
    let m26 = sessions.0["M26"].clone();
    app.point("area:standings");
    app.request(
        json!({"op":"point","revision":0,"component":"space:las-villas"}),
        true,
    );
    let mut sent = app.player("p", &["choose", &m26, "0", "0:pass"]);
    let (_, answer) = app.answered_while(&mut sent, 1, "hover dwell");
    assert_eq!(answer["status"], "applied", "{answer}");
    let view = app.request(json!({"op":"advance","steps":1}), true);
    let pending = view["pending"].to_string();
    assert!(pending.contains("hover dwell"), "{pending}");
    assert!(paper(&view)["open"].is_object(), "{pending}");
    assert_eq!(report(&view)["action"], "pass");
    app.quit();
}
