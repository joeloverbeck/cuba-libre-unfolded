//! The Special Activities (R 4.1) that the panel's instructions name: Government's
//! (R 4.2) and Syndicate's (R 4.5).
use super::*;

/// A Special Activity: its inspection row on the action choice, the action that opens it
/// inside an Operation once this build plays it, and the name the panel's instructions
/// give it. A played Special Activity can have another row where it is played, as
/// card 20's "Construct · with Profit" replaces `syndicate:profit`.
pub(crate) struct SpecialActivityEntry {
    pub menu: &'static str,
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

/// Every Special Activity of Government and Syndicate, in their menus' order: the one list
/// read by the panel's instructions and the commit button's label on a refused row, except
/// Profit's opener, which has its own words (`tabletop::choice`, CODING_STANDARDS.md
/// "Special Activity instruction parity"), and by the invariant that checks them, whose
/// rustdoc says what it covers
/// (`choice_panel_briefing_and_space_reason_invariants_hold_across_explored_states`).
/// 26July's and Directorio's are not listed.
/// Adding one: `docs/agents/special-activities.md`.
pub(crate) const SPECIAL_ACTIVITIES: [SpecialActivityEntry; 6] = [
    SpecialActivityEntry {
        menu: "government:transport",
        open: Some(transport::OPEN),
        name: "Transport",
    },
    SpecialActivityEntry {
        menu: "government:air-strike",
        open: Some(air_strike::OPEN),
        name: "Air Strike",
    },
    SpecialActivityEntry {
        menu: "government:reprisal",
        open: Some(reprisal::OPEN),
        name: "Reprisal",
    },
    SpecialActivityEntry {
        menu: "syndicate:profit",
        open: Some(construct::PROFIT_USE),
        name: "Profit",
    },
    SpecialActivityEntry {
        menu: "syndicate:muscle",
        open: Some(muscle::USE),
        name: "Muscle",
    },
    SpecialActivityEntry {
        menu: "syndicate:bribe",
        open: Some(bribe::USE),
        name: "Bribe",
    },
];
