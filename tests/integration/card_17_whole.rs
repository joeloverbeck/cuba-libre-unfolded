//! #561: *Alberto Bayo* (card 17) as one whole card, from the prepared opening through the
//! opening of *Pact of Caracas* (card 18).
//!
//! `table` holds every faction, role and choice family the March 2019 Living Rules name on
//! this card, each playable or unreachable with its reason. It is worked from the rules and
//! the prepared position, never from what the game offers:
//! - Card 17's printed order is 26July, Directorio, Government, Syndicate, all Eligible.
//! - 26July: 2 Underground Guerrillas in Santiago, 1 in Oriente and a Base in Sierra
//!   Maestra. Directorio: 2 Underground Guerrillas in Havana (Active Support) and 1 in
//!   Camagüey Province. Government: 6 Troops and 4 Police in Havana, 1 and 2 in Camagüey
//!   City, 2 and 1 in Santiago, 3 Troops in Las Villas. Syndicate: an open Casino in Havana,
//!   in Pinar del Río and in La Habana. Nothing stands in an Economic Center and no Cash is
//!   on the map.
//! - R 2.3.4–2.3.5: a 1st Eligible faction Passes, executes an Operation with or without a
//!   Special Activity, or executes the Event. After an Operation Only the 2nd Eligible may
//!   take a Limited Operation; after an Operation with a Special Activity it may instead
//!   execute the Event; after the Event it may execute an Operation, with a Special Activity
//!   if desired.
//!
//! The matches below are `ROUTES`, worked from the rules for families that random play seldom
//! reaches; random plays on fixed seeds, with nothing pruned; and random plays aimed at each
//! playable cell that no route and few random plays played. A cell counts as played only in a
//! match that settled card 17 and opened card 18. An unreachable cell fails the check where
//! one of these matches is offered it; none looks for it, so its reason rests on the rules.
//! `card_17_legal` says which offers and results of these positions it compares with the rules.
//!
//! `Reader` holds a decision to those rules on any card. `whole_games` uses it for the shuffled
//! deck, where no position of card 17's bounds the table (`Positions::WholeDeck`).
use super::{
    card_17_advance::{advance_to_pact, eligible_after, pact_roles},
    card_17_legal::{
        Compared, asks_for_cash, cash_piece, compare, follows, launder_menu, legal_menu,
        may_launder, train_waits, unresolved, unresolved_price,
    },
    card_17_worked::FREE_FLIP,
    cash_holders::cash_faults,
    explore::{Explored, Picks, all_explored, parallel, pick_by_kind},
    random_play::{Match, play_on},
    routes::{Route, chain},
    session::act,
    shuffled_deck::order,
};
use cuba_libre_unfolded::{
    CardAction, CardActionKind, Choice, CloseTarget, EventText, Faction, Group, Kind, Observation,
    Space, State, Terrain, save::Session,
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};

use Faction::{Directorio, Government, M26, Syndicate};

// --- The closed table ---------------------------------------------------------------

/// A faction's place in the Sequence of Play when it acts (R 2.3.4), by what the 1st
/// Eligible executed. A Pass hands on the same role (R 2.3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Role {
    First,
    AfterOperation,
    AfterActivity,
    AfterEvent,
}
use Role::{AfterActivity, AfterEvent, AfterOperation, First};

/// The order card 17 prints (R 2.3.2). Each acts or Passes once, so the next to decide is the
/// one after the last recorded.
const ORDER: [Faction; 4] = [M26, Directorio, Government, Syndicate];
/// The two texts of a dual-use Event (R 5.2).
pub(super) const TEXTS: [&str; 2] = ["Event, unshaded", "Event, shaded"];
pub(super) const ROLES: [Role; 4] = [First, AfterOperation, AfterActivity, AfterEvent];
/// The roles that take whole Operations, and those that take Limited ones (R 2.3.4).
pub(super) const WHOLE: [Role; 2] = [First, AfterEvent];
const LIMITED: [Role; 2] = [AfterOperation, AfterActivity];
/// The roles that may execute the Event (R 2.3.4).
const EVENT: [Role; 2] = [First, AfterActivity];

/// A faction (by name, as `Faction` has no order), its role and a choice family.
pub(super) type Cell = (&'static str, Role, String);

/// An Operation of a faction's aid sheet, with the procedures its rule names (R 3.2, 3.3).
struct Operation {
    faction: Faction,
    name: &'static str,
    procedures: &'static [&'static str],
}

/// A Special Activity, the Operations it may accompany and its procedures (R 4.2–4.5).
struct Activity {
    faction: Faction,
    name: &'static str,
    accompanies: &'static [&'static str],
    procedures: &'static [&'static str],
}

const RALLY: &[&str] = &[
    "places 1 Guerrilla",
    "recruits at a Base",
    "replaces 2 Guerrillas with a Base",
    "flips its Guerrillas Underground",
    "pays and changes nothing",
];
const MARCH: &[&str] = &[
    "into a City or Province",
    "into an Economic Center",
    "from two origins into one destination",
    "into two destinations",
    "Activates a group on entry",
];
const TERROR: &[&str] = &["in a City", "in a Province", "in an Economic Center"];
const ATTACK: &[&str] = &[
    "fails its roll",
    "succeeds on its roll",
    "captures goods on a 1",
    "removes Troops",
    "removes Police",
    "removes a Guerrilla",
    "removes a Base",
    "closes a Casino",
    "stops before the first piece",
    "stops at one piece of several",
    "in two spaces",
];

const OPERATIONS: &[Operation] = &[
    Operation {
        faction: M26,
        name: "Rally",
        procedures: RALLY,
    },
    Operation {
        faction: M26,
        name: "March",
        procedures: MARCH,
    },
    Operation {
        faction: M26,
        name: "Attack",
        procedures: ATTACK,
    },
    Operation {
        faction: M26,
        name: "Terror",
        procedures: TERROR,
    },
    Operation {
        faction: Directorio,
        name: "Rally",
        procedures: RALLY,
    },
    Operation {
        faction: Directorio,
        name: "March",
        procedures: MARCH,
    },
    Operation {
        faction: Directorio,
        name: "Attack",
        procedures: ATTACK,
    },
    Operation {
        faction: Directorio,
        name: "Terror",
        procedures: TERROR,
    },
    Operation {
        faction: Government,
        name: "Train",
        procedures: &[
            "in a City",
            "in a Province without a Government Base",
            "in a Province with a Government Base",
            "places Troops",
            "places Police",
            "replaces 2 cubes with a Base",
            "Civic Action shifts toward Active Support",
            "Civic Action removes a Terror marker",
        ],
    },
    Operation {
        faction: Government,
        name: "Garrison",
        procedures: &[
            "moves cubes to an Economic Center",
            "moves cubes to a City",
            "moves no cube",
            "from two origins into one destination",
            "into two destinations",
            "Activates in an Economic Center",
            "Assaults in an Economic Center",
        ],
    },
    Operation {
        faction: Government,
        name: "Sweep",
        procedures: &[
            "moves Troops in",
            "moves no Troops",
            "from two origins into one destination",
            "in two destinations",
            "Activates in a City or open Province",
            "Activates in a Forest",
        ],
    },
    Operation {
        faction: Government,
        name: "Assault",
        procedures: &[
            "removes a 26July Guerrilla",
            "removes a 26July Base",
            "removes a Directorio Guerrilla",
            "closes a Casino",
            "targets two factions in one space",
            "removes nothing",
        ],
    },
    Operation {
        faction: Syndicate,
        name: "Rally",
        procedures: &[
            "places 1 Guerrilla",
            "flips its Guerrillas Underground",
            "pays and changes nothing",
        ],
    },
    Operation {
        faction: Syndicate,
        name: "Construct",
        procedures: &["places a closed Casino", "opens a closed Casino"],
    },
    Operation {
        faction: Syndicate,
        name: "March",
        procedures: MARCH,
    },
    Operation {
        faction: Syndicate,
        name: "Terror",
        procedures: TERROR,
    },
];

const ACTIVITIES: &[Activity] = &[
    Activity {
        faction: M26,
        name: "Infiltrate",
        accompanies: &["Rally", "March"],
        procedures: &["replaces a cube", "removes a cube"],
    },
    Activity {
        faction: M26,
        name: "Ambush",
        accompanies: &["Attack"],
        procedures: &[],
    },
    Activity {
        faction: M26,
        name: "Kidnap",
        accompanies: &["Terror"],
        procedures: &[
            "takes Resources from Government",
            "takes Resources from Syndicate",
            "takes Cash",
        ],
    },
    Activity {
        faction: Directorio,
        name: "Subvert",
        accompanies: &["Rally", "March"],
        procedures: &[],
    },
    Activity {
        faction: Directorio,
        name: "Ambush",
        accompanies: &["Attack"],
        procedures: &[],
    },
    Activity {
        faction: Directorio,
        name: "Assassinate",
        accompanies: &["Terror"],
        procedures: &[],
    },
    Activity {
        faction: Government,
        name: "Transport",
        accompanies: &["Train", "Garrison", "Sweep", "Assault"],
        procedures: &[],
    },
    Activity {
        faction: Government,
        name: "Air Strike",
        accompanies: &["Garrison", "Sweep", "Assault"],
        procedures: &["removes a Guerrilla", "removes a Base", "closes a Casino"],
    },
    Activity {
        faction: Government,
        name: "Reprisal",
        accompanies: &["Garrison", "Sweep", "Assault"],
        procedures: &["relocates a Guerrilla", "finds no Guerrilla"],
    },
    Activity {
        faction: Syndicate,
        name: "Profit",
        accompanies: &["Rally", "Construct", "March"],
        procedures: &[
            "places 1 Cash",
            "places 2 Cash",
            "under Troops",
            "under Police",
            "under a 26July Guerrilla",
            "under a Directorio Guerrilla",
            "under a Syndicate Guerrilla",
            "closes a Casino",
            "removes Syndicate Cash",
        ],
    },
    Activity {
        faction: Syndicate,
        name: "Muscle",
        accompanies: &["Rally", "Construct", "March"],
        procedures: &[
            "moves Police to a City",
            "moves Troops to a Province",
            "moves Troops to an Economic Center",
        ],
    },
    Activity {
        faction: Syndicate,
        name: "Bribe",
        accompanies: &["Rally", "March", "Construct", "Terror"],
        procedures: &[
            "removes cubes",
            "removes a Guerrilla",
            "flips a Guerrilla",
            "removes one Guerrilla and flips another",
            "removes a Base",
        ],
    },
];

/// When a Special Activity falls in its Operation: "at any one time immediately before,
/// during, or immediately after" (R 4.1).
const TIMES: [&str; 3] = [
    "before the first space",
    "between two spaces",
    "after the last space",
];
/// Garrison pays once (R 3.2.2), and this build pays for all of Sweep's spaces together, though
/// R 3.2.3 prices each (local policy, "Mid-Sweep Transport does not add new Sweep destinations
/// after commitment"). So neither has a time between two paid spaces: "before" and "after" are
/// around that one payment.
const PAID_AT_ONCE: [&str; 2] = ["Garrison", "Sweep"];
/// Ambush and Assassinate resolve inside a space their Operation selected (R 4.3.2, 4.4.3),
/// so they have no time of their own.
const INSIDE_A_SPACE: [&str; 2] = ["Ambush", "Assassinate"];

/// The pieces each faction has (R 1.4), which it may return to Available while it executes
/// (R 1.4.1); Syndicate may also close its own Casino in place (R 1.4.5).
fn own_pieces(faction: Faction) -> &'static [&'static str] {
    match faction {
        M26 | Directorio => &["returns its Guerrillas", "returns its Base"],
        Government => &[
            "returns its Troops",
            "returns its Police",
            "returns its Base",
        ],
        Syndicate => &[
            "returns its Guerrillas",
            "returns an open Casino",
            "returns a closed Casino",
            "closes its own Casino",
        ],
    }
}

/// Resources change hands while either faction executes (R 1.5.1, 1.8).
const TRANSFERS: [&str; 2] = ["receives Resources", "gives Resources"];

/// The free Rally of the unshaded text (R 3.1.2, 3.3.1, 5.5): what 26July may do there.
const FREE_RALLY: &[&str] = &[
    "26July recruits at a Base",
    "26July replaces 2 Guerrillas with a Base",
    "26July flips its Guerrillas Underground",
    "26July changes nothing at a Base",
    "26July Rallies in two Base spaces",
    "26July returns its Guerrillas",
    "26July returns its Base",
    "26July receives Resources",
    "26July gives Resources",
    "Directorio has no Base and Rallies nowhere",
];

/// Cash on the map belongs to its holder's faction, which may transfer it at any time to
/// another Guerrilla or cube in the space (R 4.5.2).
const CASH: &[&str] = &[
    "Government moves its Cash between cubes",
    "Government gives its Cash to Directorio",
    "Government gives its Cash to Syndicate",
    "Directorio gives its Cash to Government",
    "Directorio gives its Cash to Syndicate",
    "Syndicate gives its Cash to Government",
    "Syndicate gives its Cash to Directorio",
    "26July holds Cash",
    "returns a Guerrilla that holds Cash",
];

/// Why a cell of the table cannot be played, worked from the rules and the position above.
pub(super) struct Never {
    pub(super) faction: Faction,
    pub(super) roles: &'static [Role],
    /// The families, whole or, with a final `*`, by their beginning.
    pub(super) families: &'static [&'static str],
    pub(super) reason: &'static str,
}

pub(super) const NEVER: &[Never] = &[
    // 26July.
    Never {
        faction: M26,
        roles: &[First],
        families: &["March: Activates a group on entry"],
        reason: "R 3.3.2 Activates a group that enters an Economic Center, or a City or \
            Province with Support, only where its Guerrillas and the cubes there exceed 3. \
            Santiago's 2 Guerrillas, and 1 that Infiltrate adds, can enter only Sierra \
            Maestra, at Opposition. The others that March are single: Oriente's, and one \
            that Infiltrate adds in Las Villas once Oriente's has entered Camagüey \
            Province. No Economic Center and no Province with Support that they border holds \
            a cube.",
    },
    Never {
        faction: M26,
        roles: &[First],
        families: &["Rally: flips its Guerrillas Underground"],
        reason: "R 3.3.1 turns over Active Guerrillas. 26July acts first, so all its \
            Guerrillas are Underground, as are those its Rally and Infiltrate add.",
    },
    Never {
        faction: M26,
        roles: &[First],
        families: &["Attack: removes a Guerrilla", "Attack: in two spaces"],
        reason: "R 3.3.3 needs a 26July Guerrilla and an enemy piece in the space: only \
            Santiago holds both, and its enemies are Government cubes.",
    },
    Never {
        faction: M26,
        roles: &[First],
        families: &["Attack: removes a Base", "Attack: closes a Casino"],
        reason: "No enemy Base or Casino is in Santiago, the only Attack space.",
    },
    Never {
        faction: M26,
        roles: &[First],
        families: &["Terror: in an Economic Center"],
        reason: "R 3.3.4 needs an Underground Guerrilla in the space; none starts in an \
            Economic Center and 26July acts once.",
    },
    Never {
        faction: M26,
        roles: &[First],
        families: &["Terror with Kidnap: takes Resources from Syndicate"],
        reason: "R 4.3.3 targets Syndicate only in a Terror space with an open Casino; no \
            26July Guerrilla is in one.",
    },
    Never {
        faction: M26,
        roles: &[First],
        families: &["Terror with Kidnap: takes Cash"],
        reason: "No Cash is on the map: only Syndicate's Profit places it (R 4.5.1–2), and \
            Syndicate acts after 26July.",
    },
    // Directorio.
    Never {
        faction: Directorio,
        roles: &ROLES,
        families: &[
            "Rally: recruits at a Base",
            "Rally: replaces 2 Guerrillas with a Base",
            "Rally: flips its Guerrillas Underground",
            "Rally: pays and changes nothing",
            "Limited Rally: recruits at a Base",
            "Limited Rally: replaces 2 Guerrillas with a Base",
            "Limited Rally: flips its Guerrillas Underground",
            "Limited Rally: pays and changes nothing",
        ],
        reason: "Directorio has no Base. Its only two Guerrillas in one space are in Havana, \
            at Active Support, where R 3.3.1 forbids its Rally, and nobody shifts Havana \
            before it acts.",
    },
    Never {
        faction: Directorio,
        roles: &ROLES,
        families: &[
            "*: returns its Base",
            "Event, unshaded: returns its Base during the free Rally",
        ],
        reason: "Directorio never has a Base on this card.",
    },
    Never {
        faction: Directorio,
        roles: &ROLES,
        families: &[
            "March: from two origins into one destination",
            "Limited March: from two origins into one destination",
        ],
        reason: "Its Guerrillas are in Havana, which borders only La Habana, and Camagüey \
            Province, which does not border La Habana (R 1.3, 3.3.2).",
    },
    Never {
        faction: Directorio,
        roles: &WHOLE,
        families: &["Attack: removes a Guerrilla", "Attack: in two spaces"],
        reason: "No 26July Operation came before, so Camagüey Province holds no enemy and \
            Havana's are Government's cubes and the Casino they protect (R 3.3.3).",
    },
    Never {
        faction: Directorio,
        roles: &LIMITED,
        families: &[
            "Limited Attack: in two spaces",
            "Limited March: into two destinations",
        ],
        reason: "R 2.3.5: a Limited Operation is in just 1 space, a March's its destination.",
    },
    Never {
        faction: Directorio,
        roles: &ROLES,
        families: &[
            "Attack: removes a Base",
            "Limited Attack: removes a Base",
            "Attack: closes a Casino",
            "Limited Attack: closes a Casino",
        ],
        reason: "26July can build no Base in Havana or Camagüey Province before Directorio \
            acts, and Havana's cubes protect its Casino (R 3.3.3).",
    },
    Never {
        faction: Directorio,
        roles: &ROLES,
        families: &[
            "Terror: in an Economic Center",
            "Limited Terror: in an Economic Center",
        ],
        reason: "No Directorio Guerrilla starts in an Economic Center and Directorio acts \
            once (R 3.3.4).",
    },
    Never {
        faction: Directorio,
        roles: &WHOLE,
        families: &["Terror with Assassinate*"],
        reason: "R 4.4.3 needs Directorio Guerrillas to outnumber Police and an enemy piece \
            there: Havana has 4 Police to 2 Guerrillas, Camagüey Province no enemy (#549).",
    },
    // Government.
    Never {
        faction: Government,
        roles: &ROLES,
        families: &[
            "Train: in a Province with a Government Base",
            "Limited Train: in a Province with a Government Base",
        ],
        reason: "Government has no Base until its Train's last step builds one (R 3.2.1).",
    },
    Never {
        faction: Government,
        roles: &WHOLE,
        families: &["Train: Civic Action removes a Terror marker"],
        reason: "No Terror marker is on the map: an earlier Terror leaves only a Limited \
            Operation (R 2.3.4), and Reprisal does not accompany Train (R 4.2.3).",
    },
    Never {
        faction: Government,
        roles: &WHOLE,
        families: &[
            "Garrison: Activates in an Economic Center",
            "Garrison: Assaults in an Economic Center",
        ],
        reason: "No Guerrilla is in an Economic Center: only a March puts one there, which \
            leaves a Limited Operation, and Reprisal relocates only from Havana into La \
            Habana and from Santiago into Sierra Maestra (R 4.2.3).",
    },
    Never {
        faction: Government,
        roles: &LIMITED,
        families: &["Limited Garrison: into two destinations"],
        reason: "R 3.2.2: all moving cubes must end on a single destination space.",
    },
    Never {
        faction: Government,
        roles: &LIMITED,
        families: &["Limited Sweep: in two destinations"],
        reason: "R 2.3.5: only 1 destination space.",
    },
    Never {
        faction: Government,
        roles: &[First],
        families: &[
            "Assault: removes a 26July Guerrilla",
            "Assault with Air Strike: removes a Guerrilla",
            "Garrison with Air Strike: removes a Guerrilla",
        ],
        reason: "26July Passed, so all its Guerrillas are Underground (R 3.2.4, 4.2.2), and \
            only Sweep Activates them outside an Economic Center.",
    },
    Never {
        faction: Government,
        roles: &WHOLE,
        families: &[
            "Assault: removes a Directorio Guerrilla",
            "Assault: targets two factions in one space",
        ],
        reason: "No Operation came before and the shaded text flips only 26July, so every \
            Directorio Guerrilla is Underground (R 3.2.4), and the only other enemies of one \
            space, 26July's and Syndicate's, are never together.",
    },
    Never {
        faction: Government,
        roles: &ROLES,
        families: &[
            "Event, unshaded: returns its Base",
            "Event, shaded: returns its Base",
            "Event, unshaded: returns its Base during the free Rally",
            "Garrison: returns its Base",
            "Sweep: returns its Base",
            "Assault: returns its Base",
            "Limited Garrison: returns its Base",
            "Limited Sweep: returns its Base",
            "Limited Assault: returns its Base",
        ],
        reason: "Only Government's own Train builds a Government Base.",
    },
    // Syndicate.
    Never {
        faction: Syndicate,
        roles: &ROLES,
        families: &[
            "Rally: flips its Guerrillas Underground",
            "Limited Rally: flips its Guerrillas Underground",
        ],
        reason: "No Syndicate Guerrilla is on the map until this Rally places one, and R 3.1 \
            selects its space only once, so none that Bribe Activates there is turned back.",
    },
    Never {
        faction: Syndicate,
        roles: &ROLES,
        families: &["March*", "Limited March*", "Terror*", "Limited Terror*"],
        reason: "R 3.3.2 and 3.3.4 need a Syndicate Guerrilla: none is on the map before \
            Syndicate's only action (#557).",
    },
    Never {
        faction: Syndicate,
        roles: &ROLES,
        families: &[
            "Event, unshaded: returns its Guerrillas",
            "Event, shaded: returns its Guerrillas",
            "Event, unshaded: returns its Guerrillas during the free Rally",
            "Construct: returns its Guerrillas",
            "Limited Construct: returns its Guerrillas",
            "Construct: returns a Guerrilla that holds Cash",
            "Construct: Government gives its Cash to Syndicate",
            "Construct: Directorio gives its Cash to Syndicate",
            "Construct: Syndicate gives its Cash to Government",
            "Construct: Syndicate gives its Cash to Directorio",
            "Construct with Profit: under a Syndicate Guerrilla",
        ],
        reason: "Only Syndicate's Rally places a Syndicate Guerrilla.",
    },
    Never {
        faction: Syndicate,
        roles: &WHOLE,
        families: &["Construct with Profit: places 2 Cash"],
        reason: "Profit needs a Guerrilla or cube beside each open Casino (R 4.5.1). Only \
            Havana has one, and Construct opens no Casino elsewhere that has one: it places \
            Casinos closed (R 3.3.5) and selects a space once (R 3.1).",
    },
    Never {
        faction: Syndicate,
        roles: &WHOLE,
        families: &[
            "Rally with Profit: removes Syndicate Cash",
            "Construct with Profit: removes Syndicate Cash",
        ],
        reason: "Only an earlier Profit could have placed Cash, and this is Syndicate's only \
            action (R 4.1, 4.5.1).",
    },
    Never {
        faction: Syndicate,
        roles: &WHOLE,
        families: &[
            "Rally with Profit: under a 26July Guerrilla",
            "Construct with Profit: under a 26July Guerrilla",
            "Rally: 26July holds Cash",
            "Construct: 26July holds Cash",
        ],
        reason: "No 26July Guerrilla is beside an open Casino: 26July Passed or executed the \
            Event, whose free Rally is only where it has a Base.",
    },
];

/// Why the rules' own order of play closes a cell, before `NEVER`'s positions.
const NOT_SECOND: &str = "26July is leftmost and Eligible, so it is always 1st Eligible (R 2.3.2).";
const NO_EVENT: &str = "R 2.3.4: the 2nd Eligible may execute the Event only after an Operation \
    with a Special Activity.";
const ONLY_LIMITED: &str = "R 2.3.4: after an Operation the 2nd Eligible takes only a Limited one.";
const NOT_LIMITED: &str =
    "R 2.3.4: a 1st Eligible, and a 2nd Eligible after the Event, takes a whole Operation.";
const LIMITED_ALONE: &str = "R 2.3.5: a Limited Operation has no Special Activity.";
const NOT_TOGETHER: &str = "R 3.2–3.3, 4.2–4.5: it does not accompany this Operation.";
const NOTHING_BEFORE: &str = "R 2.3.2: 26July Passed or is itself 1st Eligible, so Sierra Maestra \
    holds its only Base and no Guerrilla.";
const NO_FLIP: &str = "R 1.4.3, 3.3.1–3.3.4, 4.2.3: no Active 26July Guerrilla is at a 26July Base \
    when this faction executes the Event. 26July's own action leaves none there: Rally and Infiltrate \
    place Guerrillas Underground, a March into Sierra Maestra (Opposition) keeps their face, and Attack \
    and Terror, which build no Base, Activate only in Santiago and Oriente. Only Government's Reprisal \
    moves an Active one to Sierra Maestra, and only Syndicate executes the Event after Government.";
const NO_LAUNDER: &str = "R 2.3.6: only Profit puts Cash on the map, Syndicate acts last, and an \
    Operation with Profit has executed a Special Activity. After an earlier Operation without one \
    Syndicate takes only a Limited Operation, so no Profit.";

/// What a faction's Launder adds to the Operation that it interrupts (R 2.3.6): the free one of
/// any of its legal types (R 2.3.5; Construct is never free, R 3.3.5), and a payment that comes
/// before it while what it pays for comes after (Attack pays for its space before rolling or
/// Ambush directly, so it has no separate pay-ahead step). The marker may be another faction's,
/// which answers for it. No position of card 17 has one.
fn launders_for(faction: Faction, operation: &str) -> Vec<&'static str> {
    let mut parts: Vec<&'static str> = match faction {
        Government => vec![
            "launders a free Limited Train",
            "launders a free Limited Garrison",
            "launders a free Limited Sweep",
            "launders a free Limited Assault",
        ],
        M26 | Directorio => vec![
            "launders a free Limited Rally",
            "launders a free Limited March",
            "launders a free Limited Attack",
            "launders a free Limited Terror",
        ],
        Syndicate => vec![
            "launders a free Limited Rally",
            "launders a free Limited March",
            "launders a free Limited Terror",
        ],
    };
    if operation != "Attack" {
        parts.push(PAYS_AHEAD);
    }
    parts.extend(CASH_REQUESTS);
    parts
}
pub(super) const PAYS_AHEAD: &str = "pays, launders and resolves what it paid for";
pub(super) const CASH_REQUESTS: [&str; 3] = [CASH_SPENT, CASH_DECLINED, CASH_WITHDRAWN];
pub(super) const CASH_SPENT: &str = "launders with the Cash of a faction that it asked";
pub(super) const CASH_DECLINED: &str = "asks for Cash to launder and is declined";
pub(super) const CASH_WITHDRAWN: &str = "asks for Cash to launder and withdraws that";

/// The positions that a table is about: over the whole deck, none of card 17's closes a cell.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Positions {
    Card17,
    WholeDeck,
}

/// Every cell the rules name, with the reason it cannot be played, or `None` for playable.
pub(super) type Table = BTreeMap<Cell, Option<&'static str>>;

/// The cells of `OPERATIONS`, `ACTIVITIES` and the lists above in each role, closed by the
/// order of play and then by `never`. An entry of `never` that names no playable cell is
/// itself an error.
pub(super) fn table(never: &[Never], positions: Positions) -> Table {
    let whole_deck = positions == Positions::WholeDeck;
    let mut cells = Table::new();
    let mut name = |faction: Faction, role, family: String, reach: Option<&'static str>| {
        let first = cells.insert((faction.name(), role, family.clone()), reach);
        assert!(
            first.is_none(),
            "{faction:?} {role:?} {family} is named twice"
        );
    };
    for faction in Faction::ALL {
        for role in ROLES {
            if faction == M26 && role != First && !whole_deck {
                name(faction, role, "any action".into(), Some(NOT_SECOND));
                continue;
            }
            name(faction, role, "Pass".into(), None);
            if !whole_deck {
                name(faction, role, "Launder".into(), Some(NO_LAUNDER));
            }
            for text in TEXTS {
                if !EVENT.contains(&role) {
                    name(faction, role, text.into(), Some(NO_EVENT));
                    continue;
                }
                name(faction, role, text.into(), None);
                for side in own_pieces(faction).iter().chain(&TRANSFERS) {
                    name(faction, role, format!("{text}: {side}"), None);
                }
            }
            // While 26July makes the free Rally, this faction executes the Event that grants it
            // (R 3.1.2, 5.5), so what it may do while it executes it may do then too. 26July's
            // own are in `FREE_RALLY`, where it may be the executor as well.
            if EVENT.contains(&role) && faction != M26 {
                for side in own_pieces(faction).iter().chain(&TRANSFERS) {
                    let family = format!("Event, unshaded: {side} during the free Rally");
                    name(faction, role, family, None);
                }
            }
            if EVENT.contains(&role) {
                for part in FREE_RALLY {
                    let family = format!("Event, unshaded: {part}");
                    let reach = match *part {
                        _ if whole_deck => None,
                        "26July flips its Guerrillas Underground"
                            if (faction, role) != (Syndicate, AfterActivity) =>
                        {
                            Some(NO_FLIP)
                        }
                        "26July replaces 2 Guerrillas with a Base"
                        | "26July Rallies in two Base spaces"
                            if role == First =>
                        {
                            Some(NOTHING_BEFORE)
                        }
                        _ => None,
                    };
                    name(faction, role, family, reach);
                }
            }
            for operation in OPERATIONS.iter().filter(|o| o.faction == faction) {
                let whole = WHOLE.contains(&role);
                let limited = format!("Limited {}", operation.name);
                let (played, other, closed) = if whole {
                    (operation.name.to_owned(), limited, NOT_LIMITED)
                } else {
                    (limited, operation.name.to_owned(), ONLY_LIMITED)
                };
                name(faction, role, other, Some(closed));
                // An Operation finished without a Special Activity, and its procedures.
                name(faction, role, played.clone(), None);
                let sides = own_pieces(faction).iter().chain(&TRANSFERS);
                let mut parts: Vec<&str> =
                    operation.procedures.iter().chain(sides).copied().collect();
                // Only Syndicate's whole Operations take Profit, which places Cash.
                if whole && ["Rally", "Construct"].contains(&operation.name) && faction == Syndicate
                {
                    parts.extend(CASH);
                }
                if whole_deck {
                    parts.extend(launders_for(faction, operation.name));
                }
                for part in parts {
                    name(faction, role, format!("{played}: {part}"), None);
                }
                for activity in ACTIVITIES.iter().filter(|a| a.faction == faction) {
                    let with = format!("{played} with {}", activity.name);
                    if !whole {
                        name(faction, role, with, Some(LIMITED_ALONE));
                        continue;
                    }
                    if !activity.accompanies.contains(&operation.name) {
                        name(faction, role, with, Some(NOT_TOGETHER));
                        continue;
                    }
                    name(faction, role, with.clone(), None);
                    for part in activity.procedures {
                        name(faction, role, format!("{with}: {part}"), None);
                    }
                    if INSIDE_A_SPACE.contains(&activity.name) {
                        continue;
                    }
                    for time in TIMES {
                        if time == TIMES[1] && PAID_AT_ONCE.contains(&operation.name) {
                            continue;
                        }
                        name(faction, role, format!("{with} {time}"), None);
                    }
                }
            }
        }
    }
    for entry in never {
        for pattern in entry.families {
            let mut closed = 0;
            for ((faction, role, family), reach) in &mut cells {
                let matches = match (pattern.strip_prefix('*'), pattern.strip_suffix('*')) {
                    (Some(end), _) => family.ends_with(end),
                    (_, Some(start)) => family.starts_with(start),
                    _ => family == pattern,
                };
                if *faction == entry.faction.name()
                    && entry.roles.contains(role)
                    && matches
                    && reach.is_none()
                {
                    *reach = Some(entry.reason);
                    closed += 1;
                }
            }
            assert!(
                closed > 0,
                "{:?} {pattern} names no playable cell",
                entry.faction
            );
        }
    }
    cells
}

// --- Reading a match into the table's cells -----------------------------------------

/// A faction and the kind of decision a saved match waits for it to make.
type Wait = (&'static str, &'static str);

/// What a faction has done in its action so far. It is read from its decisions, except for two
/// things that the board shows after them: whether a Train space is paid for yet, and what a
/// decision came to (`outcome`).
#[derive(Clone)]
pub(super) struct Turn {
    pub(super) actor: Faction,
    role: Role,
    /// "Rally", "Limited March", "Event, unshaded".
    pub(super) name: String,
    /// The Special Activity committed, and how many spaces were paid for before it.
    pub(super) activity: Option<(&'static str, usize)>,
    pub(super) paid: usize,
    /// Resources actually paid by this Operation so far (R 2.3.6: 0-cost EC Terror or EC March
    /// opens no Launder until something is paid for).
    pub(super) spent_resources: u32,
    /// The spaces its Operation, or the free Rally, has selected.
    pub(super) selected: BTreeSet<String>,
    /// Train's Base or Civic Action is under way, so no space may follow (R 3.2.1).
    pub(super) followed_up: bool,
    /// Who makes the unshaded text's free Rally, and in how many spaces so far.
    pub(super) free_rally: Option<(Faction, usize)>,
    /// The faction that opened the last removal or Resource transfer.
    pub(super) opener: Option<Faction>,
    /// The removal or the transfer the Event's decisions have opened and not yet closed. Only
    /// the Event's comparisons read it: a paid Rally's withdrawal does not clear it.
    pub(super) side: Option<Side>,
    /// March's selected origin and destination, and its planned groups.
    pub(super) origin: String,
    pub(super) destination: String,
    pub(super) groups: Vec<(String, String)>,
    /// The spaces March has already paid to enter.
    pub(super) entered: BTreeSet<String>,
    /// The space from which Transport or Reprisal now moves a piece, or Assassinate's.
    pub(super) from: String,
    /// What Train's selected City or Province plays, or a Base exchange that asks where its Cash
    /// goes, until it is paid for.
    unpaid: Vec<String>,
    /// The space it selected last.
    pub(super) placing: String,
    /// Bribe's selected pieces: whether each is removed, and its group.
    pub(super) bribed: Vec<(bool, String)>,
    /// The cells its decisions have played, which count once it is recorded.
    cells: Vec<String>,
    /// Whether it is the free Limited Operation of a Launder (R 2.3.6, 3.1.2).
    pub(super) free: bool,
    /// Whether it has used Launder.
    pub(super) laundered: bool,
    /// The factions that it has asked for Cash to launder since it last paid for or resolved
    /// something and Resources last moved (local policy, #808).
    pub(super) asked_for_cash: Vec<Faction>,
    /// What it has paid for and not resolved: a space's id, or its name for a whole Operation.
    pub(super) ahead: Option<String>,
}

/// A decision that a faction may open beside its Operation or Event (R 1.4.1, 1.5.1).
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Side {
    Removal,
    Transfer,
}

impl Turn {
    /// The moves that it plans out of a space are planned again where a decision that interrupts
    /// it changes the pieces or the faction's own Cash there (local policy, #806, #808).
    fn plans_again(&mut self, before: &Observation, after: &Observation) {
        let own_cash = |space: &Space| -> Vec<_> {
            let held = space.cash.iter().cloned();
            held.filter(|holder| holder.faction == self.actor).collect()
        };
        let changed: BTreeSet<&str> = (before.spaces.iter().zip(&after.spaces))
            .filter(|(was, is)| was.pieces != is.pieces || own_cash(was) != own_cash(is))
            .map(|(was, _)| was.id.as_str())
            .collect();
        self.groups
            .retain(|(from, _)| !changed.contains(from.as_str()));
        if changed.contains(self.origin.as_str()) && !self.destination.is_empty() {
            self.origin.clear();
            self.destination.clear();
        }
    }

    fn new(actor: Faction, role: Role, name: String) -> Self {
        Self {
            actor,
            role,
            name,
            activity: None,
            paid: 0,
            spent_resources: 0,
            selected: BTreeSet::new(),
            followed_up: false,
            free_rally: None,
            opener: None,
            side: None,
            origin: String::new(),
            destination: String::new(),
            groups: vec![],
            entered: BTreeSet::new(),
            from: String::new(),
            unpaid: vec![],
            placing: String::new(),
            bribed: vec![],
            cells: vec![],
            free: false,
            laundered: false,
            asked_for_cash: vec![],
            ahead: None,
        }
    }
    /// The factions that may remove their own pieces and open a Resource transfer now (R 1.4.1,
    /// 1.5.1): the actor, and 26July too while it makes the free Rally that the Event grants it.
    /// R 3.1.2 has a free Operation "executed by a Faction other than the one playing an Event".
    pub(super) fn executing(&self) -> Vec<Faction> {
        let rallying = self.free_rally.map(|(faction, _)| faction);
        let rallying = rallying.filter(|&faction| faction != self.actor);
        rallying.into_iter().chain([self.actor]).collect()
    }
    /// The faction that `action` lets open a removal or a transfer: the one the Operation or the
    /// free Rally belongs to, or the Event's executor beside it.
    fn opens(&self, action: &str) -> Option<Faction> {
        match action {
            "transfer" | "remove" => Some(self.free_rally.map_or(self.actor, |(by, _)| by)),
            "executor:transfer" | "executor:remove" => {
                let (rallying, _) = self.free_rally?;
                Some(self.actor).filter(|&actor| actor != rallying)
            }
            _ => None,
        }
    }
    /// The family of `part` when `by` plays it.
    fn part(&self, by: Faction, part: &str) -> String {
        match self.free_rally {
            None => format!("{}: {part}", self.name),
            Some((rallying, _)) if by == rallying => {
                format!("{}: {} {part}", self.name, by.name())
            }
            Some(_) => format!("{}: {part} during the free Rally", self.name),
        }
    }
}

pub(super) fn space<'a>(view: &'a Observation, id: &str) -> &'a Space {
    view.spaces
        .iter()
        .find(|space| space.id == id)
        .unwrap_or_else(|| panic!("{id} is a space"))
}

pub(super) fn on_map(
    view: &Observation,
    faction: Faction,
    kind: Kind,
    state: Option<State>,
) -> u32 {
    view.spaces
        .iter()
        .map(|space| pieces(space, faction, kind, state))
        .sum()
}

pub(super) fn pieces(space: &Space, faction: Faction, kind: Kind, state: Option<State>) -> u32 {
    space
        .pieces
        .iter()
        .filter(|g| g.faction == faction && g.kind == kind && state.is_none_or(|s| g.state == s))
        .map(|g| u32::from(g.count))
        .sum()
}

pub(super) fn is_ec(id: &str) -> bool {
    id.starts_with("ec-")
}

/// Decisions that select, cancel or look, and so play no family by themselves.
const NAVIGATION: &[&str] = &[
    "transfer",
    "executor:transfer",
    "executor:remove",
    "back",
    "wait",
    "reopen",
    "decline",
    "remove",
    "done-removal",
    "back-to-choice",
    "withdraw-request",
    "infiltrate:cancel",
    "kidnap:cancel",
    "subvert:cancel",
    "transport:cancel",
    "transport:change-origin",
    "air-strike:cancel",
    "reprisal:cancel",
    "reprisal:change-space",
    "profit:leave",
    "profit:side:close",
    "profit:side:place",
    "muscle:leave",
    "muscle:change-destination",
    "bribe:leave",
    "march:cancel-selection",
    "sweep:cancel-move",
    "sweep:plan-move",
    "garrison:cancel-move",
    "garrison:plan-move",
    "train:base:cancel",
    "train:civic:cancel",
    "train:place:cancel",
    "train:followup:base",
    "train:followup:civic-action",
    // Launder, which `Reader::launders` follows across all four factions.
    "launder",
];
/// The same, for actions that go on to name a space, a piece or a count.
const NAVIGATION_WITH: &[&str] = &[
    "transport:origin:",
    "reprisal:space:",
    "profit:unselect:",
    "muscle:to:",
    "muscle:take:",
    "muscle:drop:",
    "march:origin:",
    "march:destination:",
    "march:quantity:",
    "march:group:",
    "march:undo:",
    "sweep:dest:",
    "sweep:move:",
    "sweep:origin:",
    "sweep:quantity:",
    "sweep:undo:",
    "garrison:destination:",
    "garrison:origin:",
    "garrison:quantity:",
    "garrison:undo:",
    "train:base:space:",
    "train:place:police:",
    "train:place:troops:",
    "bribe:drop:",
    "launder:",
];

/// The steps of an Attack that are neither a space to pay for, a removal nor its Ambush.
const ATTACK_STEPS: [&str; 5] = ["roll", "remove-no-more", "place", "place-none", "finish"];

/// The Special Activity an action opens or commits, by its first word.
pub(super) fn activity_of(action: &str) -> Option<&'static str> {
    let action = action.strip_prefix("directorio:").unwrap_or(action);
    Some(match action.split(':').next().unwrap() {
        "infiltrate" => "Infiltrate",
        "kidnap" => "Kidnap",
        "subvert" => "Subvert",
        "assassinate" => "Assassinate",
        "transport" => "Transport",
        "air-strike" => "Air Strike",
        "reprisal" => "Reprisal",
        "profit" => "Profit",
        "muscle" => "Muscle",
        "bribe" => "Bribe",
        "attack" if action.starts_with("attack:ambush") => "Ambush",
        _ => return None,
    })
}

/// The families `action`, played by `owner`, would play in `turn` at `view`, by the rules' own
/// names. An error where the action is none this file knows: the table cannot then be closed.
///
/// What depends on the committed result (a roll, the pieces that moved) is read afterwards
/// by `outcome`.
fn families(
    turn: &Turn,
    view: &Observation,
    owner: Faction,
    action: &str,
) -> Result<Vec<String>, String> {
    let words: Vec<&str> = action.split(':').collect();
    // The giver authorizes; the faction that asked receives.
    let by = match words[0] {
        "authorize" => turn.opener.unwrap_or(turn.actor),
        _ => owner,
    };
    let named = |part: &str| Ok(vec![turn.part(by, part)]);
    if NAVIGATION.contains(&action) || NAVIGATION_WITH.iter().any(|p| action.starts_with(p)) {
        return Ok(vec![]);
    }
    if let Some(activity) = activity_of(action) {
        let words = match words[0] {
            "directorio" => words[1..].to_vec(),
            _ => words,
        };
        let with = format!("{} with {activity}", turn.name);
        let base = || Ok(vec![with.clone()]);
        let part = |part: &str| Ok(vec![with.clone(), format!("{with}: {part}")]);
        return match *words.as_slice() {
            // Opening it, and what is still being selected.
            [_] | ["profit" | "muscle" | "bribe", "commit" | "clear"] => base(),
            ["kidnap", "ransom", ..] => part("takes Cash"),
            ["kidnap", _, _] => base(),
            ["kidnap", "roll"] => match view.kidnap_stakes.as_ref().unwrap().target {
                Government => part("takes Resources from Government"),
                Syndicate => part("takes Resources from Syndicate"),
                _ => Err("Invalid Kidnap target".into()),
            },
            // Where the Cash of a removed piece goes (R 4.5.2).
            ["infiltrate" | "bribe" | "air-strike", "cash" | "take", ..] => Ok(vec![]),
            ["infiltrate", _, "replace", ..] => part("replaces a cube"),
            ["infiltrate", _, "remove", ..] => part("removes a cube"),
            ["attack", "ambush", ..] | ["subvert", _] | ["transport", "move", ..] => base(),
            ["air-strike", "strike", _, _, "guerrilla", ..] => part("removes a Guerrilla"),
            ["air-strike", "strike", _, _, "base"] => part("removes a Base"),
            ["air-strike", "strike", _, _, "casino"] => part("closes a Casino"),
            ["reprisal", "here", _] => part("finds no Guerrilla"),
            ["reprisal", "move", ..] => part("relocates a Guerrilla"),
            ["assassinate", "cancel" | "space" | "cash" | "take", ..] => Ok(vec![]),
            ["assassinate", "target", ..] => base(),
            ["profit", "place", _, "government", "troops", ..] => part("under Troops"),
            ["profit", "place", _, "government", "police", ..] => part("under Police"),
            ["profit", "place", _, "26july", ..] => part("under a 26July Guerrilla"),
            ["profit", "place", _, "directorio", ..] => part("under a Directorio Guerrilla"),
            ["profit", "place", _, "syndicate", ..] => part("under a Syndicate Guerrilla"),
            ["profit", "close", _, "casino", _] => part("closes a Casino"),
            ["profit", "close", ..] => part("removes Syndicate Cash"),
            ["bribe", "remove", _, "troops" | "police", ..] => part("removes cubes"),
            ["bribe", "remove", _, "26july-base"] => part("removes a Base"),
            ["bribe", "remove", ..] => part("removes a Guerrilla"),
            ["bribe", "flip", ..] => part("flips a Guerrilla"),
            _ => Err(format!("{action} is no {activity} this table names")),
        };
    }
    match *words.as_slice() {
        ["ask", _, _] => Ok(vec![]),
        ["give", _, "0"] | ["authorize", "0"] => Ok(vec![]),
        ["give", _, _] => named("gives Resources"),
        ["authorize", _] => named("receives Resources"),
        ["remove", _, _, _, "holder", ..] => named("returns a Guerrilla that holds Cash"),
        ["remove", _, group, _] => named(match group {
            "troops" => "returns its Troops",
            "police" => "returns its Police",
            "base" => "returns its Base",
            "open-casino" => "returns an open Casino",
            "closed-casino" => "returns a closed Casino",
            _ => "returns its Guerrillas",
        }),
        ["close-casino", ..] => named("closes its own Casino"),
        ["cash-transfer", _, from, _, _, "to", to, ..] => {
            let faction = |slug| Faction::ALL.into_iter().find(|f| f.slug() == slug).unwrap();
            let (from, to) = (faction(from), faction(to));
            named(&if from == M26 || to == M26 {
                "26July holds Cash".to_owned()
            } else if from == to {
                format!("{} moves its Cash between cubes", from.name())
            } else {
                format!("{} gives its Cash to {}", from.name(), to.name())
            })
        }
        // The Event.
        ["resolve-shaded"] => Ok(vec![]),
        ["rally", "beneficiary", "26july"] => Ok(vec![]),
        ["rally", "beneficiary", "directorio"] => {
            named("Directorio has no Base and Rallies nowhere")
        }
        ["rally", _, "place", "0"] => named("changes nothing at a Base"),
        ["rally", _, "place", _] => named("recruits at a Base"),
        ["rally", "exchange", ..] => Ok(vec![]),
        ["rally", _, "base", ..] => named("replaces 2 Guerrillas with a Base"),
        ["rally", _, "flip"] => named("flips its Guerrillas Underground"),
        // Rally.
        ["paid-rally", "finish"] | ["paid-rally", "exchange", ..] => Ok(vec![]),
        ["paid-rally", _, "place" | "flip", "0"] => named("pays and changes nothing"),
        ["paid-rally", _, "flip", _] => named("flips its Guerrillas Underground"),
        ["paid-rally", _, "base", ..] => named("replaces 2 Guerrillas with a Base"),
        ["paid-rally", id, "place", n] => {
            let at_base = pieces(space(view, id), turn.actor, Kind::Base, None) > 0;
            named(if at_base && n != "1" {
                "recruits at a Base"
            } else {
                "places 1 Guerrilla"
            })
        }
        // March: its planned groups move together (R 3.3.2).
        ["march", "finish" | "resolve-plan"] => {
            let to: BTreeSet<&str> = turn.groups.iter().map(|(_, to)| to.as_str()).collect();
            let mut found = vec![];
            for destination in &to {
                let origins = turn.groups.iter().filter(|(_, to)| to == destination);
                let origins: BTreeSet<&str> = origins.map(|(from, _)| from.as_str()).collect();
                if origins.len() > 1 {
                    found.push(turn.part(by, "from two origins into one destination"));
                }
                found.push(turn.part(
                    by,
                    if is_ec(destination) {
                        "into an Economic Center"
                    } else {
                        "into a City or Province"
                    },
                ));
            }
            if to.len() > 1 {
                found.push(turn.part(by, "into two destinations"));
            }
            Ok(found)
        }
        // Attack: what it removes. Its roll is an outcome.
        ["attack", "cash" | "take", ..] => Ok(vec![]),
        ["attack", "remove", _, piece, ..] => match piece {
            "troops" => named("removes Troops"),
            "police" => named("removes Police"),
            "active" | "underground" => named("removes a Guerrilla"),
            "base" => named("removes a Base"),
            "open-casino" => named("closes a Casino"),
            _ => Err(format!("{action} takes no piece this table names")),
        },
        ["attack", "remove-no-more"] => {
            let attack = view.attack.as_ref().and_then(|attack| attack.open_space());
            let attacked = attack.expect("a success ends in an open space");
            let removed = &attacked.result.as_ref().unwrap().removed;
            // Its faction has a Guerrilla or cube, which nothing protects.
            let there = space(view, &attacked.space);
            let more = |first: &Group| {
                let loose = [Kind::Guerrilla, Kind::Troops, Kind::Police];
                let mut pieces = there.pieces.iter();
                pieces.any(|g| g.faction == first.faction && loose.contains(&g.kind))
            };
            match removed.last() {
                None => named("stops before the first piece"),
                Some(first) if more(first) => named("stops at one piece of several"),
                Some(_) => Ok(vec![]),
            }
        }
        ["attack", id] if ATTACK_STEPS.contains(&id) => Ok(vec![]),
        ["attack", _] if turn.paid > 0 => named("in two spaces"),
        ["attack", _] => Ok(vec![]),
        // Terror.
        ["terror", "finish"] | ["terror", _, "none"] => Ok(vec![]),
        ["terror", id, ..] => named(match space(view, id).terrain {
            Terrain::City => "in a City",
            Terrain::EconomicCenter => "in an Economic Center",
            _ => "in a Province",
        }),
        // Train.
        ["train", "finish"] | ["train", "place", "confirm"] => Ok(vec![]),
        ["train", "select", id] => {
            let there = space(view, id);
            named(if there.terrain == Terrain::City {
                "in a City"
            } else if pieces(there, Government, Kind::Base, None) > 0 {
                "in a Province with a Government Base"
            } else {
                "in a Province without a Government Base"
            })
        }
        ["train", "base", "mix", ..] => named("replaces 2 cubes with a Base"),
        ["train", "base", "cash", ..] | ["train", "base", "commit"] => Ok(vec![]),
        // R 6.3.2: each 4 Resources remove a Terror marker or, with none left, shift the space.
        ["train", "civic", "space", id] => named(if space(view, id).terror > 0 {
            "Civic Action removes a Terror marker"
        } else {
            "Civic Action shifts toward Active Support"
        }),
        ["train", "civic", "step"] => Ok(vec![]),
        // Garrison and Sweep: what moved is an outcome.
        ["garrison", "commit-moves" | "finish"] => Ok(vec![]),
        ["garrison", "activate", _, "none"] => Ok(vec![]),
        ["garrison", "activate", ..] => named("Activates in an Economic Center"),
        ["garrison", "assault", _, "none"] => Ok(vec![]),
        ["garrison", "assault", "cash" | "seize", ..] => Ok(vec![]),
        ["garrison", "assault", ..] => named("Assaults in an Economic Center"),
        ["sweep", "commit" | "finish"] => Ok(vec![]),
        ["sweep", "activate", _, "none"] => Ok(vec![]),
        ["sweep", "activate", id, ..] => named(if space(view, id).terrain == Terrain::Forest {
            "Activates in a Forest"
        } else {
            "Activates in a City or open Province"
        }),
        // Assault: what it removes is an outcome.
        ["end-assault"] => Ok(vec![]),
        ["assault", "cash" | "seize", ..] => Ok(vec![]),
        ["assault", _, "none"] => named("removes nothing"),
        ["assault", _, targets, ..] if targets.contains('+') => {
            named("targets two factions in one space")
        }
        ["assault", _, "26july" | "directorio" | "syndicate", ..] => Ok(vec![]),
        // Construct.
        ["end-construct"] | ["construct", _, "none"] => Ok(vec![]),
        ["construct", _, "place"] => named("places a closed Casino"),
        ["construct", _, "open"] => named("opens a closed Casino"),
        _ => Err(format!("{action} is no choice this table names")),
    }
}

/// The families that `action` played by its committed result, `before` and `after` it.
fn outcome(turn: &Turn, before: &Observation, action: &str, after: &Observation) -> Vec<String> {
    let words: Vec<&str> = action.split(':').collect();
    let fell = |faction, kind, state| {
        on_map(before, faction, kind, state) > on_map(after, faction, kind, state)
    };
    let mut found: Vec<&str> = vec![];
    match *words.as_slice() {
        // R 3.3.3: a roll of at most its Guerrillas there succeeds, and a 1 places another,
        // after the pieces that a success removes.
        ["attack", "roll" | "remove" | "remove-no-more" | "place", ..] => {
            let own = |view| on_map(view, turn.actor, Kind::Guerrilla, None);
            if words[1] == "roll" {
                let attack = after.attack.as_ref().unwrap();
                let attacked = attack.spaces().last().unwrap();
                let attackers = space(before, &attacked.space);
                let attackers = pieces(attackers, turn.actor, Kind::Guerrilla, None);
                let face = attacked.result.as_ref().unwrap().face.unwrap();
                found.push(if u32::from(face) <= attackers {
                    "succeeds on its roll"
                } else {
                    "fails its roll"
                });
            }
            if turn.activity.is_none() && own(after) > own(before) {
                found.push("captures goods on a 1");
            }
        }
        ["march", "finish" | "resolve-plan"] => {
            let active = |view| on_map(view, turn.actor, Kind::Guerrilla, Some(State::Active));
            if active(after) > active(before) {
                found.push("Activates a group on entry");
            }
        }
        ["train", "place", "confirm"] => {
            for (kind, part) in [
                (Kind::Troops, "places Troops"),
                (Kind::Police, "places Police"),
            ] {
                if on_map(after, Government, kind, None) > on_map(before, Government, kind, None) {
                    found.push(part);
                }
            }
        }
        // R 6.3.2: every 4 Resources remove a Terror marker or shift the space.
        ["train", "civic", "step"] | ["train", "civic", "space", _] => {
            let terror =
                |view: &Observation| view.spaces.iter().map(|s| u32::from(s.terror)).sum::<u32>();
            found.push(if terror(after) < terror(before) {
                "Civic Action removes a Terror marker"
            } else {
                "Civic Action shifts toward Active Support"
            });
        }
        ["garrison", "commit-moves"] | ["sweep", "commit"] => {
            let cubes = |space: &Space| {
                pieces(space, Government, Kind::Troops, None)
                    + pieces(space, Government, Kind::Police, None)
            };
            let changed = |more: bool| -> Vec<&Space> {
                let both = before.spaces.iter().zip(&after.spaces);
                both.filter(|(b, a)| {
                    if more {
                        cubes(a) > cubes(b)
                    } else {
                        cubes(a) < cubes(b)
                    }
                })
                .map(|(_, a)| a)
                .collect()
            };
            let (into, from) = (changed(true), changed(false));
            if from.len() > 1 && into.len() == 1 {
                found.push("from two origins into one destination");
            }
            if words[0] == "garrison" {
                if into.iter().any(|s| is_ec(&s.id)) {
                    found.push("moves cubes to an Economic Center");
                }
                if into.iter().any(|s| s.terrain == Terrain::City) {
                    found.push("moves cubes to a City");
                }
                if into.is_empty() {
                    found.push("moves no cube");
                }
                if into.len() > 1 {
                    found.push("into two destinations");
                }
            } else {
                found.push(if into.is_empty() {
                    "moves no Troops"
                } else {
                    "moves Troops in"
                });
                if before
                    .sweep
                    .as_ref()
                    .is_some_and(|s| s.destinations.len() > 1)
                {
                    found.push("in two destinations");
                }
            }
        }
        ["assault", ..] => {
            for (faction, kind, state, part) in [
                (M26, Kind::Guerrilla, None, "removes a 26July Guerrilla"),
                (M26, Kind::Base, None, "removes a 26July Base"),
                (
                    Directorio,
                    Kind::Guerrilla,
                    None,
                    "removes a Directorio Guerrilla",
                ),
                (
                    Syndicate,
                    Kind::Casino,
                    Some(State::Open),
                    "closes a Casino",
                ),
            ] {
                if fell(faction, kind, state) {
                    found.push(part);
                }
            }
        }
        ["profit", "commit"] => {
            return match before.cash_available.saturating_sub(after.cash_available) {
                0 => vec![],
                n => vec![format!("{} with Profit: places {n} Cash", turn.name)],
            };
        }
        ["muscle", "commit"] => {
            let mut found = vec![];
            for (b, a) in before.spaces.iter().zip(&after.spaces) {
                let more =
                    |kind| pieces(a, Government, kind, None) > pieces(b, Government, kind, None);
                let part = if more(Kind::Police) {
                    "moves Police to a City"
                } else if !more(Kind::Troops) {
                    continue;
                } else if is_ec(&a.id) {
                    "moves Troops to an Economic Center"
                } else {
                    "moves Troops to a Province"
                };
                found.push(format!("{} with Muscle: {part}", turn.name));
            }
            return found;
        }
        ["bribe", "commit"] => {
            let removed = |r: bool| turn.bribed.iter().any(|(removes, _)| *removes == r);
            return if removed(true) && removed(false) {
                vec![format!(
                    "{} with Bribe: removes one Guerrilla and flips another",
                    turn.name
                )]
            } else {
                vec![]
            };
        }
        _ => {}
    }
    let named = found.into_iter().map(|part| turn.part(turn.actor, part));
    named.collect()
}

/// The actions that pay for a space, or for Garrison's and Sweep's whole Operation.
fn pays_for_a_space(turn: &Turn, action: &str) -> bool {
    match *action.split(':').collect::<Vec<_>>().as_slice() {
        ["paid-rally", "exchange", "commit"] | ["construct", _, _] => true,
        ["paid-rally", _, "place" | "flip" | "base", ..] => true,
        ["assault", space, _, ..] if !matches!(space, "cash" | "seize") => true,
        ["terror", id, ..] => id != "finish",
        ["attack", id] => id != "ambush" && !ATTACK_STEPS.contains(&id),
        ["garrison", "commit-moves"] | ["sweep", "commit"] => true,
        ["march", "finish" | "resolve-plan"] => !turn.groups.is_empty(),
        _ => false,
    }
}

/// Whether `action` Trains in a space: when its cubes are placed, or at once where it places none
/// (R 3.2.1).
fn trains(turn: &Turn, before: &Observation, action: &str) -> bool {
    let select = action.strip_prefix("train:select:");
    action == "train:place:confirm" || select.is_some_and(|id| !train_waits(turn, before, id))
}

/// The actions that commit a Special Activity, not the ones that open or select it.
fn commits_activity(action: &str) -> bool {
    let action = action.strip_prefix("directorio:").unwrap_or(action);
    match *action.split(':').collect::<Vec<_>>().as_slice() {
        ["profit" | "muscle" | "bribe", "commit"] | ["kidnap", "roll" | "ransom", ..] => true,
        ["infiltrate", "cash" | "take", ..] => false,
        ["attack", "ambush", ..] => true,
        ["infiltrate", _, _, ..] | ["transport", "move", ..] | ["air-strike", "strike", ..] => true,
        ["reprisal", "here" | "move", ..] | ["assassinate", "target", ..] => true,
        ["subvert", id] => id != "cancel",
        _ => false,
    }
}

/// What this build plays of a card and what it leaves to a later stage of #785.
pub(super) struct Built {
    /// The texts of the card's Event that it plays, as `menu` names them.
    pub(super) events: &'static [&'static str],
}

/// A card read into cells as it is played, with everything found wrong on the way.
pub(super) struct Reader {
    /// The factions that act on the card, in the order it prints (R 2.3.2).
    order: Vec<Faction>,
    built: Built,
    /// The record of the card as the decisions alone give it.
    pub(super) record: Vec<(Faction, String, Option<&'static str>)>,
    pub(super) turn: Option<Turn>,
    /// The Operation that a faction's Launder interrupts. `turn` is then its free one, or none
    /// while that is being chosen.
    pub(super) interrupted: Option<Turn>,
    pub(super) role: Role,
    /// The faction asked for Resources, while its answer is owed (R 1.5.1).
    asked: Option<Faction>,
    /// The faction asked for Cash to launder, while its answer is owed (R 2.3.6).
    cash_asked: Option<Faction>,
    offered: BTreeSet<Cell>,
    pub(super) played: BTreeSet<Cell>,
    waits: BTreeSet<Wait>,
    /// How often each selection was compared with the rules (`card_17_legal`).
    compared: BTreeMap<String, usize>,
    pub(super) wrong: Vec<(Rule, String)>,
}

/// What each test asserts of every play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Rule {
    /// An action the table does not name.
    Named,
    /// What `card_17_legal` compares agrees with the rules, or with the local policy it cites.
    Legal,
    /// The record is what the decisions executed (R 2.3.4).
    Recorded,
    /// Before settlement there is a choice, and no refusal blames the build.
    Playable,
    /// Pieces, Cash, Resources, stacking (R 1.4.1–2, 1.8, 4.5.2).
    Conserved,
    /// Eligibility and card 18's opening (R 2.3.7–8).
    Advanced,
    /// Only an executing faction opens a Resource transfer or a removal and carries it on, and
    /// the faction it asks answers.
    Transfers,
}

/// The game's own names for the choices a faction makes from its menu, by the Operation or
/// text they execute. The rules' name depends on the role, so a Limited name in a role that
/// takes whole Operations stays Limited and is found out.
pub(super) fn menu(role: Role, action: &str) -> Result<String, String> {
    let word = action.rsplit(':').next().unwrap();
    let operation = match (action, word) {
        (_, "pass") => return Ok("Pass".into()),
        (_, "unshaded") => return Ok("Event, unshaded".into()),
        (_, "shaded") => return Ok("Event, shaded".into()),
        (_, "event") => return Ok("Event".into()),
        ("directorio:limited-operation" | "syndicate:limited-rally", _) => {
            return Ok("Limited Rally".into());
        }
        ("syndicate:limited-operation", _) => return Ok("Limited Construct".into()),
        (_, "rally") => "Rally",
        (_, "march") => "March",
        (_, "attack") => "Attack",
        (_, "terror") => "Terror",
        (_, "train") => "Train",
        (_, "garrison") => "Garrison",
        (_, "sweep") => "Sweep",
        (_, "assault") => "Assault",
        (_, "construct") => "Construct",
        _ => return Err(format!("{action} is no action this table names")),
    };
    Ok(if LIMITED.contains(&role) {
        format!("Limited {operation}")
    } else {
        operation.into()
    })
}

impl Reader {
    /// At the opening of a card on which `order` acts.
    pub(super) fn new(order: Vec<Faction>, built: Built) -> Self {
        Self {
            order,
            built,
            record: vec![],
            turn: None,
            interrupted: None,
            role: First,
            asked: None,
            cash_asked: None,
            offered: BTreeSet::new(),
            played: BTreeSet::new(),
            waits: BTreeSet::new(),
            compared: BTreeMap::new(),
            wrong: vec![],
        }
    }
    /// Who decides once the faction that now decides has acted, by the order the card prints.
    pub(super) fn following(&self) -> Option<Faction> {
        self.order.get(self.record.len() + 1).copied()
    }
    /// How card 17 ended, by what the 1st and 2nd Eligible executed.
    fn ending(&self) -> Ending {
        let acts = self.record.iter().filter(|(_, name, _)| name != "Pass");
        acts.map(|(faction, name, activity)| {
            let took = match activity {
                Some(_) => "Operation with a Special Activity",
                None if name.starts_with("Event") => name,
                None if name.starts_with("Limited") => "Limited Operation",
                None => "Operation",
            };
            (faction.name(), took.to_owned())
        })
        .collect()
    }

    /// The table's cells that `choice` plays at `view`.
    fn cells(&self, view: &Observation, choice: &Choice) -> Result<Vec<Cell>, String> {
        let action = choice.action();
        let (faction, names) = match &self.turn {
            None if action.starts_with("cash-transfer:") => return Ok(vec![]),
            None if self.interrupted.is_some() => return Ok(vec![]),
            None => (choice.owner, vec![menu(self.role, action)?]),
            Some(turn) => (turn.actor, families(turn, view, choice.owner, action)?),
        };
        let cells = names
            .into_iter()
            .map(|name| (faction.name(), self.role, name));
        Ok(cells.collect())
    }

    fn fault(&mut self, rule: Rule, what: String) {
        self.wrong.push((rule, what));
    }

    /// Reads the choices offered at `view`, before one is made.
    pub(super) fn offers(&mut self, view: &Observation) {
        let supported: Vec<_> = view.choices.iter().filter(|c| c.supported).collect();
        if supported.is_empty() {
            self.fault(Rule::Playable, format!("no choice: {}", view.operation));
        }
        let reasons = view.space_reasons.iter().map(|r| &r.reason);
        let menu_open = self.turn.is_none();
        let events = self.built.events;
        let built = view.choices.iter().filter(|c| {
            !(menu_open
                && menu(First, c.action()).is_ok_and(|name| {
                    name.starts_with("Event") && !events.contains(&name.as_str())
                }))
        });
        for (what, text) in built
            .map(|c| (c.action(), &c.explanation))
            .chain(reasons.map(|r| ("a space", r)))
        {
            let text = text.to_lowercase();
            for blame in [
                "this build offers",
                "this build does not",
                "this build cannot",
                "inspection only",
                "not built yet",
                "not supported",
            ] {
                if text.contains(blame) {
                    self.fault(
                        Rule::Playable,
                        format!("the refusal of {what} blames the build: {text}"),
                    );
                }
            }
        }
        let compared = self.compared(view);
        self.compares(compared);
        for choice in &supported {
            let action = choice.action();
            self.checks_transfer(choice.owner, action);
            self.waits_for(choice.owner, action);
            match self.cells(view, choice) {
                Ok(cells) => self.offered.extend(cells),
                Err(why) => self.fault(Rule::Named, why),
            }
        }
    }

    /// What `view` offers beside what the rules allow: the menu, or the choices of this turn.
    fn compared(&self, view: &Observation) -> Vec<Compared> {
        match &self.turn {
            Some(turn) => compare(turn, view),
            None if self.interrupted.is_some() => {
                let turn = self.interrupted.as_ref().unwrap();
                vec![launder_menu(turn, self.cash_asked, view)]
            }
            None => {
                let next = self.order[self.record.len()];
                let limited = LIMITED.contains(&self.role);
                // Cash moves at any time (R 4.5.2), so also between two actions.
                let acts = |c: &&Choice| !c.action().starts_with("cash-transfer:");
                let supported = view.choices.iter().filter(|c| c.supported);
                let choices = supported.filter(acts).map(|choice| {
                    let named = menu(self.role, choice.action());
                    format!("{}: {}", choice.owner.name(), named.unwrap_or_default())
                });
                vec![Compared {
                    what: format!("{} {:?}: the menu", next.name(), self.role),
                    offered: choices.collect(),
                    legal: legal_menu(next, limited, view)
                        .into_iter()
                        .chain(
                            EVENT
                                .contains(&self.role)
                                .then_some(self.built.events)
                                .into_iter()
                                .flatten()
                                .map(|&text| text.to_owned()),
                        )
                        .map(|name| format!("{}: {name}", next.name()))
                        .collect(),
                }]
            }
        }
    }

    /// Counts each comparison and keeps those that differ.
    fn compares(&mut self, compared: Vec<Compared>) {
        for compared in compared {
            *self.compared.entry(compared.what.clone()).or_default() += 1;
            if compared.offered != compared.legal {
                let Compared {
                    what,
                    offered,
                    legal,
                } = compared;
                let extra: Vec<_> = offered.difference(&legal).collect();
                let missing: Vec<_> = legal.difference(&offered).collect();
                self.wrong.push((
                    Rule::Legal,
                    format!("{what}: has {extra:?} against the rules and lacks {missing:?}"),
                ));
            }
        }
    }

    /// What a match saved at `choice` waits for (`WAITS`).
    fn waits_for(&mut self, owner: Faction, action: &str) {
        let kind = match (&self.turn, action.split(':').next().unwrap()) {
            (None, _) if self.record.is_empty() || self.interrupted.is_some() => return,
            (None, _) => "a handoff",
            (_, "authorize") => "a transfer reply",
            (_, "transfer" | "remove" | "executor" | "give" | "ask") => return,
            _ if matches!(action, "attack:roll" | "kidnap:roll") => "a roll",
            _ if commits_activity(action) => "a Special Activity decision",
            (Some(turn), _)
                if pays_for_a_space(turn, action) || action.starts_with("train:select:") =>
            {
                "a payment"
            }
            _ if NAVIGATION_WITH.iter().any(|with| action.starts_with(with)) => "a target choice",
            _ if action.starts_with("attack:remove:") => "a target choice",
            _ => return,
        };
        self.waits.insert((owner.name(), kind));
    }

    /// R 1.4.1, and R 1.5.1 and 1.8 as local policy narrows them ("Who opens a Resource
    /// transfer", `docs/local-rule-policies.md`): one of `Turn::executing` removes its pieces,
    /// gives or asks, and only the faction it asked answers.
    fn checks_transfer(&mut self, owner: Faction, action: &str) {
        let words: Vec<_> = action.split(':').collect();
        let turn = self.turn.as_ref();
        let expected = match words[0] {
            "transfer" | "executor" => turn.and_then(|turn| turn.opens(action)),
            "remove" if words.len() == 1 => turn.and_then(|turn| turn.opens(action)),
            "give" | "ask" | "remove" | "close-casino" | "done-removal" => {
                turn.and_then(|turn| turn.opener)
            }
            "authorize" | "decline" | "wait" | "reopen" => self.asked,
            _ => return,
        };
        if expected != Some(owner) {
            self.fault(
                Rule::Transfers,
                format!("{owner:?} is offered {action}, not {expected:?}"),
            );
        }
        if let ["give" | "ask", other, _] = *words
            && Some(by_index(other)) == expected
        {
            self.fault(
                Rule::Transfers,
                format!("{expected:?} is offered {action} with itself"),
            );
        }
    }

    /// Resources given at once, or authorized on request, move from giver to receiver in the
    /// named amount and change nothing else.
    fn moves_resources(&mut self, before: &Observation, action: &str, after: &Observation) {
        let executing = self.turn.as_ref().and_then(|turn| turn.opener);
        let words: Vec<_> = action.split(':').collect();
        let (giver, receiver, amount) = match *words {
            ["give", other, amount] => (executing, Some(by_index(other)), amount),
            ["authorize", amount] => (self.asked, executing, amount),
            _ => return,
        };
        let amount: i16 = amount.parse().unwrap();
        // A wrong giver may not have the amount: that is a difference to report, not a panic.
        let mut worked = before.resources.map(i16::from);
        worked[giver.unwrap().index()] -= amount;
        worked[receiver.unwrap().index()] += amount;
        if after.resources.map(i16::from) != worked {
            self.fault(
                Rule::Transfers,
                format!("{action} leaves {:?}, not {worked:?}", after.resources),
            );
        }
    }

    /// Reads the decision `action`, made at `before` with the result `after`.
    pub(super) fn decides(&mut self, before: &Observation, action: &str, after: &Observation) {
        // Where its Operation stands: what it has paid for, resolved and changed.
        let stands = |reader: &Self, view: &Observation| {
            let turn = reader.interrupted.as_ref().or(reader.turn.as_ref())?;
            let board = view.spaces.iter().map(|s| (s.pieces.clone(), s.support));
            let board: Vec<_> = board.collect();
            Some((turn.paid, turn.ahead.clone(), view.resources, board))
        };
        let was = stands(self, before);
        self.follows(before, action, after);
        // Giving up its own pieces is no step of an Operation (R 1.4.1).
        let gives_up = ["remove:", "close-casino:"];
        let gives_up = gives_up.iter().any(|by| action.starts_with(by));
        // An Attack that misses is resolved, as is an Activation of nothing. Neither changes the map.
        let resolves = ["attack:roll", "sweep:activate:", "garrison:activate:"];
        let resolves = resolves.iter().any(|by| action.starts_with(by));
        let goes_on = resolves || was != stands(self, after);
        if !gives_up
            && goes_on
            && let Some(turn) = self.interrupted.as_mut().or(self.turn.as_mut())
        {
            turn.asked_for_cash.clear();
        }
    }

    fn follows(&mut self, before: &Observation, action: &str, after: &Observation) {
        let actor = before
            .choices
            .iter()
            .find(|c| c.action() == action)
            .unwrap()
            .owner;
        self.moves_resources(before, action, after);
        self.compares(follows(self.turn.as_ref(), before, action, after));
        match action.split(':').collect::<Vec<_>>().as_slice() {
            ["ask", index, _] => self.asked = Some(by_index(index)),
            ["authorize", _] | ["decline"] | ["back-to-choice"] | ["paid-rally", "withdraw"] => {
                self.asked = None;
            }
            _ => {}
        }
        if self.launders(before, action, after) {
            return;
        }
        let role = self.role;
        let Some(turn) = &mut self.turn else {
            if action.starts_with("cash-transfer:") {
                return;
            }
            match menu(role, action) {
                Ok(name) => {
                    let mut turn = Turn::new(actor, role, name.clone());
                    if name.starts_with("Event") || name == "Pass" {
                        turn.cells.push(name);
                    }
                    self.turn = Some(turn);
                }
                Err(why) => self.fault(Rule::Named, why),
            }
            self.records(before, after);
            return;
        };
        if turn.opens(action).is_some() {
            turn.opener = Some(actor);
            turn.side = Some(if action.ends_with("remove") {
                Side::Removal
            } else {
                Side::Transfer
            });
        }
        // Done closes a removal; a gift, an answer or a withdrawal closes a transfer.
        let word = action.split(':').next().unwrap();
        if ["done-removal", "back", "give", "authorize", "decline"].contains(&word) {
            turn.side = None;
        }
        if action == "back-to-choice" {
            if turn.paid > 0 || turn.activity.is_some() {
                self.fault(Rule::Recorded, "went back after an effect".into());
            }
            self.turn = None;
            return;
        }
        // An opened or selected Special Activity counts when it is committed.
        let selects = activity_of(action).is_some() && !commits_activity(action);
        let mut named = match families(turn, before, actor, action) {
            Ok(named) => named,
            Err(why) => {
                self.fault(Rule::Named, why);
                return;
            }
        };
        match *action.split(':').collect::<Vec<_>>().as_slice() {
            ["kidnap", "roll" | "ransom", ..] => {
                turn.from = before.kidnap_stakes.as_ref().unwrap().space.clone()
            }
            ["march", "origin", id] => turn.origin = id.into(),
            ["march", "destination", id] => turn.destination = id.into(),
            ["march", "group", ..] => {
                let origin = std::mem::take(&mut turn.origin);
                let destination = std::mem::take(&mut turn.destination);
                turn.groups.push((origin, destination));
            }
            ["march", "cancel-selection"] => {
                turn.origin.clear();
                turn.destination.clear();
            }
            ["transport", "origin", id]
            | ["reprisal", "space", id]
            | ["directorio", "assassinate", "space", id] => turn.from = id.into(),
            ["march", "undo", n] => {
                turn.groups.remove(n.parse().unwrap());
            }
            // R 3.3.2: a removal or Casino management releases the plan (`card_17_march`, #798).
            ["remove" | "close-casino", _, _, ..] => {
                turn.groups.clear();
                turn.origin.clear();
                turn.destination.clear();
            }
            ["rally", "beneficiary", "26july"] => turn.free_rally = Some((M26, 0)),
            // Without a Base it Rallies nowhere, and the Event is over (card 17).
            ["rally", "beneficiary", _] => {
                if on_map(before, Directorio, Kind::Base, None) > 0 {
                    turn.free_rally = Some((Directorio, 0));
                }
            }
            // An exchange that returns Cash holders ends with its commit.
            ["rally", _, "base", _, "holders", ..]
            | ["rally", "exchange", "cash" | "rechoose" | "cancel", ..] => {}
            ["rally", _, _, ..] => {
                let (by, spaces) = turn.free_rally.as_mut().expect("a faction Rallies");
                *spaces += 1;
                if *spaces == 2 {
                    let by = *by;
                    named.push(turn.part(by, "Rallies in two Base spaces"));
                }
            }
            ["bribe", "remove", _, group, ..] => turn.bribed.push((true, group.into())),
            // The words after the group say how much Cash the Guerrilla holds, which a transfer can
            // change.
            ["bribe", "flip", _, group, ..] => turn.bribed.push((false, group.into())),
            ["bribe", "drop", how, group, ..] => {
                let dropped = (how == "remove", group.into());
                let at = turn.bribed.iter().position(|b| *b == dropped).unwrap();
                turn.bribed.remove(at);
            }
            ["bribe", "clear" | "leave"] => turn.bribed.clear(),
            ["bribe", "commit"]
                if turn
                    .bribed
                    .iter()
                    .any(|(_, group)| group.starts_with("syndicate-")) =>
            {
                turn.groups.clear();
                turn.origin.clear();
                turn.destination.clear();
            }
            ["profit", "commit"] => {
                if let Some(profit) = &before.profit {
                    let touched: BTreeSet<&str> = profit
                        .placements
                        .iter()
                        .filter(|p| p.faction == Syndicate && p.kind == Kind::Guerrilla)
                        .map(|p| p.space.as_str())
                        .chain(
                            profit
                                .closings
                                .iter()
                                .filter(|item| matches!(item.target, CloseTarget::Cash { .. }))
                                .map(|item| item.space.as_str()),
                        )
                        .collect();
                    if !touched.is_empty() {
                        turn.groups.retain(|(o, _)| !touched.contains(o.as_str()));
                        if touched.contains(turn.origin.as_str()) && !turn.destination.is_empty() {
                            turn.origin.clear();
                            turn.destination.clear();
                        }
                    }
                }
            }
            [
                "cash-transfer",
                space,
                from,
                from_piece,
                _,
                "to",
                to,
                to_piece,
                ..,
            ] => {
                let actor = match turn.actor {
                    Government => "government",
                    M26 => "26july",
                    Directorio => "directorio",
                    Syndicate => "syndicate",
                };
                let is_guerrilla = |f, p| f == actor && matches!(p, "underground" | "active");
                if is_guerrilla(from, from_piece) || is_guerrilla(to, to_piece) {
                    turn.groups.retain(|(o, _)| o != space);
                    if turn.origin == space && !turn.destination.is_empty() {
                        turn.origin.clear();
                        turn.destination.clear();
                    }
                }
            }
            _ => {}
        }
        match *action.split(':').collect::<Vec<_>>().as_slice() {
            ["paid-rally" | "rally", "exchange", "cancel"] => {
                turn.selected.remove(&turn.placing);
                turn.unpaid.clear();
            }
            ["paid-rally" | "rally", "exchange", ..] | ["assault", "cash" | "seize", ..] => {}
            ["paid-rally" | "rally" | "assault" | "construct", id, _, ..]
            | ["attack", id]
            | ["terror", id, ..]
            | ["train", "select", id] => {
                turn.selected.insert(id.to_owned());
                turn.placing = id.to_owned();
            }
            ["train", "place", "cancel"] => {
                turn.selected.remove(&turn.placing);
            }
            // Cubes that hold Cash ask first where it goes, and may still be put back.
            ["train", "base", ..] => {
                let bases = |view| on_map(view, Government, Kind::Base, None);
                turn.followed_up |= bases(after) > bases(before);
            }
            ["train", "civic", "space" | "step", ..] => turn.followed_up = true,
            _ => {}
        }
        if !selects {
            named.extend(outcome(turn, before, action, after));
        }
        if let Some(activity) = activity_of(action).filter(|_| commits_activity(action)) {
            let with = format!("{} with {activity}", turn.name);
            if turn.paid == 0 && !INSIDE_A_SPACE.contains(&activity) {
                named.push(format!("{with} {}", TIMES[0]));
            }
            if turn.activity.replace((activity, turn.paid)).is_some() {
                self.wrong.push((
                    Rule::Recorded,
                    format!("a second Special Activity: {action}"),
                ));
            }
        }
        let asks = action.starts_with("paid-rally:") && asks_for_cash(after);
        let resolves = pays_for_a_space(turn, action) || trains(turn, before, action);
        // What was paid for before a Launder is only resolved now.
        let ahead = (resolves && !asks)
            .then(|| turn.ahead.take())
            .flatten()
            .is_some();
        if ahead && turn.laundered {
            named.push(turn.part(actor, PAYS_AHEAD));
        }
        let pays = resolves && !asks && !ahead;
        if action.starts_with("train:select:") || (asks && action.contains(":base:")) {
            turn.unpaid = std::mem::take(&mut named);
        }
        if pays {
            named.append(&mut turn.unpaid);
        }
        if pays {
            if let Some((activity, at)) = turn.activity
                && at > 0
                && at == turn.paid
                && !INSIDE_A_SPACE.contains(&activity)
            {
                named.push(format!("{} with {activity} {}", turn.name, TIMES[1]));
            }
            if !turn.free {
                let coin = u32::from(before.alliance.coin_cost());
                let cost = match *action.split(':').collect::<Vec<_>>().as_slice() {
                    ["paid-rally", ..] | ["attack", _] => 1,
                    ["terror", id, ..] => u32::from(!is_ec(id)),
                    ["construct", ..] => 5,
                    ["march", "finish" | "resolve-plan"] => {
                        let to: BTreeSet<&String> = turn.groups.iter().map(|(_, to)| to).collect();
                        to.into_iter()
                            .filter(|to| !turn.entered.contains(*to) && !is_ec(to))
                            .count() as u32
                    }
                    ["sweep", "commit"] => {
                        let dests = before
                            .sweep
                            .as_ref()
                            .map_or(0, |sweep| sweep.destinations.len())
                            as u32;
                        coin * dests
                    }
                    ["train" | "garrison" | "assault", ..] => coin,
                    _ => 0,
                };
                turn.spent_resources += cost;
            }
            turn.paid += 1;
        }
        if matches!(action, "march:finish" | "march:resolve-plan") {
            let groups = std::mem::take(&mut turn.groups);
            turn.entered.extend(groups.into_iter().map(|(_, to)| to));
        }
        if let Some(interrupted) = &mut self.interrupted {
            interrupted.plans_again(before, after);
        }
        if selects {
            // Selected pieces are committed together: keep what they will play.
            named.retain(|name| name.contains(": "));
        }
        turn.cells.extend(named);
        if matches!(
            action,
            "profit:leave" | "profit:side:close" | "profit:side:place"
        ) {
            let start = format!("{} with Profit: ", turn.name);
            turn.cells.retain(|cell| !cell.starts_with(&start));
        }
        if action.starts_with("bribe:drop") || matches!(action, "bribe:clear" | "bribe:leave") {
            let start = format!("{} with Bribe: ", turn.name);
            turn.cells.retain(|cell| !cell.starts_with(&start));
            for (removes, group) in turn.bribed.clone() {
                let how = if removes { "remove" } else { "flip" };
                let again =
                    families(turn, before, actor, &format!("bribe:{how}:havana:{group}")).unwrap();
                turn.cells
                    .extend(again.into_iter().filter(|name| name.contains(": ")));
            }
        }
        if action.starts_with("profit:unselect") {
            // The panel drops one selection: what is left is read at the commit.
            let start = format!("{} with Profit: under", turn.name);
            turn.cells.retain(|cell| !cell.starts_with(&start));
        }
        self.records(before, after);
    }

    /// Follows any faction's Launder (R 2.3.6, 4.5.2): out of its Operation, through the choice of
    /// its marker and its free Operation, and back. Returns whether `action` is such a step.
    fn launders(&mut self, before: &Observation, action: &str, after: &Observation) -> bool {
        let free = self.turn.as_ref().filter(|turn| turn.free);
        let pay_ahead_space = action
            .strip_prefix("launder:assault:")
            .map(|id| (id, u32::from(before.alliance.coin_cost())))
            .or_else(|| action.strip_prefix("launder:rally:").map(|id| (id, 1)))
            .or_else(|| action.strip_prefix("launder:terror:").map(|id| (id, 1)))
            .or_else(|| action.strip_prefix("launder:construct:").map(|id| (id, 5)));
        let mut commits_march = false;
        if action == "launder" || pay_ahead_space.is_some() {
            let mut turn = self.turn.take().expect("an Operation is open");
            if let Some((space, price)) = pay_ahead_space {
                turn.paid += 1;
                turn.spent_resources += price;
                let unpaid = std::mem::take(&mut turn.unpaid);
                turn.cells.extend(unpaid);
                turn.ahead = Some(space.to_owned());
            } else if let Some(ahead) = unresolved(&turn, before) {
                let price = unresolved_price(&turn, before);
                turn.paid += 1;
                turn.spent_resources += price;
                if ahead == "March" {
                    let dests: Vec<String> = turn.groups.iter().map(|(_, to)| to.clone()).collect();
                    turn.entered.extend(dests);
                }
                let unpaid = std::mem::take(&mut turn.unpaid);
                turn.cells.extend(unpaid);
                turn.ahead = Some(ahead);
            }
            self.interrupted = Some(turn);
        } else if self.turn.is_none() && self.interrupted.is_some() {
            match action {
                "launder:back" => self.turn = self.interrupted.take(),
                "launder:decline" | "withdraw-request" => {
                    let answer = match action {
                        "launder:decline" => CASH_DECLINED,
                        _ => CASH_WITHDRAWN,
                    };
                    self.cash_asked = None;
                    let turn = self.interrupted.as_mut().unwrap();
                    turn.cells.push(turn.part(turn.actor, answer));
                    // It goes on with its Operation where no Cash is left to choose or ask for.
                    if !may_launder(turn, after) {
                        self.turn = self.interrupted.take();
                    }
                }
                _ if let Some(asked) = action.strip_prefix("launder:ask:") => {
                    let named = |faction: &Faction| faction.slug() == asked;
                    self.cash_asked = Faction::ALL.into_iter().find(named);
                    let turn = self.interrupted.as_mut().unwrap();
                    turn.asked_for_cash.extend(self.cash_asked);
                }
                _ if let Some(marker) = action.strip_prefix("launder:cash:") => {
                    self.cash_asked = None;
                    let chosen = after.launder.as_ref().and_then(|l| l.cash.as_ref());
                    let name = chosen.map(|cash| {
                        let (from, held) = (&cash.from, cash.from.holder.unwrap_or(0));
                        let piece = cash_piece(from.kind, from.state);
                        format!("{}:{}:{piece}:{held}", from.space, from.faction.slug())
                    });
                    if name.as_deref() != Some(marker) {
                        self.fault(Rule::Conserved, format!("{action} spends {chosen:?}"));
                    }
                }
                // Cash moves at any time (R 4.5.2), and a group is planned by the Cash it carries.
                _ if action.starts_with("cash-transfer:") => {
                    let interrupted = self.interrupted.as_mut().unwrap();
                    interrupted.plans_again(before, after);
                }
                _ => match menu(AfterOperation, action) {
                    Ok(name) => {
                        let actor = self.interrupted.as_ref().unwrap().actor;
                        let mut turn = Turn::new(actor, self.role, name);
                        turn.free = true;
                        self.turn = Some(turn);
                    }
                    Err(why) => self.fault(Rule::Named, why),
                },
            }
        } else if let Some(free) = free
            && (action == "back-to-choice"
                || action == "end-assault"
                || action.ends_with(":finish"))
        {
            // Until its first effect the marker stays, and the faction may go back (#806, #807).
            // A free Limited March commits its planned moves and finishes in one click.
            commits_march = action == "march:finish" && !free.groups.is_empty();
            let played = (free.paid > 0 || commits_march).then(|| free.name.clone());
            let finished = action != "back-to-choice";
            if finished != played.is_some() {
                self.fault(Rule::Recorded, format!("{action} with {played:?}"));
            }
            self.turn = None;
            if let Some(name) = played {
                let mut turn = self.interrupted.take().expect("a Launder interrupts one");
                if commits_march {
                    turn.plans_again(before, after);
                }
                let actor = turn.actor;
                let part = format!("launders a free {name}");
                turn.cells.push(turn.part(actor, &part));
                let paying = before.launder.as_ref().and_then(|l| l.cash.as_ref());
                if paying.is_some_and(|cash| cash.from.faction != actor) {
                    turn.cells.push(turn.part(actor, CASH_SPENT));
                }
                turn.laundered = true;
                self.turn = Some(turn);
            }
        } else {
            return false;
        }
        let record = |view: &Observation| view.eligibility.card_actions.clone();
        let cash = |view: &Observation| (view.cash_available, view.spaces.clone());
        if record(before) != record(after) {
            self.fault(Rule::Recorded, format!("{action} records an action"));
        }
        // Each of these steps leaves the board and its Cash as they were, except one-click free
        // March which spends Cash and moves its groups together.
        if !commits_march && cash(before) != cash(after) && !action.starts_with("cash-transfer:") {
            self.fault(Rule::Conserved, format!("{action} changes the map"));
        }
        true
    }

    /// Ends the turn once the game records its action, and compares the two records.
    pub(super) fn records(&mut self, before: &Observation, after: &Observation) {
        let actions = &after.eligibility.card_actions;
        if actions.len() == before.eligibility.card_actions.len() {
            return;
        }
        let Some(turn) = self.turn.take() else {
            return;
        };
        self.asked = None;
        let activity = turn.activity.map(|(name, _)| name);
        let recorded = actions.last().unwrap();
        if recorded.faction != turn.actor || !records(recorded, turn.role, &turn.name, activity) {
            self.fault(
                Rule::Recorded,
                format!(
                    "{} with {activity:?} is recorded as {recorded:?}",
                    turn.name
                ),
            );
        }
        let mut cells = turn.cells.clone();
        if !turn.name.starts_with("Event") && turn.name != "Pass" {
            if turn.paid == 0 {
                self.fault(
                    Rule::Recorded,
                    format!("{} finished in no space", turn.name),
                );
            }
            match turn.activity {
                None => cells.push(turn.name.clone()),
                Some((name, at)) if at == turn.paid && !INSIDE_A_SPACE.contains(&name) => {
                    cells.push(format!("{} with {name} {}", turn.name, TIMES[2]));
                }
                Some(_) => {}
            }
        }
        for cell in cells {
            self.played.insert((turn.actor.name(), turn.role, cell));
        }
        if turn.name != "Pass" && self.role == First {
            self.role = match (turn.name.starts_with("Event"), activity) {
                (true, _) => AfterEvent,
                (false, Some(_)) => AfterActivity,
                (false, None) => AfterOperation,
            };
        }
        self.record.push((turn.actor, turn.name, activity));
    }

    /// What stays true whatever is chosen (R 1.4.1–1.4.2, 1.8, 4.5.2).
    pub(super) fn conserves(&mut self, view: &Observation) {
        // The chart of Available Forces, R p. 20.
        for (faction, kind, all) in [
            (Government, Kind::Troops, 15),
            (Government, Kind::Police, 15),
            (Government, Kind::Base, 2),
            (M26, Kind::Guerrilla, 15),
            (M26, Kind::Base, 4),
            (Directorio, Kind::Guerrilla, 15),
            (Directorio, Kind::Base, 4),
            (Syndicate, Kind::Guerrilla, 6),
            (Syndicate, Kind::Casino, 10),
        ] {
            let available = view.available.iter();
            let available = available.filter(|g| g.faction == faction && g.kind == kind);
            let held: u32 = available.map(|g| u32::from(g.count)).sum();
            let found = held + on_map(view, faction, kind, None);
            if found != all {
                self.fault(
                    Rule::Conserved,
                    format!("{found} {faction:?} {kind:?} of {all}"),
                );
            }
        }
        for fault in cash_faults(view) {
            self.fault(Rule::Conserved, fault);
        }
        for there in &view.spaces {
            let bases: u32 = [Government, M26, Directorio]
                .map(|f| pieces(there, f, Kind::Base, None))
                .iter()
                .sum();
            let casinos = pieces(there, Syndicate, Kind::Casino, None);
            let most = if is_ec(&there.id) { 0 } else { 2 };
            if bases > most || casinos > most {
                self.fault(Rule::Conserved, format!("stacking in {}", there.id));
            }
        }
        // R 3.3.4, 6.2.1: 20 markers in all, Terror in Provinces and Cities and at most 1
        // Sabotage in an Economic Center.
        let terror: u32 = view.spaces.iter().map(|s| u32::from(s.terror)).sum();
        let sabotage = view.spaces.iter().filter(|s| s.sabotage).count() as u32;
        let supply = view.marker_supply;
        let on_map = [supply.terror_on_map, supply.sabotage_on_map].map(u32::from);
        let misplaced = |s: &Space| {
            if is_ec(&s.id) {
                s.terror > 0
            } else {
                s.sabotage
            }
        };
        if on_map != [terror, sabotage]
            || terror + sabotage + u32::from(supply.available) != 20
            || view.spaces.iter().any(misplaced)
        {
            let found = format!("{terror} Terror and {sabotage} Sabotage, with {supply:?}");
            self.fault(Rule::Conserved, found);
        }
        if view.resources.iter().any(|&r| r > 49) {
            self.fault(Rule::Conserved, format!("Resources {:?}", view.resources));
        }
    }

    /// The advance to the next card, against R 2.3.7–2.3.8 and the game's action record, which `records`
    /// has compared with the decisions.
    pub(super) fn advances(&mut self, settled: &Observation, opening: &Observation) {
        let record: Vec<CardAction> = settled.eligibility.card_actions.clone();
        let eligible = eligible_after(settled.current_card, &record);
        let mut order = order(opening.current_card)
            .into_iter()
            .filter(|faction| eligible[faction.index()]);
        let (first, second) = (order.next().unwrap(), order.next());
        let mut found = vec![];
        let mut check = |what: &str, holds: bool| {
            if !holds {
                found.push(format!("{what}: {record:?}"));
            }
        };
        let choices: Vec<_> = settled.choices.iter().map(|c| c.action()).collect();
        check("the advance alone is offered", choices == ["advance-card"]);
        check(
            "the preview is open",
            Some(opening.current_card) == settled.preview_card,
        );
        check(
            "the deck gave one card",
            settled.draw_count == opening.draw_count + 1,
        );
        check("Eligibility", opening.eligible == eligible);
        check(
            "the 1st and 2nd Eligible",
            (opening.eligibility.first, opening.eligibility.second) == (first, second),
        );
        check("the decision owner", opening.owner == first);
        check(
            "nothing on the table moves",
            opening.spaces == settled.spaces
                && opening.available == settled.available
                && opening.resources == settled.resources
                && opening.cash_available == settled.cash_available
                && opening.marker_supply == settled.marker_supply
                && (opening.aid, opening.alliance) == (settled.aid, settled.alliance),
        );
        check(
            "the 1st Eligible may take its decision",
            opening
                .choices
                .iter()
                .any(|c| c.supported && c.owner == first),
        );
        for what in found {
            self.fault(Rule::Advanced, what);
        }
    }
}

/// Whether the game's record of an action is what its decisions executed.
fn records(recorded: &CardAction, role: Role, name: &str, activity: Option<&'static str>) -> bool {
    match recorded.kind {
        CardActionKind::Pass { .. } => name == "Pass",
        CardActionKind::Event(Some(EventText::Unshaded)) => name == "Event, unshaded",
        CardActionKind::Event(Some(EventText::Shaded)) => name == "Event, shaded",
        CardActionKind::Event(None) => name == "Event",
        CardActionKind::LimitedOperation(operation) => {
            LIMITED.contains(&role)
                && name == format!("Limited {}", operation.name())
                && activity.is_none()
        }
        CardActionKind::OperationOnly(operation) => {
            role == First && name == operation.name() && activity.is_none()
        }
        CardActionKind::OperationWithSpecialActivity {
            operation,
            special_activity,
        } => name == operation.name() && Some(special_activity.name()) == activity && role == First,
        CardActionKind::OperationAfterEvent {
            operation,
            special_activity,
        } => {
            name == operation.name()
                && special_activity.map(|a| a.name()) == activity
                && role == AfterEvent
        }
    }
}

// --- Playing the card ---------------------------------------------------------------

/// One play of card 17, read.
struct Play {
    name: String,
    /// How it ended: each action taken but Passes, once card 18 opened.
    ending: Option<Ending>,
    /// The action record card 17 settled with.
    settled: Vec<CardAction>,
    reader: Reader,
    match_seed: u64,
    decisions: Vec<(Faction, String)>,
}

/// Who acted 1st and 2nd, and how, by the rules' names.
type Ending = Vec<(&'static str, String)>;

impl Play {
    /// `played` at its opening.
    fn new(name: String, match_seed: u64, played: &Match) -> Self {
        let mut reader = Reader::new(ORDER.to_vec(), Built { events: &TEXTS });
        reader.conserves(played.now());
        Self {
            name,
            ending: None,
            settled: vec![],
            reader,
            match_seed,
            decisions: vec![],
        }
    }

    /// Reads the decisions `played` has made since, checking each position.
    fn read(&mut self, played: &Match) {
        while self.ending.is_none() && self.decisions.len() < played.decisions.len() {
            let at = self.decisions.len();
            self.decisions.push(played.decisions[at].clone());
            let action = &self.decisions[at].1;
            let (before, after) = (&played.seen[at], &played.seen[at + 1]);
            let reader = &mut self.reader;
            let wrong = reader.wrong.len();
            if action == "advance-card" {
                reader.advances(before, after);
                assert_eq!((after.current_card, after.preview_card), (18, Some(19)));
                self.settled = before.eligibility.card_actions.clone();
                self.ending = Some(reader.ending());
            } else {
                reader.offers(before);
                reader.decides(before, action, after);
            }
            reader.conserves(after);
            for (_, what) in &mut reader.wrong[wrong..] {
                let route: Vec<_> = self.decisions.iter().map(|(_, a)| a.as_str()).collect();
                let (name, seed) = (&self.name, self.match_seed);
                *what = format!("{what}\n  {name}, seed {seed}: {}", route.join(" "));
            }
        }
    }
}

/// The faction a transfer names by its place in `Faction::ALL`.
fn by_index(index: &str) -> Faction {
    Faction::ALL[index.parse::<usize>().unwrap()]
}

/// The kind of a decision: its words without the spaces it names and without any word that
/// starts with a digit (an amount, `26july`, a mix such as `1t1p`), so that a choice of many
/// amounts or spaces is as likely as a choice of one.
fn kind(action: &str) -> String {
    const SPACES: [&str; 13] = [
        "havana",
        "camaguey-city",
        "santiago",
        "pinar-del-rio",
        "la-habana",
        "matanzas",
        "las-villas",
        "camaguey-province",
        "oriente",
        "sierra-maestra",
        "ec-pinar-la-habana",
        "ec-las-villas-camaguey",
        "ec-oriente-sierra",
    ];
    let words = action
        .split(':')
        .filter(|word| !SPACES.contains(word) && !word.starts_with(|c: char| c.is_ascii_digit()));
    words.collect::<Vec<_>>().join(":")
}

/// How many kinds of comparison `card_17_legal` makes over these plays.
const KINDS: usize = 207;

/// Who a play means to have act 1st and 2nd; the factions before and between them Pass.
/// Without a plan, Passes would leave Government and Syndicate few plays.
const PLANS: [(Faction, Option<Faction>); 10] = [
    (M26, Some(Directorio)),
    (M26, Some(Government)),
    (M26, Some(Syndicate)),
    (M26, None),
    (Directorio, Some(Government)),
    (Directorio, Some(Syndicate)),
    (Directorio, None),
    (Government, Some(Syndicate)),
    (Government, None),
    (Syndicate, None),
];

/// What a play means a faction to execute, where the Sequence of Play offers it.
#[derive(Clone, Copy, PartialEq)]
enum Means {
    Operation,
    Activity,
    Event,
}

/// A play's plan. Every offered choice can still be picked at every decision: what the plan
/// means is only likelier.
struct Plan {
    first: (Faction, Means),
    second: Option<(Faction, Means)>,
}

impl Plan {
    fn of(seed: u64) -> Self {
        let seed = seed as usize;
        let (first, second) = PLANS[seed % PLANS.len()];
        let seed = seed / PLANS.len();
        let means = [
            Means::Activity,
            Means::Operation,
            Means::Activity,
            Means::Event,
        ];
        let then = [Means::Operation, Means::Event, Means::Activity];
        Self {
            first: (first, means[seed % means.len()]),
            second: second.map(|second| (second, then[seed / means.len() % then.len()])),
        }
    }
    /// What it means the faction deciding at `view` to do, or `None` to Pass.
    fn means(&self, view: &Observation) -> Option<Means> {
        let mut actions = view.eligibility.card_actions.iter();
        let acted = actions.any(|action| !action.kind.is_pass());
        let planned = if acted { self.second } else { Some(self.first) };
        let (faction, means) = planned?;
        (view.executing.is_some() || faction == view.owner).then_some(means)
    }
}

/// The buttons that open a Special Activity, and Ambush, which has none.
const OPENS_ACTIVITY: [&str; 10] = [
    "infiltrate",
    "kidnap",
    "attack:ambush",
    "subvert",
    "transport",
    "air-strike",
    "reprisal",
    "profit",
    "muscle",
    "bribe",
];

/// Picks the next decision at `view`, by `plan` more often than not.
fn pick(plan: &Plan, view: &Observation, picks: &mut Picks) -> Option<String> {
    let supported = |keep: &dyn Fn(&str) -> bool| {
        let mut choices = view.choices.iter().filter(|c| c.supported);
        choices.any(|c| keep(c.action()))
    };
    let passes = |action: &str| action == "pass" || action.ends_with(":pass");
    let event = |action: &str| action.starts_with("event:");
    let opens = |action: &str| OPENS_ACTIVITY.contains(&action);
    let means = plan.means(view);
    if picks.below(16) > 0 {
        let any = |keep: &dyn Fn(&str) -> bool, picks: &mut Picks| {
            pick_by_kind(view, picks, kind, keep, &[])
        };
        if supported(&passes) {
            return match means {
                None => any(&passes, picks),
                Some(Means::Event) if supported(&event) => any(&event, picks),
                Some(_) => any(&|action| !passes(action) && !event(action), picks),
            };
        }
        if means == Some(Means::Activity) && supported(&opens) && picks.below(3) == 0 {
            return any(&opens, picks);
        }
    }
    let poor = view.resources[view.owner.index()] < 2;
    let rarely = [
        "back-to-choice",
        "back",
        "remove",
        "march:cancel-selection",
        "march:undo",
        "garrison:cancel-move",
        "sweep:cancel-move",
        "train:base:cancel",
        "train:civic:cancel",
        "profit:leave",
        "muscle:leave",
        "bribe:leave",
        "bribe:clear",
        "executor:remove",
        "executor:transfer",
        "transfer",
    ];
    // A faction that can pay for nothing asks for Resources more often.
    let rarely = &rarely[..rarely.len() - usize::from(poor)];
    pick_by_kind(view, picks, kind, |_| true, rarely)
}

/// Random plays, with nothing pruned: each seed plans who acts and picks every decision.
const PLAYS: u64 = 3000;
/// A playable cell that no worked route and fewer random plays than this have played through
/// is aimed at.
const ENOUGH: usize = 3;
/// How many plays aim at one cell before it counts as never played.
const TRIES: u64 = 1000;
/// No play is this long; one that is has not settled.
const MOST: usize = 600;

/// Plays card 17 by `plan` from picks of `seed`. `prefer` may pick a decision first, from
/// what the play has read so far.
fn play_by(
    name: String,
    seed: u64,
    plan: &Plan,
    prefer: impl Fn(&Reader, &Observation, &mut Picks) -> Option<String>,
) -> Play {
    let match_seed = 1 + seed;
    let mut played = Match::opening(match_seed);
    let play = RefCell::new(Play::new(name, match_seed, &played));
    let picks = |played: &Match, picks: &mut Picks| {
        let view = played.now();
        if view.current_card != 17 {
            return None;
        }
        let preferred = prefer(&play.borrow().reader, view, picks);
        preferred.or_else(|| pick(plan, view, picks))
    };
    let reads = |played: &Match, _: &mut Picks| play.borrow_mut().read(played);
    play_on(&mut played, &mut Picks(seed), MOST, picks, reads);
    play.into_inner()
}

fn random_play(seed: u64) -> Play {
    let name = format!("random play {seed}");
    play_by(name, seed, &Plan::of(seed), |_, _, _| None)
}

/// Plays that aim at `cell`: the factions before it take the action that gives its role, and
/// it takes that Operation or Event, and the choice itself more often than not. Every other
/// decision is random. They end with the first that plays the cell through.
fn aimed_plays(index: usize, cell: &Cell) -> Vec<Play> {
    let (faction, role, family) = cell;
    let at = ORDER.iter().position(|f| f.name() == *faction).unwrap();
    let means = if family.starts_with("Event") {
        Means::Event
    } else if family.contains(" with ") {
        Means::Activity
    } else {
        Means::Operation
    };
    let activity = |action: &str| {
        activity_of(action).is_some_and(|name| family.contains(&format!(" with {name}")))
    };
    let mut plays = vec![];
    for attempt in 0..TRIES {
        // Seeds of their own, apart from the random plays'.
        let seed = (index as u64 + 1) * 1_000_000 + attempt;
        let earlier = match role {
            First => None,
            AfterOperation => Some(Means::Operation),
            AfterActivity => Some(Means::Activity),
            AfterEvent => Some(Means::Event),
        };
        let plan = match earlier {
            None => Plan {
                first: (ORDER[at], means),
                second: None,
            },
            Some(earlier) => Plan {
                first: (ORDER[attempt as usize % at], earlier),
                second: Some((ORDER[at], means)),
            },
        };
        let prefer = |reader: &Reader, view: &Observation, picks: &mut Picks| {
            let supported = view.choices.iter().filter(|c| c.supported);
            let mut wanted: Vec<&str> = vec![];
            let Some(turn) = &reader.turn else {
                // The menu: the Operation or text that the family belongs to.
                if view.owner != ORDER[at] || reader.role != *role || picks.below(16) == 0 {
                    return None;
                }
                wanted.extend(supported.map(|c| c.action()).filter(|action| {
                    menu(*role, action).is_ok_and(|name| family.starts_with(&name))
                }));
                return (!wanted.is_empty()).then(|| wanted[picks.below(wanted.len())].to_owned());
            };
            if turn.actor.name() != *faction || reader.role != *role {
                return None;
            }
            for choice in supported {
                let plays = |cells: Vec<Cell>| cells.contains(cell);
                let opens = turn.activity.is_none()
                    && OPENS_ACTIVITY.contains(&choice.action())
                    && activity(choice.action());
                if opens || reader.cells(view, choice).is_ok_and(plays) {
                    wanted.push(choice.action());
                }
            }
            (!wanted.is_empty() && picks.below(2) == 0)
                .then(|| wanted[picks.below(wanted.len())].to_owned())
        };
        let play = play_by(
            format!("aimed play {seed} at {cell:?}"),
            seed,
            &plan,
            prefer,
        );
        let done = play.ending.is_some() && play.reader.played.contains(cell);
        plays.push(play);
        if done {
            break;
        }
    }
    plays
}

// What two or more of the routes below play after different openings.
const GARRISON_FROM_TWO_ORIGINS: [&str; 12] = [
    "directorio:pass",
    "government:garrison",
    "garrison:origin:havana",
    "garrison:destination:ec-las-villas-camaguey",
    "garrison:quantity:troops:add",
    "garrison:plan-move",
    "garrison:origin:las-villas",
    "garrison:destination:ec-las-villas-camaguey",
    "garrison:quantity:troops:add",
    "garrison:plan-move",
    "garrison:commit-moves",
    "garrison:finish",
];
const SWEEP_FROM_TWO_ORIGINS: [&str; 14] = [
    "directorio:pass",
    "government:sweep",
    "sweep:dest:add:camaguey-province",
    "sweep:move:camaguey-province",
    "sweep:origin:las-villas",
    "sweep:quantity:troops:add",
    "sweep:plan-move",
    "sweep:move:camaguey-province",
    "sweep:origin:camaguey-city",
    "sweep:quantity:troops:add",
    "sweep:plan-move",
    "sweep:commit",
    "sweep:activate:camaguey-province:directorio=1",
    "sweep:finish",
];
const TRANSPORT_AND_ASSAULT: [&str; 7] = [
    "directorio:pass",
    "government:assault",
    "transport",
    "transport:origin:havana",
    "transport:move:sierra-maestra:3",
    "assault:sierra-maestra:26july",
    "end-assault",
];
const MARCH_SUBVERT_MARCH: [&str; 11] = [
    "directorio:march",
    "march:origin:havana",
    "march:destination:la-habana",
    "march:group:2:0",
    "march:resolve-plan",
    "subvert",
    "subvert:camaguey-province",
    "march:origin:camaguey-province",
    "march:destination:ec-las-villas-camaguey",
    "march:group:1:0",
    "march:finish",
];
const PROFIT_AND_EVERY_TRANSFER: [&str; 19] = [
    "directorio:pass",
    "government:pass",
    "syndicate:rally",
    "paid-rally:havana:place:1",
    "paid-rally:la-habana:place:1",
    "profit",
    "profit:place:havana:government:police",
    "profit:place:la-habana:syndicate:underground",
    "profit:commit",
    "cash-transfer:havana:government:police:1:to:syndicate:underground",
    "cash-transfer:havana:syndicate:underground:1:to:government:police",
    "cash-transfer:havana:government:police:1:to:directorio:underground",
    "cash-transfer:havana:directorio:underground:1:to:syndicate:underground",
    "cash-transfer:havana:syndicate:underground:1:to:directorio:underground",
    "cash-transfer:havana:directorio:underground:1:to:syndicate:underground",
    "remove",
    "remove:havana:underground:1:holder:1:cash:directorio:underground",
    "done-removal",
    "paid-rally:finish",
];
const TRAIN_BUILDS_AND_RETURNS: [&str; 13] = [
    "directorio:pass",
    "government:train",
    "train:select:camaguey-city",
    "train:place:troops:add",
    "train:place:police:add",
    "train:place:confirm",
    "train:followup:base",
    "train:base:space:camaguey-city",
    "train:base:mix:1t1p",
    "remove",
    "remove:camaguey-city:base:1",
    "done-removal",
    "train:finish",
];

/// Plays worked from the rules for families that random play seldom reaches.
const ROUTES: &[Route] = &[
    Route {
        name: "Sweep with Reprisal, then Syndicate's Event flips the relocated Guerrilla",
        seed: 5,
        decisions: &FREE_FLIP,
    },
    // R 4.1: Infiltrate after one March group and before the next. Then R 3.3.1: 26July's 2
    // Guerrillas in Sierra Maestra may become a Base in the free Rally Syndicate grants.
    Route {
        name: "March, Infiltrate, March and Syndicate's Event",
        seed: 5,
        decisions: &[
            "march",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:resolve-plan",
            "infiltrate",
            "infiltrate:santiago:replace",
            "march:origin:santiago",
            "march:destination:sierra-maestra",
            "march:group:3:0",
            "march:finish",
            "directorio:pass",
            "government:pass",
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:base:2",
        ],
    },
    // R 3.3.3: 26July's Rally puts an enemy beside Directorio's 1 Guerrilla in Camagüey
    // Province, where its Attack succeeds only on a 1; seed 19's first roll is a 1.
    Route {
        name: "Limited Attack in Camagüey Province",
        seed: 19,
        decisions: &[
            "rally",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "paid-rally:camaguey-province:place:1",
            "paid-rally:finish",
            "directorio:attack",
            "attack:camaguey-province",
            "attack:roll",
            "attack:remove:26july:underground",
            "attack:finish",
        ],
    },
    // R 3.2.2: cubes of Havana and Las Villas end in one Economic Center.
    Route {
        name: "Garrison from two origins",
        seed: 5,
        decisions: &chain::<13>(&["pass"], &GARRISON_FROM_TWO_ORIGINS),
    },
    Route {
        name: "Garrison from two origins after the Event",
        seed: 5,
        decisions: &chain::<14>(
            &["event:shaded", "resolve-shaded"],
            &GARRISON_FROM_TWO_ORIGINS,
        ),
    },
    // R 3.2.3: 2 Troops in a Forest Activate 1 Guerrilla, which R 4.2.2 may then remove.
    Route {
        name: "Sweep from two origins and Air Strike",
        seed: 5,
        decisions: &[
            "pass",
            "directorio:pass",
            "government:sweep",
            "sweep:dest:add:camaguey-province",
            "sweep:move:camaguey-province",
            "sweep:origin:las-villas",
            "sweep:quantity:troops:add",
            "sweep:plan-move",
            "sweep:move:camaguey-province",
            "sweep:origin:camaguey-city",
            "sweep:quantity:troops:add",
            "sweep:plan-move",
            "sweep:commit",
            "sweep:activate:camaguey-province:directorio=1",
            "air-strike",
            "air-strike:strike:camaguey-province:directorio:guerrilla",
            "sweep:finish",
        ],
    },
    Route {
        name: "Sweep from two origins after the Event",
        seed: 5,
        decisions: &chain::<16>(&["event:shaded", "resolve-shaded"], &SWEEP_FROM_TWO_ORIGINS),
    },
    // R 3.2.4, 4.2.1: 3 Troops Transported into Sierra Maestra remove 1 piece there ("only 1
    // piece for every 2 Troops" in Mountain), 26July's Base, as it has no Guerrilla there.
    Route {
        name: "Transport and Assault on Sierra Maestra after the Event",
        seed: 5,
        decisions: &chain::<9>(&["event:shaded", "resolve-shaded"], &TRANSPORT_AND_ASSAULT),
    },
    // R 2.3.5, 3.2.2: a Limited Garrison brings cubes of two origins to one Economic Center,
    // Activates the Guerrilla that marched there and Assaults it.
    Route {
        name: "Limited Garrison from two origins after March",
        seed: 5,
        decisions: &[
            "march",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:finish",
            "directorio:pass",
            "government:garrison",
            "garrison:origin:havana",
            "garrison:destination:ec-oriente-sierra",
            "garrison:quantity:troops:add",
            "garrison:plan-move",
            "garrison:origin:santiago",
            "garrison:destination:ec-oriente-sierra",
            "garrison:quantity:police:add",
            "garrison:plan-move",
            "garrison:commit-moves",
            "garrison:activate:ec-oriente-sierra:m26=1",
            "garrison:assault:ec-oriente-sierra:m26=1",
            "garrison:finish",
        ],
    },
    Route {
        name: "Limited Garrison from two origins after March with Infiltrate",
        seed: 5,
        decisions: &[
            "march",
            "march:origin:oriente",
            "march:destination:ec-oriente-sierra",
            "march:group:1:0",
            "march:resolve-plan",
            "infiltrate",
            "infiltrate:santiago:replace",
            "march:finish",
            "directorio:pass",
            "government:garrison",
            "garrison:origin:havana",
            "garrison:destination:ec-oriente-sierra",
            "garrison:quantity:troops:add",
            "garrison:plan-move",
            "garrison:origin:santiago",
            "garrison:destination:ec-oriente-sierra",
            "garrison:quantity:troops:add",
            "garrison:plan-move",
            "garrison:commit-moves",
            "garrison:activate:ec-oriente-sierra:m26=1",
            "garrison:assault:ec-oriente-sierra:m26=1",
            "garrison:finish",
        ],
    },
    // R 2.3.5, 3.2.3: a Limited Sweep brings Troops of two origins to one Forest.
    Route {
        name: "Limited Sweep from two origins after March",
        seed: 5,
        decisions: &chain::<19>(
            &[
                "march",
                "march:origin:oriente",
                "march:destination:ec-oriente-sierra",
                "march:group:1:0",
                "march:finish",
            ],
            &SWEEP_FROM_TWO_ORIGINS,
        ),
    },
    Route {
        name: "Limited Sweep from two origins after March with Infiltrate",
        seed: 5,
        decisions: &chain::<22>(
            &[
                "march",
                "march:origin:oriente",
                "march:destination:ec-oriente-sierra",
                "march:group:1:0",
                "march:resolve-plan",
                "infiltrate",
                "infiltrate:santiago:replace",
                "march:finish",
            ],
            &SWEEP_FROM_TWO_ORIGINS,
        ),
    },
    // R 3.2.1, 6.3.2: with Troops, Police and Control in Santiago (3 cubes to 2 Guerrillas), 4
    // Resources remove the Terror marker that 26July's Terror placed.
    Route {
        name: "Limited Train removes a Terror marker",
        seed: 5,
        decisions: &[
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:pass",
            "government:train",
            "train:select:santiago",
            "train:place:confirm",
            "train:followup:civic-action",
            "train:civic:space:santiago",
            "train:finish",
        ],
    },
    // Seed 19's Kidnap rolls a 1, which leaves Government 5: Syndicate gives it the sixth.
    Route {
        name: "Limited Train removes a Terror marker after Kidnap",
        seed: 19,
        decisions: &[
            "terror",
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:pass",
            "government:train",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "train:select:santiago",
            "train:place:confirm",
            "train:followup:civic-action",
            "train:civic:space:santiago",
            "train:finish",
        ],
    },
    Route {
        name: "Transport and Assault on Sierra Maestra",
        seed: 5,
        decisions: &chain::<8>(&["pass"], &TRANSPORT_AND_ASSAULT),
    },
    // R 4.1, 4.4.1: Subvert between March's two groups, before it takes Camagüey Province's
    // only Guerrilla away, and with Directorio Control there; then after the March.
    Route {
        name: "March, Subvert, March",
        seed: 5,
        decisions: &chain::<12>(&["pass"], &MARCH_SUBVERT_MARCH),
    },
    Route {
        name: "March, Subvert, March after the Event",
        seed: 5,
        decisions: &chain::<13>(&["event:shaded", "resolve-shaded"], &MARCH_SUBVERT_MARCH),
    },
    Route {
        name: "March, then Subvert",
        seed: 5,
        decisions: &[
            "pass",
            "directorio:march",
            "march:origin:havana",
            "march:destination:la-habana",
            "march:group:2:0",
            "march:resolve-plan",
            "subvert",
            "subvert:camaguey-province",
            "march:finish",
        ],
    },
    Route {
        name: "Sweep, then Reprisal after the Event",
        seed: 5,
        decisions: &[
            "event:shaded",
            "resolve-shaded",
            "directorio:pass",
            "government:sweep",
            "sweep:dest:add:havana",
            "sweep:commit",
            "sweep:activate:havana:directorio=2",
            "reprisal",
            "reprisal:here:camaguey-city",
            "sweep:finish",
        ],
    },
    // R 3.3.1, 5.5: 26July's Rally gives it a second Base space before Syndicate's Event.
    Route {
        name: "Syndicate grants a free Rally in two Base spaces",
        seed: 5,
        decisions: &[
            "rally",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "infiltrate",
            "infiltrate:santiago:replace",
            "paid-rally:santiago:base:2",
            "paid-rally:finish",
            "directorio:pass",
            "government:pass",
            "event:unshaded",
            "rally:beneficiary:26july",
            "rally:sierra-maestra:place:0",
            "rally:santiago:place:1",
        ],
    },
    // R 4.5.1–4.5.2: Syndicate's Rally puts Guerrillas beside its Casinos, so Profit may place
    // 2 Cash, and Cash moves between the owners in Havana.
    Route {
        name: "Rally with Profit and every Cash transfer",
        seed: 5,
        decisions: &chain::<20>(&["pass"], &PROFIT_AND_EVERY_TRANSFER),
    },
    Route {
        name: "Rally with Profit and every Cash transfer after the Event",
        seed: 5,
        decisions: &chain::<21>(
            &["event:shaded", "resolve-shaded"],
            &PROFIT_AND_EVERY_TRANSFER,
        ),
    },
    // R 3.2.4: 26July's Terror left an Active Guerrilla in Santiago.
    Route {
        name: "Limited Assault in Santiago after Terror",
        seed: 5,
        decisions: &[
            "terror",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "terror:santiago:opposition",
            "terror:finish",
            "directorio:pass",
            "government:assault",
            "assault:santiago:26july",
            "end-assault",
        ],
    },
    Route {
        name: "Limited Train builds and returns a Base",
        seed: 5,
        decisions: &chain::<19>(
            &[
                "terror",
                "transfer",
                "ask:3:1",
                "authorize:1",
                "terror:santiago:opposition",
                "terror:finish",
            ],
            &TRAIN_BUILDS_AND_RETURNS,
        ),
    },
    // 26July starts with no Resources, so it is given some before it gives any.
    Route {
        name: "26July gives Resources during its Event",
        seed: 5,
        decisions: &[
            "event:unshaded",
            "transfer",
            "ask:3:2",
            "authorize:2",
            "transfer",
            "give:0:1",
            "rally:beneficiary:26july",
            "transfer",
            "give:0:1",
            "rally:sierra-maestra:place:4",
        ],
    },
    Route {
        name: "Garrison into two destinations",
        seed: 5,
        decisions: &[
            "pass",
            "directorio:pass",
            "government:garrison",
            "garrison:origin:havana",
            "garrison:destination:ec-pinar-la-habana",
            "garrison:quantity:troops:add",
            "garrison:plan-move",
            "garrison:origin:las-villas",
            "garrison:destination:ec-las-villas-camaguey",
            "garrison:quantity:troops:add",
            "garrison:plan-move",
            "garrison:commit-moves",
            "garrison:finish",
        ],
    },
    // As the first Limited Attack above, on the same seed's roll of 1.
    Route {
        name: "Limited Attack in Camagüey Province after Rally with Infiltrate",
        seed: 19,
        decisions: &[
            "rally",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "paid-rally:camaguey-province:place:1",
            "infiltrate",
            "infiltrate:santiago:replace",
            "paid-rally:finish",
            "directorio:attack",
            "attack:camaguey-province",
            "attack:roll",
            "attack:remove:26july:underground",
            "attack:finish",
        ],
    },
    Route {
        name: "Train builds and returns a Base",
        seed: 5,
        decisions: &chain::<14>(&["pass"], &TRAIN_BUILDS_AND_RETURNS),
    },
    // R 3.3.1, 4.3.1: Santiago's 2 Guerrillas become a Base with none left to protect it from
    // Santiago's 2 Troops (R 3.2.4).
    Route {
        name: "Limited Assault on Santiago's new Base",
        seed: 5,
        decisions: &[
            "rally",
            "transfer",
            "ask:3:1",
            "authorize:1",
            "infiltrate",
            "infiltrate:santiago:remove",
            "paid-rally:santiago:base:2",
            "paid-rally:finish",
            "directorio:pass",
            "government:assault",
            "assault:santiago:26july",
            "end-assault",
        ],
    },
];

/// Plays a route, then a Pass by each faction still Eligible.
fn route_play(route: &Route) -> Play {
    let (name, seed) = (route.name, route.seed);
    let mut played = Match::played(seed, route.decisions);
    while played.now().current_card == 17 {
        let ends = |action: &str| action.ends_with("pass") || action == "advance-card";
        let mut choices = played.now().choices.iter().filter(|c| c.supported);
        let next = choices.find(|c| ends(c.action()));
        let next = next.unwrap_or_else(|| panic!("{name} does not settle"));
        let next = next.action().to_owned();
        played.play(&[&next]);
    }
    let mut play = Play::new(name.into(), seed, &Match::opening(seed));
    play.read(&played);
    play
}

/// Every play, read once for all the tests below: the routes, the random plays, and plays
/// aimed at each playable cell that no route and fewer than `ENOUGH` random plays played
/// through. No play aims at a cell that the table calls unreachable.
static CARD: LazyLock<Vec<Play>> = LazyLock::new(|| {
    let mut plays: Vec<Play> = ROUTES.iter().map(route_play).collect();
    let routed: BTreeSet<Cell> = plays
        .iter()
        .flat_map(|play| play.reader.played.clone())
        .collect();
    let seeds: Vec<u64> = (0..PLAYS).collect();
    plays.extend(parallel(&seeds, |_, &seed| random_play(seed)));
    let mut counts: BTreeMap<&Cell, usize> = BTreeMap::new();
    for play in plays.iter().filter(|play| play.ending.is_some()) {
        for cell in &play.reader.played {
            *counts.entry(cell).or_default() += 1;
        }
    }
    let table = table(NEVER, Positions::Card17);
    let seldom = |cell: &Cell| counts.get(cell).is_none_or(|&count| count < ENOUGH);
    let seldom: Vec<&Cell> = table
        .iter()
        .filter(|(cell, reach)| reach.is_none() && !routed.contains(*cell) && seldom(cell))
        .map(|(cell, _)| cell)
        .collect();
    let aimed = parallel(&seldom, |index, cell| aimed_plays(index, cell));
    plays.extend(aimed.into_iter().flatten());
    plays
});

/// What the plays found wrong under `rule`, the first few of each.
fn wrong(rule: Rule) -> Vec<String> {
    let all = CARD.iter().flat_map(|play| &play.reader.wrong);
    all.filter(|(r, _)| *r == rule)
        .map(|(_, what)| what.clone())
        .take(5)
        .collect()
}

/// What the plays offered (with a play that shows it) and played through to card 18.
struct Found {
    offered: BTreeMap<Cell, String>,
    played: BTreeSet<Cell>,
}

static FOUND: LazyLock<Found> = LazyLock::new(|| {
    let mut found = Found {
        offered: BTreeMap::new(),
        played: BTreeSet::new(),
    };
    for play in CARD.iter() {
        for cell in play.reader.offered.iter().chain(&play.reader.played) {
            if !found.offered.contains_key(cell) {
                found.offered.insert(cell.clone(), play.name.clone());
            }
        }
        if play.ending.is_some() {
            found.played.extend(play.reader.played.iter().cloned());
        }
    }
    found
});

/// How `found` fails `table`: a cell offered that it does not name or calls unreachable,
/// and a playable cell that no settled play played.
fn failures(table: &Table, found: &Found) -> Vec<String> {
    let mut failures = vec![];
    for (cell, play) in &found.offered {
        match table.get(cell) {
            None => failures.push(format!("{cell:?} is offered and not named ({play})")),
            Some(Some(why)) => failures.push(format!("{cell:?} is offered ({play}), yet: {why}")),
            Some(None) => {}
        }
    }
    for (cell, reach) in table {
        if reach.is_none() && !found.played.contains(cell) {
            failures.push(format!("{cell:?} is playable and was never played through"));
        }
    }
    failures
}

#[test]
fn every_choice_family_is_played_through_or_is_unreachable_for_its_reason() {
    assert_eq!(wrong(Rule::Named), Vec::<String>::new());
    let failures = failures(&table(NEVER, Positions::Card17), &FOUND);
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The table is closed: without any one playable cell, or with it called unreachable, it no
/// longer holds.
#[test]
fn the_table_fails_without_a_cell_or_with_a_playable_one_called_unreachable() {
    let mut cells = table(NEVER, Positions::Card17);
    let playable: Vec<Cell> = cells
        .iter()
        .filter(|(_, reach)| reach.is_none())
        .map(|(cell, _)| cell.clone())
        .collect();
    for cell in playable {
        cells.insert(cell.clone(), Some("a planted reason"));
        assert_eq!(
            failures(&cells, &FOUND).len(),
            1,
            "{cell:?} called unreachable"
        );
        cells.remove(&cell);
        assert_eq!(failures(&cells, &FOUND).len(), 1, "{cell:?} deleted");
        cells.insert(cell, None);
    }
}

#[test]
fn random_play_keeps_what_the_rules_keep() {
    for rule in [
        Rule::Playable,
        Rule::Conserved,
        Rule::Recorded,
        Rule::Advanced,
    ] {
        let wrong = wrong(rule);
        assert!(wrong.is_empty(), "{rule:?}: {}", wrong.join("\n"));
    }
    let stuck: Vec<_> = CARD
        .iter()
        .filter(|play| play.ending.is_none())
        .map(|play| (&play.name, play.match_seed, play.decisions.len()))
        .collect();
    assert_eq!(stuck, [], "plays that did not settle");
}

/// What the game offers and does agrees with the rules, or with the local policy cited there,
/// in each comparison that `card_17_legal` lists at its head, in every position of these plays
/// where that comparison applies.
#[test]
fn the_menus_selections_and_prices_compared_follow_the_rules() {
    let mut kinds: BTreeMap<String, (usize, &String)> = BTreeMap::new();
    let all = CARD.iter().flat_map(|play| &play.reader.wrong);
    for (_, what) in all.filter(|(rule, _)| *rule == Rule::Legal) {
        let kind = what.lines().next().unwrap().to_owned();
        let seen = kinds.entry(kind).or_insert((0, what));
        seen.0 += 1;
        if what.len() < seen.1.len() {
            seen.1 = what;
        }
    }
    let mut compared: BTreeMap<&String, usize> = BTreeMap::new();
    for (what, n) in CARD.iter().flat_map(|play| &play.reader.compared) {
        *compared.entry(what).or_default() += n;
    }
    // The count that a run gave, kept so that no comparison disappears unnoticed.
    assert_eq!(compared.len(), KINDS, "{compared:#?}");
    let rare: Vec<_> = compared.iter().filter(|(_, n)| **n < 3).collect();
    assert_eq!(rare, [], "compared too seldom");
    let mut kinds: Vec<_> = kinds.into_values().collect();
    kinds.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    let list: Vec<_> = kinds
        .iter()
        .map(|(n, what)| format!("{n} x {what}"))
        .collect();
    assert!(
        list.is_empty(),
        "{} kinds of difference:\n{}",
        list.len(),
        list.join("\n")
    );
}

/// R 2.3.6 lets a faction launder Cash only after an Operation that "executes no Special
/// Activity". No Cash starts on the map and only Profit, a Special Activity of Syndicate,
/// puts any there (R 4.5.1). Syndicate is last in card 17's order, so no Operation follows
/// its own, and that one has executed Profit. Nor can Cash serve an earlier faction's paid
/// Operation: one without a Special Activity leaves Syndicate a Limited Operation, which takes
/// no Profit (R 2.3.4–2.3.5). So nobody can launder, whoever holds the Cash.
/// The positions played above and the explored graph's agree.
#[test]
fn no_card_17_position_offers_launder() {
    assert!(
        FOUND
            .offered
            .keys()
            .all(|(_, _, family)| family != "Launder")
    );
    let mut with_cash = 0;
    for Explored { start, nodes } in all_explored() {
        let found = parallel(nodes, |_, node| {
            let view = node.game.observe();
            if view.current_card != 17 {
                return false;
            }
            for choice in &view.choices {
                // Government's Operation lists it, and says why it is closed (#806).
                assert!(
                    !choice.supported || !choice.action().contains("launder"),
                    "{start}: {}",
                    choice.id
                );
            }
            view.spaces.iter().any(|space| !space.cash.is_empty())
        });
        with_cash += found.iter().filter(|cash| **cash).count();
    }
    assert!(with_cash > 0, "no explored position has Cash on the map");
}

/// R 1.4.1 and local policy, "Who opens a Resource transfer" (`docs/local-rule-policies.md`): in
/// every position of these plays only an executing faction, which during the free Rally is
/// 26July or the Event's executor, removes its pieces, gives or asks for Resources. The one that
/// opened the transfer carries it on, only the faction it asked answers, and the amount moves
/// between those two. Who executes is read from the decisions, not from the game.
#[test]
fn only_an_executing_faction_opens_a_transfer_or_a_removal() {
    let wrong = wrong(Rule::Transfers);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every way R 2.3.4 lets card 17 end: nobody acts, or a 1st Eligible takes one of its three
/// boxes, the Event's with either text, alone or followed by one of the actions that box leaves
/// a 2nd Eligible.
fn endings() -> BTreeSet<Ending> {
    const WITH: &str = "Operation with a Special Activity";
    let mut endings = BTreeSet::from([vec![]]);
    for (at, first) in ORDER.iter().enumerate() {
        for (action, left) in [
            ("Operation", vec!["Limited Operation"]),
            (WITH, vec!["Limited Operation", TEXTS[0], TEXTS[1]]),
            (TEXTS[0], vec!["Operation", WITH]),
            (TEXTS[1], vec!["Operation", WITH]),
        ] {
            let first = (first.name(), action.to_owned());
            endings.insert(vec![first.clone()]);
            for second in &ORDER[at + 1..] {
                for then in &left {
                    endings.insert(vec![first.clone(), (second.name(), (*then).to_owned())]);
                }
            }
        }
    }
    endings
}

/// The shortest play of each ending.
fn shortest() -> BTreeMap<&'static Ending, &'static Play> {
    let mut shortest: BTreeMap<&Ending, &Play> = BTreeMap::new();
    for play in CARD.iter() {
        if let Some(ending) = &play.ending {
            let kept = shortest.entry(ending).or_insert(play);
            if play.decisions.len() < kept.decisions.len() {
                *kept = play;
            }
        }
    }
    shortest
}

/// Plays `play` again as a saved match, opened from disk before every decision: each
/// position and the last are those of the uninterrupted game, so nothing is repeated,
/// lost or rolled again. Then card 18 opens once (`advance_to_pact`).
fn resumes_everywhere(play: &Play) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("card-17.json");
    drop(Session::create_seeded(&path, play.match_seed).unwrap());
    let mut game = Match::opening(play.match_seed);
    let (advance, decisions) = play.decisions.split_last().unwrap();
    assert_eq!(advance.1, "advance-card", "{}", play.name);
    for (_, action) in decisions {
        let mut session = Session::open(&path, None).unwrap();
        assert_eq!(
            session.observe(),
            *game.now(),
            "{} before {action}",
            play.name
        );
        act(&mut session, action);
        game.play(&[action]);
        assert_eq!(
            session.observe(),
            *game.now(),
            "{} after {action}",
            play.name
        );
    }
    let mut session = Session::open(&path, None).unwrap();
    let settled = session.observe();
    assert_eq!(settled, *game.now(), "{} settled", play.name);
    let record = &settled.eligibility.card_actions;
    let eligible = eligible_after(17, record);
    let eligible: Vec<Faction> = [M26, Directorio, Government, Syndicate]
        .into_iter()
        .filter(|faction| eligible[faction.index()])
        .collect();
    advance_to_pact(&mut session, &path, &eligible);
}

/// Each ending R 2.3.4 names is played, saved and reopened before each of its decisions, and
/// opens card 18 with the factions R 2.3.7 leaves Eligible; each faction opens it somewhere.
#[test]
fn every_ending_resumes_from_each_decision_and_opens_card_18() {
    let shortest = shortest();
    let played: BTreeSet<&Ending> = shortest.keys().copied().collect();
    let named = endings();
    assert_eq!(named.len(), 65);
    assert_eq!(played, named.iter().collect());
    let plays: Vec<&Play> = shortest.values().copied().collect();
    parallel(&plays, |_, play| resumes_everywhere(play));

    let openers: BTreeSet<&str> = plays
        .iter()
        .map(|play| {
            let last = &play.settled;
            let eligible = eligible_after(17, last);
            pact_roles(|faction| eligible[faction.index()]).0.name()
        })
        .collect();
    assert_eq!(openers.len(), 4, "{openers:?}");
}

/// What a saved match may be waiting for, by faction. 26July opens card 17, so nothing is
/// handed to it, and only Attack and Kidnap roll a die (R 3.3.3, 4.3.3).
const WAITS: [(&str, &[Faction]); 6] = [
    ("a handoff", &[Directorio, Government, Syndicate]),
    ("a payment", &Faction::ALL),
    ("a target choice", &Faction::ALL),
    ("a roll", &[M26, Directorio]),
    ("a Special Activity decision", &Faction::ALL),
    ("a transfer reply", &Faction::ALL),
];

/// A saved match resumes wherever it stopped: the shortest play that waits for each decision
/// above is reopened before every one of its decisions.
#[test]
fn a_saved_match_resumes_at_each_kind_of_decision() {
    let mut plays: BTreeMap<Wait, &Play> = BTreeMap::new();
    for play in CARD.iter().filter(|play| play.ending.is_some()) {
        for wait in &play.reader.waits {
            let kept = plays.entry(*wait).or_insert(play);
            if play.decisions.len() < kept.decisions.len() {
                *kept = play;
            }
        }
    }
    let named: BTreeSet<Wait> = WAITS
        .iter()
        .flat_map(|(kind, factions)| factions.iter().map(move |f| (f.name(), *kind)))
        .collect();
    assert_eq!(plays.keys().copied().collect::<BTreeSet<_>>(), named);
    let plays: Vec<&Play> = plays.into_values().collect();
    parallel(&plays, |_, play| resumes_everywhere(play));
}
