//! A removed holder's Cash (#348, R 4.5.2) through the checked submission held seats
//! use, with the save: the played Havana tie route returning one Directorio and one
//! Syndicate Guerrilla, Construct with Profit placing Cash under Syndicate's Guerrilla
//! in Havana, then Syndicate returning that Guerrilla (review W1's route); and the
//! two-Directorio mix, where both Syndicate Guerrillas stay (review 3's S1).
use super::persistence::{SPLIT, TWO_DIRECTORIO, act, havana_tie};
use cuba_libre_unfolded::{Faction, HeldCash, Kind, Observation, save::Session};
use std::path::Path;

use Faction::{Directorio, Government, Syndicate};

const PLAIN: &str = "remove:havana:underground:1";
const HOLDER: &str = "remove:havana:underground:1:holder:1";

fn holder_return(path: &Path, mix: &str) -> Session {
    let mut session = havana_tie(path);
    for action in [
        "event:shaded",
        mix,
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:syndicate:underground",
        "profit:commit",
        "remove",
    ] {
        act(&mut session, action);
    }
    session
}

fn held(view: &Observation) -> Vec<(String, Faction, Kind, u8)> {
    HeldCash::on(&view.spaces)
        .into_iter()
        .map(|h| (h.space, h.owner, h.kind, h.cash))
        .collect()
}

/// Refuses `action` as `owner` at `revision` and checks that neither the match nor
/// its save changed.
fn refused(
    session: &mut Session,
    path: &Path,
    owner: Faction,
    revision: u64,
    action: &str,
) -> String {
    let (view, saved) = (session.observe(), std::fs::read(path).unwrap());
    let reason = session
        .submit(owner, revision, &format!("{revision}:{action}"))
        .unwrap_err()
        .to_string();
    assert_eq!(session.observe(), view, "{action}");
    assert_eq!(std::fs::read(path).unwrap(), saved, "{action}");
    reason
}

#[test]
fn a_returned_holder_s_cash_goes_where_syndicate_chooses_and_restarts_exactly() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("transfer.json");
    let mut session = holder_return(&path, SPLIT);
    let before = session.observe();
    assert_eq!(
        held(&before),
        [("havana".into(), Syndicate, Kind::Guerrilla, 1)]
    );
    let mut destinations: Vec<(&str, bool)> = before
        .choices
        .iter()
        .filter(|c| c.action().starts_with(PLAIN))
        .map(|c| (c.label.as_str(), c.supported))
        .collect();
    destinations.sort_unstable();
    assert_eq!(
        destinations,
        [
            ("Directorio Guerrilla · Underground", true),
            ("Government Police", true),
            ("Government Troops", true),
            ("Remove the Cash to Available", true),
            ("Return 1 Guerrilla to Available · holding no Cash", false),
            ("Return the Guerrilla holding Cash to Available", false),
        ]
    );

    // No destination, a wrong seat, a stale revision and an absent receiver change
    // nothing, in the match or its save.
    let at = before.revision;
    let to_directorio = format!("{HOLDER}:cash:directorio:underground");
    assert!(refused(&mut session, &path, Syndicate, at, HOLDER).contains("R 4.5.2"));
    refused(&mut session, &path, Government, at, &to_directorio);
    refused(&mut session, &path, Syndicate, at - 1, &to_directorio);
    refused(
        &mut session,
        &path,
        Syndicate,
        at,
        &format!("{HOLDER}:cash:26july:underground"),
    );

    act(&mut session, &to_directorio);
    let after = session.observe();
    assert_eq!(
        held(&after),
        [("havana".into(), Directorio, Kind::Guerrilla, 1)]
    );
    assert_eq!(after.cash_available, 3);
    assert!(
        after.removal.is_some(),
        "removal mode stays open until Done"
    );
    // The report states the return and where its Cash went (review 3's S2).
    let report = session.reports().into_iter().last().unwrap();
    let returned = report
        .articles
        .iter()
        .find(|a| a.title == "Syndicate removes its own pieces")
        .unwrap();
    assert_eq!(
        returned.lines,
        [
            "Havana: 1 Underground Guerrilla.",
            "Havana: the 1 Cash returned with Syndicate's Guerrilla goes under Directorio's Guerrilla, Directorio owns it."
        ]
    );
    // A same-build restart after the transfer resumes exactly.
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), after);

    // Construct finishes as before; the Cash stays Directorio's.
    act(&mut session, "done-removal");
    act(&mut session, "end-construct");
    let ended = session.observe();
    assert!(ended.choices.is_empty());
    assert_eq!(
        held(&ended),
        [("havana".into(), Directorio, Kind::Guerrilla, 1)]
    );
    drop(session);
    assert_eq!(Session::open(&path, None).unwrap().observe(), ended);
}

/// Review 3's S1, played: both Syndicate Guerrillas stay in Havana and one holds the
/// Cash. Syndicate returns the holder with its Cash removed to Available while the
/// other Guerrilla stays; the report says so, and a restart resumes exactly.
#[test]
fn syndicate_returns_the_holder_while_its_other_guerrilla_stays() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("two-directorio.json");
    let mut session = holder_return(&path, TWO_DIRECTORIO);
    let before = session.observe();
    let offered: Vec<(&str, bool)> = before
        .choices
        .iter()
        .filter(|c| c.action().starts_with(PLAIN))
        .map(|c| (c.action(), c.supported))
        .collect();
    assert!(offered.contains(&(PLAIN, true)), "{offered:?}");
    assert!(
        offered.contains(&("remove:havana:underground:1:holder:1:cash:available", true)),
        "{offered:?}"
    );
    act(&mut session, &format!("{HOLDER}:cash:available"));
    let after = session.observe();
    assert!(held(&after).is_empty());
    assert_eq!(after.cash_available, 4);
    let havana = after.spaces.iter().find(|s| s.id == "havana").unwrap();
    assert_eq!(
        havana
            .pieces
            .iter()
            .filter(|p| p.faction == Syndicate && p.kind == Kind::Guerrilla)
            .map(|p| p.count)
            .sum::<u8>(),
        1
    );
    assert_eq!(after.standings, before.standings);
    let report = session.reports().into_iter().last().unwrap();
    let returned = report
        .articles
        .iter()
        .find(|a| a.title == "Syndicate removes its own pieces")
        .unwrap();
    assert_eq!(
        returned.lines,
        [
            "Havana: 1 Underground Guerrilla.",
            "Havana: the 1 Cash returned with Syndicate's Guerrilla goes back to Available.",
            "Cash Available 3 → 4."
        ]
    );
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), after);
    act(&mut session, "done-removal");
    act(&mut session, "end-construct");
    assert!(session.observe().choices.is_empty());
}
