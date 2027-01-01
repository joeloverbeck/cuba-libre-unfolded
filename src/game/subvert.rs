//! Directorio's Subvert with Rally or March (R 4.1, 4.4.1).
use super::*;

pub(super) const OPEN: &str = "subvert";
pub(super) const CANCEL: &str = "subvert:cancel";
pub(super) const PREFIX: &str = "subvert:";
const RULE: &str = "R 4.1, 4.4.1";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Subvert {
    Selecting,
    Used(Subverted),
}

/// What a committed Subvert did. Its Province is Neutral.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Subverted {
    pub(crate) space: String,
    /// The Resources Directorio gained, which the cap can hold below the Province's
    /// Population (R 1.8).
    pub(crate) gained: u8,
}

/// Whether `action` resolves Subvert in a space (not opening or leaving it).
pub(super) fn resolves(action: &str) -> bool {
    action.starts_with(PREFIX) && action != CANCEL
}

impl Game {
    pub(crate) fn selecting_subvert(&self) -> bool {
        self.operations.subvert() == Some(&Subvert::Selecting)
    }

    pub(super) fn subverted(&self) -> bool {
        matches!(self.operations.subvert(), Some(Subvert::Used(_)))
    }

    /// Why `space` cannot be Subverted now, read from the board as it stands (R 1.7).
    fn subvert_refusal(space: &Space) -> Option<&'static str> {
        if matches!(space.terrain, Terrain::City | Terrain::EconomicCenter) {
            Some("Subvert needs a Province.")
        } else if space.control() != Some(Faction::Directorio) {
            Some("Directorio does not Control this Province.")
        } else {
            None
        }
    }

    /// The map tag's one-line reason, a short phrase like the other Operations' ("No
    /// enemy piece"). [`Self::subvert_refusal`]'s sentences stay in `apply_subvert`'s
    /// execution guard; the checked submission never reaches it for an unoffered space,
    /// refusing it as a stale or unknown choice.
    pub(super) fn subvert_reason(&self, space: &Space) -> String {
        if matches!(space.terrain, Terrain::City | Terrain::EconomicCenter) {
            "Not a Province".into()
        } else if space.control() != Some(Faction::Directorio) {
            "No Directorio Control".into()
        } else {
            format!("Subvert · +{}", resources(self.subvert_gain(space)))
        }
    }

    /// Whether this action may still use Subvert. Callers check the Operation, Limited status
    /// and targets.
    pub(super) fn may_use_subvert(&self) -> bool {
        self.operations.subvert().is_none()
    }

    /// The Provinces that Subvert may choose now.
    fn subvert_targets(&self) -> impl Iterator<Item = &Space> {
        (self.spaces.iter()).filter(|space| Self::subvert_refusal(space).is_none())
    }

    /// Whether Directorio may still use Subvert and Controls a Province for it (R 4.4.1).
    pub(super) fn may_subvert_a_province(&self) -> bool {
        self.may_use_subvert() && self.subvert_targets().next().is_some()
    }

    fn subvert_gain(&self, space: &Space) -> u8 {
        let balance = self.resources[Faction::Directorio.index()];
        balance.saturating_add(space.population).min(RESOURCE_CAP) - balance
    }

    /// The Subvert offer inside Directorio's Rally or March. A Limited Operation takes
    /// no Special Activity (R 2.3.5), so there the offer states its refusal.
    /// `space_possible` reports whether the accompanying Operation can still execute a
    /// space once Directorio holds that many more Resources.
    pub(super) fn subvert_offer(
        &self,
        limited: bool,
        space_possible: impl Fn(u8) -> bool,
    ) -> Option<Choice> {
        if !self.may_use_subvert() {
            return None;
        }
        if let Some(refused) = self.closed_by_launder(OPEN, "Subvert") {
            return Some(refused);
        }
        if limited {
            return Some(
                self.offer(
                    OPEN,
                    "Subvert",
                    false,
                    "R 2.3.5, 4.1, 4.4.1",
                    "A Limited Operation takes no Special Activity.",
                )
                .refused_as(Refusal::Rules),
            );
        }
        // As Infiltrate does, Subvert is offered once a target exists: Control is read
        // when it executes, so a Rally space or March move can create one (R 1.7).
        let targets: Vec<&Space> = self.subvert_targets().collect();
        if targets.is_empty() {
            return None;
        }
        let possible = targets
            .iter()
            .any(|space| space_possible(self.subvert_gain(space)));
        let mut choice = self.offer(
            OPEN,
            "Subvert",
            possible,
            RULE,
            if possible {
                "Choose one Directorio-Controlled Province on the map: add its Population to Directorio Resources and set it to Neutral."
            } else {
                "Keep an affordable accompanying Operation space before committing Subvert."
            },
        )
        .refused_as(Refusal::Rules);
        if !possible && self.balance_after_transfers(Faction::Directorio) > 0 {
            choice.needs_transfer();
        }
        Some(choice)
    }

    pub(super) fn subvert_choices(&self) -> Vec<Choice> {
        let before = self.resources[Faction::Directorio.index()];
        let support = total_support(&self.spaces);
        let opposition = total_opposition(&self.spaces);
        let mut choices: Vec<Choice> = self
            .subvert_targets()
            .map(|space| {
                let gain = self.subvert_gain(space);
                let neutral = space.opinion_contribution_at(0);
                let now = space.opinion_contribution();
                let totals = Self::fangio_totals_line(
                    space.population,
                    support,
                    support - now.support + neutral.support,
                    opposition,
                    opposition - now.opposition + neutral.opposition,
                );
                let cap = if gain < space.population {
                    format!(" (the cap of {RESOURCE_CAP})")
                } else {
                    String::new()
                };
                self.offer(
                    &format!("{PREFIX}{}", space.id),
                    format!("Subvert · +{} · Neutral", resources(gain)),
                    true,
                    RULE,
                    format!(
                        "Directorio Resources {before} → {}{cap}. {}: {} → Neutral. {totals}",
                        before + gain,
                        space.name,
                        support_level(space.support),
                    ),
                )
                .at(&space.id, true)
            })
            .collect();
        choices.push(self.offer(
            CANCEL,
            "Back to Operation",
            true,
            RULE,
            "Return to the Operation.",
        ));
        choices
    }

    pub(super) fn apply_subvert(&mut self, action: &str) -> Result<(), String> {
        let target = action
            .strip_prefix(PREFIX)
            .ok_or("Unknown Subvert choice.")?;
        let index = self
            .spaces
            .iter()
            .position(|space| space.id == target)
            .ok_or("Unknown Subvert space.")?;
        if let Some(reason) = Self::subvert_refusal(&self.spaces[index]) {
            return Err(reason.into());
        }
        let gain = self.subvert_gain(&self.spaces[index]);
        self.resources[Faction::Directorio.index()] += gain;
        self.spaces[index].support = 0;
        let done = Subverted {
            space: target.to_owned(),
            gained: gain,
        };
        self.operations
            .set_activity(Activity::Subvert(Subvert::Used(done)));
        self.operations.place_activity_after_its_steps();
        self.operations.mark_side_effect();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R 1.8 caps Resources at 49. Card 17's played routes cannot bring Directorio near
    /// it (every faction's Resources together total about 26), so this prepared
    /// position starts Directorio at 49 after 26July's Pass.
    #[test]
    fn subvert_at_the_resource_cap_still_sets_the_province_neutral() {
        let mut game = Game::opening();
        for action in ["pass", paid_rally::START] {
            game.apply(action).unwrap();
        }
        game.resources[Faction::Directorio.index()] = RESOURCE_CAP;
        game.apply(OPEN).unwrap();
        let offer = game
            .subvert_choices()
            .into_iter()
            .find(|choice| choice.action() == "subvert:camaguey-province")
            .unwrap();
        assert_eq!(offer.label, "Subvert · +0 Resources · Neutral");
        assert!(offer.explanation.contains("49 → 49 (the cap of 49)"));
        game.apply("subvert:camaguey-province").unwrap();
        assert_eq!(game.resources[Faction::Directorio.index()], RESOURCE_CAP);
        let camaguey = game
            .spaces
            .iter()
            .find(|s| s.id == "camaguey-province")
            .unwrap();
        assert_eq!(camaguey.support, 0);
    }
}
