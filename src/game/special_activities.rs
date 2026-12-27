//! The Special Activities (R 4.1) that the panel's instructions name: Government's
//! (R 4.2), 26July's Infiltrate (R 4.3.1), Directorio's Subvert (R 4.4.1) and Syndicate's
//! (R 4.5).
use super::*;

/// A Special Activity: its inspection row on the action choice, the action that opens it
/// inside an Operation once this build plays it, and the name the panel's instructions
/// give it. Infiltrate's and Subvert's `menu` is `None`, since the words of their rows name the
/// Operations they go with. A played Special Activity can have another row where it is played, as
/// card 20's "Construct · with Profit" replaces `syndicate:profit`.
pub(crate) struct SpecialActivityEntry {
    pub menu: Option<&'static str>,
    pub open: Option<&'static str>,
    pub name: &'static str,
}

impl SpecialActivityEntry {
    /// Whether `choice`'s label names this Special Activity as an opener does: the name
    /// alone, as Government's openers read, or "Use Profit", as Syndicate's does.
    #[cfg(test)]
    pub fn labels(&self, choice: &Choice) -> bool {
        choice.label.strip_prefix("Use ").unwrap_or(&choice.label) == self.name
    }
}

/// Every Special Activity of Government and Syndicate, in their menus' order, with Infiltrate
/// and Subvert, which 26July's and Directorio's Rally and March take: the one list
/// read by the panel's instructions and the commit button's label on a refused row, except
/// Profit's opener, which has its own words (`tabletop::choice`, CODING_STANDARDS.md
/// "Special Activity instruction parity"), and by the invariant that checks them, whose
/// rustdoc says what it covers
/// (`choice_panel_briefing_and_space_reason_invariants_hold_across_explored_states`).
/// Those of Attack and Terror are not listed, so the invariant does not check them.
/// Adding one: `docs/agents/special-activities.md`.
pub(crate) const SPECIAL_ACTIVITIES: [SpecialActivityEntry; 8] = [
    SpecialActivityEntry {
        menu: Some("government:transport"),
        open: Some(transport::OPEN),
        name: "Transport",
    },
    SpecialActivityEntry {
        menu: Some("government:air-strike"),
        open: Some(air_strike::OPEN),
        name: "Air Strike",
    },
    SpecialActivityEntry {
        menu: Some("government:reprisal"),
        open: Some(reprisal::OPEN),
        name: "Reprisal",
    },
    SpecialActivityEntry {
        menu: None,
        open: Some(infiltrate::OPEN),
        name: "Infiltrate",
    },
    SpecialActivityEntry {
        menu: None,
        open: Some(subvert::OPEN),
        name: "Subvert",
    },
    SpecialActivityEntry {
        menu: Some("syndicate:profit"),
        open: Some(construct::PROFIT_USE),
        name: "Profit",
    },
    SpecialActivityEntry {
        menu: Some("syndicate:muscle"),
        open: Some(muscle::USE),
        name: "Muscle",
    },
    SpecialActivityEntry {
        menu: Some("syndicate:bribe"),
        open: Some(bribe::USE),
        name: "Bribe",
    },
];
