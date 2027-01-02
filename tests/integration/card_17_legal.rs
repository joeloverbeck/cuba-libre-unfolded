//! #561: what the March 2019 Living Rules allow on card 17, and on any card of a shuffled game
//! (#794), worked from the board and the decisions so far, and compared with the game in each
//! position that `card_17_whole` or `whole_games` plays.
//! A legal choice that the game does not offer is a defect, and so is one it offers that is
//! not legal.
//!
//! These expected answers follow local policy (`docs/local-rule-policies.md`) and not the
//! rules alone. The comment at each names its policy.
//! - A Special Activity before the Operation's first space must leave what that space needs:
//!   its cost, the Terror owed after a Kidnap, and for Construct a Controlled space.
//! - Transport moves at least 1 Troop.
//! - Reprisal may choose a space where no Guerrilla stands.
//! - Air Strike has no target where only a closed Casino stands.
//! - Profit stays shut once no open Casino and no Cash of Syndicate's is left, though a Close of
//!   nothing would be legal.
//! - Sweep pays for all its spaces together.
//! - Construct opens without a space only where one step of Syndicate's gives it one.
//!
//! Compared, wherever a play reaches it:
//! - The menu of actions, for each faction in each role (R 2.3.3–2.3.5).
//! - The next space of Rally with its result there, Terror, Attack, Train, Assault and
//!   Construct; the first origin and destination of March and Garrison, and the first origin
//!   of Sweep; Sweep's destinations; the spaces for Train's Base and Civic Action.
//! - Which pieces a successful Attack takes, and when it may stop (R 1.4.1, 3.1, 3.3.3).
//! - The space of each Special Activity, and its button before, between and after the
//!   Operation's spaces (R 4.1); where Transport and Reprisal move which pieces.
//! - Where any faction may Launder, the markers and free Operations that it chooses from, and what
//!   the interrupted Operation has left afterwards (R 2.3.6).
//! - The Resources that each decision leaves, and the cube that Infiltrate takes.
//! - Which factions may open a removal or a Resource transfer while the Event is open, and which
//!   pieces each may return or close (R 1.4.1, 1.4.5, 1.5.1).
//!
//! Not compared here: what follows the first planned move of March, Garrison or Sweep; how
//! many pieces or which faces move, except in Transport and Reprisal; how many cubes Train
//! places; which pieces an Assault, Bribe or Activation affects, and how many; Muscle's
//! origins; which piece Profit puts Cash under, and the Cash transfers offered after it; the
//! limits of Resource transfers, and removals during an Operation. Other tests assert much of this in positions of
//! their own.
use super::card_17_whole::{Role, Side, Turn, is_ec, menu, on_map, pieces, space};
use cuba_libre_unfolded::{
    CashHolder, Choice, Faction, GarrisonPhaseView, Kind, LaunderPhase, Observation, Space, State,
    SweepPhaseView, Terrain, TrainPhaseView,
};
use std::collections::{BTreeMap, BTreeSet};

use Faction::{Directorio, Government, M26, Syndicate};
use Kind::{Base, Casino, Guerrilla, Police, Troops};
use State::{Active, Open, Underground};

/// The Provinces and Cities that touch on the printed board, and each Economic Center with the
/// two Provinces whose boundary it covers (R 1.3), checked one by one against the board's
/// picture. The game's own list, `BORDERS` in `src/game/march.rs`, has the same 15.
const ADJACENT: [(&str, &str); 15] = [
    ("havana", "la-habana"),
    ("pinar-del-rio", "la-habana"),
    ("la-habana", "matanzas"),
    ("matanzas", "las-villas"),
    ("las-villas", "camaguey-province"),
    ("camaguey-province", "camaguey-city"),
    ("camaguey-province", "oriente"),
    ("oriente", "sierra-maestra"),
    ("sierra-maestra", "santiago"),
    ("ec-pinar-la-habana", "pinar-del-rio"),
    ("ec-pinar-la-habana", "la-habana"),
    ("ec-las-villas-camaguey", "las-villas"),
    ("ec-las-villas-camaguey", "camaguey-province"),
    ("ec-oriente-sierra", "oriente"),
    ("ec-oriente-sierra", "sierra-maestra"),
];

pub(super) fn beside(a: &str, b: &str) -> bool {
    ADJACENT.contains(&(a, b)) || ADJACENT.contains(&(b, a))
}

fn all(space: &Space, faction: Faction, kind: Kind) -> u32 {
    pieces(space, faction, kind, None)
}
fn cubes(space: &Space) -> u32 {
    all(space, Government, Troops) + all(space, Government, Police)
}
/// Pieces that count for Control: closed Casinos do not (R 1.7).
fn strength(space: &Space, faction: Faction) -> u32 {
    match faction {
        Government => cubes(space) + all(space, Government, Base),
        Syndicate => {
            all(space, Syndicate, Guerrilla) + pieces(space, Syndicate, Casino, Some(Open))
        }
        _ => all(space, faction, Guerrilla) + all(space, faction, Base),
    }
}
/// R 1.7: more pieces than every other faction together, in a City or Province.
fn controls(space: &Space, faction: Faction) -> bool {
    let others = Faction::ALL.into_iter().filter(|&f| f != faction);
    !is_ec(&space.id) && strength(space, faction) > others.map(|f| strength(space, f)).sum::<u32>()
}
fn bases(space: &Space) -> u32 {
    all(space, Government, Base) + all(space, M26, Base) + all(space, Directorio, Base)
}
fn available(view: &Observation, faction: Faction, kind: Kind) -> u32 {
    let groups = view.available.iter();
    groups
        .filter(|g| g.faction == faction && g.kind == kind)
        .map(|g| u32::from(g.count))
        .sum()
}

/// What `start` is followed by among the choices that can be made now, up to `keep` words.
fn offered(view: &Observation, start: &str, keep: usize) -> BTreeSet<String> {
    let choices = view.choices.iter().filter(|c| c.supported);
    choices
        .filter_map(|c| c.action().strip_prefix(start))
        .map(|rest| rest.split(':').take(keep).collect::<Vec<_>>().join(":"))
        .collect()
}

/// The Cash that each holder among `faction`'s Guerrillas of one face in `space` holds.
fn held(space: &Space, faction: Faction, state: State) -> Vec<u8> {
    let holders = space.cash.iter();
    holders
        .filter(|h| (h.faction, h.kind, h.state) == (faction, Guerrilla, state))
        .map(|h| h.cash)
        .collect()
}

/// How ids name each pick of 1 Underground Guerrilla of `faction` in `space`. The faction selects
/// its own (R 3.1), and Guerrillas are alike but for their Cash (R 4.5.2): one that holds none is
/// not named, the first holder of each amount is, and nothing is where all are alike.
fn picks(space: &Space, faction: Faction) -> Vec<String> {
    let held = held(space, faction, Underground);
    let bare = pieces(space, faction, Guerrilla, Some(Underground)) > held.len() as u32;
    let first = (0..held.len()).filter(|&k| !held[..k].contains(&held[k]));
    let holders = first.map(|k| format!(":holder:{}", k + 1));
    let found: Vec<String> = bare.then(String::new).into_iter().chain(holders).collect();
    match found.len() {
        1 => vec![String::new()],
        _ => found,
    }
}

fn spaces(view: &Observation, legal: impl Fn(&Space) -> bool) -> BTreeSet<String> {
    let spaces = view.spaces.iter().filter(|space| legal(space));
    spaces.map(|space| space.id.clone()).collect()
}

/// Every number of each group of its own pieces that `faction` may return to Available while it
/// executes (R 1.4.1), and for the Syndicate also each open Casino it may close (R 1.4.5).
fn returns(view: &Observation, faction: Faction) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for space in &view.spaces {
        for group in space.pieces.iter().filter(|g| g.faction == faction) {
            let name = match (group.kind, group.state) {
                (Troops, _) => "troops",
                (Police, _) => "police",
                (Base, _) => "base",
                (Guerrilla, Active) => "active",
                (Guerrilla, _) => "underground",
                (Casino, Open) => "open-casino",
                (Casino, _) => "closed-casino",
            };
            for n in 1..=group.count {
                found.insert(format!("remove:{}:{name}:{n}", space.id));
                if name == "open-casino" {
                    found.insert(format!("close-casino:{}:{name}:{n}", space.id));
                }
            }
        }
    }
    found
}

/// One comparison between the game and the rules, or the local policy cited at its place.
pub(super) struct Compared {
    /// What is compared.
    pub(super) what: String,
    /// What the game offers, or for `follows` what a decision left in the game.
    pub(super) offered: BTreeSet<String>,
    /// What it should offer or leave.
    pub(super) legal: BTreeSet<String>,
}

/// R 3.3.1's results in `space` for `faction`, named `place:<n>`, `base:<Underground
/// replaced>` and `flip`. Placing or flipping none changes nothing and is left out.
fn rally_results(view: &Observation, faction: Faction, space: &Space) -> BTreeSet<String> {
    let own = all(space, faction, Guerrilla);
    let active = pieces(space, faction, Guerrilla, Some(Active));
    let bases_here = all(space, faction, Base);
    let population = u32::from(space.population);
    let most = match faction {
        M26 if bases_here > 0 => 2 * bases_here + 2 * population,
        Directorio if bases_here > 0 => bases_here + population,
        _ => 1,
    };
    let mut results: BTreeSet<String> = (1..=most.min(available(view, faction, Guerrilla)))
        .map(|n| format!("place:{n}"))
        .collect();
    let insurgent = matches!(faction, M26 | Directorio);
    if insurgent && own >= 2 && bases(space) < 2 && available(view, faction, Base) > 0 {
        let (least, most) = (2u32.saturating_sub(active), (own - active).min(2));
        results.extend((least..=most).map(|underground| format!("base:{underground}")));
    }
    let may_flip = if faction == Syndicate {
        pieces(space, Syndicate, Casino, Some(Open)) > 0
    } else {
        bases_here > 0
    };
    if may_flip && active > 0 {
        results.insert("flip".into());
    }
    results
}

/// The same results as the game offers them after `start`, by space.
fn offered_results(view: &Observation, start: &str) -> BTreeSet<String> {
    let mut results = BTreeSet::new();
    for rest in offered(view, start, 3) {
        match *rest.split(':').collect::<Vec<_>>().as_slice() {
            [_, "place" | "flip", "0"] => {}
            [space, "flip", ..] => {
                results.insert(format!("{space}:flip"));
            }
            [space, how, n] => {
                results.insert(format!("{space}:{how}:{n}"));
            }
            _ => {}
        }
    }
    results
}

fn results_in(
    view: &Observation,
    faction: Faction,
    legal: impl Fn(&Space) -> bool,
) -> BTreeSet<String> {
    let spaces = view.spaces.iter().filter(|space| legal(space));
    spaces
        .flat_map(|space| {
            let results = rally_results(view, faction, space).into_iter();
            results.map(|result| format!("{}:{result}", space.id))
        })
        .collect()
}

/// Whether `faction` may select `space` for a Rally (R 3.3.1).
fn rallies_at(faction: Faction, space: &Space) -> bool {
    let support = match faction {
        M26 => space.support <= 0,
        Directorio => space.support.abs() < 2,
        _ => true,
    };
    !is_ec(&space.id) && support
}

/// What `faction` may choose at its menu, by the rules' names, the Event aside: a Pass, and
/// each Operation of its aid sheet that the board gives a space (R 2.3.3–2.3.5, 3.1). Its
/// Resources close none, since it may ask for more once it executes (R 1.5.1).
pub(super) fn legal_menu(faction: Faction, limited: bool, view: &Observation) -> Vec<String> {
    let guerrilla = |state| on_map(view, faction, Guerrilla, state) > 0;
    let march = ("March", guerrilla(None));
    let terror = (
        "Terror",
        guerrilla(Some(Underground))
            || (faction == Syndicate && !limited && guerrilla(Some(Active))),
    );
    let meets_enemy = |s: &Space| {
        all(s, faction, Guerrilla) > 0 && s.pieces.iter().any(|group| group.faction != faction)
    };
    // R 3.3.1's levels. Subvert may first set a Province that Directorio Controls to Neutral
    // (R 4.1, 4.4.1), which a Limited Operation cannot (R 2.3.5).
    let subverts = |s: &Space| {
        let province = !is_ec(&s.id) && s.terrain != Terrain::City;
        faction == Directorio && !limited && province && controls(s, Directorio)
    };
    let rallies = |s: &Space| rallies_at(faction, s) || subverts(s);
    let rally = ("Rally", view.spaces.iter().any(rallies));
    let operations = match faction {
        Government => ["Train", "Garrison", "Sweep", "Assault"].map(|name| (name, true)),
        Syndicate => [
            rally,
            march,
            terror,
            ("Construct", construct_opens(view, limited)),
        ],
        _ => [
            rally,
            march,
            ("Attack", view.spaces.iter().any(meets_enemy)),
            terror,
        ],
    };
    let limited = if limited { "Limited " } else { "" };
    let operations = operations.into_iter().filter(|(_, open)| *open);
    let mut legal = vec!["Pass".to_owned()];
    legal.extend(operations.map(|(name, _)| format!("{limited}{name}")));
    legal
}

/// How an action changes the strength of each faction in a space, as `Faction::ALL` orders them.
type Changes = [i32; 4];

/// What an action does to one of Syndicate's Casinos in a space, named beside it.
#[derive(Clone, Copy, PartialEq)]
enum Turned {
    /// An open one closes in place (R 1.4.5).
    Closes,
    /// An open one returns to Available (R 1.4.1).
    Returns,
    /// A closed one returns to Available, which changes no Control (R 1.7).
    ReturnsClosed,
}
type Casinos<'a> = Option<(&'a str, Turned)>;

/// Whether Government or Syndicate Controls a City or Province with a Casino to place within
/// stacking, or a closed one to open (R 1.4.2, 3.3.5), after `changes` and what `casinos` does.
fn builds(view: &Observation, changes: &dyn Fn(&Space) -> Changes, casinos: Casinos) -> bool {
    view.spaces.iter().any(|s| {
        let here = casinos.map(|(id, turned)| (id == s.id, turned));
        builds_at(view, s, changes(s), here)
    })
}

/// The same of the space `s`. `casinos` says whether what it does is done there.
fn builds_at(
    view: &Observation,
    s: &Space,
    changes: Changes,
    casinos: Option<(bool, Turned)>,
) -> bool {
    let returns = casinos.is_some_and(|(_, turned)| turned != Turned::Closes);
    let stock = returns || available(view, Syndicate, Casino) > 0;
    let [government, m26, directorio, syndicate] =
        Faction::ALL.map(|f| strength(s, f) as i32 + changes[f.index()]);
    let here = casinos.filter(|(here, _)| *here).map(|(_, turned)| turned);
    let room = all(s, Syndicate, Casino) < 2 || here.is_some() && returns;
    let closed = pieces(s, Syndicate, Casino, Some(State::Closed))
        - u32::from(here == Some(Turned::ReturnsClosed));
    let casino = stock && room || closed > 0 || here == Some(Turned::Closes);
    !is_ec(&s.id) && casino && (government - syndicate).abs() > m26 + directorio
}

/// Whether Syndicate, with `balance`, can close Casinos and remove its own Cash for 3 Resources
/// each (R 4.5.1) so that Construct has a space and its 5 Resources. For the sake of one space it
/// may close every Casino elsewhere.
fn closes_for_construct(view: &Observation, balance: u32) -> bool {
    let open = |s: &Space| pieces(s, Syndicate, Casino, Some(Open));
    let everywhere = on_map(view, Syndicate, Casino, Some(Open));
    let cash = view.spaces.iter().flat_map(|s| &s.cash);
    let owned = cash.filter(|holder| holder.faction == Syndicate);
    let owned: u32 = owned.map(|holder| u32::from(holder.cash)).sum();
    view.spaces.iter().any(|s| {
        (0..=open(s)).any(|n| {
            let gains = everywhere - open(s) + n + owned;
            let closes = (n > 0).then_some((true, Turned::Closes));
            let changes = [0, 0, 0, -(n as i32)];
            gains > 0 && balance + 3 * gains >= 5 && builds_at(view, s, changes, closes)
        })
    })
}

/// The cubes that Muscle moves to a space: a City takes Police, a Province or Economic Center
/// Troops (R 4.5.3).
fn muscled(to: &Space) -> Kind {
    if to.terrain == Terrain::City {
        Police
    } else {
        Troops
    }
}

/// The spaces that Muscle may protect (R 4.5.3), with such a cube elsewhere.
fn muscle_spaces(view: &Observation) -> BTreeSet<String> {
    spaces(view, |s| {
        let elsewhere = on_map(view, Government, muscled(s), None) > all(s, Government, muscled(s));
        (is_ec(&s.id) || pieces(s, Syndicate, Casino, Some(Open)) > 0) && elsewhere
    })
}

/// Whether Muscle can move one cube, or two, to `to` and leave Construct a space.
fn muscle_leaves_construct(view: &Observation, to: &str) -> bool {
    let kind = muscled(space(view, to));
    let others = view.spaces.iter().filter(|s| s.id != to);
    let cubes: Vec<&str> = others
        .flat_map(|s| (0..all(s, Government, kind).min(2)).map(move |_| s.id.as_str()))
        .collect();
    let moves = |first: usize, second: usize| {
        let moved = [first, second];
        let moved = &moved[..if first == second { 1 } else { 2 }];
        let changes = |at: &Space| {
            let left = moved.iter().filter(|&&cube| cubes[cube] == at.id).count();
            let came = if at.id == to { moved.len() } else { 0 };
            [came as i32 - left as i32, 0, 0, 0]
        };
        builds(view, &changes, None)
    };
    (0..cubes.len()).any(|first| (first..cubes.len()).any(|second| moves(first, second)))
}

/// What a Bribe in `s` may do to the strengths there (R 4.5.4): up to 2 cubes removed, up to 2
/// Guerrillas removed or turned over, or an enemy Base removed. The 2 Guerrillas are not of two
/// enemy factions that each have another there (R 1.4.1; #845).
fn bribes(s: &Space) -> Vec<Changes> {
    let takes = |faction: Faction, count: u32| {
        let mut taken = [0; 4];
        taken[faction.index()] = -(count as i32);
        taken
    };
    let guerrillas = Faction::ALL.into_iter().flat_map(|f| {
        let there = all(s, f, Guerrilla).min(2);
        (0..there).map(move |_| f)
    });
    let guerrillas: Vec<Faction> = guerrillas.collect();
    let mut bribes = vec![];
    bribes.extend((1..=cubes(s).min(2)).map(|n| takes(Government, n)));
    for (at, &one) in guerrillas.iter().enumerate() {
        bribes.extend([[0; 4], takes(one, 1)]);
        for &two in &guerrillas[at + 1..] {
            let more = |f| f != Syndicate && all(s, f, Guerrilla) > 1;
            if one != two && more(one) && more(two) {
                continue;
            }
            let mut both = takes(one, 1);
            both[two.index()] -= 1;
            bribes.push(both);
        }
    }
    let bases = [Government, M26, Directorio].into_iter();
    bribes.extend(bases.filter(|&f| all(s, f, Base) > 0).map(|f| takes(f, 1)));
    bribes
}

/// Whether Construct has a space, or Syndicate can give it one first: by Profit, Muscle or
/// Bribe, except in a Limited Operation (R 2.3.5, 4.1), or by removing its own pieces while it
/// executes (R 1.4.1). Each step before the first paid space has to leave it one (local policy,
/// "Profit before Construct on card 20" and #215), so what only two steps would do is not there.
fn construct_opens(view: &Observation, limited: bool) -> bool {
    let at = |s: &Space, change: Changes| {
        let id = s.id.clone();
        move |other: &Space| if other.id == id { change } else { [0; 4] }
    };
    let own = |n: u32| [0, 0, 0, -(n as i32)];
    let open = |s: &Space| pieces(s, Syndicate, Casino, Some(Open));
    let removes = |s: &Space| {
        let guerrillas = [Underground, Active].into_iter().any(|state| {
            let there = pieces(s, Syndicate, Guerrilla, Some(state));
            (1..=there).any(|n| builds(view, &at(s, own(n)), None))
        });
        let casinos = (1..=open(s)).any(|n| {
            let turns = |turned| builds(view, &at(s, own(n)), Some((&s.id, turned)));
            turns(Turned::Closes) || turns(Turned::Returns)
        });
        // With every Casino on the map, a closed one returned can be placed elsewhere.
        let returned = Some((s.id.as_str(), Turned::ReturnsClosed));
        let closed = pieces(s, Syndicate, Casino, Some(State::Closed)) > 0;
        guerrillas || casinos || closed && builds(view, &|_| [0; 4], returned)
    };
    let by_bribe = |s: &Space| {
        let mut bribes = bribes(s).into_iter();
        bribes.any(|change| builds(view, &at(s, change), None))
    };
    // Profit's closing is a removal's (R 4.5.1).
    builds(view, &|_| [0; 4], None)
        || view.spaces.iter().any(removes)
        || !limited
            && (view.spaces.iter().any(by_bribe)
                || (muscle_spaces(view).iter()).any(|to| muscle_leaves_construct(view, to)))
}

/// Whether a Base exchange or a removal-time Cash/Seizure question waits to hear where Cash goes.
pub(super) fn asks_for_cash(view: &Observation) -> bool {
    view.cash_question.is_some()
        || view.choices.iter().any(|c| {
            matches!(
                c.action(),
                "paid-rally:exchange:cancel" | "rally:exchange:cancel"
            )
        })
}

/// Any faction may Launder in an Operation that has paid Resources and used no Special Activity,
/// for 1 Cash marker on a card, its own or another faction's, and the free one that it gets leads
/// to no other (R 2.3.6). It asks each other owner once at one point (local policy, #808).
pub(super) fn may_launder(turn: &Turn, view: &Observation) -> bool {
    let mut owners = view.spaces.iter().flat_map(|s| &s.cash).map(|h| h.faction);
    let cash = owners.any(|owner| !turn.asked_for_cash.contains(&owner));
    cash && turn.activity.is_none() && !turn.free && !turn.laundered
}

/// The same once `turn` has paid for something more, when it may ask every owner again.
fn may_launder_once_paid(turn: &Turn, view: &Observation) -> bool {
    let mut paid = turn.clone();
    paid.asked_for_cash.clear();
    may_launder(&paid, view)
}

/// `view` with the unspent Launder Cash marker removed when a free Operation has not committed
/// its first effect yet (R 2.3.6, 4.5.2).
fn without_unspent_launder_cash(view: &Observation) -> Observation {
    let mut out = view.clone();
    let Some(launder) = view.launder.as_ref().filter(|l| !l.spent) else {
        return out;
    };
    let Some(cash) = &launder.cash else {
        return out;
    };
    if let Some(space) = out.spaces.iter_mut().find(|s| s.id == cash.from.space) {
        let holder = |h: &CashHolder| {
            (h.faction, h.kind, h.state, h.cash)
                == (
                    cash.from.faction,
                    cash.from.kind,
                    cash.from.state,
                    cash.held,
                )
        };
        if let Some(at) = space.cash.iter().position(holder) {
            space.cash[at].cash -= 1;
            space.cash.retain(|h| h.cash > 0);
            out.cash_available += 1;
        }
    }
    out
}

/// Whether Training in the space `id` is a step after its selection: where cubes can be placed
/// (R 3.2.1), and where a Launder can come between its payment and what it pays for (#806).
pub(super) fn train_waits(turn: &Turn, view: &Observation, id: &str) -> bool {
    let there = space(view, id);
    let takes_cubes = there.terrain == Terrain::City || all(there, Government, Base) > 0;
    let cubes = available(view, Government, Troops) + available(view, Government, Police);
    takes_cubes && cubes > 0 || may_launder_once_paid(turn, view)
}

/// What the open step of an Operation has chosen, and neither paid for nor resolved:
/// Garrison (R 3.2.2), Sweep's spaces (R 3.2.3), the space that Train places cubes in, or the
/// unpaid non-EC destinations planned for a March that has paid nothing yet (R 3.3.2). Spaces of
/// Assault, Rally, Terror and Construct are paid for on the map.
pub(super) fn unresolved(turn: &Turn, view: &Observation) -> Option<String> {
    let none = turn.ahead.is_none();
    match turn.name.trim_start_matches("Limited ") {
        "Garrison" => (none && turn.paid == 0).then(|| "Garrison".into()),
        "Sweep" => {
            let chosen = &view.sweep.as_ref()?.destinations;
            (none && turn.paid == 0 && !chosen.is_empty()).then(|| "Sweep".into())
        }
        "Train" => {
            let placing = view.train.as_ref()?.placing.as_ref()?;
            none.then(|| placing.space.clone())
        }
        "March" => {
            let to: BTreeSet<&String> = turn.groups.iter().map(|(_, to)| to).collect();
            let paid_dests = to
                .into_iter()
                .filter(|to| !turn.entered.contains(*to) && !is_ec(to))
                .count();
            (none && turn.spent_resources == 0 && paid_dests > 0).then(|| "March".into())
        }
        _ => None,
    }
}

/// What [`unresolved`] costs.
pub(super) fn unresolved_price(turn: &Turn, view: &Observation) -> u32 {
    match unresolved(turn, view).as_deref() {
        None => 0,
        Some("Sweep") => {
            let spaces = view.sweep.as_ref().unwrap().destinations.len() as u32;
            spaces * u32::from(view.alliance.coin_cost())
        }
        Some("March") => {
            let to: BTreeSet<&String> = turn.groups.iter().map(|(_, to)| to).collect();
            to.into_iter()
                .filter(|to| !turn.entered.contains(*to) && !is_ec(to))
                .count() as u32
        }
        Some(_) => u32::from(view.alliance.coin_cost()),
    }
}

/// The choices of the Launder that `turn` opened, and who makes each: a Cash marker that its
/// faction owns (R 4.5.2) or a request to another owner; while `asked` decides, one of that
/// faction's markers or none, and the withdrawal (R 2.3.6, #808); or the free Limited Operation of
/// any legal type except Construct (R 2.3.5–6, 3.1.2, 3.3.5). Before it, no Launder after all
/// (#806, #807).
pub(super) fn launder_menu(turn: &Turn, asked: Option<Faction>, view: &Observation) -> Compared {
    let actor = turn.actor;
    let choosing_op = view
        .launder
        .as_ref()
        .is_some_and(|l| l.phase == LaunderPhase::ChoosingOperation);
    let (offered, legal) = if choosing_op {
        let choices = view.choices.iter().filter(|c| c.supported);
        let offered: BTreeSet<String> = choices
            .map(Choice::action)
            .filter(|id| !id.starts_with("cash-transfer:"))
            .map(|id| {
                if id == "launder:back" {
                    id.to_owned()
                } else {
                    menu(Role::AfterOperation, id).unwrap_or_else(|_| id.to_owned())
                }
            })
            .collect();
        let has_free_rally = |actor: Faction| -> bool {
            let avail_g = available(view, actor, Guerrilla) > 0;
            let avail_b = available(view, actor, Base) > 0;
            view.spaces.iter().any(|s| {
                let excluded = match actor {
                    M26 => s.terrain == Terrain::EconomicCenter || s.support > 0,
                    Directorio => s.terrain == Terrain::EconomicCenter || s.support.abs() == 2,
                    Syndicate => s.terrain == Terrain::EconomicCenter,
                    Government => true,
                };
                if excluded {
                    return false;
                }
                let flip = if actor == Syndicate {
                    pieces(s, Syndicate, Casino, Some(Open)) > 0
                } else {
                    all(s, actor, Base) > 0
                };
                let exchange = actor != Syndicate
                    && avail_b
                    && all(s, actor, Guerrilla) >= 2
                    && (all(s, Government, Base)
                        + all(s, M26, Base)
                        + all(s, Directorio, Base)
                        + all(s, Syndicate, Casino))
                        < 2;
                avail_g || flip || exchange
            })
        };
        let legal: BTreeSet<String> = legal_menu(actor, true, view)
            .into_iter()
            .filter(|name| {
                name != "Pass"
                    && name != "Limited Construct"
                    && (name != "Limited Rally" || has_free_rally(actor))
            })
            .chain(["launder:back".to_owned()])
            .collect();
        (offered, legal)
    } else {
        let choices = view.choices.iter().filter(|c| c.supported);
        let choices = choices.filter(|c| !c.action().starts_with("cash-transfer:"));
        let offered = choices.map(|c| format!("{}: {}", c.owner.name(), c.action()));
        let payer = asked.unwrap_or(actor);
        // Each group's holders are numbered from 1, and only the first of those alike is offered.
        let mut owned = vec![];
        for s in &view.spaces {
            let mut groups: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
            for holder in s.cash.iter().filter(|holder| holder.faction == payer) {
                let piece = cash_piece(holder.kind, holder.state);
                let held = groups.entry(piece).or_default();
                let alike = held.contains(&holder.cash);
                held.push(holder.cash);
                if !alike {
                    let (owner, slug, n) = (payer.name(), payer.slug(), held.len());
                    owned.push(format!("{owner}: launder:cash:{}:{slug}:{piece}:{n}", s.id));
                }
            }
        }
        let others = Faction::ALL.into_iter().filter(|owner| {
            let mut held = view.spaces.iter().flat_map(|s| &s.cash);
            *owner != actor
                && !turn.asked_for_cash.contains(owner)
                && held.any(|holder| holder.faction == *owner)
        });
        let beside: Vec<String> = match asked {
            Some(asked) => vec![
                format!("{}: launder:decline", asked.name()),
                format!("{}: withdraw-request", actor.name()),
            ],
            None => others
                .map(|owner| format!("{}: launder:ask:{}", actor.name(), owner.slug()))
                .chain([format!("{}: launder:back", actor.name())])
                .collect(),
        };
        (offered.collect(), owned.into_iter().chain(beside).collect())
    };
    Compared {
        what: format!("{}'s Launder", actor.name()),
        offered,
        legal,
    }
}

/// A piece that holds Cash, as choice ids name it.
pub(super) fn cash_piece(kind: Kind, state: State) -> &'static str {
    match (kind, state) {
        (Troops, _) => "troops",
        (Police, _) => "police",
        (Guerrilla, Active) => "active",
        _ => "underground",
    }
}

/// What the decision `action` does at once by the rules, `before` and `after` it: the
/// Resources it leaves, and the cube Infiltrate takes. `card_17_whole` checks what a Resource
/// transfer moves.
pub(super) fn follows(
    turn: Option<&Turn>,
    before: &Observation,
    action: &str,
    after: &Observation,
) -> Vec<Compared> {
    let words: Vec<&str> = action.split(':').collect();
    if matches!(words[0], "give" | "authorize") {
        return vec![];
    }
    // R 3.1.2: a free Operation costs nothing. What was paid for before a Launder is paid.
    let free = turn.is_some_and(|turn| turn.free || turn.ahead.is_some());
    let cost = if free {
        0
    } else {
        i32::from(before.alliance.coin_cost())
    };
    let entry = |id: &str| i32::from(!is_ec(id));
    let actor = turn.map_or(before.owner, |turn| turn.actor);
    let name = turn.map_or_else(|| actor.name(), |turn| &turn.name);
    let mut worked = before.resources.map(i32::from);
    // What is paid or received for, and how much.
    let (what, change) = match (turn, words.as_slice()) {
        // R 2.3.3.
        (None, [.., "pass"]) => ("a Pass", if actor == Government { 3 } else { 1 }),
        (Some(_), ["launder", "assault", _]) => ("an Assault space before a Launder", -cost),
        (Some(_), ["launder", "rally", _]) => ("a Rally space before a Launder", -1),
        (Some(_), ["launder", "terror", _]) => ("a Terror space before a Launder", -1),
        (Some(_), ["launder", "construct", _]) => ("a Construct space before a Launder", -5),
        (Some(turn), ["launder"]) => (
            "what a Launder comes before",
            -(unresolved_price(turn, before) as i32),
        ),
        (None, _) => ("a decision without a price", 0),
        // R 3.3.1–3.3.5.
        // A Base exchange that asks where its Cash goes pays once that is answered.
        (Some(_), ["paid-rally", _, "base", ..]) if asks_for_cash(after) => ("a question", 0),
        (Some(_), ["paid-rally", "exchange", "commit"]) => {
            ("a Rally space", if free { 0 } else { -1 })
        }
        (Some(_), ["paid-rally", _, "place" | "flip" | "base", ..]) => {
            ("a Rally space", if free { 0 } else { -1 })
        }
        (Some(turn), ["march", "finish" | "resolve-plan"]) => {
            let to: BTreeSet<&String> = turn.groups.iter().map(|(_, to)| to).collect();
            let new = to.into_iter().filter(|to| !turn.entered.contains(*to));
            let price = if turn.free {
                0
            } else {
                -new.map(|to| entry(to)).sum::<i32>()
            };
            ("March's destinations", price)
        }
        (Some(_), ["attack", id]) if before.spaces.iter().any(|s| s.id == *id) => {
            ("an Attack space", if free { 0 } else { -1 })
        }
        (Some(_), ["terror", id, ..]) if *id != "finish" => {
            ("a Terror space", if free { 0 } else { -entry(id) })
        }
        (Some(_), ["construct", _, _]) => ("a Construct space", if free { 0 } else { -5 }),
        // R 3.2.1–3.2.4 and the US Alliance track (R 6.3.1). This build takes a Train space's
        // payment once its cubes are placed, or at once where it takes none. Where a Launder is
        // possible it always waits, and the Launder's row may take it first (R 2.3.6).
        (Some(turn), ["train", "select", id]) => {
            let waits = train_waits(turn, before, id);
            ("a Train space", if waits { 0 } else { -cost })
        }
        (Some(_), ["train", "place", "confirm"]) => ("a Train space", -cost),
        (Some(_), ["garrison", "commit-moves"]) => ("Garrison", -cost),
        // R 3.2.3 prices each space. That all are paid for together is local policy, "Mid-Sweep
        // Transport does not add new Sweep destinations after commitment".
        (Some(_), ["sweep", "commit"]) => {
            let destinations = before
                .sweep
                .as_ref()
                .map_or(0, |sweep| sweep.destinations.len());
            ("Sweep's spaces", -cost * destinations as i32)
        }
        (Some(_), ["assault", space, _, ..]) if !matches!(*space, "cash" | "seize") => {
            ("an Assault space", -cost)
        }
        // R 6.3.2.
        (Some(_), ["train", "civic", "step"] | ["train", "civic", "space", _]) => {
            ("Civic Action", -4)
        }
        // R 4.3.3: the chosen target pays, even what 26July loses above 49.
        (Some(_), ["kidnap", "roll"]) => {
            let target = before.kidnap_stakes.as_ref().unwrap().target.index();
            let die = i32::from(after.kidnap.as_ref().unwrap().die);
            let taken = die.min(worked[target]);
            worked[target] -= taken;
            ("Kidnap", taken)
        }
        // R 4.3.3: a target that holds Cash there gives 1 marker and no Resources.
        (Some(_), ["kidnap", "ransom", ..]) => ("a Cash Ransom", 0),
        // R 4.4.1.
        (Some(_), ["subvert", id]) if *id != "cancel" => {
            ("Subvert", i32::from(space(before, id).population))
        }
        // R 4.5.1: 3 for each Casino closed and each Cash marker removed.
        (Some(_), ["profit", "commit"]) => {
            let casinos = |view| on_map(view, Syndicate, Casino, Some(Open)) as i32;
            let closed = casinos(before) - casinos(after);
            let removed = i32::from(after.cash_available) - i32::from(before.cash_available);
            ("Profit", 3 * (closed + removed.max(0)))
        }
        // R 4.5.4.
        (Some(_), ["bribe", "commit"]) => ("Bribe", -3),
        (Some(_), _) => ("a decision without a price", 0),
    };
    // R 1.8: Resources stop at 49.
    let own = &mut worked[actor.index()];
    *own = (*own + change).min(49);
    let mut compared = vec![Compared {
        what: format!("{name}: Resources after {what}"),
        offered: BTreeSet::from([format!("{:?}", after.resources)]),
        legal: BTreeSet::from([format!("{worked:?}")]),
    }];
    // R 4.3.1: "Police, if any there, otherwise Troops". A replaced cube leaves an Underground
    // 26July Guerrilla.
    if let ["infiltrate", id, how @ ("remove" | "replace"), ..] = *words.as_slice()
        // While the cube's owner is asked about its Cash, it is still there (R 4.5.2).
        && !asks_for_cash(before)
        && !asks_for_cash(after)
    {
        let count = |view, more: [u32; 3]| {
            let there = space(view, id);
            let [police, troops, placed] = more;
            format!(
                "{} Police, {} Troops, {} Underground",
                all(there, Government, Police) + police,
                all(there, Government, Troops) + troops,
                pieces(there, M26, Guerrilla, Some(Underground)) + placed
            )
        };
        let police = u32::from(all(space(before, id), Government, Police) > 0);
        let replaced = u32::from(how == "replace");
        compared.push(Compared {
            what: format!("{name}: the cube that Infiltrate takes"),
            offered: BTreeSet::from([count(after, [police, 1 - police, 0])]),
            legal: BTreeSet::from([count(before, [0, 0, replaced])]),
        });
    }
    // R 4.3.3: "transfer 1 Cash marker to a 26July Guerrilla there".
    if let ["kidnap", "ransom", ..] = *words.as_slice() {
        let stakes = before.kidnap_stakes.as_ref().unwrap();
        let count = |view, [paid, taken]: [u32; 2]| {
            let cash = |of: Faction, kinds: &[Kind]| -> u32 {
                let holders = space(view, &stakes.space).cash.iter();
                let held = holders.filter(|h| h.faction == of && kinds.contains(&h.kind));
                held.map(|h| u32::from(h.cash)).sum()
            };
            format!(
                "{} {} Cash, {} 26July Cash",
                cash(stakes.target, &[Guerrilla, Troops, Police]) + paid,
                stakes.target.name(),
                cash(M26, &[Guerrilla]) + taken
            )
        };
        compared.push(Compared {
            what: format!("{name}: the marker that Cash Ransom takes"),
            offered: BTreeSet::from([count(after, [1, 0])]),
            legal: BTreeSet::from([count(before, [0, 1])]),
        });
    }
    // R 3.3.4: one Underground Guerrilla turns Active. A City or Province gets a Terror marker and
    // shifts 1 level, toward Neutral or where 26July says so toward Active Opposition; an economic
    // center gets Sabotage once. No marker is placed once all 20 are on the map.
    if let (Some(turn), ["terror", id, way @ ..]) = (turn, words.as_slice())
        && *id != "finish"
        && way != ["none"]
    {
        let spent_now = !before.launder.as_ref().is_some_and(|l| l.spent)
            && after.launder.as_ref().is_some_and(|l| l.spent);
        let eff_before = if spent_now {
            without_unspent_launder_cash(before)
        } else {
            before.clone()
        };
        let guerrillas = |view, state| pieces(space(view, id), turn.actor, Guerrilla, Some(state));
        let (was, is) = (space(&eff_before, id), space(after, id));
        // Its Cash stays with the Guerrilla that turns (R 4.5.2).
        let hides = guerrillas(before, Underground);
        let mut cash = [Underground, Active].map(|state| held(was, turn.actor, state));
        let turned = match way {
            [.., "holder", k] => k.parse::<usize>().ok(),
            // No id names it where every one holds as much.
            _ => (cash[0].len() as u32 == hides).then_some(1),
        };
        if let Some(k) = turned {
            let carried = cash[0].remove(k - 1);
            cash[1].push(carried);
        }
        let sorted = |mut cash: [Vec<u8>; 2]| {
            cash.iter_mut().for_each(|held| held.sort_unstable());
            cash
        };
        let of = |s: &Space, underground, active, cash: [Vec<u8>; 2]| {
            let Space {
                support,
                terror,
                sabotage,
                ..
            } = s;
            format!(
                "level {support}, {terror} Terror, Sabotage {sabotage}, {underground} Underground, {active} Active, Cash {:?}",
                sorted(cash)
            )
        };
        let placed = before.marker_supply.available > 0;
        let mut worked = was.clone();
        if is_ec(id) {
            worked.sabotage |= placed;
        } else {
            worked.terror += u8::from(placed);
            worked.support += match way {
                ["opposition", ..] => -i8::from(was.support > -2),
                _ => -was.support.signum(),
            };
        }
        compared.push(Compared {
            what: format!("{name}: what Terror does in its space"),
            offered: BTreeSet::from([of(
                is,
                guerrillas(after, Underground),
                guerrillas(after, Active),
                [Underground, Active].map(|state| held(is, turn.actor, state)),
            )]),
            legal: BTreeSet::from([of(&worked, hides - 1, guerrillas(before, Active) + 1, cash)]),
        });
    }
    compared
}

/// The comparisons of `view` in `turn`. A faction selects its Operation's next space
/// where the menu of that Operation is open: `transfer` is listed there and in no panel.
pub(super) fn compare(turn: &Turn, view: &Observation) -> Vec<Compared> {
    let mut compared = vec![];
    let mut add = |what: &str, offered: BTreeSet<String>, legal: BTreeSet<String>| {
        compared.push(Compared {
            what: format!("{}: {what}", turn.name),
            offered,
            legal,
        });
    };
    let has = |action: &str| view.choices.iter().any(|c| c.action() == action);
    let allowed = |action: &str| {
        let mut offered = view.choices.iter();
        offered.any(|c| c.supported && c.action() == action)
    };
    let lists = |start: &str| view.choices.iter().any(|c| c.action().starts_with(start));
    let balance = u32::from(view.resources[turn.actor.index()]);
    let limited = turn.name.starts_with("Limited");
    let operation = turn.name.trim_start_matches("Limited ");
    let open_spaces = !(limited && turn.paid > 0);
    let unselected = |space: &Space| !turn.selected.contains(&space.id);
    let province = |space: &Space| !is_ec(&space.id) && space.terrain != Terrain::City;
    let open = has("transfer") && !has("back") && !has("done-removal");
    // No Resource transfer or removal stands before the Operation's own selection.
    let selecting = view.transfer.is_none() && view.removal.is_none();
    // A group of March, Garrison or Sweep half selected: finish or cancel it first.
    let half = [
        "march:cancel-selection",
        "garrison:cancel-move",
        "sweep:cancel-move",
    ];
    let top = open && !half.into_iter().any(has) && !asks_for_cash(view);
    let cost = match turn.free {
        true => 0,
        false => u32::from(view.alliance.coin_cost()),
    };
    // What a Kidnap before its space's Terror still owes it: local policy, "Owed Terror after an
    // early Kidnap" (`docs/local-rule-policies.md`), not R 4.3.3.
    // The same policy holds Resources for the Terror space that Assassinate chose first.
    let owed_space = match turn.activity {
        Some(("Kidnap" | "Assassinate", _)) => Some(turn.from.as_str()),
        _ => None,
    };
    let owed_space = owed_space.filter(|id| !turn.selected.contains(*id));

    if turn.name.starts_with("Event") {
        let during = match turn.free_rally {
            Some(_) => "the free Rally",
            None => "the Event",
        };
        // R 1.4.1, 1.5.1: each executing faction opens both, once.
        if turn.side.is_none() {
            let opens = ["transfer", "remove"];
            let mut times: BTreeMap<(&str, &str), usize> = BTreeMap::new();
            for choice in view.choices.iter().filter(|c| c.supported) {
                let word = choice.action().rsplit(':').next().unwrap();
                if opens.contains(&word) {
                    *times.entry((choice.owner.name(), word)).or_default() += 1;
                }
            }
            let said = |((by, word), n): ((&str, &str), usize)| format!("{by} {word} x{n}");
            let legal = turn.executing().into_iter();
            add(
                &format!("side decisions during {during}"),
                times.into_iter().map(said).collect(),
                legal
                    .flat_map(|by| opens.map(|word| said(((by.name(), word), 1))))
                    .collect(),
            );
        }
        if let (Some(Side::Removal), Some(opener)) = (turn.side, turn.opener) {
            let removals = ["remove:", "close-casino:"];
            let allowed = view.choices.iter().filter(|c| c.supported);
            let listed = allowed.map(|c| c.action());
            add(
                &format!("own pieces to return during {during}"),
                listed
                    .filter(|action| removals.iter().any(|start| action.starts_with(start)))
                    // The words after the count say where a holder's Cash goes (R 4.5.2).
                    .map(|action| action.split(':').take(4).collect::<Vec<_>>().join(":"))
                    .collect(),
                returns(view, opener),
            );
        }
        if let Some((by, _)) = turn.free_rally
            && turn.side.is_none()
            && !asks_for_cash(view)
        {
            add(
                "the free Rally",
                offered_results(view, "rally:"),
                results_in(view, by, |s| all(s, by, Base) > 0 && unselected(s)),
            );
        }
        return compared;
    }
    if open && operation == "March" && turn.paid == 0 && turn.groups.is_empty() {
        let (from, to) = (&turn.origin, &turn.destination);
        if !from.is_empty() && to.is_empty() {
            add(
                "March's destination",
                offered(view, "march:destination:", 1),
                spaces(view, |s| beside(from, &s.id)),
            );
        }
    }
    if top {
        match operation {
            "Rally" => {
                let price = u32::from(!(turn.free || turn.ahead.is_some()));
                let paid = open_spaces && balance >= price;
                add(
                    "Rally",
                    offered_results(view, "paid-rally:"),
                    results_in(view, turn.actor, |s| match &turn.ahead {
                        Some(ahead) => s.id == *ahead,
                        None => paid && rallies_at(turn.actor, s) && unselected(s),
                    }),
                );
            }
            "Terror" => {
                let mut found = offered(view, "terror:", 4);
                found.remove("finish");
                let eff = if turn.free && view.launder.as_ref().is_some_and(|l| !l.spent) {
                    without_unspent_launder_cash(view)
                } else {
                    view.clone()
                };
                let legal = if let Some(ahead) = &turn.ahead {
                    let s = space(&eff, ahead);
                    if pieces(s, turn.actor, Guerrilla, Some(Underground)) == 0 {
                        BTreeSet::from([format!("{ahead}:none")])
                    } else {
                        let two = turn.actor == M26 && !is_ec(ahead) && s.support <= 0;
                        let ways: &[&str] = if two {
                            &[":opposition", ":neutral"]
                        } else {
                            &[""]
                        };
                        let picks = picks(s, turn.actor);
                        ways.iter()
                            .flat_map(|way| {
                                picks
                                    .iter()
                                    .map(|pick| format!("{ahead}{way}{pick}"))
                                    .collect::<Vec<_>>()
                            })
                            .collect()
                    }
                } else {
                    let legal_spaces = spaces(&eff, |s| {
                        let price = if turn.free {
                            0
                        } else {
                            u32::from(!is_ec(&s.id))
                        };
                        let owed = owed_space.filter(|id| *id != s.id);
                        let owed = owed.map_or(0, |id| u32::from(!is_ec(id)));
                        open_spaces
                            && unselected(s)
                            && balance >= price + owed
                            && pieces(s, turn.actor, Guerrilla, Some(Underground)) > 0
                    });
                    // 26July chooses the way that a City or Province shifts. From Support both ways
                    // lead to the same level.
                    let ways = |id: String| {
                        let two = turn.actor == M26 && !is_ec(&id) && space(&eff, &id).support <= 0;
                        let ways: &[&str] = if two {
                            &[":opposition", ":neutral"]
                        } else {
                            &[""]
                        };
                        let picks = picks(space(&eff, &id), turn.actor);
                        let named = |way: &&str| -> Vec<String> {
                            let picks = picks.iter();
                            picks.map(|pick| format!("{id}{way}{pick}")).collect()
                        };
                        ways.iter().flat_map(named).collect::<Vec<_>>()
                    };
                    legal_spaces.into_iter().flat_map(ways).collect()
                };
                add("Terror", found, legal);
            }
            "Attack" if !has("attack:roll") && !lists("attack:remove") && !has("attack:place") => {
                let mut found = offered(view, "attack:", 1);
                found.remove("finish");
                let price = u32::from(!turn.free);
                add(
                    "Attack",
                    found,
                    spaces(view, |s| {
                        let enemy = Faction::ALL
                            .into_iter()
                            .filter(|&f| f != turn.actor)
                            .any(|f| s.pieces.iter().any(|g| g.faction == f));
                        open_spaces
                            && unselected(s)
                            && balance >= price
                            && enemy
                            && all(s, turn.actor, Guerrilla) > 0
                    }),
                );
            }
            "March" if turn.paid == 0 && turn.groups.is_empty() => {
                // Moves are planned before their payment, so none is refused for its cost.
                add(
                    "March's origin",
                    offered(view, "march:origin:", 1),
                    spaces(view, |s| all(s, turn.actor, Guerrilla) > 0),
                );
            }
            "Train" if !has("train:place:confirm") => add(
                "Train",
                offered(view, "train:select:", 1),
                spaces(view, |s| {
                    open_spaces
                        && !turn.followed_up
                        && !is_ec(&s.id)
                        && unselected(s)
                        && balance >= cost
                }),
            ),
            "Assault" => add(
                "Assault",
                offered(view, "assault:", 1),
                spaces(view, |s| match &turn.ahead {
                    Some(paid) => s.id == *paid,
                    None => open_spaces && unselected(s) && balance >= cost,
                }),
            ),
            "Construct" => {
                let paid = turn.ahead.is_some() || (open_spaces && balance >= 5);
                let mut legal = BTreeSet::new();
                for s in &view.spaces {
                    if let Some(ahead) = &turn.ahead
                        && s.id != *ahead
                    {
                        continue;
                    }
                    let before_space = legal.len();
                    if paid && unselected(s) && (controls(s, Government) || controls(s, Syndicate))
                    {
                        if all(s, Syndicate, Casino) < 2 && available(view, Syndicate, Casino) > 0 {
                            legal.insert(format!("{}:place", s.id));
                        }
                        if pieces(s, Syndicate, Casino, Some(State::Closed)) > 0 {
                            legal.insert(format!("{}:open", s.id));
                        }
                    }
                    if turn.ahead.as_deref() == Some(s.id.as_str()) && legal.len() == before_space {
                        legal.insert(format!("{}:none", s.id));
                    }
                }
                add("Construct", offered(view, "construct:", 2), legal);
            }
            _ => {}
        }
    }
    // R 2.3.6: where a Launder is open, and for space-priced Operations the space that is paid for
    // first. Attack only offers Launder outside post-roll removals/placements.
    if top && !lists("attack:remove") && !has("attack:place") {
        let yes = |open: bool| BTreeSet::from([open.to_string()]);
        let may = may_launder(turn, view);
        let may_once_paid = may_launder_once_paid(turn, view);
        let price = unresolved_price(turn, view);
        let pays = price > 0 && balance >= price;
        let open = may && turn.spent_resources > 0 || may_once_paid && pays;
        add("Launder", yes(allowed("launder")), yes(open));
        match operation {
            "Assault" => {
                let ahead = may_once_paid && open_spaces && turn.ahead.is_none() && balance >= cost;
                add(
                    "a space to pay for and then Launder",
                    offered(view, "launder:assault:", 1),
                    spaces(view, |s| ahead && unselected(s)),
                );
            }
            "Rally" => {
                let ahead = may_once_paid && open_spaces && turn.ahead.is_none() && balance >= 1;
                add(
                    "a space to pay for and then Launder",
                    offered(view, "launder:rally:", 1),
                    spaces(view, |s| {
                        let has_choice = available(view, turn.actor, Guerrilla) > 0
                            || (turn.actor == Syndicate
                                && pieces(s, Syndicate, Casino, Some(Open)) > 0)
                            || (turn.actor != Syndicate && all(s, turn.actor, Base) > 0)
                            || !rally_results(view, turn.actor, s).is_empty();
                        ahead && rallies_at(turn.actor, s) && unselected(s) && has_choice
                    }),
                );
            }
            "Terror" => {
                let ahead = may_once_paid && open_spaces && turn.ahead.is_none();
                add(
                    "a space to pay for and then Launder",
                    offered(view, "launder:terror:", 1),
                    spaces(view, |s| {
                        let owed = owed_space.filter(|id| *id != s.id);
                        let owed = owed.map_or(0, |id| u32::from(!is_ec(id)));
                        ahead
                            && !is_ec(&s.id)
                            && unselected(s)
                            && balance > owed
                            && pieces(s, turn.actor, Guerrilla, Some(Underground)) > 0
                    }),
                );
            }
            "Construct" => {
                let ahead = may_once_paid && open_spaces && turn.ahead.is_none() && balance >= 5;
                add(
                    "a space to pay for and then Launder",
                    offered(view, "launder:construct:", 1),
                    spaces(view, |s| {
                        let has_plan = (all(s, Syndicate, Casino) < 2
                            && available(view, Syndicate, Casino) > 0)
                            || pieces(s, Syndicate, Casino, Some(State::Closed)) > 0;
                        ahead
                            && unselected(s)
                            && (controls(s, Government) || controls(s, Syndicate))
                            && has_plan
                    }),
                );
            }
            _ => {}
        }
    }
    if let Some(sweep) = view.sweep.as_ref().filter(|s| !s.moved) {
        let chosen = &sweep.destinations;
        if top && sweep.paid.is_none() {
            add(
                "Sweep",
                offered(view, "sweep:dest:add:", 1),
                spaces(view, |s| {
                    !is_ec(&s.id) && !chosen.contains(&s.id) && !(limited && !chosen.is_empty())
                }),
            );
        }
        if let Some(to) = &sweep.destination
            && sweep.moves.is_empty()
            && sweep.phase == SweepPhaseView::PlanningOrigin
            && selecting
        {
            add(
                "Sweep's origin",
                offered(view, "sweep:origin:", 1),
                spaces(view, |s| {
                    beside(&s.id, to) && all(s, Government, Troops) > 0
                }),
            );
        }
    }
    if let Some(garrison) = view.garrison.as_ref().filter(|g| !g.moved)
        && garrison.moves.is_empty()
    {
        if let Some(from) = &garrison.origin {
            if garrison.phase == GarrisonPhaseView::PlanningDestination && selecting {
                add(
                    "Garrison's destination",
                    offered(view, "garrison:destination:", 1),
                    spaces(view, |s| {
                        (is_ec(&s.id) || s.terrain == Terrain::City) && s.id != *from
                    }),
                );
            }
        } else if top {
            add(
                "Garrison's origin",
                offered(view, "garrison:origin:", 1),
                spaces(view, |s| cubes(s) > 0),
            );
        }
    }
    let training = |phase| {
        view.train
            .as_ref()
            .is_some_and(|train| train.phase == phase)
    };
    if training(TrainPhaseView::ChoosingBaseSpace) {
        add(
            "Train's Base",
            offered(view, "train:base:space:", 1),
            spaces(view, |s| {
                turn.selected.contains(&s.id)
                    && cubes(s) >= 2
                    && bases(s) < 2
                    && available(view, Government, Base) > 0
            }),
        );
    }
    if training(TrainPhaseView::ChoosingCivicSpace) {
        add(
            "Civic Action",
            offered(view, "train:civic:space:", 1),
            spaces(view, |s| {
                turn.selected.contains(&s.id)
                    && all(s, Government, Troops) > 0
                    && all(s, Government, Police) > 0
                    && controls(s, Government)
                    && balance >= 4
                    && (s.terror > 0 || s.support < 2)
            }),
        );
    }

    // R 4.2.1: up to 3 Troops go to any 1 other space. That at least 1 goes is local policy,
    // "Transport requires moving 1 to 3 Troops".
    if has("transport:change-origin") {
        let most = all(space(view, &turn.from), Government, Troops).min(3);
        let others = view.spaces.iter().filter(|s| s.id != turn.from);
        add(
            "where Transport moves how many Troops",
            offered(view, "transport:move:", 2),
            others
                .flat_map(|s| (1..=most).map(|n| format!("{}:{n}", s.id)))
                .collect(),
        );
    }
    // R 4.2.3: 1 Guerrilla of any faction goes to an adjacent space.
    if has("reprisal:change-space") {
        let from = space(view, &turn.from);
        let groups = from
            .pieces
            .iter()
            .filter(|g| g.kind == Guerrilla && g.count > 0);
        let groups: Vec<String> = groups
            .map(|g| {
                let face = if g.state == Active {
                    "active"
                } else {
                    "underground"
                };
                format!("{}:{face}", g.faction.slug())
            })
            .collect();
        let beside = view.spaces.iter().filter(|s| beside(&s.id, &from.id));
        add(
            "where Reprisal moves which Guerrilla",
            offered(view, "reprisal:move:", 3),
            beside
                .flat_map(|s| groups.iter().map(|group| format!("{}:{group}", s.id)))
                .collect(),
        );
    }

    // R 3.3.3: a success takes enemy pieces there one after the other, a Base after all its
    // faction's cubes or Guerrillas, and an open Casino once no Syndicate Guerrilla, Troop or
    // Police is left.
    if lists("attack:remove") {
        let attack = view.attack.as_ref().and_then(|attack| attack.open_space());
        let attacked = attack.expect("a success takes pieces in an open space");
        let there = space(view, &attacked.space);
        let mut legal = BTreeMap::new();
        for group in there.pieces.iter().filter(|g| g.faction != turn.actor) {
            let guerrillas = all(there, group.faction, Guerrilla);
            let guards = match (group.kind, group.faction) {
                (Base, Government) => cubes(there),
                (Base, _) => guerrillas,
                (Casino, _) => cubes(there) + all(there, Syndicate, Guerrilla),
                _ => 0,
            };
            if guards == 0 && (group.kind, group.state) != (Casino, State::Closed) {
                let piece = match (group.kind, group.state) {
                    (Troops, _) => "troops",
                    (Police, _) => "police",
                    (Guerrilla, Active) => "active",
                    (Guerrilla, _) => "underground",
                    (Base, _) => "base",
                    (Casino, _) => "open-casino",
                };
                let slug = group.faction.slug();
                legal.insert(format!("{slug}:{piece}"), group.faction);
            }
        }
        // R 3.3.3: "up to 2", so it may stop before either piece (#850).
        add(
            "that the Attack may take no more",
            BTreeSet::from([allowed("attack:remove-no-more").to_string()]),
            BTreeSet::from(["true".to_owned()]),
        );
        // R 1.4.1, 3.1: once it takes a piece of a faction, a second one is of that faction while it
        // can be.
        let removed = &attacked.result.as_ref().unwrap().removed;
        let first = removed.last().map(|group| group.faction);
        let owed = first.filter(|first| legal.values().any(|left| left == first));
        if let Some(owed) = owed {
            legal.retain(|_, faction| *faction == owed);
        }
        add(
            "what Attack takes",
            offered(view, "attack:remove:", 2),
            legal.into_keys().collect(),
        );
    }

    // R 4.3.2, 4.4.2: Ambush replaces the roll in the space just selected.
    if has("attack:roll") {
        let open = turn.activity.is_none()
            && !limited
            && !turn.laundered
            && pieces(
                space(view, &turn.placing),
                turn.actor,
                Guerrilla,
                Some(Underground),
            ) > 0;
        add(
            "Ambush",
            offered(view, "attack:", 3)
                .into_iter()
                .filter(|w| w.starts_with("ambush"))
                .collect(),
            (picks(space(view, &turn.placing), turn.actor).iter())
                .filter(|_| open)
                .map(|pick| format!("ambush{pick}"))
                .collect(),
        );
    }
    // R 4.3.3 and the owed Terror policy. A 1 must suffice for an early roll. Cash Ransom brings no
    // Resources, so 26July needs its own for a Terror that follows it.
    if top && operation == "Terror" && turn.actor == M26 {
        let mut legal = BTreeSet::new();
        for s in &view.spaces {
            if limited
                || turn.activity.is_some()
                || turn.laundered
                || all(s, M26, Guerrilla) <= all(s, Government, Police)
            {
                continue;
            }
            for target in [Government, Syndicate] {
                let location = if target == Government {
                    is_ec(&s.id) || s.terrain == Terrain::City
                } else {
                    pieces(s, Syndicate, Casino, Some(Open)) > 0
                };
                let ransom = s.cash.iter().any(|holder| holder.faction == target);
                let rolls = !ransom && view.resources[target.index()] > 0;
                let pays = is_ec(&s.id)
                    || turn.ahead.as_deref() == Some(s.id.as_str())
                    || balance > 0
                    || rolls;
                let early = pays && pieces(s, M26, Guerrilla, Some(Underground)) > 0;
                if location && (turn.selected.contains(&s.id) || early) {
                    legal.insert(format!("{}:{}", s.id, target.slug()));
                }
            }
        }
        let offered = view
            .choices
            .iter()
            .filter(|c| c.supported && c.action().starts_with("kidnap"))
            .map(|c| {
                let stakes = c.preview.as_ref().unwrap().kidnap.as_ref().unwrap();
                format!("{}:{}", c.space().unwrap(), stakes.target.slug())
            })
            .collect();
        add("Kidnap targets", offered, legal);
    }
    // R 4.5.1, before anything is selected in its panel.
    let casinos = |s: &Space| pieces(s, Syndicate, Casino, Some(Open)) > 0;
    let holds_cash = |s: &Space| {
        s.pieces
            .iter()
            .any(|g| g.count > 0 && !matches!(g.kind, Base | Casino))
    };
    if lists("profit:") && has("profit:leave") && !lists("profit:unselect:") {
        if lists("profit:place:") {
            add(
                "Profit places Cash",
                offered(view, "profit:place:", 1),
                spaces(view, |s| {
                    casinos(s) && holds_cash(s) && view.cash_available > 0
                }),
            );
        } else if lists("profit:close:") {
            add(
                "Profit closes Casinos",
                offered(view, "profit:close:", 1),
                spaces(view, |s| {
                    casinos(s) || s.cash.iter().any(|holder| holder.faction == Syndicate)
                }),
            );
        }
    }

    // What the first space costs, which must still be affordable after an earlier Special
    // Activity. The rules set no such condition. It is local policy: for Infiltrate and Subvert
    // "An ordinary Operation needs an executed space", for Government's three "Leaving Limited
    // Construct on card 18", and for Syndicate's three "Profit before Construct on card 20".
    let by_an_ec = |s: &Space| {
        let beside_it = |ec: &Space| is_ec(&ec.id) && beside(&ec.id, &s.id);
        view.spaces.iter().any(beside_it)
    };
    let first_space = match operation {
        "Rally" => 1,
        "March" => {
            let leaves = |s: &Space| all(s, turn.actor, Guerrilla) > 0 && by_an_ec(s);
            u32::from(!view.spaces.iter().any(leaves))
        }
        "Terror" => {
            let free = |s: &Space| {
                is_ec(&s.id)
                    && (pieces(s, turn.actor, Guerrilla, Some(Underground)) > 0
                        || (turn.actor == Syndicate
                            && pieces(s, Syndicate, Guerrilla, Some(Active)) > 0))
            };
            u32::from(!view.spaces.iter().any(free))
        }
        "Construct" => 5,
        _ => cost,
    };
    // Special Activities: each one's legal spaces, its panel's prefixes and its button.
    let near_underground = |s: &Space| {
        let underground = |s: &Space| pieces(s, M26, Guerrilla, Some(Underground)) > 0;
        underground(s)
            || view
                .spaces
                .iter()
                .any(|by| beside(&by.id, &s.id) && underground(by))
    };
    let mut activities: BTreeMap<&str, (&[&str], BTreeSet<String>)> = BTreeMap::new();
    // The Special Activities that would leave the Operation no space.
    let mut closed = BTreeSet::new();
    match (turn.actor, operation) {
        (M26, "Rally" | "March") => {
            // R 4.3.1. It names no cube as a condition of the space; that one must be there is read
            // from its procedure, "Remove or replace 1 cube in the space".
            let legal = spaces(view, |s| {
                (is_ec(&s.id) || s.support <= 0) && cubes(s) > 0 && near_underground(s)
            });
            activities.insert("infiltrate", (&["infiltrate:"], legal));
        }
        (Directorio, "Rally" | "March") => {
            // R 4.4.1.
            let legal = spaces(view, |s| province(s) && controls(s, Directorio));
            activities.insert("subvert", (&["subvert:"], legal));
        }
        (Government, _) => {
            // R 4.2.1, with a Troop to move ("Transport requires moving 1 to 3 Troops").
            let legal = spaces(view, |s| {
                (s.terrain == Terrain::City || all(s, Government, Base) > 0)
                    && all(s, Government, Troops) > 0
            });
            activities.insert("transport", (&["transport:origin:"], legal));
            if operation != "Train" {
                // R 4.2.2; US Alliance stays Firm on card 17. That a closed Casino is no target is
                // local policy, "Air Strike offers no closed Casino as its only target".
                let legal = spaces(view, |s| {
                    s.terrain != Terrain::City
                        && Faction::ALL.into_iter().any(|f| {
                            let own = all(s, f, Guerrilla);
                            pieces(s, f, Guerrilla, Some(Active)) > 0
                                || (f != Government
                                    && own == 0
                                    && (all(s, f, Base) > 0
                                        || pieces(s, f, Casino, Some(Open)) > 0))
                        })
                });
                activities.insert("air-strike", (&["air-strike:strike:"], legal));
                // R 4.2.3 names only Control. That a space without a Guerrilla qualifies is local
                // policy, "Reprisal without a Guerrilla there".
                let legal = spaces(view, |s| controls(s, Government));
                activities.insert("reprisal", (&["reprisal:space:", "reprisal:here:"], legal));
            }
        }
        (Syndicate, _) => {
            // Before Construct pays for a space, Profit and Muscle must leave it one that
            // Government or Syndicate Controls after they have changed the pieces there. The
            // rules set no such condition. It is local policy, "Profit before Construct on card
            // 20", which its paragraph "Muscle on card 17" extends to Muscle and Bribe.
            let leaves_construct = |changes: &dyn Fn(&Space) -> Changes, casinos: Casinos| {
                operation != "Construct" || turn.paid > 0 || builds(view, changes, casinos)
            };
            // The same policy for Rally: Muscle and Profit change no Guerrilla, so what they leave
            // it is a Guerrilla that is Available now, or an open Casino that Profit does not
            // close, where Syndicate turns over all its Guerrillas, be they none (R 3.3.1).
            let first_rally = operation == "Rally" && turn.paid == 0;
            let places_guerrilla = available(view, Syndicate, Guerrilla) > 0;
            let leaves_rally = |closes: Option<&Space>| {
                let kept = |s: &&Space| {
                    closes.is_none_or(|closed| {
                        closed.id != s.id || pieces(s, Syndicate, Casino, Some(Open)) > 1
                    })
                };
                !first_rally || places_guerrilla || view.spaces.iter().filter(kept).any(casinos)
            };
            // Profit and Muscle accompany Rally, March or Construct, never Terror (R 4.5.1, 4.5.3).
            if operation != "Terror" {
                let mut legal = muscle_spaces(view);
                legal.retain(|to| {
                    operation != "Construct" || turn.paid > 0 || muscle_leaves_construct(view, to)
                });
                if legal.is_empty() {
                    closed.insert("muscle");
                }
                activities.insert("muscle", (&["muscle:to:"], legal));
                if !leaves_rally(None) {
                    closed.insert("muscle");
                }
                // R 4.5.1: placing Cash needs a piece to hold it, and closing a Casino does not. A
                // closed one gives no Control. That one open Casino, or Cash that Syndicate owns, is
                // needed at all is local policy, "An empty Profit Close".
                let legal = spaces(view, |s| {
                    // Placing Cash earns nothing, so the first space's price must be there already.
                    let pays = turn.paid > 0 || balance >= first_space;
                    let unchanged = leaves_construct(&|_| [0; 4], None) && leaves_rally(None);
                    let places = pays && holds_cash(s) && view.cash_available > 0 && unchanged;
                    // "Close any Casinos desired", here and elsewhere, and remove Syndicate's own Cash.
                    let owned = s.cash.iter().any(|holder| holder.faction == Syndicate);
                    let (closes, removes) = if operation == "Construct" && turn.paid == 0 {
                        let leaves = closes_for_construct(view, balance);
                        (leaves, leaves)
                    } else {
                        (leaves_rally(Some(s)), leaves_rally(None))
                    };
                    casinos(s) && (places || closes) || owned && removes
                });
                activities.insert("profit", (&[], legal));
            }
            // R 4.5.4, for 3 Resources. Before a Rally with no Guerrilla to place or turn over,
            // only one of Syndicate's own leaves it one. Before Terror's first space, Bribe must
            // leave an affordable Underground Syndicate Guerrilla (and may flip an Active one
            // Underground to create it).
            let left_after_bribe = balance.saturating_sub(3);
            let leaves_terror = |s: &Space| {
                if operation != "Terror" || turn.paid > 0 {
                    return true;
                }
                let ug_elsewhere = view.spaces.iter().any(|at| {
                    at.id != s.id
                        && pieces(at, Syndicate, Guerrilla, Some(Underground)) > 0
                        && (left_after_bribe >= 1 || is_ec(&at.id))
                });
                if ug_elsewhere {
                    return true;
                }
                let here_affordable = left_after_bribe >= 1 || is_ec(&s.id);
                if !here_affordable {
                    return false;
                }
                let active_here = pieces(s, Syndicate, Guerrilla, Some(Active)) > 0;
                let ug_here = pieces(s, Syndicate, Guerrilla, Some(Underground));
                let other_target = cubes(s) > 0
                    || [Government, M26, Directorio]
                        .into_iter()
                        .any(|f| all(s, f, Base) > 0 || all(s, f, Guerrilla) > 0);
                active_here || ug_here >= 2 || (ug_here == 1 && other_target)
            };
            let legal = spaces(view, |s| {
                let leaves = |bribe: &Changes| {
                    let changes = |at: &Space| if at.id == s.id { *bribe } else { [0; 4] };
                    leaves_construct(&changes, None)
                };
                balance >= 3
                    && (leaves_rally(None) || all(s, Syndicate, Guerrilla) > 0)
                    && leaves_terror(s)
                    && bribes(s).iter().any(leaves)
            });
            activities.insert("bribe", (&["bribe:remove:", "bribe:flip:"], legal));
        }
        _ => {}
    }
    for (name, (panel, mut legal)) in activities {
        let left = match name {
            // R 4.4.1 adds a Province's Population to the balance.
            "subvert" => {
                let earns = legal.iter().map(|id| u32::from(space(view, id).population));
                balance + earns.max().unwrap_or(0)
            }
            // R 4.5.4.
            "bribe" => balance.saturating_sub(3),
            // R 4.5.1: +3 for each Casino closed and each of Syndicate's Cash removed.
            "profit" => {
                let cash = view.spaces.iter().flat_map(|s| &s.cash);
                let owned = cash.filter(|holder| holder.faction == Syndicate);
                let owned: u32 = owned.map(|holder| u32::from(holder.cash)).sum();
                balance + 3 * (on_map(view, Syndicate, Casino, Some(Open)) + owned)
            }
            _ => balance,
        };
        let mut affordable = turn.paid > 0 || left >= first_space;
        // The Guerrilla that Infiltrate places can March to an economic center for nothing
        // (R 3.3.2, 4.3.1), so there it may come first without Resources.
        if name == "infiltrate" && operation == "March" && !affordable {
            legal.retain(|id| by_an_ec(space(view, id)) && available(view, M26, Guerrilla) > 0);
            affordable = true;
        }
        // Open whenever it has a legal space, at any one time around the Operation's (R 4.1).
        let open = turn.activity.is_none()
            && !limited
            // R 2.3.6: Launder needs an Operation without one.
            && !turn.laundered
            && affordable
            && !legal.is_empty()
            && !closed.contains(name);
        // A question about the Cash of the piece that it removes lists no space.
        if panel.iter().any(|start| lists(start)) && !asks_for_cash(view) {
            if name == "bribe" && !turn.bribed.is_empty() {
                continue;
            }
            let found = panel.iter().flat_map(|start| offered(view, start, 1));
            let is_space = |word: &String| view.spaces.iter().any(|s| s.id == *word);
            add(name, found.filter(is_space).collect(), legal);
        } else if top && view.choices.iter().any(|c| c.action() == name) {
            let yes = |open: bool| -> BTreeSet<String> {
                open.then(|| "open".to_owned()).into_iter().collect()
            };
            let supported = view
                .choices
                .iter()
                .any(|c| c.supported && c.action() == name);
            add(&format!("{name}'s button"), yes(supported), yes(open));
        } else if top && open {
            let open = BTreeSet::from(["open".to_owned()]);
            add(&format!("{name}'s button, unlisted"), BTreeSet::new(), open);
        }
    }
    compared
}
