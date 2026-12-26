//! #757: while a Resource request waits for its giver, the faction that asked can always
//! withdraw it, and a Rally with a Base exchange pending cannot strand itself.
//!
//! Independent expectations, from the March 2019 Living Rules and accepted policy:
//! - R 1.5.1: "Players may make any mutual arrangements within the rules but may voluntarily
//!   transfer only Resources (1.8) or Cash (4.5.2) [...] The rules do not bind players to
//!   agreements." A request that nobody has answered moves nothing and binds no one.
//! - Local policy (#530, #531): before an Operation's first effect its faction may go back to
//!   its action choice, and Resources already transferred stay where they moved.
//! - Local policy (#757, after #284's for Rally): otherwise the withdrawal closes the request
//!   and nothing else, so the position is the one before the transfer was opened.
//! - Local policy (#563): a voluntary removal before the first space waits until the faction
//!   holds that space's cost.
use super::explore;
use super::routes;
use super::session::{act, refused};
use super::waiting_requests::{self, Asking};
use cuba_libre_unfolded::{Choice, Faction, Observation, Refusal, Transfer, save::Session};
use std::{collections::BTreeSet, path::PathBuf};

const WITHDRAW: &str = "withdraw-request";
const BACK: &str = "back-to-choice";

/// A match with its own save.
struct Played {
    _dir: tempfile::TempDir,
    path: PathBuf,
    session: Session,
}

impl Played {
    fn new(seed: u64, decisions: impl IntoIterator<Item = &'static str>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("withdrawal.json");
        let session = Session::create_seeded(&path, seed).unwrap();
        let mut played = Self {
            _dir: dir,
            path,
            session,
        };
        for decision in decisions {
            act(&mut played.session, decision);
        }
        played
    }

    fn at(asking: &Asking) -> Self {
        Self::new(asking.seed, asking.decisions())
    }

    fn act(&mut self, action: &str) -> Observation {
        act(&mut self.session, action);
        self.session.observe()
    }

    fn request(&mut self, asking: &Asking, amount: u8) -> Observation {
        for decision in asking.request(amount) {
            self.act(&decision);
        }
        self.session.observe()
    }

    /// The match again from its save, as after a restart, showing the same position.
    fn reopen(&mut self) {
        let before = self.session.observe();
        // The open session holds the save, so a copy is opened in its place.
        let copy = self
            .path
            .with_extension(format!("{}.json", before.revision));
        std::fs::copy(&self.path, &copy).unwrap();
        self.session = Session::open(&copy, None).unwrap();
        self.path = copy;
        assert_eq!(self.session.observe(), before);
    }

    /// The position without its revision, as a save records it.
    fn position(&self) -> String {
        explore::key(self.session.game())
    }

    /// Every line of the reports of what followed `revision`.
    fn lines_since(&self, revision: u64) -> Vec<String> {
        let reports = self.session.reports_since(revision);
        let articles = reports.iter().flat_map(|report| &report.articles);
        articles.flat_map(|article| article.lines.clone()).collect()
    }
}

/// The asker's supported choices while its request waits.
fn ways_on(view: &Observation, asker: Faction) -> Vec<&Choice> {
    let own = view.choices.iter().filter(|c| c.owner == asker);
    own.filter(|c| c.supported).collect()
}

fn actions(view: &Observation) -> BTreeSet<String> {
    view.choices.iter().map(|c| c.action().to_owned()).collect()
}

/// Every named position waits as it says: the giver owns the decision, and nothing moved.
fn assert_waits(asking: &Asking, before: &Observation, asked: &Observation) {
    let what = asking.what;
    assert!(
        matches!(asked.transfer, Some(Transfer::Authorizing { giver, recipient, .. })
            if (giver, recipient) == (asking.giver, asking.asker)),
        "{what}: {:?}",
        asked.transfer
    );
    assert_eq!(asked.owner, asking.giver, "{what}");
    assert_eq!(asked.resources, before.resources, "{what}");
    assert_eq!(asked.executing, Some(asking.asker), "{what}");
}

/// Nobody but the asker withdraws, and the refusal changes nothing.
fn assert_only_the_asker(played: &mut Played, asking: &Asking, action: &str) {
    let revision = played.session.observe().revision;
    for faction in Faction::ALL {
        if faction != asking.asker {
            let id = format!("{revision}:{action}");
            let path = played.path.clone();
            refused(&mut played.session, &path, faction, revision, &id);
        }
    }
}

/// Before the first effect the withdrawal is the Operation's own Back: the request is gone,
/// what was transferred before stays, and the faction is at its action choice.
fn assert_goes_back(asking: &Asking) {
    let what = asking.what;
    let mut played = Played::at(asking);
    let opened = played.session.observe();
    played.request(asking, 2);
    let funded = played.act("authorize:1");
    let mut expected = opened.resources;
    expected[asking.giver.index()] -= 1;
    expected[asking.asker.index()] += 1;
    assert_eq!(funded.resources, expected, "{what}");

    let asked = played.request(asking, 1);
    assert_waits(asking, &funded, &asked);
    let own = ways_on(&asked, asking.asker);
    let own: Vec<_> = own.iter().map(|c| c.action()).collect();
    assert_eq!(own, [BACK], "{what}");
    let back = asked.choices.iter().find(|c| c.action() == BACK).unwrap();
    assert_eq!(
        back.label,
        format!("{} withdraws · back to action choice", asking.asker.name()),
        "{what}"
    );
    let says = back.explanation.to_lowercase();
    for word in ["withdraw", "pending", "request"] {
        assert!(says.contains(word), "{what}: {}", back.explanation);
    }

    played.reopen();
    assert_only_the_asker(&mut played, asking, BACK);
    let left = played.act(BACK);
    assert_eq!(left.transfer, None, "{what}");
    assert_eq!(left.executing, None, "{what}");
    assert_eq!(left.owner, asking.asker, "{what}");
    assert_eq!(left.resources, expected, "{what}");
    // The same options as before the Operation was chosen.
    let chosen = asking.decisions().count() - 1;
    let choice = Played::new(asking.seed, asking.decisions().take(chosen));
    assert_eq!(actions(&left), actions(&choice.session.observe()), "{what}");
    played.reopen();

    // Read from the waiting request on, the report says that it was withdrawn. The report of
    // the whole action undoes the request with the Operation.
    let withdrawn = format!(
        "{} withdraws its request to {}.",
        asking.asker.name(),
        asking.giver.name()
    );
    assert_eq!(played.lines_since(asked.revision), [withdrawn], "{what}");
    assert_no_unmet_request(what, &played.lines_since(0));
}

fn assert_no_unmet_request(what: &str, lines: &[String]) {
    for line in lines {
        assert!(
            !line.contains("with nothing") && !line.contains(" answered "),
            "{what}: {line}"
        );
    }
}

/// Where nothing goes back, the withdrawal closes the request and nothing else.
fn assert_withdraws(asking: &Asking) {
    let what = asking.what;
    let mut played = Played::at(asking);
    let start = played.session.observe();
    let position = played.position();
    assert!(
        !start.choices.iter().any(|c| c.action() == BACK),
        "{what} can still go back"
    );

    let asked = played.request(asking, 1);
    assert_waits(asking, &start, &asked);
    let own = ways_on(&asked, asking.asker);
    let own: Vec<_> = own.iter().map(|c| (c.action(), c.label.as_str())).collect();
    let label = format!("Withdraw request · continue {}", asking.continues);
    assert_eq!(own, [(WITHDRAW, label.as_str())], "{what}");
    let withdraw = asked.choices.iter().find(|c| c.action() == WITHDRAW);
    let explanation = &withdraw.unwrap().explanation;
    assert!(
        explanation.contains(&format!("Earlier {} effects stand", asking.continues)),
        "{what}: {explanation}"
    );

    played.reopen();
    assert_only_the_asker(&mut played, asking, WITHDRAW);
    let withdrawn = played.act(WITHDRAW);
    assert_eq!(played.position(), position, "{what}");
    assert_eq!(withdrawn.owner, start.owner, "{what}");
    assert_eq!(actions(&withdrawn), actions(&start), "{what}");
    assert!(!actions(&withdrawn).contains(WITHDRAW), "{what}");
    played.reopen();

    // A second request, set aside by its giver, can be withdrawn too.
    played.request(asking, 1);
    let aside = played.act("wait");
    assert_eq!(ways_on(&aside, asking.asker).len(), 1, "{what}");
    played.act(WITHDRAW);
    assert_eq!(played.position(), position, "{what}");

    // The report says so, read from the waiting request on and for the whole action.
    let withdrawn = format!("{} withdraws 1 request.", asking.asker.name());
    let since = played.lines_since(aside.revision);
    assert!(since.contains(&withdrawn), "{what}: {since:?}");
    let whole = played.lines_since(0);
    let withdraws = whole.iter().filter(|line| line.contains(" withdraws "));
    assert!(withdraws.count() > 0, "{what}: {whole:?}");
    assert_no_unmet_request(what, &whole);
}

#[test]
fn before_the_first_effect_the_asker_goes_back_and_its_request_is_gone() {
    for asking in waiting_requests::BEFORE_AN_EFFECT {
        assert_goes_back(&asking);
    }
}

#[test]
fn after_a_committed_effect_the_asker_withdraws_and_the_operation_continues() {
    for asking in waiting_requests::AFTER_AN_EFFECT {
        assert_withdraws(&asking);
    }
}

/// `asking` as a Limited Operation: 26July opens with Terror alone where it passed, so the
/// Operation after it is 2nd Eligible's (R 2.3.4). `None` for 26July's own, as 1st Eligible.
fn limited(asking: &Asking) -> Option<Asking> {
    const TERROR_ALONE: &[&str] = &[
        "terror",
        "transfer",
        "ask:3:1",
        "authorize:1",
        "terror:oriente",
        "end-terror",
    ];
    let ["pass", then @ ..] = asking.then else {
        return None;
    };
    let then: Vec<_> = then
        .iter()
        .map(|decision| match *decision {
            "directorio:rally" => "directorio:limited-operation",
            "syndicate:construct" => "syndicate:limited-operation",
            "syndicate:rally" => "syndicate:limited-rally",
            other => other,
        })
        .collect();
    let chosen = |d: &&str| !d.ends_with(":pass");
    let operation = then.iter().position(chosen).unwrap();
    let menu = Played::new(
        asking.seed,
        TERROR_ALONE.iter().chain(&then[..operation]).copied(),
    );
    let menu = menu.session.observe();
    let mut offered = menu.choices.iter();
    let option = offered.find(|c| c.action() == then[operation]).unwrap();
    assert!(
        option.label.ends_with("· Limited Operation"),
        "{}: {}",
        asking.what,
        option.label
    );
    Some(Asking {
        route: TERROR_ALONE,
        then: then.leak(),
        ..*asking
    })
}

/// The four Operations of Directorio, Government's four and Syndicate's two, each Limited.
#[test]
fn a_limited_operation_is_withdrawn_from_as_an_ordinary_one_is() {
    let before: Vec<_> = waiting_requests::BEFORE_AN_EFFECT
        .iter()
        .filter_map(limited)
        .collect();
    let after: Vec<_> = waiting_requests::AFTER_AN_EFFECT
        .iter()
        .filter_map(limited)
        .collect();
    assert_eq!((before.len(), after.len()), (10, 10));
    before.iter().for_each(assert_goes_back);
    after.iter().for_each(assert_withdraws);
}

#[test]
fn during_an_event_the_asker_withdraws_and_the_event_continues() {
    for asking in waiting_requests::during_an_event() {
        assert_withdraws(&asking);
    }
}

/// 26July's Terror also keeps End Terror's withdrawal. While Santiago's Terror is owed it is
/// refused, and its remedy waits for the giver; once Terror has resolved a space it is
/// offered beside the withdrawal.
#[test]
fn end_terror_still_withdraws_beside_the_withdrawal() {
    let owed = waiting_requests::AFTER_AN_EFFECT[0];
    let mut played = Played::at(&owed);
    let asked = played.request(&owed, 1);
    let end = |view: &Observation| {
        let end = view.choices.iter().find(|c| c.action() == "end-terror");
        end.unwrap().clone()
    };
    assert!(!end(&asked).supported);
    assert_eq!(end(&asked).owner, Faction::M26);
    assert_eq!(end(&asked).label, "26July withdraws · End Terror");
    assert_eq!(
        end(&asked).remedies,
        ["Resolve Santiago's Terror once Syndicate has decided"]
    );

    played.act(WITHDRAW);
    let resolved = played.act("terror:santiago");
    let asked = played.request(&owed, 1);
    let own: BTreeSet<_> = ways_on(&asked, Faction::M26)
        .iter()
        .map(|c| c.action().to_owned())
        .collect();
    assert_eq!(
        own,
        BTreeSet::from(["end-terror", WITHDRAW].map(str::to_owned))
    );
    let ended = played.act("end-terror");
    assert_eq!(ended.transfer, None);
    assert_eq!(ended.resources, resolved.resources);
    assert_eq!(ended.owner, Faction::Directorio);
}

/// The issue's route: Directorio on card 21 with the exchange pending and its last 4
/// Resources given away.
fn broke_with_an_exchange_pending() -> Played {
    let route = routes::BROKE_WITH_AN_EXCHANGE_PENDING;
    Played::new(routes::KIDNAP_ROLLS_1, route)
}

/// With a Base exchange pending and no space paid, a removal waits for Rally's Resource, as in
/// the ordinary menu: the same reason, kind and remedy. Before #757 it was offered here, and
/// the removal then closed Back with nothing left to pay a space.
#[test]
fn a_pending_exchange_refuses_a_removal_that_would_strand_the_rally() {
    let mut played = broke_with_an_exchange_pending();
    let removal = |view: &Observation| {
        let removal = view.choices.iter().find(|c| c.action() == "remove");
        removal.expect("Remove own pieces is listed").clone()
    };
    let pending = played.session.observe();
    assert_eq!(pending.current_card, 21);
    assert_eq!(pending.resources[Faction::Directorio.index()], 0);
    let rally = pending.paid_rally.as_ref().unwrap();
    assert!(rally.pending_exchange.is_some());
    assert!(rally.resolutions.is_empty());

    let refusal = removal(&pending);
    assert!(!refusal.supported);
    assert_eq!(refusal.label, "Remove own pieces");
    assert!(
        refusal.explanation.contains(
            "Rally needs 1 Directorio Resource for a space before Directorio removes pieces"
        ),
        "{}",
        refusal.explanation
    );
    assert_eq!(refusal.refusal, Some(Refusal::NeedsTransfer));
    let id = refusal.id.clone();
    let path = played.path.clone();
    refused(
        &mut played.session,
        &path,
        Faction::Directorio,
        pending.revision,
        &id,
    );

    // The ordinary menu, with the exchange cancelled, says the same.
    let ordinary = removal(&played.act("paid-rally:exchange:cancel"));
    let without_id = |choice: &Choice| Choice {
        id: String::new(),
        ..choice.clone()
    };
    assert_eq!(without_id(&refusal), without_id(&ordinary));

    // The remedy it names: Syndicate gives 1, and the removal is offered again, with the
    // Resource then kept for the space the Rally owes.
    let mut funded = broke_with_an_exchange_pending();
    for decision in ["transfer", "ask:3:1", "authorize:1"] {
        funded.act(decision);
    }
    assert!(removal(&funded.session.observe()).supported);
    for decision in [
        "remove",
        "remove:camaguey-province:underground:1",
        "done-removal",
    ] {
        funded.act(decision);
    }
    let kept = funded.act("transfer");
    assert!(
        !kept.choices.iter().any(|c| c.action() == "give:3:1"),
        "Directorio keeps the Resource its Rally owes"
    );
}
