//! The free Operation granted by Alberto Bayo's unshaded text.
use super::cash::{Pick, Piece, cash_words};
use super::rally_exchange::{PendingExchange, exchange_rows};
use super::*;

/// What the ids of the free Rally's choices begin with.
pub(super) const PREFIX: &str = "rally:";

/// One resolution per qualifying space, in the beneficiary's chosen order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rally {
    pub beneficiary: Faction,
    pub resolutions: Vec<RallyResolution>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub pending_exchange: Option<PendingExchange>,
}

impl Rally {
    pub(crate) fn remaining_spaces<'a>(
        &'a self,
        spaces: &'a [Space],
    ) -> impl Iterator<Item = &'a Space> {
        rally_spaces(spaces, self.beneficiary)
            .filter(|space| !self.resolutions.iter().any(|step| step.space == space.id))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RallyResolution {
    pub space: String,
    pub action: RallyAction,
    /// Resources paid for this space: 1 for a paid Rally, 0 for a free Rally (R 3.1.2, 3.3.1).
    pub paid: u8,
    /// Cash movements committed atomically with a Base exchange (R 4.5.2).
    pub cash_moves: Vec<ReturnedCash>,
    /// Cash markers carried Underground by flipped Guerrillas (R 4.5.2).
    pub carried_cash: u8,
}

impl RallyResolution {
    pub fn simple(space: String, action: RallyAction) -> Self {
        Self {
            space,
            action,
            paid: 0,
            cash_moves: vec![],
            carried_cash: 0,
        }
    }
}

/// R 3.3.1 gives a choice of procedure in each qualifying space, with the affected
/// piece counts its description names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum RallyAction {
    Place(u8),
    FlipUnderground(u8),
    ReplaceWithBase { underground: u8, active: u8 },
}

impl RallyResolution {
    fn id(&self) -> String {
        let method = match self.action {
            RallyAction::Place(count) => format!("place:{count}"),
            RallyAction::FlipUnderground(_) => "flip".into(),
            RallyAction::ReplaceWithBase { underground, .. } => format!("base:{underground}"),
        };
        format!("{PREFIX}{}:{method}", self.space)
    }

    /// A free Rally space as a DONE item (spec #353, #365): the space and what Rally
    /// did there with `beneficiary`'s pieces, since the list is the Event's executor's
    /// (the final review's W2): "Sierra Maestra · placed 2 Underground 26July
    /// Guerrillas". None when it changed nothing (a placement of none, or no flip): a
    /// rule note says so ([`RallyResolution::free_note`], W3).
    pub fn free_done(&self, space_name: &str, beneficiary: Faction) -> Option<ResultItem> {
        let f = beneficiary.name();
        let did = match self.action {
            RallyAction::Place(0) | RallyAction::FlipUnderground(0) => return None,
            RallyAction::Place(1) => format!("placed 1 Underground {f} Guerrilla"),
            RallyAction::Place(count) => format!("placed {count} Underground {f} Guerrillas"),
            RallyAction::FlipUnderground(1) => format!("flipped 1 {f} Guerrilla Underground"),
            RallyAction::FlipUnderground(count) => {
                format!("flipped {count} {f} Guerrillas Underground")
            }
            RallyAction::ReplaceWithBase {
                underground,
                active,
            } => format!(
                "replaced {underground} Underground and {active} Active {f} Guerrillas with a {f} Base"
            ),
        };
        let line = self.action.line(space_name, beneficiary);
        Some(ResultItem::new(format!("{space_name} · {did}")).drawn(line))
    }

    /// A free Rally space that changed nothing, or a flip that carried Cash Underground, as a rule
    /// note: "Sierra Maestra: 26July chose to place 0 Guerrillas, so no piece moved."
    pub fn free_note(&self, space_name: &str, beneficiary: Faction) -> Option<String> {
        let f = beneficiary.name();
        match self.action {
            RallyAction::Place(0) => Some(format!(
                "{space_name}: {f} chose to place 0 Guerrillas, so no piece moved."
            )),
            RallyAction::FlipUnderground(0) => {
                Some(format!("{space_name}: no {f} Guerrilla changed face."))
            }
            _ => self.carried_note(space_name, beneficiary),
        }
    }

    /// Cash movements committed atomically with a Base exchange, one DONE item per
    /// returned holder (spec #353, R 4.5.2).
    pub fn cash_done(&self) -> Vec<ResultItem> {
        self.cash_moves
            .iter()
            .map(|moved| results::cash_item(&moved.space, moved.cash, &moved.destination))
            .collect()
    }

    /// The Cash that a flip carried Underground, as a rule note.
    pub fn carried_note(&self, space_name: &str, faction: Faction) -> Option<String> {
        let RallyAction::FlipUnderground(n) = self.action else {
            return None;
        };
        (self.carried_cash > 0).then(|| {
            format!(
                "{space_name}: {} moved Underground with {name}'s {} and stays {name}'s (R 4.5.2).",
                cash_words(self.carried_cash),
                if n == 1 { "Guerrilla" } else { "Guerrillas" },
                name = faction.name(),
            )
        })
    }
}

/// The space and the procedure that `step` names: `<space>:place:<n>`, `<space>:flip:<n>`, or
/// `<space>:base:<n>` for `n` Underground Guerrillas of the 2 that a Base replaces.
pub(super) fn procedure(step: &str) -> Option<(&str, RallyAction)> {
    let (space, method) = step.split_once(':')?;
    let (procedure, amount) = method.split_once(':')?;
    let amount: u8 = amount.parse().ok()?;
    let action = match procedure {
        "place" => RallyAction::Place(amount),
        "base" if amount <= 2 => RallyAction::ReplaceWithBase {
            underground: amount,
            active: 2 - amount,
        },
        "flip" => RallyAction::FlipUnderground(amount),
        _ => return None,
    };
    Some((space, action))
}

/// `faction`'s Guerrillas of one face.
pub(super) fn guerrilla(faction: Faction, state: State) -> Piece {
    (faction, Kind::Guerrilla, state)
}

impl RallyAction {
    /// Whether the procedure moves or flips any piece: placing none, or flipping
    /// none, changes nothing.
    pub(crate) fn changes(self) -> bool {
        !matches!(self, Self::Place(0) | Self::FlipUnderground(0))
    }

    /// The action's line of pieces in `space`, `faction` being the one whose pieces Rally.
    pub(super) fn line(self, space: &str, faction: Faction) -> PieceLine {
        let guerrillas = |faces| PieceLine::new(space, Shown::guerrillas(faction, faces));
        match self {
            Self::Place(count) => guerrillas([count, 0]).say("placed"),
            Self::FlipUnderground(count) => {
                let faces = [State::Active, State::Underground];
                PieceLine::turned(space, (faction, Kind::Guerrilla), faces, count)
            }
            Self::ReplaceWithBase {
                underground,
                active,
            } => {
                let base = Shown::pieces(faction, Kind::Base, State::Ordinary, 1);
                guerrillas([underground, active]).into_pieces([base])
            }
        }
    }

    /// What the action did, for a DONE item, in the past tense of Construct's
    /// "placed 1 closed Casino": "placed 2 Underground Guerrillas", "flipped 1
    /// Guerrilla Underground", "replaced 2 Underground and 1 Active with a Base".
    pub(crate) fn done(self) -> String {
        match self {
            Self::Place(1) => "placed 1 Underground Guerrilla".into(),
            Self::Place(count) => format!("placed {count} Underground Guerrillas"),
            Self::FlipUnderground(0) => "no Guerrillas changed face".into(),
            Self::FlipUnderground(1) => "flipped 1 Guerrilla Underground".into(),
            Self::FlipUnderground(count) => format!("flipped {count} Guerrillas Underground"),
            Self::ReplaceWithBase {
                underground,
                active,
            } => {
                format!("replaced {underground} Underground and {active} Active with a Base")
            }
        }
    }

    pub(crate) fn description(self) -> String {
        match self {
            Self::Place(1) => "Place 1 Underground Guerrilla".into(),
            Self::Place(count) => format!("Place {count} Underground Guerrillas"),
            Self::FlipUnderground(0) => "No Guerrillas change face".into(),
            Self::FlipUnderground(1) => "Flip 1 Guerrilla Underground".into(),
            Self::FlipUnderground(count) => format!("Flip {count} Guerrillas Underground"),
            Self::ReplaceWithBase {
                underground,
                active,
            } => match (underground, active) {
                (_, 0) => format!("Replace {underground} Underground with a Base"),
                (0, _) => format!("Replace {active} Active with a Base"),
                _ => format!("Replace {underground} Underground and {active} Active with a Base"),
            },
        }
    }
}

fn beneficiary_id(faction: Faction) -> &'static str {
    match faction {
        Faction::M26 => "rally:beneficiary:26july",
        Faction::Directorio => "rally:beneficiary:directorio",
        _ => unreachable!("Alberto Bayo names 26July and Directorio"),
    }
}

pub(crate) const BENEFICIARIES: [Faction; 2] = [Faction::M26, Faction::Directorio];

fn count(pieces: &[Group], faction: Faction, kind: Kind, state: Option<State>) -> u8 {
    pieces
        .iter()
        .find(|group| {
            group.faction == faction && group.kind == kind && state.is_none_or(|s| group.state == s)
        })
        .map_or(0, |group| group.count)
}

pub(super) fn base_exchanges(
    space: &Space,
    faction: Faction,
    available_bases: u8,
) -> impl Iterator<Item = RallyAction> {
    let pieces = &space.pieces;
    let active = count(pieces, faction, Kind::Guerrilla, Some(State::Active));
    let underground = count(pieces, faction, Kind::Guerrilla, Some(State::Underground));
    let has_base_slot = space.ordinary_base_capacity() > 0;
    (0..=2).filter_map(move |n| {
        (has_base_slot && available_bases > 0 && underground >= n && active >= 2 - n).then_some(
            RallyAction::ReplaceWithBase {
                underground: n,
                active: 2 - n,
            },
        )
    })
}

fn rally_spaces(spaces: &[Space], beneficiary: Faction) -> impl Iterator<Item = &Space> {
    spaces.iter().filter(move |space| {
        space.terrain != Terrain::EconomicCenter
            && count(&space.pieces, beneficiary, Kind::Base, None) > 0
    })
}

pub(crate) fn rally_base_summary(spaces: &[Space], beneficiary: Faction) -> String {
    let bases: Vec<_> = rally_spaces(spaces, beneficiary)
        .map(|space| space.name.as_str())
        .collect();
    if bases.is_empty() {
        "No qualifying Base spaces. The Event finishes without a Rally effect (R 5.1.3).".into()
    } else {
        format!(
            "{}. {} directs the free Rally there.",
            bases.join(", "),
            beneficiary.name()
        )
    }
}

struct RallyTarget<'a> {
    space: &'a Space,
    beneficiary: Faction,
    available: u8,
    bases: u8,
}

/// Recruitment where the Rallying faction already has a Base (R 3.3.1).
pub(super) fn recruitment_ceiling(faction: Faction, bases: u8, population: u8) -> u8 {
    let multiplier = if faction == Faction::M26 { 2 } else { 1 };
    multiplier * (bases + population)
}

impl RallyTarget<'_> {
    fn ceiling(&self) -> u8 {
        recruitment_ceiling(self.beneficiary, self.bases, self.space.population)
    }

    fn explanation(&self, action: RallyAction) -> String {
        let arithmetic = if self.beneficiary == Faction::M26 {
            format!(
                "2 × {} Base + 2 × {} Population",
                self.bases, self.space.population
            )
        } else {
            format!("{} Base + {} Population", self.bases, self.space.population)
        };
        // The ledger shows the Available count; the explanation names it only where it
        // is what limits the placement (#161).
        let limit = if self.available < self.ceiling() {
            format!(
                "With {} Available Guerrillas, place up to {}.",
                self.available, self.available
            )
        } else {
            format!("Place up to {}.", self.ceiling())
        };
        let available_clause = match action {
            RallyAction::Place(0) => "No pieces move.".into(),
            RallyAction::Place(count) => format!(
                "This leaves {} Guerrillas in Available Forces.",
                self.available - count
            ),
            RallyAction::FlipUnderground(_) => "Available Forces stay the same.".into(),
            RallyAction::ReplaceWithBase { .. } => {
                "Return 2 Guerrillas and take 1 Base from Available Forces.".into()
            }
        };
        format!(
            "{arithmetic} = {}. {limit} {available_clause} Rally treats {} as Neutral. Actual {} stays. Cost: 0 Resources.",
            self.ceiling(),
            self.space.name,
            support_level(self.space.support),
        )
    }

    /// Its placements and its flip.
    fn actions(&self) -> Vec<RallyAction> {
        let mut actions: Vec<_> = (0..=self.ceiling().min(self.available))
            .map(RallyAction::Place)
            .collect();
        let pieces = &self.space.pieces;
        let active = count(
            pieces,
            self.beneficiary,
            Kind::Guerrilla,
            Some(State::Active),
        );
        if active > 0 {
            actions.push(RallyAction::FlipUnderground(active));
        }
        actions
    }
}

impl Game {
    pub(super) fn rally_beneficiary_choices(&self) -> Vec<Choice> {
        BENEFICIARIES
            .into_iter()
            .map(|faction| {
                self.offer(
                    beneficiary_id(faction),
                    format!("Grant Rally to {}", faction.name()),
                    true,
                    "R 5.1",
                    rally_base_summary(&self.spaces, faction),
                )
            })
            .collect()
    }

    /// Every way to Rally free that commits at once.
    pub(super) fn rally_options(&self, rally: &Rally) -> Vec<RallyResolution> {
        let beneficiary = rally.beneficiary;
        let options = rally.remaining_spaces(&self.spaces).flat_map(|space| {
            let target = self.rally_target(space, beneficiary);
            let free = |state| space.free(guerrilla(beneficiary, state));
            let bases = base_exchanges(space, beneficiary, self.rally_bases(beneficiary));
            let bases = bases.filter(move |exchange| match *exchange {
                RallyAction::ReplaceWithBase {
                    underground,
                    active,
                } => underground <= free(State::Underground) && active <= free(State::Active),
                _ => false,
            });
            let actions = target.actions().into_iter().chain(bases);
            actions.map(|action| RallyResolution::simple(space.id.clone(), action))
        });
        options.collect()
    }

    fn rally_target<'a>(&self, space: &'a Space, beneficiary: Faction) -> RallyTarget<'a> {
        RallyTarget {
            space,
            beneficiary,
            available: count(&self.available, beneficiary, Kind::Guerrilla, None),
            bases: count(&space.pieces, beneficiary, Kind::Base, None),
        }
    }

    /// `beneficiary`'s Bases in Available Forces.
    fn rally_bases(&self, beneficiary: Faction) -> u8 {
        count(&self.available, beneficiary, Kind::Base, None)
    }

    pub(super) fn rally_choices(&self, rally: &Rally) -> Vec<Choice> {
        if let Some(pending) = &rally.pending_exchange {
            return self.pending_exchange_choices(pending);
        }
        let beneficiary = rally.beneficiary;
        let remaining_count = rally.remaining_spaces(&self.spaces).count();
        // Foundation 2: when the beneficiary has a genuine choice of Operation space
        // (>1 qualifying Base space, or continuing a multi-space Rally after resolving
        // an earlier space), space selection belongs on the map (`Site`). At the
        // untouched opening, Sierra Maestra is 26July's only qualifying Base space.
        // An exchange that asks where Cash goes is made at its space on the map, so the only
        // space is chosen there too where one could.
        let bases = self.rally_bases(beneficiary);
        let asks = |space| {
            let mut rows = exchange_rows(space, beneficiary, bases).into_iter();
            rows.any(|row| row.asks.is_some())
        };
        let on_map = remaining_count > 1
            || !rally.resolutions.is_empty()
            || rally.remaining_spaces(&self.spaces).any(asks);
        let mut choices = vec![];
        for space in rally.remaining_spaces(&self.spaces) {
            let target = self.rally_target(space, beneficiary);
            let mut offer =
                |id: &str, action: RallyAction, pick: Option<&str>, rule, said: String| {
                    let choice = self.offer(id, action.description(), true, rule, said);
                    let choice = choice.picking(pick);
                    choices.push(match on_map {
                        true => choice.at(&space.id, action.changes()),
                        false => choice,
                    });
                };
            for action in target.actions() {
                let id = RallyResolution::simple(space.id.clone(), action).id();
                let said = target.explanation(action);
                offer(&id, action, None, "R 3.3.1, 5.5", said);
            }
            for row in exchange_rows(space, beneficiary, bases) {
                let id = format!("{PREFIX}{}", row.step);
                let (rule, said) = match row.asks {
                    None => ("R 3.3.1, 5.5", target.explanation(row.action)),
                    Some(asks) => (
                        "R 3.3.1, 4.5.2, 5.5",
                        format!("{asks} before the Base is placed. Cost: 0 Resources."),
                    ),
                };
                offer(&id, row.action, row.pick.as_deref(), rule, said);
            }
        }
        choices
    }

    pub(super) fn select_rally_beneficiary(&mut self, action: &str) -> Result<(), String> {
        let beneficiary = BENEFICIARIES
            .into_iter()
            .find(|&f| beneficiary_id(f) == action)
            .ok_or("Unknown Rally beneficiary.")?;
        self.event = Some(super::EventStep::Rally);
        self.operations.open_free(
            false,
            Steps::EventRally(Rally {
                beneficiary,
                resolutions: vec![],
                pending_exchange: None,
            }),
        );
        self.continue_rally();
        Ok(())
    }

    pub(super) fn resolve_rally(&mut self, action: &str) -> Result<(), String> {
        let rally = self.operations.event_rally().expect("the Rally is open");
        let beneficiary = rally.beneficiary;
        let mut step = self
            .rally_options(rally)
            .into_iter()
            .find(|step| step.id() == action)
            .ok_or("Unknown Rally choice.")?;
        if matches!(step.action, RallyAction::FlipUnderground(_)) {
            let space = self.space_named(&step.space);
            let turned = Pick::all(space, guerrilla(beneficiary, State::Active));
            step.carried_cash = turned.cash(space);
        }
        self.change_rally_pieces(beneficiary, &step)?;
        self.record_free_rally(step);
        Ok(())
    }

    /// Records what the free Rally did in a space, and goes on or completes the Event.
    pub(super) fn record_free_rally(&mut self, step: RallyResolution) {
        let rally = self.operations.event_rally_mut();
        rally.expect("the Rally is open").resolutions.push(step);
        self.continue_rally();
    }

    /// Completes the free Rally, and the Event with it, once no space is left for it.
    pub(super) fn continue_rally(&mut self) {
        let rally = self.operations.event_rally().expect("the Rally is open");
        if !self.rally_options(rally).is_empty() {
            return;
        }
        // An exchange that was open lost its space.
        let rally = self.operations.event_rally_mut();
        rally.expect("the Rally is open").pending_exchange = None;
        let faction = self
            .event_executor
            .expect("unshaded card 17 Event has an executor");
        self.operations.finish();
        self.sequence.record(
            faction,
            super::CardActionKind::Event(Some(super::EventText::Unshaded)),
        );
    }

    /// Pieces move in opposite directions on the map and in Available Forces.
    /// For a flip, the two changes cancel in Available Forces.
    pub(super) fn change_rally_pieces(
        &mut self,
        beneficiary: Faction,
        step: &RallyResolution,
    ) -> Result<(), String> {
        let space = self
            .spaces
            .iter_mut()
            .find(|space| space.id == step.space)
            .ok_or("Unknown Rally space.")?;
        if step.action == RallyAction::Place(0) {
            return Ok(());
        }
        if let RallyAction::FlipUnderground(n) = step.action {
            // R 4.5.2: Cash markers placed beneath a Guerrilla move with it when it flips
            // Underground, preserving ownership and stacked Cash counts.
            let active = (beneficiary, Kind::Guerrilla, State::Active);
            let all = cash::Pick::all(space, active);
            if all.count != n {
                return Err("Rally turns all Guerrillas there Underground (R 3.3.1).".into());
            }
            return space.turn(&all, State::Underground);
        }
        let mut pieces = space.pieces.clone();
        let mut available = self.available.clone();
        let (active, underground, base) = match step.action {
            RallyAction::Place(n) => (0, i16::from(n), 0),
            RallyAction::FlipUnderground(_) => unreachable!("turned above"),
            RallyAction::ReplaceWithBase {
                active,
                underground,
            } => (-i16::from(active), -i16::from(underground), 1),
        };
        for (kind, state, change) in [
            (Kind::Guerrilla, State::Active, active),
            (Kind::Guerrilla, State::Underground, underground),
            (Kind::Base, State::Ordinary, base),
        ] {
            if change != 0 {
                adjust(&mut pieces, beneficiary, kind, state, change)?;
            }
        }
        pieces.retain(|group| group.count > 0);
        for (kind, change) in [
            (Kind::Guerrilla, -active - underground),
            (Kind::Base, -base),
        ] {
            if change != 0 {
                let group = available
                    .iter_mut()
                    .find(|group| group.faction == beneficiary && group.kind == kind)
                    .ok_or("Rally choice has no piece supply.")?;
                group.count = shifted(group.count, change)?;
            }
        }
        space.pieces = pieces;
        self.available = available;
        Ok(())
    }

    /// Why `space` is in its map state while *Alberto Bayo*'s unshaded free Rally is open.
    /// Each string fits strictly on one line in the space tag's fixed reason row (`STATUS.md`).
    pub(super) fn free_rally_space_reason(
        &self,
        rally: &Rally,
        space: &Space,
        here: &[&Choice],
    ) -> String {
        if let Some(reason) = self.exchange_space_reason(space) {
            return reason;
        }
        if rally.resolutions.iter().any(|r| r.space == space.id) {
            return "Free Rally resolved (R 3.1)".into();
        }
        if !here.is_empty() {
            if here
                .iter()
                .any(|c| c.supported && c.site.as_ref().is_some_and(|site| site.effect))
            {
                return "Free Rally · 0 Resources".into();
            }
            return "Free Rally · no piece moves".into();
        }
        if space.terrain == Terrain::EconomicCenter {
            return "EC · no Bases (R 1.4.2)".into();
        }
        format!("No {} Base here", rally.beneficiary.name())
    }
}

fn shifted(count: u8, delta: i16) -> Result<u8, String> {
    u8::try_from(i16::from(count) + delta).map_err(|_| "Rally piece count is impossible.".into())
}

pub(super) fn adjust(
    pieces: &mut Vec<Group>,
    faction: Faction,
    kind: Kind,
    state: State,
    delta: i16,
) -> Result<(), String> {
    if let Some(group) = pieces
        .iter_mut()
        .find(|g| g.faction == faction && g.kind == kind && g.state == state)
    {
        group.count = shifted(group.count, delta)?;
    } else {
        pieces.push(Group {
            faction,
            kind,
            state,
            count: shifted(0, delta)?,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R 4.5.2: "If a piece holding Cash is removed, the owner must immediately transfer the
    /// Cash marker to another Guerrilla or cube or remove it." The Event's executor returns a
    /// piece holding Cash during the free Rally under the same choices and with the same result
    /// as before it names the beneficiary (#737). A prepared rule fixture:
    /// one of Directorio's 2 Guerrillas in Havana holds 1 of the 4 markers.
    #[test]
    fn the_executor_s_returned_piece_moves_its_cash_during_the_free_rally() {
        let act = |game: &mut Game, action: &str| {
            let view = game.observe();
            let choice = view.choices.iter().find(|c| c.action() == action);
            let choice = choice.unwrap_or_else(|| panic!("{action} is offered"));
            game.submit(choice.owner, view.revision, &choice.id)
                .unwrap();
        };
        let returns = |game: &Game| -> Vec<(String, bool, String)> {
            let removes = |c: &Choice| c.action().starts_with("remove:");
            let choices = game.observe().choices.into_iter().filter(removes);
            choices
                .map(|c| (c.action().to_owned(), c.supported, c.explanation))
                .collect()
        };
        let mut before = Game::opening_with_seed(5);
        act(&mut before, "pass");
        act(&mut before, "event:unshaded");
        let havana = before.spaces.iter().position(|s| s.id == "havana").unwrap();
        before.spaces[havana].cash.push(CashHolder {
            faction: Faction::Directorio,
            kind: Kind::Guerrilla,
            state: State::Underground,
            cash: 1,
        });
        let mut during = before.clone();
        act(&mut before, "remove");
        act(&mut during, "rally:beneficiary:26july");
        act(&mut during, "executor:remove");
        assert_eq!(returns(&during), returns(&before));

        for (destination, holder, available) in [
            ("available", None, 4),
            ("government:troops", Some(Faction::Government), 3),
            ("directorio:underground", Some(Faction::Directorio), 3),
        ] {
            let action = format!("remove:havana:underground:1:holder:1:cash:{destination}");
            let (mut before, mut during) = (before.clone(), during.clone());
            act(&mut before, &action);
            act(&mut during, &action);
            assert_eq!(during.spaces, before.spaces, "{destination}");
            assert_eq!(during.available, before.available, "{destination}");
            assert_eq!(during.cash_available(), available, "{destination}");
            let owners = during.spaces[havana].cash.iter().map(|held| held.faction);
            assert_eq!(owners.collect::<Vec<_>>(), Vec::from_iter(holder));
            act(&mut during, "done-removal");
            assert_eq!(during.owner(), Faction::M26);
        }
    }

    fn sierra_maestra(game: &Game) -> &Space {
        game.spaces
            .iter()
            .find(|space| space.id == "sierra-maestra")
            .unwrap()
    }

    /// R 3.3.1: 26July places up to 2 × (Bases + Population) in a Base space; R 1.4.1:
    /// never more than its Available Guerrillas. Sierra Maestra has 1 Base and
    /// Population 1, a ceiling of 4. The prepared scenario always has 12 Available, so
    /// the binding case is a constructed target (#161).
    #[test]
    fn the_explanation_names_the_available_count_only_where_it_binds() {
        let game = Game::opening();
        let target = |available| RallyTarget {
            space: sierra_maestra(&game),
            beneficiary: Faction::M26,
            available,
            bases: 1,
        };
        // Below the ceiling, Available is the limit: 3 Guerrillas allow 3 of 4.
        let short = target(3);
        assert_eq!(short.actions().last(), Some(&RallyAction::Place(3)));
        let text = short.explanation(RallyAction::Place(3));
        assert!(
            text.starts_with(
                "2 × 1 Base + 2 × 1 Population = 4. With 3 Available Guerrillas, place up to 3. \
                 This leaves 0 Guerrillas in Available Forces. "
            ),
            "{text}"
        );
        // At or above the ceiling, the ceiling alone.
        for available in [4, 12] {
            let text = target(available).explanation(RallyAction::Place(4));
            assert!(
                text.starts_with(&format!(
                    "2 × 1 Base + 2 × 1 Population = 4. Place up to 4. \
                     This leaves {} Guerrillas in Available Forces. ",
                    available - 4
                )),
                "{text}"
            );
            assert!(!text.contains("Available Guerrillas"), "{text}");
        }
        // "Place 0" says no pieces move, then the space's other facts.
        assert_eq!(
            target(12).explanation(RallyAction::Place(0)),
            "2 × 1 Base + 2 × 1 Population = 4. Place up to 4. No pieces move. \
             Rally treats Sierra Maestra as Neutral. Actual Active Opposition stays. \
             Cost: 0 Resources."
        );
    }

    /// The flip and the Base replacement state their change to Available Forces, and
    /// the rules make it (R 3.3.1). The prepared scenario has no Guerrilla in Sierra
    /// Maestra at its Rally, so this position places 2 Active 26July Guerrillas there
    /// from Available, which keeps 26July's 15 Guerrillas and 4 Bases (p. 20).
    #[test]
    fn a_flip_and_a_base_state_and_make_their_change_to_available_forces() {
        let mut rally = crate::terror_chosen(Game::opening_with_seed(5));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:unshaded",
            "rally:beneficiary:26july",
        ] {
            rally.apply(action).unwrap();
        }
        let space = rally
            .spaces
            .iter_mut()
            .find(|space| space.id == "sierra-maestra")
            .unwrap();
        space.pieces.push(Group {
            faction: Faction::M26,
            kind: Kind::Guerrilla,
            state: State::Active,
            count: 2,
        });
        let guerrillas = rally
            .available
            .iter_mut()
            .find(|group| group.faction == Faction::M26 && group.kind == Kind::Guerrilla)
            .unwrap();
        guerrillas.count -= 2;
        // Every piece is Available or on the map, here and after each Rally below.
        let breaches = |game: &Game| crate::inventory_breaches(&game.available, &game.spaces);
        assert_eq!(breaches(&rally), Vec::<String>::new());
        let explanation = |game: &Game, action: &str| {
            game.observe()
                .choices
                .into_iter()
                .find(|choice| choice.action() == action)
                .unwrap_or_else(|| panic!("{action} is offered"))
                .explanation
        };
        let available = |game: &Game, kind| count(&game.available, Faction::M26, kind, None);
        assert_eq!(
            (
                available(&rally, Kind::Guerrilla),
                available(&rally, Kind::Base)
            ),
            (10, 3)
        );

        let mut flip = rally.clone();
        let text = explanation(&flip, "rally:sierra-maestra:flip");
        assert!(text.contains("Available Forces stay the same."), "{text}");
        flip.apply("rally:sierra-maestra:flip").unwrap();
        assert_eq!(
            (
                available(&flip, Kind::Guerrilla),
                available(&flip, Kind::Base)
            ),
            (10, 3)
        );
        assert_eq!(breaches(&flip), Vec::<String>::new());
        assert_eq!(
            count(
                &sierra_maestra(&flip).pieces,
                Faction::M26,
                Kind::Guerrilla,
                Some(State::Underground)
            ),
            2
        );

        let mut base = rally;
        let text = explanation(&base, "rally:sierra-maestra:base:0");
        assert!(
            text.contains("Return 2 Guerrillas and take 1 Base from Available Forces."),
            "{text}"
        );
        base.apply("rally:sierra-maestra:base:0").unwrap();
        assert_eq!(
            (
                available(&base, Kind::Guerrilla),
                available(&base, Kind::Base)
            ),
            (12, 2)
        );
        assert_eq!(breaches(&base), Vec::<String>::new());
        let pieces = &sierra_maestra(&base).pieces;
        assert_eq!(count(pieces, Faction::M26, Kind::Base, None), 2);
        assert_eq!(count(pieces, Faction::M26, Kind::Guerrilla, None), 0);
    }

    #[test]
    fn free_rally_drops_base_exchange_when_another_faction_fills_the_last_slot() {
        let mut rally = crate::terror_chosen(Game::opening_with_seed(5));
        for action in [
            "kidnap",
            "kidnap:roll",
            "terror:santiago:opposition",
            "terror:finish",
            "event:unshaded",
            "rally:beneficiary:26july",
        ] {
            rally.apply(action).unwrap();
        }
        let space = rally
            .spaces
            .iter_mut()
            .find(|space| space.id == "sierra-maestra")
            .unwrap();
        space.pieces.push(Group {
            faction: Faction::M26,
            kind: Kind::Guerrilla,
            state: State::Active,
            count: 2,
        });
        rally
            .available
            .iter_mut()
            .find(|group| group.faction == Faction::M26 && group.kind == Kind::Guerrilla)
            .unwrap()
            .count -= 2;
        assert!(
            rally
                .observe()
                .choices
                .iter()
                .any(|c| c.action() == "rally:sierra-maestra:base:0" && c.supported)
        );

        // Another faction's non-Casino Base fills the 2nd ordinary Base slot (R 1.4.2).
        rally
            .available
            .iter_mut()
            .find(|group| group.faction == Faction::Directorio && group.kind == Kind::Base)
            .unwrap()
            .count -= 1;
        rally
            .spaces
            .iter_mut()
            .find(|space| space.id == "sierra-maestra")
            .unwrap()
            .pieces
            .push(Group {
                faction: Faction::Directorio,
                kind: Kind::Base,
                state: State::Ordinary,
                count: 1,
            });
        assert_eq!(
            crate::inventory_breaches(&rally.available, &rally.spaces),
            Vec::<String>::new()
        );

        let view = rally.observe();
        assert!(
            !view
                .choices
                .iter()
                .any(|c| c.action().starts_with("rally:sierra-maestra:base:"))
        );
        assert!(
            view.choices
                .iter()
                .any(|c| c.action() == "rally:sierra-maestra:place:1" && c.supported)
        );
        assert!(
            view.choices
                .iter()
                .any(|c| c.action() == "rally:sierra-maestra:flip" && c.supported)
        );

        let snap = rally.clone();
        let rev = view.revision;
        assert!(
            rally
                .submit(
                    Faction::M26,
                    rev,
                    &format!("{rev}:rally:sierra-maestra:base:0")
                )
                .is_err()
        );
        assert_eq!(rally, snap);
    }

    /// #504 AC 2 & AC 4: When a beneficiary has >1 qualifying Base space (genuine
    /// choice of Operation space), every free Rally choice carries a map `Site`
    /// (`targets::space_targets` highlights each qualifying space), treats Active
    /// Support spaces as Neutral without changing actual Support/Opposition, obeys
    /// Available Guerrillas and R 1.4.2 non-Casino Base stacking (Casinos do not fill
    /// non-Casino Base slots), keeps the remaining space on the map after resolving the
    /// first, and refreshes cleanly on removal.
    #[test]
    fn multi_base_free_rally_uses_map_sites_all_procedures_and_refreshes_on_removal() {
        use crate::targets::{SpaceState, space_targets};

        let mut game = Game::opening_with_seed(5);
        game.apply("event:unshaded").unwrap();
        // Rule fixture: place a 2nd 26July Base + 2 Active 26July Guerrillas in Havana
        // (Active Support +2, 1 open Syndicate Casino) from Available Forces.
        let havana = game.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        havana.pieces.push(Group {
            faction: Faction::M26,
            kind: Kind::Base,
            state: State::Ordinary,
            count: 1,
        });
        havana.pieces.push(Group {
            faction: Faction::M26,
            kind: Kind::Guerrilla,
            state: State::Active,
            count: 2,
        });
        for group in &mut game.available {
            if group.faction == Faction::M26 && group.kind == Kind::Base {
                group.count -= 1;
            }
            if group.faction == Faction::M26 && group.kind == Kind::Guerrilla {
                group.count -= 2;
            }
        }
        assert_eq!(
            crate::inventory_breaches(&game.available, &game.spaces),
            Vec::<String>::new()
        );

        let choose_ben = game.observe();
        let m26_ben = choose_ben
            .choices
            .iter()
            .find(|c| c.action() == "rally:beneficiary:26july")
            .unwrap();
        assert!(
            m26_ben.explanation.contains("Havana")
                && m26_ben.explanation.contains("Sierra Maestra"),
            "{}",
            m26_ben.explanation
        );

        game.apply("rally:beneficiary:26july").unwrap();
        let multi = game.observe();
        let rally_choices: Vec<_> = multi
            .choices
            .iter()
            .filter(|c| c.action().starts_with("rally:"))
            .collect();
        assert!(!rally_choices.is_empty());
        assert!(
            rally_choices.iter().all(|c| c.site.is_some()),
            "every multi-space free Rally choice must carry a map Site"
        );
        let place0 = rally_choices
            .iter()
            .find(|c| c.action() == "rally:havana:place:0")
            .unwrap();
        assert!(!place0.site.as_ref().unwrap().effect);
        // Havana ceiling = 2 * (1 Base + 6 Pop) = 14, capped by 10 Available Guerrillas.
        assert!(
            rally_choices
                .iter()
                .any(|c| c.action() == "rally:havana:place:10" && c.site.as_ref().unwrap().effect)
        );
        assert!(
            rally_choices
                .iter()
                .all(|c| c.action() != "rally:havana:place:11")
        );
        assert!(
            rally_choices
                .iter()
                .any(|c| c.action() == "rally:havana:flip" && c.supported)
        );
        assert!(
            rally_choices
                .iter()
                .any(|c| c.action() == "rally:havana:base:0" && c.supported)
        );
        let targets = space_targets(&multi).expect("multi-space Rally activates map targeting");
        let selectable: Vec<&str> = targets
            .iter()
            .filter(|t| t.state == SpaceState::Selectable)
            .map(|t| t.space.as_str())
            .collect();
        assert_eq!(selectable, ["havana", "sierra-maestra"]);
        assert!(
            multi
                .space_reasons
                .iter()
                .all(|r| !r.reason.contains("Terror")),
            "{:?}",
            multi.space_reasons
        );
        let havana_reason = multi
            .space_reasons
            .iter()
            .find(|r| r.space == "havana")
            .unwrap();
        assert_eq!(havana_reason.reason, "Free Rally · 0 Resources");
        let ec_reason = multi
            .space_reasons
            .iter()
            .find(|r| r.space == "ec-pinar-la-habana")
            .unwrap();
        assert_eq!(ec_reason.reason, "EC · no Bases (R 1.4.2)");
        let no_base_reason = multi
            .space_reasons
            .iter()
            .find(|r| r.space == "matanzas")
            .unwrap();
        assert_eq!(no_base_reason.reason, "No 26July Base here");

        // Branch 0: with 0 Available Guerrillas (all remaining 10 placed on the map in Matanzas),
        // Sierra Maestra (0 Guerrillas there) has only `place:0` (`no-effect`) and reports
        // `"Free Rally · no piece moves"`.
        let mut no_moves = game.clone();
        if let Some(group) = no_moves
            .available
            .iter_mut()
            .find(|g| g.faction == Faction::M26 && g.kind == Kind::Guerrilla)
        {
            let moved = group.count;
            group.count = 0;
            let matanzas = no_moves
                .spaces
                .iter_mut()
                .find(|s| s.id == "matanzas")
                .unwrap();
            matanzas.pieces.push(Group {
                faction: Faction::M26,
                kind: Kind::Guerrilla,
                state: State::Underground,
                count: moved,
            });
        }
        let no_moves_view = no_moves.observe();
        let no_moves_targets = space_targets(&no_moves_view).expect("map targeting active");
        assert_eq!(
            no_moves_targets
                .iter()
                .find(|t| t.space == "sierra-maestra")
                .unwrap()
                .state,
            SpaceState::NoEffect
        );
        assert_eq!(
            no_moves_view
                .space_reasons
                .iter()
                .find(|r| r.space == "sierra-maestra")
                .unwrap()
                .reason,
            "Free Rally · no piece moves"
        );

        // Branch 1: remove Havana's Base -> refreshes to single-space Sierra Maestra (no map choice).
        let mut removed = game.clone();
        removed.apply("remove").unwrap();
        removed.apply("remove:havana:base:1").unwrap();
        removed.apply("done-removal").unwrap();
        let after_rm = removed.observe();
        assert!(
            after_rm
                .choices
                .iter()
                .all(|c| !c.action().starts_with("rally:havana:"))
        );
        assert!(
            after_rm
                .choices
                .iter()
                .any(|c| c.action() == "rally:sierra-maestra:place:4" && c.site.is_none())
        );

        // Branch 2: resolve Havana by Base exchange -> keeps Active Support (+2), Havana
        // becomes NotInvolved ("Free Rally resolved (R 3.1)"), Sierra Maestra stays Selectable on the map.
        game.apply("rally:havana:base:0").unwrap();
        let after_havana = game.observe();
        let havana_after = after_havana
            .spaces
            .iter()
            .find(|s| s.id == "havana")
            .unwrap();
        assert_eq!(havana_after.support, 2);
        assert_eq!(
            count(&havana_after.pieces, Faction::M26, Kind::Base, None),
            2
        );
        let targets2 = space_targets(&after_havana).expect("remaining space stays on map");
        let selectable2: Vec<&str> = targets2
            .iter()
            .filter(|t| t.state == SpaceState::Selectable)
            .map(|t| t.space.as_str())
            .collect();
        assert_eq!(selectable2, ["sierra-maestra"]);
        let done_reason = after_havana
            .space_reasons
            .iter()
            .find(|r| r.space == "havana")
            .unwrap();
        assert_eq!(done_reason.reason, "Free Rally resolved (R 3.1)");

        // Resolve Sierra Maestra -> Event completes, Directorio becomes 2nd Eligible.
        game.apply("rally:sierra-maestra:place:4").unwrap();
        let done = game.observe();
        assert_eq!(done.owner, Faction::Directorio);
        assert_eq!(done.eligibility.m26_box, Some(SequenceBox::Event));
        assert_eq!(
            done.spaces
                .iter()
                .find(|s| s.id == "sierra-maestra")
                .unwrap()
                .support,
            -2
        );
        assert_eq!(
            crate::inventory_breaches(&game.available, &game.spaces),
            Vec::<String>::new()
        );
    }
}
