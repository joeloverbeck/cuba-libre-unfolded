//! Positions from which a faction asks another for Resources (#757): in each Operation
//! before and after its first effect, and in each Event this build plays. The integration
//! tests (`tests/integration/withdrawal.rs`) and the library's table tests
//! (`src/tabletop/discovery.rs`) share this one copy. The includer brings `Faction` and
//! `routes` into scope.
use super::{Faction, routes};
use Faction::{Directorio, Government, M26, Syndicate};

/// A position in which `asker` may open a Resource transfer, and whom it asks.
#[derive(Clone, Copy, Debug)]
pub struct Asking {
    /// What is open, and who executes it.
    pub what: &'static str,
    pub asker: Faction,
    pub giver: Faction,
    pub seed: u64,
    /// The decisions from the opening position to here: a played route, then these.
    pub route: &'static [&'static str],
    pub then: &'static [&'static str],
    /// The asker's choice that opens the transfer.
    pub open: &'static str,
    /// What the asker executes, as its withdrawal names it.
    pub continues: &'static str,
}

impl Asking {
    pub fn decisions(&self) -> impl Iterator<Item = &'static str> {
        self.route.iter().chain(self.then).copied()
    }

    /// The two decisions that send the giver a request for `amount`.
    pub fn request(&self, amount: u8) -> [String; 2] {
        [
            self.open.to_owned(),
            format!("ask:{}:{amount}", self.giver.index()),
        ]
    }
}

/// The seed of the positions on card 17, but for Kidnap's.
const SEED: u64 = 5;

const fn card_17(
    what: &'static str,
    asker: Faction,
    continues: &'static str,
    then: &'static [&'static str],
) -> Asking {
    Asking {
        what,
        asker,
        giver: if matches!(asker, Syndicate) {
            Government
        } else {
            Syndicate
        },
        seed: SEED,
        route: &[],
        then,
        open: "transfer",
        continues,
    }
}

/// Each Operation just chosen, with nothing committed, for every faction that can execute
/// it here.
pub const BEFORE_AN_EFFECT: [Asking; 14] = [
    card_17("26July's Terror", M26, "Terror", &["terror"]),
    card_17("26July's Attack", M26, "Attack", &["attack"]),
    card_17("26July's March", M26, "March", &["march"]),
    card_17("26July's Rally", M26, "Rally", &["rally"]),
    card_17(
        "Directorio's Terror",
        Directorio,
        "Terror",
        &["pass", "directorio:terror"],
    ),
    card_17(
        "Directorio's Attack",
        Directorio,
        "Attack",
        &["pass", "directorio:attack"],
    ),
    card_17(
        "Directorio's March",
        Directorio,
        "March",
        &["pass", "directorio:march"],
    ),
    card_17(
        "Directorio's Rally",
        Directorio,
        "Rally",
        &["pass", "directorio:rally"],
    ),
    card_17(
        "Government's Train",
        Government,
        "Train",
        &["pass", "directorio:pass", "government:train"],
    ),
    card_17(
        "Government's Garrison",
        Government,
        "Garrison",
        &["pass", "directorio:pass", "government:garrison"],
    ),
    card_17(
        "Government's Sweep",
        Government,
        "Sweep",
        &["pass", "directorio:pass", "government:sweep"],
    ),
    card_17(
        "Government's Assault",
        Government,
        "Assault",
        &["pass", "directorio:pass", "government:assault"],
    ),
    card_17(
        "Syndicate's Construct",
        Syndicate,
        "Construct",
        &[
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:construct",
        ],
    ),
    card_17(
        "Syndicate's Rally",
        Syndicate,
        "Rally",
        &[
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:rally",
        ],
    ),
];

/// Each Operation after an effect that closed its Back.
pub const AFTER_AN_EFFECT: [Asking; 14] = [
    Asking {
        // Kidnap rolled before Santiago's Terror, which 26July then owes: End Terror is
        // refused.
        seed: routes::KIDNAP_ROLLS_1,
        ..card_17(
            "26July's Terror",
            M26,
            "Terror",
            &["terror", "kidnap", "kidnap:roll"],
        )
    },
    card_17(
        "26July's Attack",
        M26,
        "Attack",
        &[
            "attack",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "attack:santiago",
        ],
    ),
    card_17(
        "26July's March",
        M26,
        "March",
        &["march", "infiltrate", "infiltrate:santiago:replace"],
    ),
    card_17(
        "26July's Rally",
        M26,
        "Rally",
        &[
            "rally",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "paid-rally:sierra-maestra:place:1",
        ],
    ),
    card_17(
        "Directorio's Terror",
        Directorio,
        "Terror",
        &["pass", "directorio:terror", "directorio:terror:havana"],
    ),
    card_17(
        "Directorio's Attack",
        Directorio,
        "Attack",
        &["pass", "directorio:attack", "attack:havana"],
    ),
    card_17(
        "Directorio's March",
        Directorio,
        "March",
        &[
            "pass",
            "directorio:march",
            "remove",
            "remove:havana:underground:1",
            "done-removal",
        ],
    ),
    card_17(
        "Directorio's Rally",
        Directorio,
        "Rally",
        &[
            "pass",
            "directorio:rally",
            "remove",
            "remove:camaguey-province:underground:1",
            "done-removal",
        ],
    ),
    card_17(
        "Government's Train",
        Government,
        "Train",
        &[
            "pass",
            "directorio:pass",
            "government:train",
            "remove",
            "remove:las-villas:troops:1",
            "done-removal",
        ],
    ),
    card_17(
        "Government's Garrison",
        Government,
        "Garrison",
        &[
            "pass",
            "directorio:pass",
            "government:garrison",
            "remove",
            "remove:las-villas:troops:1",
            "done-removal",
        ],
    ),
    card_17(
        "Government's Sweep",
        Government,
        "Sweep",
        &[
            "pass",
            "directorio:pass",
            "government:sweep",
            "remove",
            "remove:las-villas:troops:1",
            "done-removal",
        ],
    ),
    card_17(
        "Government's Assault",
        Government,
        "Assault",
        &[
            "pass",
            "directorio:pass",
            "government:assault",
            "remove",
            "remove:las-villas:troops:1",
            "done-removal",
        ],
    ),
    card_17(
        "Syndicate's Construct",
        Syndicate,
        "Construct",
        &[
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:construct",
            "construct:havana:place",
        ],
    ),
    card_17(
        "Syndicate's Rally",
        Syndicate,
        "Rally",
        &[
            "pass",
            "directorio:pass",
            "government:pass",
            "syndicate:rally",
            "remove",
            "close-casino:la-habana:open-casino:1",
            "done-removal",
        ],
    ),
];

/// The decisions before card 20's 1st Eligible faction chooses.
const TO_CARD_20: &[&str] = &routes::HAVANA_TIE_DECISIONS;

/// Each Event during which this build lets a faction ask for Resources: each case of what is
/// open and which side asks.
pub fn during_an_event() -> [Asking; 9] {
    let later = |what, asker, route, then| Asking {
        seed: routes::KIDNAP_ROLLS_1,
        route,
        ..card_17(what, asker, "Event", then)
    };
    let to_card_21 = routes::CARDS_17_TO_22.before("event:unshaded");
    [
        card_17(
            "Alberto Bayo's shaded text",
            M26,
            "Event",
            &["event:shaded"],
        ),
        card_17(
            "Alberto Bayo's choice of who Rallies",
            M26,
            "Event",
            &["event:unshaded"],
        ),
        card_17(
            "26July's free Rally, executing alone",
            M26,
            "Rally",
            &["event:unshaded", "rally:beneficiary:26july"],
        ),
        Asking {
            giver: Government,
            ..card_17(
                "26July's free Rally, beside Syndicate",
                M26,
                "Rally",
                &[
                    "pass",
                    "directorio:pass",
                    "government:pass",
                    "event:unshaded",
                    "rally:beneficiary:26july",
                ],
            )
        },
        Asking {
            open: "executor:transfer",
            ..card_17(
                "Syndicate's Event, beside 26July's free Rally",
                Syndicate,
                "Event",
                &[
                    "pass",
                    "directorio:pass",
                    "government:pass",
                    "event:unshaded",
                    "rally:beneficiary:26july",
                ],
            )
        },
        later(
            "the Manifesto",
            M26,
            routes::HAVANA_TIE.through("m26:event"),
            &[],
        ),
        later(
            "The Twelve's shaded text",
            M26,
            TO_CARD_20,
            &["event:shaded"],
        ),
        later(
            "Fangio's unshaded text",
            Government,
            to_card_21,
            &["event:unshaded"],
        ),
        later(
            "Fangio's shaded text",
            Government,
            to_card_21,
            &["event:shaded"],
        ),
    ]
}
