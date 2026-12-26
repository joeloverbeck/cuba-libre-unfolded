//! The integration tests, as one test binary. Each module used to be its own binary;
//! together they link the Bevy-built library once instead of sixteen times, and
//! their tests share one parallel libtest pool. The native regressions stay in
//! `tests/native.rs`, a separate binary that `scripts/native` runs with `--ignored`.
//!
//! Run one module with a name filter, e.g.
//! `cargo test --locked --test integration seat_brief::`.

/// The task's reachable states, which `honest_hints` and `seat_reference` share. It
/// is loaded once here: Clippy refuses one file loaded as two modules of a binary.
#[path = "../support/explore.rs"]
mod explore;
/// The opening's inspection-only option, which the native tests activate too.
#[path = "../support/inspection_only.rs"]
mod inspection_only;
/// The longest actions, which the native tests play too.
#[path = "../support/longest.rs"]
mod longest;
/// The named played routes, which the played-route dump (`tests/route_dump.rs`) replays too.
/// The dump reads every route's name; these tests play some routes and decisions.
#[allow(dead_code)]
#[path = "../support/routes.rs"]
mod routes;
#[path = "../support/session.rs"]
mod session;
#[path = "../support/terror_chosen.rs"]
mod terror_chosen;
/// The positions from which a faction asks for Resources, which the table's tests play too.
#[path = "../support/waiting_requests.rs"]
mod waiting_requests;
// Not unused: `explore`, `longest` and `terror_chosen` take these from their includer,
// through `super::`.
use cuba_libre_unfolded::{Attack, Choice, Faction, Game, Observation, Operation, TransferChoice};
use terror_chosen::terror_chosen;
/// The longest actions' seed: its Kidnap die is a 3.
const SEED: u64 = 5;

mod action_choice;
mod admission;
mod assault;
mod assault_side;
mod available_forces;
mod back_after_transfer;
mod card_17_advance;
mod card_17_air_strike;
mod card_17_assault;
mod card_17_bribe;
mod card_17_cash_transfer;
mod card_17_construct;
mod card_17_directorio_attack;
mod card_17_directorio_rally;
mod card_17_garrison;
mod card_17_infiltrate;
mod card_17_legal;
mod card_17_march;
mod card_17_muscle;
mod card_17_passes;
mod card_17_rally;
mod card_17_reprisal;
mod card_17_seats;
mod card_17_shaded;
mod card_17_subvert;
mod card_17_sweep;
mod card_17_syndicate_rally;
mod card_17_syndicate_refusals;
mod card_17_terror;
mod card_17_train;
mod card_17_transport;
mod card_17_unshaded;
mod card_17_whole;
mod card_17_worked;
mod card_facts;
mod card_scoped_state;
mod cash_transfer;
mod cash_wad;
mod change_texts;
mod construct_transfers;
mod editions;
mod eligibility;
mod faction_seats;
mod fangio_advance;
mod fangio_pass;
mod fangio_rally;
mod fangio_shaded;
mod fangio_side;
mod fangio_unshaded;
mod focus_mark;
mod gltf;
mod highlights;
mod honest_hints;
mod kidnap;
mod kidnap_die;
mod main_view;
mod map_targets;
mod marker_supply;
mod moved_pieces;
mod open_operation;
mod persistence;
mod pile_tags;
mod piles;
mod play;
mod player_client;
mod player_folders;
mod popover;
mod position;
mod previews;
mod random_play;
mod raul;
mod removal;
mod reports;
mod save_quit;
mod seat_brief;
mod seat_briefs;
mod seat_reference;
mod sequence_record;
mod session_costs;
mod syndicate_card_20;
mod terror;
mod terror_token;
mod the_twelve_side;
mod transfers;
mod withdrawal;
