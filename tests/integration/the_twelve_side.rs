//! 26July's side decisions while it executes the shaded Event of The Twelve (#302):
//! the voluntary return of its own pieces (R 1.4.1) and Resource transfers while it
//! executes (R 1.5.1). Every position here is reached in play from the ordinary
//! opening by checked decisions; none is a prepared rule fixture.
use super::persistence::{
    SPLIT, TWO_DIRECTORIO, available_guerrillas, guerrillas_of, havana_tie, open_manifesto,
};
use super::session::act;
use Faction::{Directorio, Government, M26, Syndicate};
use cuba_libre_unfolded::{Faction, Kind, Observation, State, Transfer, save::Session};
use std::path::Path;

/// The played board where 26July's Manifesto placement makes Santiago a third space
/// with 4 Guerrillas: 2 Active from card 17's Terror and 2 placed Underground.
fn three_way_tie(path: &Path) -> Session {
    let mut session = open_manifesto(path);
    for action in [
        "manifesto:place:santiago:guerrilla-guerrilla",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:place:havana:guerrilla-guerrilla",
        "manifesto:decline",
        "directorio:rally",
        "paid-rally:camaguey-province:place:2",
        "paid-rally:finish",
        "advance-card",
    ] {
        act(&mut session, action);
    }
    session
}

/// The played board where Santiago alone has the most Guerrillas, 4: Syndicate and
/// Government decline, and Directorio's Rally places 1 in Camagüey Province.
fn santiago_alone(path: &Path) -> Session {
    let mut session = open_manifesto(path);
    for action in [
        "manifesto:place:santiago:guerrilla-guerrilla",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
        "directorio:rally",
        "paid-rally:camaguey-province:place:1",
        "paid-rally:finish",
        "advance-card",
    ] {
        act(&mut session, action);
    }
    session
}

fn target_spaces(view: &Observation) -> Vec<(String, u8, u8)> {
    view.the_twelve
        .as_ref()
        .unwrap()
        .targets
        .iter()
        .map(|t| (t.space.clone(), t.guerrillas, t.quota))
        .collect()
}

fn actions(view: &Observation) -> Vec<&str> {
    view.choices.iter().map(|c| c.action()).collect()
}

fn reason<'a>(view: &'a Observation, space: &str) -> &'a str {
    &view
        .space_reasons
        .iter()
        .find(|r| r.space == space)
        .unwrap()
        .reason
}

/// Every Guerrilla, on the map and Available, by space, faction and face.
fn every_guerrilla(view: &Observation) -> Vec<(String, Faction, State, u8)> {
    let mut all: Vec<_> = view
        .spaces
        .iter()
        .flat_map(|s| {
            s.pieces
                .iter()
                .filter(|p| p.kind == Kind::Guerrilla)
                .map(|p| (s.id.clone(), p.faction, p.state, p.count))
        })
        .collect();
    all.extend(
        view.available
            .iter()
            .filter(|g| g.kind == Kind::Guerrilla)
            .map(|g| ("available".to_owned(), g.faction, g.state, g.count)),
    );
    all
}

fn refused(session: &mut Session, path: &Path, owner: Faction, revision: u64, id: &str) -> String {
    let (seen, bytes) = (session.observe(), std::fs::read(path).unwrap());
    let error = session
        .submit(owner, revision, id)
        .expect_err(id)
        .to_string();
    assert_eq!(session.observe(), seen, "{id}");
    assert_eq!(std::fs::read(path).unwrap(), bytes, "{id}");
    error
}

#[test]
fn a_voluntary_removal_breaks_santiagos_tie_and_its_obsolete_mix_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("three-way.json");
    let mut session = three_way_tie(&path);
    let opening = session.observe();
    assert_eq!(
        guerrillas_of(&opening, "santiago"),
        [(M26, State::Active, 2), (M26, State::Underground, 2)]
    );
    // No transfer or removal before 26July executes the Event (R 1.4.1, 1.5.1).
    assert!(!actions(&opening).contains(&"transfer"));
    assert!(!actions(&opening).contains(&"remove"));
    act(&mut session, "event:shaded");
    let open = session.observe();
    assert_eq!(
        target_spaces(&open),
        [
            ("havana".into(), 4, 2),
            ("santiago".into(), 4, 2),
            ("camaguey-province".into(), 4, 2)
        ]
    );
    for side in ["transfer", "remove"] {
        let choice = open.choices.iter().find(|c| c.action() == side).unwrap();
        assert!(choice.supported && choice.owner == M26, "{side}");
        assert!(choice.site.is_none(), "{side} is a panel choice");
    }
    // Each mix previews the Event's own return, not card 17's voluntary removal
    // (review finding C1 on #300).
    let mixes: Vec<_> = open
        .choices
        .iter()
        .filter(|c| c.action().starts_with("the-twelve:remove:"))
        .collect();
    assert_eq!(mixes.len(), 7);
    for mix in mixes {
        assert_eq!(
            mix.preview.as_ref().unwrap().notes,
            [
                "The Event's required return (R 5.1): each Guerrilla goes to its owner's Available Forces. 26July's voluntary removals do not count toward it."
            ],
            "{}",
            mix.id
        );
    }
    let obsolete = format!(
        "{}:the-twelve:remove:santiago:26july-active-2",
        open.revision
    );
    assert!(open.choices.iter().any(|c| c.id == obsolete));
    let paid_rally = open.paid_rally.clone();

    act(&mut session, "remove");
    let mode = session.observe();
    // Removal mode offers only 26July's own pieces, and no mix.
    assert!(
        mode.choices
            .iter()
            .all(|c| c.action().starts_with("remove:") || c.action() == "done-removal"),
        "{:?}",
        actions(&mode)
    );
    let removal = mode
        .choices
        .iter()
        .find(|c| c.action() == "remove:santiago:active:1")
        .unwrap();
    let preview = removal.preview.as_ref().unwrap();
    assert_eq!(
        preview.notes,
        [
            "R 1.4.1: the piece returns to 26July's Available Forces. This is not the Event's return, which is still owed.",
            "The Event then acts on Havana and Camagüey Province, 4 Guerrillas each: remove 2.",
        ]
    );
    let gone: Vec<&str> = preview
        .unavailable
        .iter()
        .map(|u| u.choice.as_str())
        .collect();
    assert_eq!(
        gone,
        [
            "the-twelve:remove:santiago:26july-underground-2",
            "the-twelve:remove:santiago:26july-underground-1,26july-active-1",
            "the-twelve:remove:santiago:26july-active-2",
        ]
    );
    act(&mut session, "remove:santiago:active:1");
    // Restart inside removal mode: the removal is not repeated.
    let removed = session.observe();
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), removed);
    act(&mut session, "done-removal");
    let after = session.observe();
    assert_eq!((after.owner, after.executing), (M26, Some(M26)));
    assert!(after.the_twelve.as_ref().unwrap().removal.is_none());
    assert_eq!(
        target_spaces(&after),
        [("havana".into(), 4, 2), ("camaguey-province".into(), 4, 2)]
    );
    assert_eq!(
        guerrillas_of(&after, "santiago"),
        [(M26, State::Active, 1), (M26, State::Underground, 2)]
    );
    assert_eq!(
        available_guerrillas(&after, M26),
        available_guerrillas(&open, M26) + 1
    );
    assert_eq!(after.resources, open.resources);
    assert_eq!(reason(&after, "santiago"), "3 Guerrillas · fewer than 4");
    assert_eq!(reason(&after, "havana"), "Tied for most: 4 · remove 2");
    assert!(after.choices.iter().all(|c| c.space() != Some("santiago")));
    // The selection made before the removal is refused: at its revision, and again as
    // the current revision would name it.
    assert_eq!(
        refused(&mut session, &path, M26, open.revision, &obsolete),
        "Stale match revision; observe again."
    );
    let renamed = format!(
        "{}:the-twelve:remove:santiago:26july-active-1",
        after.revision
    );
    assert_eq!(
        refused(&mut session, &path, M26, after.revision, &renamed),
        "Stale or unknown choice identity."
    );

    // The Event's return is still the full quota, from a newly valid space.
    act(&mut session, TWO_DIRECTORIO);
    let done = session.observe();
    let record = done.the_twelve.as_ref().unwrap().removal.as_ref().unwrap();
    assert_eq!(record.pieces.iter().map(|g| g.count).sum::<u8>(), 2);
    assert_eq!(
        guerrillas_of(&done, "havana"),
        [(Syndicate, State::Underground, 2)]
    );
    assert_eq!(
        guerrillas_of(&done, "santiago"),
        guerrillas_of(&after, "santiago")
    );
    assert_eq!(done.owner, Syndicate);
    assert!(!actions(&done).contains(&"transfer"));
    assert!(!actions(&done).contains(&"remove"));
    // Card 19's finished Rally record is untouched by card 20's side decisions.
    assert_eq!(done.paid_rally, paid_rally);

    // The report tells the voluntary removal and the Event's return apart.
    let report = session.reports().pop().unwrap();
    assert_eq!(report.faction, M26);
    assert!(report.complete);
    let articles = serde_json::to_value(&report.articles).unwrap();
    let titles: Vec<&str> = articles
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles.len(), 2, "{articles}");
    assert!(titles.contains(&"The Twelve in Havana"), "{articles}");
    let text = articles.to_string();
    assert_eq!(text.matches("Santiago").count(), 1, "{text}");
    assert_eq!(
        text.matches("Directorio: 2 Underground Guerrillas return to Available Forces.")
            .count(),
        1,
        "{text}"
    );
    let reports = session.reports();
    drop(session);
    let resumed = Session::open(&path, None).unwrap();
    assert_eq!(resumed.observe(), done);
    assert_eq!(resumed.reports(), reports);
}

#[test]
fn removing_from_the_sole_maximum_lowers_the_maximum_and_adds_a_tie() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("santiago-alone.json");
    let mut session = santiago_alone(&path);
    act(&mut session, "event:shaded");
    let open = session.observe();
    assert_eq!(target_spaces(&open), [("santiago".into(), 4, 2)]);
    assert_eq!(reason(&open, "santiago"), "Most Guerrillas: 4 · remove 2");
    assert_eq!(
        reason(&open, "camaguey-province"),
        "3 Guerrillas · fewer than 4"
    );
    act(&mut session, "remove");
    act(&mut session, "remove:santiago:underground:1");
    act(&mut session, "done-removal");
    let after = session.observe();
    // The maximum falls from 4 to 3: Santiago and Camagüey Province tie.
    assert_eq!(
        target_spaces(&after),
        [
            ("santiago".into(), 3, 2),
            ("camaguey-province".into(), 3, 2)
        ]
    );
    assert_eq!(reason(&after, "santiago"), "Tied for most: 3 · remove 2");
    let camaguey = format!(
        "{}:the-twelve:remove:camaguey-province:directorio-underground-2",
        after.revision
    );
    assert!(after.choices.iter().any(|c| c.id == camaguey));
    act(
        &mut session,
        "the-twelve:remove:camaguey-province:directorio-underground-2",
    );
    let done = session.observe();
    assert_eq!(
        guerrillas_of(&done, "camaguey-province"),
        [(Directorio, State::Underground, 1)]
    );
    assert_eq!(
        guerrillas_of(&done, "santiago"),
        [(M26, State::Active, 2), (M26, State::Underground, 1)]
    );
}

/// Played (exact review of #302): as `santiago_alone`, but Directorio's Rally pays
/// for no space, so Camagüey Province keeps 2. Santiago's 4 give quota 2. 26July
/// returns its 2 Active there: Havana, Santiago and Camagüey Province then tie at 2,
/// and half of 2, rounded up, is 1. A mix of two is refused, and the Event returns 1.
#[test]
fn returning_two_from_the_sole_maximum_lowers_the_quota() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("santiago-quota.json");
    let mut session = open_manifesto(&path);
    for action in [
        "manifesto:place:santiago:guerrilla-guerrilla",
        "manifesto:place:camaguey-province:guerrilla-base",
        "manifesto:decline",
        "manifesto:decline",
        "directorio:rally",
        // Finish needs a paid space (#563); Directorio returns the Guerrilla it placed.
        "paid-rally:matanzas:place:1",
        "remove",
        "remove:matanzas:underground:1",
        "done-removal",
        "paid-rally:finish",
        "advance-card",
        "event:shaded",
    ] {
        act(&mut session, action);
    }
    let open = session.observe();
    assert_eq!(target_spaces(&open), [("santiago".into(), 4, 2)]);
    const TWO: &str = "the-twelve:remove:santiago:26july-underground-2";
    assert!(actions(&open).contains(&TWO));
    act(&mut session, "remove");
    let removal = session.observe();
    let choice = removal
        .choices
        .iter()
        .find(|c| c.action() == "remove:santiago:active:2")
        .unwrap();
    assert_eq!(
        choice.preview.as_ref().unwrap().notes,
        [
            "R 1.4.1: the pieces return to 26July's Available Forces. This is not the Event's return, which is still owed.",
            "The Event then acts on Havana, Santiago de Cuba and Camagüey Province, 2 Guerrillas each: remove 1.",
        ]
    );
    act(&mut session, "remove:santiago:active:2");
    act(&mut session, "done-removal");
    let after = session.observe();
    assert_eq!(
        target_spaces(&after),
        [
            ("havana".into(), 2, 1),
            ("santiago".into(), 2, 1),
            ("camaguey-province".into(), 2, 1)
        ]
    );
    assert_eq!(reason(&after, "santiago"), "Tied for most: 2 · remove 1");
    assert_eq!(
        actions(&after)
            .into_iter()
            .filter(|a| a.starts_with("the-twelve:"))
            .collect::<Vec<_>>(),
        [
            "the-twelve:remove:havana:directorio-underground-1",
            "the-twelve:remove:santiago:26july-underground-1",
            "the-twelve:remove:camaguey-province:directorio-underground-1",
        ]
    );
    let error = refused(
        &mut session,
        &path,
        M26,
        after.revision,
        &format!("{}:{TWO}", after.revision),
    );
    assert_eq!(error, "Stale or unknown choice identity.");
    let available = available_guerrillas(&after, M26);
    act(
        &mut session,
        "the-twelve:remove:santiago:26july-underground-1",
    );
    let done = session.observe();
    assert_eq!(
        guerrillas_of(&done, "santiago"),
        [(M26, State::Underground, 1)]
    );
    assert_eq!(available_guerrillas(&done, M26), available + 1);
    assert_eq!(done.owner, Syndicate);
}

#[test]
fn transfers_open_only_while_the_event_executes_and_a_pending_request_survives_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("twelve-transfer.json");
    let mut session = havana_tie(&path);
    act(&mut session, "event:shaded");
    let open = session.observe();
    let pieces = every_guerrilla(&open);

    // 26July holds no Resources here, so it gives at most 0 and asks for more.
    act(&mut session, "transfer");
    let selecting = session.observe();
    assert_eq!(selecting.owner, M26);
    assert!(selecting.choices.iter().all(|c| c.space().is_none()));
    // Every offered pair has 26July at one end (R 1.5.1).
    for choice in &selecting.choices {
        if let Some((verb, rest)) = choice.action().split_once(':') {
            let other: usize = rest.split_once(':').unwrap().0.parse().unwrap();
            assert!(matches!(verb, "give" | "ask"), "{}", choice.action());
            assert_ne!(Faction::ALL[other], M26);
        }
    }
    // A request belongs to its giver, who can decline.
    act(&mut session, "ask:0:2");
    let asked = session.observe();
    assert_eq!(asked.owner, Government);
    assert!(matches!(
        asked.transfer,
        Some(Transfer::Authorizing {
            giver: Government,
            recipient: M26,
            amount: 2,
            ..
        })
    ));
    assert!(asked.choices.iter().all(|c| c.space().is_none()));
    // Card 19's finished Rally offers no withdrawal here.
    assert!(!actions(&asked).contains(&"back-to-choice"));
    assert!(!actions(&asked).contains(&"paid-rally:withdraw"));
    let authorize = format!("{}:authorize:2", asked.revision);
    assert_eq!(
        refused(&mut session, &path, M26, asked.revision, &authorize),
        "Only the current decision owner may submit."
    );
    act(&mut session, "decline");
    let declined = session.observe();
    assert_eq!((declined.owner, declined.resources), (M26, open.resources));
    assert_eq!(actions(&declined), actions(&open));

    // A request set aside survives a restart with its giver deciding.
    act(&mut session, "transfer");
    act(&mut session, "ask:3:2");
    act(&mut session, "wait");
    let waiting = session.observe();
    assert_eq!(waiting.owner, Syndicate);
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), waiting);
    act(&mut session, "reopen");
    let authorized = act(&mut session, "authorize:2");
    let funded = session.observe();
    let mut expected = open.resources;
    expected[Syndicate.index()] -= 2;
    expected[M26.index()] += 2;
    assert_eq!((funded.owner, funded.resources), (M26, expected));
    assert_eq!(every_guerrilla(&funded), pieces);
    assert_eq!(funded.the_twelve, open.the_twelve);
    // The authorization is not repeated: resubmitted, or across a restart.
    assert_eq!(
        refused(
            &mut session,
            &path,
            Syndicate,
            authorized.revision,
            &authorized.id
        ),
        "Stale match revision; observe again."
    );
    drop(session);
    let mut session = Session::open(&path, None).unwrap();
    assert_eq!(session.observe(), funded);

    // A plain transfer moves 26July's own Resources at once.
    act(&mut session, "transfer");
    act(&mut session, "give:0:1");
    let given = session.observe();
    expected[M26.index()] -= 1;
    expected[Government.index()] += 1;
    assert_eq!((given.owner, given.resources), (M26, expected));
    assert_eq!(every_guerrilla(&given), pieces);
    assert_eq!(given.the_twelve, open.the_twelve);
    assert_eq!(given.paid_rally, open.paid_rally);

    // The Event completes from the balances left, and the window closes with it.
    act(&mut session, SPLIT);
    let done = session.observe();
    assert_eq!(done.resources, given.resources);
    assert_eq!(done.owner, Syndicate);
    assert!(done.transfer.is_none());
    assert!(!actions(&done).contains(&"transfer"));
    let report = session.reports().pop().unwrap();
    let articles = serde_json::to_value(&report.articles).unwrap();
    let titles: Vec<&str> = articles
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["title"].as_str().unwrap())
        .collect();
    assert_eq!(
        titles,
        [
            "Government gives 26July nothing",
            "Syndicate gives 26July 2 Resources",
            "26July gives Government 1 Resource",
            "The Twelve in Havana",
        ],
        "{articles}"
    );
    assert!(
        articles
            .to_string()
            .contains("Syndicate 16 → 14, 26July 0 → 2."),
        "{articles}"
    );
}
