//! The named played routes (#513): each a seed and the decisions submitted from that seed's
//! opening position, as bare actions without revision prefixes. The integration tests
//! (`tests/integration/main.rs`), the library's unit tests (`src/lib.rs`) and the played-route
//! dump (`tests/route_dump.rs`) share this one copy.
//!
//! The native regressions keep copies of their own: `tests/native/card_advance.rs`,
//! `construct_transfers.rs`, `fangio_side.rs`, `fangio_rally.rs` and `fangio_shaded.rs` spell
//! out the Havana tie. Moving them here would change the native suite's inputs for no change of
//! behaviour, so a later native-changing ticket may move them.
//!
//! This file holds the routes and two ways to cut one, and names nothing from its includer,
//! so `scripts/route-diff` can copy it onto a revision from before it existed.

/// A played route: its name, its opening seed and its decisions in order.
pub struct Route {
    pub name: &'static str,
    pub seed: u64,
    pub decisions: &'static [&'static str],
}

// The dump plays whole routes; the integration tests also play a route's first decisions.
#[allow(dead_code)]
impl Route {
    /// The decisions up to and including the first `decision`, so a cut follows the route
    /// rather than an index.
    pub fn through(&self, decision: &str) -> &'static [&'static str] {
        &self.decisions[..=self.position(decision)]
    }

    /// The decisions before the first `decision`.
    pub fn before(&self, decision: &str) -> &'static [&'static str] {
        &self.decisions[..self.position(decision)]
    }

    fn position(&self, decision: &str) -> usize {
        self.decisions
            .iter()
            .position(|d| *d == decision)
            .unwrap_or_else(|| panic!("{} has no {decision}", self.name))
    }
}

/// The routes the played-route dump replays.
pub const ROUTES: [Route; 3] = [HAVANA_TIE, CARDS_17_TO_22, CARD_18_ASSAULT];

/// The played Havana tie (#300) to card 20's 1st Eligible: Directorio's Manifesto Base and
/// Guerrilla and its paid Rally of two make four Underground Directorio Guerrillas in
/// Camagüey Province, and Syndicate's two Manifesto Guerrillas join Directorio's two in
/// Havana.
pub const HAVANA_TIE: Route = Route {
    name: "havana-tie",
    seed: KIDNAP_ROLLS_1,
    decisions: &HAVANA_TIE_DECISIONS,
};

/// The Havana tie and then cards 20 to 22 (#507): The Twelve, Construct, Fangio,
/// Directorio's Pass, Raúl's Rally and Syndicate's 2nd Eligible Pass.
pub const CARDS_17_TO_22: Route = Route {
    name: "cards-17-to-22",
    seed: KIDNAP_ROLLS_1,
    decisions: &CARDS_17_TO_22_DECISIONS,
};

/// Card 17's Terror with 4 Resources given to Government and the shaded Event, then card
/// 18's Havana Assault on Syndicate and Syndicate's 2nd Eligible Pass.
pub const CARD_18_ASSAULT: Route = Route {
    name: "card-18-assault",
    seed: 2,
    decisions: &[
        "terror",
        "kidnap",
        "kidnap:roll",
        "terror:santiago",
        "transfer",
        "give:0:4",
        "end-terror",
        "event:shaded",
        "resolve-shaded",
        "advance-card",
        "government:assault",
        "assault:havana:syndicate",
        "end-assault",
        "syndicate:pass",
    ],
};

/// `Session::KIDNAP_ROLLS_1`, whose first Kidnap roll is 1. A literal, since this file
/// names nothing from its includer; the integration tests check that the two agree.
pub const KIDNAP_ROLLS_1: u64 = 19;

/// [`HAVANA_TIE`]'s decisions.
pub const HAVANA_TIE_DECISIONS: [&str; 20] = [
    "terror",
    "kidnap",
    "kidnap:roll",
    "terror:santiago",
    "end-terror",
    "event:shaded",
    "resolve-shaded",
    "advance-card",
    "government:pass",
    "syndicate:pass",
    "advance-card",
    "m26:event",
    "manifesto:decline",
    "manifesto:place:camaguey-province:guerrilla-base",
    "manifesto:place:havana:guerrilla-guerrilla",
    "manifesto:decline",
    "directorio:rally",
    "paid-rally:camaguey-province:place:2",
    "paid-rally:finish",
    "advance-card",
];

/// The Twelve's removal on card 20 that splits Havana's pieces between Directorio and
/// Syndicate.
pub const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";

/// What [`CARDS_17_TO_22`] plays after the Havana tie, from card 20's 1st Eligible.
pub const LATER: [&str; 17] = [
    "event:shaded",
    SPLIT,
    "syndicate:construct",
    "construct:las-villas:place",
    "end-construct",
    "advance-card",
    "event:unshaded",
    "fangio:shift:havana",
    "directorio:pass",
    "advance-card",
    "rally",
    // 26July has no Resource left, and Finish needs a paid space (#563): Government
    // gives 1, paid in Sierra Maestra for no piece.
    "transfer",
    "ask:0:1",
    "authorize:1",
    "paid-rally:sierra-maestra:place:0",
    "paid-rally:finish",
    "syndicate:pass",
];

const CARDS_17_TO_22_DECISIONS: [&str; 37] = chain(&HAVANA_TIE_DECISIONS, &LATER);

/// Directorio on *Fangio* (#757): after the Havana tie, Profit gives it the Cash that a Base
/// exchange in Havana then has to move, and with that exchange pending it gives its last 4
/// Resources away.
// The dump does not play it.
#[allow(dead_code)]
pub const BROKE_WITH_AN_EXCHANGE_PENDING: [&str; 35] = chain(
    &HAVANA_TIE_DECISIONS,
    &[
        "event:shaded",
        "the-twelve:remove:havana:syndicate-underground-2",
        "syndicate:construct-profit",
        "construct:las-villas:place",
        "profit",
        "profit:place:havana:directorio:underground",
        "profit:commit",
        "end-construct",
        "advance-card",
        "event:unshaded",
        "fangio:shift:havana",
        "directorio:rally",
        "paid-rally:havana:base:2:holders:underground:1",
        "transfer",
        "give:3:4",
    ],
);

/// `first` followed by `then`, as one array of `N` decisions.
pub const fn chain<const N: usize>(
    first: &[&'static str],
    then: &[&'static str],
) -> [&'static str; N] {
    assert!(first.len() + then.len() == N);
    let mut out = [""; N];
    let mut i = 0;
    while i < N {
        out[i] = if i < first.len() {
            first[i]
        } else {
            then[i - first.len()]
        };
        i += 1;
    }
    out
}
