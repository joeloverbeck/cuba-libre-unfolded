//! Syndicate's Profit with Construct on card 20 (R 4.1, 4.5.1–4.5.2): its Place Cash
//! side. "Use Profit" opens Profit mode, which pauses Construct: Syndicate chooses one
//! holder in each of one or two spaces with an open Casino, then commits them at one
//! moment, or leaves with nothing placed. Each selection is a decision, so a restart
//! in Profit mode resumes it exactly.
use super::*;

pub(in crate::game) const CONSTRUCT_PROFIT: &str = "syndicate:construct-profit";
pub(in crate::game) const USE: &str = "profit";
const PLACE: &str = "profit:place:";
const UNSELECT: &str = "profit:unselect:";
pub(in crate::game) const COMMIT: &str = "profit:commit";
const LEAVE: &str = "profit:leave";
/// Profit places Cash in 1 or 2 spaces (R 4.5.1).
const PROFIT_SPACES: usize = 2;
pub(in crate::game) const OWED_POLICY: &str = "Profit is committed, so Construct must still pay for a space: keep a legal space and 5 Resources (local policy).";

/// One piece chosen to receive a Cash marker: a Guerrilla or cube of the space's group
/// of this faction, kind and face, either one holding no Cash or that group's
/// `holder`-th piece already holding some (R 4.5.2: a piece may hold several).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashPlacement {
    pub space: String,
    pub faction: Faction,
    pub kind: Kind,
    pub state: State,
    /// Which of the group's holders receives it, from 1; `None` for a piece holding none.
    pub holder: Option<u8>,
}

impl CashPlacement {
    /// The action that chooses it: `profit:place:havana:syndicate:underground`, with
    /// `:<n>` for the group's n-th holder.
    fn action(&self) -> String {
        let mut action = format!(
            "{PLACE}{}:{}:{}",
            self.space,
            the_twelve_slug(self.faction),
            removal_group(self.kind, self.state)
        );
        if let Some(n) = self.holder {
            action.push_str(&format!(":{n}"));
        }
        action
    }

    fn parse(action: &str) -> Option<Self> {
        let mut parts = action.strip_prefix(PLACE)?.split(':');
        let space = parts.next()?.to_owned();
        let word = parts.next()?;
        let faction = Faction::ALL
            .into_iter()
            .find(|f| the_twelve_slug(*f) == word)?;
        let (kind, state) = removal_piece(parts.next()?)
            .filter(|(kind, _)| matches!(kind, Kind::Troops | Kind::Police | Kind::Guerrilla))?;
        let holder = match parts.next() {
            None => None,
            Some(n) => Some(n.parse().ok().filter(|n| *n > 0)?),
        };
        parts.next().is_none().then_some(Self {
            space,
            faction,
            kind,
            state,
            holder,
        })
    }

    /// The piece, as a holder row names it: "Syndicate Guerrilla · Underground".
    pub fn piece(&self) -> String {
        let face = match (self.kind, self.state) {
            (Kind::Guerrilla, State::Active) => " · Active",
            (Kind::Guerrilla, _) => " · Underground",
            _ => "",
        };
        let kind = match self.kind {
            Kind::Troops => "Troops",
            Kind::Police => "Police",
            _ => "Guerrilla",
        };
        let held = self
            .holder
            .map_or(String::new(), |n| format!(" · holder {n}"));
        format!("{} {kind}{face}{held}", self.faction.name())
    }

    /// The piece under which the Cash goes, as the panel's selection names it:
    /// "under Syndicate's Guerrilla".
    pub fn under(&self) -> String {
        let kind = match self.kind {
            Kind::Troops => "Troop",
            Kind::Police => "Police",
            _ => "Guerrilla",
        };
        let held = self
            .holder
            .map_or(String::new(), |n| format!(" (holder {n})"));
        format!("under {}'s {kind}{held}", self.faction.name())
    }
}

/// The lower-case faction word an action names, as The Twelve's mixes do.
fn the_twelve_slug(faction: Faction) -> &'static str {
    match faction {
        Faction::Government => "government",
        Faction::M26 => "26july",
        Faction::Directorio => "directorio",
        Faction::Syndicate => "syndicate",
    }
}

/// Profit's state while Construct with Profit is open: in Profit mode until
/// committed, then its committed placements.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profit {
    pub committed: bool,
    pub placements: Vec<CashPlacement>,
}

/// What the table shows of Profit while Syndicate executes Construct with Profit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProfitView {
    /// Whether Profit mode is open: Construct is paused.
    pub mode: bool,
    pub committed: bool,
    /// The selection in Profit mode, or the committed placements.
    pub placements: Vec<CashPlacement>,
    /// Each open-Casino space where Profit cannot place Cash now, and why.
    pub refused: Vec<SpaceReason>,
    /// The spaces where Profit can place Cash now.
    pub reach: Vec<String>,
}

/// The pieces of `space` that can receive Cash, one per holder group as the table
/// draws them: each Guerrilla or cube group's pieces holding none, then each of its
/// holders (R 4.5.1–4.5.2).
pub(crate) fn cash_holders(space: &Space) -> Vec<CashPlacement> {
    let mut holders = vec![];
    for group in space
        .pieces
        .iter()
        .filter(|g| matches!(g.kind, Kind::Troops | Kind::Police | Kind::Guerrilla))
    {
        let held = space.cash.iter().filter(|h| h.of(group)).count();
        let placement = |holder| CashPlacement {
            space: space.id.clone(),
            faction: group.faction,
            kind: group.kind,
            state: group.state,
            holder,
        };
        if usize::from(group.count) > held {
            holders.push(placement(None));
        }
        holders.extend((1..=held as u8).map(|n| placement(Some(n))));
    }
    holders
}

fn open_casino(space: &Space) -> bool {
    casinos(space, State::Open) > 0
}

impl Game {
    fn profit(&self) -> Option<&Profit> {
        self.construct.as_ref()?.profit.as_ref()
    }

    pub(in crate::game) fn profit_mode(&self) -> bool {
        self.construct_is_open() && self.profit().is_some_and(|p| !p.committed)
    }

    pub(in crate::game) fn profit_committed(&self) -> bool {
        self.profit().is_some_and(|p| p.committed)
    }

    /// Whether this Construct is Syndicate's Operation with Profit (R 2.3.4, 4.1).
    pub(in crate::game) fn construct_with_profit(&self) -> bool {
        self.construct.as_ref().is_some_and(|c| c.special)
    }

    /// Whether a committed Profit still waits for Construct's first paid space (R 4.1).
    pub(in crate::game) fn profit_owes_space(&self) -> bool {
        self.construct_is_open() && self.profit_committed() && self.construct_paid().is_empty()
    }

    pub(in crate::game) fn construct_profit_choice(&self) -> Choice {
        let mut choice = self.offer(
            CONSTRUCT_PROFIT,
            "Construct · with Profit",
            true,
            "Construct as an Operation with a Special Activity: pay 5 Resources per distinct Government- or Syndicate-controlled City or Province to open or place a Casino, and use Profit once, before, between or after the spaces. Profit places Cash under a Guerrilla or cube in 1 or 2 spaces with an open Casino; it needs Construct in at least one space (R 2.3.4, 3.3.5, 4.1, 4.5.1).",
        );
        choice.accompanies = Some(format!("{}:{OPERATION_ONLY}", self.revision));
        choice
    }

    /// Why Profit cannot place Cash in `space`, which has an open Casino, or `None`
    /// where it can.
    fn place_refusal(&self, space: &Space) -> Option<&'static str> {
        if cash_holders(space).is_empty() {
            Some("No Guerrilla or cube")
        } else if self.cash_available() == 0 {
            Some("No Cash Available (R 4.5.2)")
        } else {
            None
        }
    }

    fn profit_reach(&self) -> Vec<&Space> {
        self.spaces
            .iter()
            .filter(|space| open_casino(space) && self.place_refusal(space).is_none())
            .collect()
    }

    pub(crate) fn profit_view(&self) -> Option<ProfitView> {
        // Kept once Construct finishes, so the card's result can state the Cash.
        if !self.construct_with_profit() {
            return None;
        }
        let profit = self.profit();
        Some(ProfitView {
            mode: self.profit_mode(),
            committed: self.profit_committed(),
            placements: profit.map_or(vec![], |p| p.placements.clone()),
            refused: self
                .spaces
                .iter()
                .filter(|space| open_casino(space))
                .filter_map(|space| {
                    Some(SpaceReason {
                        space: space.id.clone(),
                        reason: self.place_refusal(space)?.into(),
                    })
                })
                .collect(),
            reach: self
                .profit_reach()
                .iter()
                .map(|space| space.id.clone())
                .collect(),
        })
    }

    /// "Use Profit", while Construct with Profit is open and Profit is unused.
    pub(super) fn use_profit_choice(&self) -> Option<Choice> {
        if !self.construct_with_profit() || self.profit().is_some() {
            return None;
        }
        let reach = self.profit_reach().len().min(PROFIT_SPACES);
        let refusal = if self.transfer.is_some() {
            Some("Finish the Resource transfer first.".to_owned())
        } else if reach == 0 {
            Some("No space with an open Casino has a Guerrilla or cube, with Cash Available, to place Cash (R 4.5.1).".to_owned())
        } else if self.construct_paid().is_empty()
            && !self.can_afford_construct_payment(self.construct_balance())
        {
            Some(format!(
                "Profit needs Construct in at least one space (R 4.1), and no space can be paid now. {OWED_POLICY}"
            ))
        } else {
            None
        };
        let unit = if reach == 1 { "space" } else { "spaces" };
        Some(self.offer(
            USE,
            "Use Profit",
            refusal.is_none(),
            refusal.unwrap_or_else(|| {
                format!(
                    "Open Profit mode: Construct pauses while you choose where to place Cash, in up to {reach} {unit} (R 4.1, 4.5.1). Leaving Profit mode places nothing."
                )
            }),
        ))
    }

    fn profit_selection(&self) -> &[CashPlacement] {
        self.profit()
            .filter(|p| !p.committed)
            .map_or(&[], |p| p.placements.as_slice())
    }

    /// Why `placement` cannot be chosen now, or `None` where it can.
    fn place_choice_refusal(&self, placement: &CashPlacement) -> Option<String> {
        let selection = self.profit_selection();
        if selection.contains(placement) {
            return Some("Selected for Profit. Remove it in the panel to choose again.".into());
        }
        let here = selection.iter().any(|p| p.space == placement.space);
        if !here && selection.len() >= PROFIT_SPACES {
            return Some(
                "Profit places Cash in at most 2 spaces. Remove one in the panel first (R 4.5.1)."
                    .into(),
            );
        }
        if !here && selection.len() >= usize::from(self.cash_available()) {
            return Some(format!(
                "Only {} Cash Available (R 4.5.2).",
                self.cash_available()
            ));
        }
        None
    }

    /// Profit mode's choices: a holder row per holder group in each space where Profit
    /// can place Cash, each selection's removal, the commit and the way out.
    pub(super) fn profit_choices(&self) -> Vec<Choice> {
        let mut choices = vec![];
        for space in self.profit_reach() {
            for placement in cash_holders(space) {
                let refusal = self.place_choice_refusal(&placement);
                choices.push(
                    self.offer(
                        &placement.action(),
                        placement.piece(),
                        refusal.is_none(),
                        refusal.unwrap_or_else(|| {
                            format!(
                                "{} · place 1 Cash {}: {} owns it (R 4.5.1, 4.5.2). Commit Profit in the panel.",
                                space.name,
                                placement.under(),
                                placement.faction.name()
                            )
                        }),
                    )
                    .at(&space.id, true),
                );
            }
        }
        let selection = self.profit_selection();
        for placement in selection {
            let name = &self.space_named_construct(&placement.space).name;
            choices.push(self.offer(
                &format!("{UNSELECT}{}", placement.space),
                // The selection, removable (×), as frame "B+ Profit mode merged" lists it.
                format!("{name} · {} ×", placement.under()),
                true,
                format!(
                    "Remove {name} from Profit's selection. Nothing is placed until the commit."
                ),
            ));
        }
        let count = selection.len();
        let refusal = if count == 0 {
            Some("Choose a highlighted space on the map and a piece to hold the Cash.".to_owned())
        } else if self.construct_paid().is_empty()
            && !self.can_afford_construct_payment(self.construct_balance())
        {
            Some(format!(
                "Profit needs Construct in at least one space (R 4.1), and no space can be paid now. {OWED_POLICY}"
            ))
        } else {
            None
        };
        let label = match count {
            0 => "Profit · Place Cash".to_owned(),
            1 => "Profit · Place 1 Cash".to_owned(),
            n => format!("Profit · Place {n} Cash"),
        };
        let commit = self.offer(
            COMMIT,
            label,
            refusal.is_none(),
            refusal.unwrap_or_else(|| {
                let owed = if self.construct_paid().is_empty() {
                    " Construct must then pay for a space before Finish (R 4.1)."
                } else {
                    ""
                };
                format!(
                    "Place {} at once: {}. Profit is then used for this action (R 4.1, 4.5.1).{owed}",
                    if count == 1 { "1 Cash" } else { "2 Cash" },
                    self.profit_outcome(selection)
                )
            }),
        );
        choices.push(commit);
        choices.push(self.offer(
            LEAVE,
            "Leave Profit mode · nothing placed",
            true,
            "Return to Construct with nothing placed. Profit stays unused.",
        ));
        choices
    }

    fn space_named_construct(&self, id: &str) -> &Space {
        self.spaces
            .iter()
            .find(|s| s.id == id)
            .expect("A map space")
    }

    /// Who would hold the selected Cash, and the Cash left Available.
    pub(crate) fn profit_outcome(&self, placements: &[CashPlacement]) -> String {
        let held: Vec<String> = placements
            .iter()
            .map(|p| {
                format!(
                    "{} holds 1 Cash in {}",
                    p.faction.name(),
                    self.space_named_construct(&p.space).name
                )
            })
            .collect();
        let available = self.cash_available();
        format!(
            "{}. Cash Available {available} → {}",
            held.join("; "),
            available.saturating_sub(placements.len() as u8)
        )
    }

    /// Why Profit cannot place this selection now (R 4.5.1–4.5.2), checked before
    /// anything moves.
    fn placement_refusal(&self, placements: &[CashPlacement]) -> Option<&'static str> {
        if placements.is_empty() || placements.len() > PROFIT_SPACES {
            return Some("Profit places Cash in 1 or 2 spaces (R 4.5.1).");
        }
        if placements.len() > usize::from(self.cash_available()) {
            return Some("Not enough Cash Available (R 4.5.2).");
        }
        for (i, placement) in placements.iter().enumerate() {
            if placements[..i].iter().any(|p| p.space == placement.space) {
                return Some("Profit places 1 Cash in each space (R 4.5.1).");
            }
            let Some(space) = self.spaces.iter().find(|s| s.id == placement.space) else {
                return Some("Unknown Profit space.");
            };
            if !open_casino(space) {
                return Some("Profit places Cash only in a space with an open Casino (R 4.5.1).");
            }
            if !cash_holders(space).contains(placement) {
                return Some("That piece is not there to hold Cash (R 4.5.1).");
            }
        }
        None
    }

    pub(super) fn apply_profit(&mut self, action: &str) -> Result<(), String> {
        match action {
            USE => {
                if self.use_profit_choice().is_none_or(|c| !c.supported) {
                    return Err("Profit cannot be used now.".into());
                }
                self.construct.as_mut().expect("Construct is open").profit =
                    Some(Profit::default());
            }
            LEAVE => {
                if !self.profit_mode() {
                    return Err("Profit mode is not open.".into());
                }
                self.construct.as_mut().expect("Construct is open").profit = None;
            }
            COMMIT => {
                let placements = self.profit_selection().to_vec();
                if let Some(refusal) = self.placement_refusal(&placements) {
                    return Err(refusal.into());
                }
                for placement in &placements {
                    let space = self
                        .spaces
                        .iter_mut()
                        .find(|s| s.id == placement.space)
                        .expect("Checked above");
                    let mut nth = 0;
                    let existing = placement.holder.and_then(|n| {
                        space.cash.iter_mut().find(|h| {
                            let same = (h.faction, h.kind, h.state)
                                == (placement.faction, placement.kind, placement.state);
                            nth += u8::from(same);
                            same && nth == n
                        })
                    });
                    match existing {
                        Some(holder) => holder.cash += 1,
                        None => space.cash.push(CashHolder {
                            faction: placement.faction,
                            kind: placement.kind,
                            state: placement.state,
                            cash: 1,
                        }),
                    }
                }
                let profit = self
                    .construct
                    .as_mut()
                    .and_then(|c| c.profit.as_mut())
                    .expect("Profit mode is open");
                profit.committed = true;
                self.mark_construct_side_effect();
            }
            _ if let Some(space) = action.strip_prefix(UNSELECT) => {
                let profit = self
                    .construct
                    .as_mut()
                    .and_then(|c| c.profit.as_mut())
                    .filter(|p| !p.committed)
                    .ok_or("Profit mode is not open.")?;
                let before = profit.placements.len();
                profit.placements.retain(|p| p.space != space);
                if profit.placements.len() == before {
                    return Err("That space is not selected for Profit.".into());
                }
            }
            _ => {
                let placement =
                    CashPlacement::parse(action).ok_or("Unsupported Profit decision.")?;
                if !self.profit_mode() {
                    return Err("Profit mode is not open.".into());
                }
                let space = self
                    .spaces
                    .iter()
                    .find(|s| s.id == placement.space)
                    .ok_or("Unknown Profit space.")?;
                if !open_casino(space) || self.place_refusal(space).is_some() {
                    return Err("Profit cannot place Cash in that space (R 4.5.1).".into());
                }
                if !cash_holders(space).contains(&placement) {
                    return Err("That piece is not there to hold Cash (R 4.5.1).".into());
                }
                if let Some(refusal) = self.place_choice_refusal(&placement) {
                    return Err(refusal);
                }
                let profit = self
                    .construct
                    .as_mut()
                    .and_then(|c| c.profit.as_mut())
                    .expect("Profit mode is open");
                profit.placements.retain(|p| p.space != placement.space);
                profit.placements.push(placement);
            }
        }
        Ok(())
    }

    /// The committed Profit's notes: each Cash placed and its owner, and the Cash
    /// left Available (R 4.5.1–4.5.2).
    pub(in crate::game) fn profit_notes(&self, after: &Game) -> Vec<String> {
        let placed = self.profit_selection();
        let mut notes: Vec<String> = placed
            .iter()
            .map(|p| {
                format!(
                    "{}: 1 Cash {}. {} owns it (R 4.5.2).",
                    self.space_named_construct(&p.space).name,
                    p.under(),
                    p.faction.name()
                )
            })
            .collect();
        notes.push(format!(
            "Cash Available {} → {}.",
            self.cash_available(),
            after.cash_available()
        ));
        if after.profit_owes_space() {
            notes.push("Construct must then pay for a space before Finish (R 4.1).".into());
        }
        notes
    }

    /// Whether `action` is one of Profit's decisions.
    pub(super) fn is_profit_action(action: &str) -> bool {
        matches!(action, USE | LEAVE | COMMIT)
            || action.starts_with(PLACE)
            || action.starts_with(UNSELECT)
    }

    /// Why each space is in its map state in Profit mode (#170).
    pub(in crate::game) fn profit_reason(&self, space: &Space) -> String {
        if let Some(placement) = self.profit_selection().iter().find(|p| p.space == space.id) {
            return format!("Selected · {}", placement.under());
        }
        if !open_casino(space) {
            return "No open Casino (R 4.5.1)".into();
        }
        match self.place_refusal(space) {
            Some(reason) => reason.into(),
            None => "Profit can place Cash here".into(),
        }
    }
}

/// Played positions come from the Havana tie route and The Twelve's split mix; the
/// positions that play does not reach are labelled rule fixtures.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::the_twelve::HAVANA_TIE_ACTIONS;
    use crate::game::the_twelve::fixture::deploy;

    const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";
    const BOTH_SYNDICATE: &str = "the-twelve:remove:havana:syndicate-underground-2";

    /// Syndicate's 2nd Eligible decision on card 20, after The Twelve returned `mix`.
    fn decision(mix: &str) -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in HAVANA_TIE_ACTIONS
            .iter()
            .copied()
            .chain(["event:shaded", mix])
        {
            game.apply(action).unwrap();
        }
        game
    }

    fn ok(game: &mut Game, action: &str) {
        game.apply(action)
            .unwrap_or_else(|e| panic!("{action}: {e}"));
    }

    fn offered(game: &Game, action: &str) -> Choice {
        game.choices()
            .into_iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} is not offered"))
    }

    fn submit(game: &mut Game, owner: Faction, revision: u64, action: &str) -> Result<(), String> {
        game.submit(owner, revision, &format!("{revision}:{action}"))
            .map(|_| ())
    }

    /// Each refused submission leaves the position exactly as it was.
    fn refuse(game: &mut Game, action: &str) -> String {
        let before = game.clone();
        let error = submit(game, Faction::Syndicate, game.revision, action)
            .expect_err(&format!("{action} was accepted"));
        assert_eq!(*game, before, "{action} changed the position");
        error
    }

    fn held(game: &Game) -> Vec<(String, Faction, Kind, u8)> {
        HeldCash::on(&game.spaces)
            .into_iter()
            .map(|h| (h.space, h.owner, h.kind, h.cash))
            .collect()
    }

    fn rows(game: &Game, space: &str) -> Vec<String> {
        game.choices()
            .iter()
            .filter(|c| c.space() == Some(space))
            .map(|c| c.action().to_owned())
            .collect()
    }

    const HAVANA_ROWS: [&str; 4] = [
        "profit:place:havana:government:troops",
        "profit:place:havana:government:police",
        "profit:place:havana:directorio:underground",
        "profit:place:havana:syndicate:underground",
    ];

    /// The played route (spec #343): Construct in Las Villas (16 → 11), then Profit
    /// can place Cash only in Havana, under any of its four groups. Syndicate's
    /// Guerrilla takes it: Syndicate owns 1 Cash and Cash Available goes 4 → 3. The
    /// card then ends as Construct without a Special Activity does (R 2.3.7).
    #[test]
    fn the_played_route_places_syndicate_cash_in_havana_after_las_villas() {
        let mut game = decision(SPLIT);
        let profit = offered(&game, CONSTRUCT_PROFIT);
        assert!(profit.supported);
        assert_eq!(profit.label, "Construct · with Profit");
        ok(&mut game, CONSTRUCT_PROFIT);
        ok(&mut game, "construct:las-villas:place");
        assert_eq!(game.resources[Faction::Syndicate.index()], 11);
        assert!(offered(&game, USE).supported);
        ok(&mut game, USE);
        let view = game.observe().profit.unwrap();
        assert!(view.mode);
        assert_eq!(view.reach, ["havana"]);
        let refused: Vec<(&str, &str)> = view
            .refused
            .iter()
            .map(|r| (r.space.as_str(), r.reason.as_str()))
            .collect();
        assert_eq!(
            refused,
            [
                ("pinar-del-rio", "No Guerrilla or cube"),
                ("la-habana", "No Guerrilla or cube")
            ]
        );
        // Construct pauses: no Construct space or Finish is offered in Profit mode.
        assert!(
            game.choices()
                .iter()
                .all(|c| !c.action().starts_with("construct:") && c.action() != FINISH)
        );
        let mut havana = rows(&game, "havana");
        havana.sort();
        let mut expected = HAVANA_ROWS.map(str::to_owned).to_vec();
        expected.sort();
        assert_eq!(havana, expected);
        assert_eq!(
            offered(&game, "profit:place:havana:directorio:underground").label,
            "Directorio Guerrilla · Underground"
        );
        assert!(!offered(&game, COMMIT).supported);
        ok(&mut game, "profit:place:havana:syndicate:underground");
        let commit = game
            .observe()
            .choices
            .into_iter()
            .find(|c| c.action() == COMMIT)
            .unwrap();
        assert_eq!(commit.label, "Profit · Place 1 Cash");
        let notes = commit.preview.unwrap().notes;
        assert_eq!(
            notes,
            [
                "Havana: 1 Cash under Syndicate's Guerrilla. Syndicate owns it (R 4.5.2).",
                "Cash Available 4 → 3."
            ]
        );
        // The selection alone places nothing.
        assert_eq!(game.cash_available(), 4);
        ok(&mut game, COMMIT);
        assert_eq!(
            held(&game),
            [("havana".into(), Faction::Syndicate, Kind::Guerrilla, 1)]
        );
        assert_eq!(game.observe().cash_available, 3);
        assert_eq!(game.observe().special_activity.as_deref(), Some("Profit"));
        // Profit is used at most once.
        assert!(game.choices().iter().all(|c| c.action() != USE));
        assert!(refuse(&mut game, USE).contains("Stale or unknown"));
        assert_eq!(game.cash_violation(), None);
        ok(&mut game, FINISH);
        let seen = game.observe();
        assert!(seen.card_20_complete());
        assert_eq!(
            seen.eligibility.syndicate_box,
            Some(SequenceBox::OperationWithSpecialActivity)
        );
        let next = seen.eligibility.next_card.unwrap();
        let eligible: Vec<(Faction, bool)> = next.iter().map(|r| (r.faction, r.eligible)).collect();
        for (faction, expected) in [
            (Faction::M26, false),
            (Faction::Syndicate, false),
            (Faction::Directorio, true),
            (Faction::Government, true),
        ] {
            assert!(eligible.contains(&(faction, expected)), "{eligible:?}");
        }
        assert_eq!(game.cash_available(), 3);
    }

    /// FID-2: Cash placed under another faction's piece is that faction's. On the
    /// played route where both Syndicate Guerrillas were returned, Profit can only
    /// give the Cash away.
    #[test]
    fn cash_under_a_government_cube_or_directorio_guerrilla_is_theirs() {
        let mut game = decision(BOTH_SYNDICATE);
        ok(&mut game, CONSTRUCT_PROFIT);
        ok(&mut game, USE);
        let mut havana = rows(&game, "havana");
        havana.sort();
        assert_eq!(
            havana,
            [
                "profit:place:havana:directorio:underground",
                "profit:place:havana:government:police",
                "profit:place:havana:government:troops",
            ]
        );
        ok(&mut game, "profit:place:havana:government:police");
        // Choosing another piece in the same space replaces the selection.
        ok(&mut game, "profit:place:havana:directorio:underground");
        assert_eq!(game.observe().profit.unwrap().placements.len(), 1);
        ok(&mut game, COMMIT);
        assert_eq!(
            held(&game),
            [("havana".into(), Faction::Directorio, Kind::Guerrilla, 1)]
        );

        let mut game = decision(SPLIT);
        ok(&mut game, CONSTRUCT_PROFIT);
        ok(&mut game, USE);
        ok(&mut game, "profit:place:havana:government:troops");
        ok(&mut game, COMMIT);
        assert_eq!(
            held(&game),
            [("havana".into(), Faction::Government, Kind::Troops, 1)]
        );
        let seen = game.observe();
        assert_eq!(seen.cash_available, 3);
    }

    /// Rule fixture: a Government Police in La Habana gives Profit a second space.
    /// Both placements commit at one moment, and a third space is refused.
    #[test]
    fn two_spaces_commit_at_once_and_a_third_is_refused() {
        let mut game = decision(SPLIT);
        deploy(
            &mut game,
            "la-habana",
            Faction::Government,
            Kind::Police,
            State::Ordinary,
            1,
        );
        deploy(
            &mut game,
            "pinar-del-rio",
            Faction::Government,
            Kind::Troops,
            State::Ordinary,
            1,
        );
        ok(&mut game, CONSTRUCT_PROFIT);
        ok(&mut game, USE);
        assert_eq!(
            game.observe().profit.unwrap().reach,
            ["havana", "pinar-del-rio", "la-habana"]
        );
        ok(&mut game, "profit:place:havana:syndicate:underground");
        ok(&mut game, "profit:place:la-habana:government:police");
        let third = offered(&game, "profit:place:pinar-del-rio:government:troops");
        assert!(!third.supported);
        assert!(
            third.explanation.contains("at most 2 spaces"),
            "{}",
            third.explanation
        );
        refuse(&mut game, "profit:place:pinar-del-rio:government:troops");
        // A selection is removable.
        ok(&mut game, "profit:unselect:la-habana");
        ok(&mut game, "profit:place:la-habana:government:police");
        assert_eq!(offered(&game, COMMIT).label, "Profit · Place 2 Cash");
        assert_eq!(game.cash_available(), 4);
        ok(&mut game, COMMIT);
        assert_eq!(
            held(&game),
            [
                ("havana".into(), Faction::Syndicate, Kind::Guerrilla, 1),
                ("la-habana".into(), Faction::Government, Kind::Police, 1)
            ]
        );
        assert_eq!(game.cash_available(), 2);
    }

    /// Profit before Construct: committed with no paid space, Finish is refused
    /// until Construct pays for one (R 4.1), and leaving Profit mode places nothing.
    #[test]
    fn profit_first_needs_a_paid_space_before_finish() {
        let mut game = decision(SPLIT);
        ok(&mut game, CONSTRUCT_PROFIT);
        let construct = game.clone();
        ok(&mut game, USE);
        ok(&mut game, "profit:place:havana:syndicate:underground");
        ok(&mut game, LEAVE);
        let mut left = game.clone();
        left.revision = construct.revision;
        assert_eq!(left, construct, "leaving Profit mode changed the position");
        assert!(offered(&game, USE).supported);

        ok(&mut game, USE);
        ok(&mut game, "profit:place:havana:syndicate:underground");
        ok(&mut game, COMMIT);
        let finish = offered(&game, FINISH);
        assert!(!finish.supported);
        assert!(
            finish.explanation.contains("(R 4.1)"),
            "{}",
            finish.explanation
        );
        refuse(&mut game, FINISH);
        // Syndicate cannot give away the 5 Resources a space still needs.
        ok(&mut game, "transfer");
        let terms = game
            .transfer_terms()
            .into_iter()
            .find(|t| t.giver == Faction::Syndicate && t.recipient == Faction::Government)
            .unwrap();
        assert_eq!(terms.limit, 16 - CONSTRUCT_COST);
        ok(&mut game, "back");
        ok(&mut game, "construct:las-villas:place");
        assert!(offered(&game, FINISH).supported);
        ok(&mut game, FINISH);
        assert!(game.observe().card_20_complete());
    }

    /// Stale, duplicate, wrong-seat and absent-holder submissions change nothing.
    #[test]
    fn refused_profit_submissions_leave_no_partial_mutation() {
        let mut game = decision(SPLIT);
        ok(&mut game, CONSTRUCT_PROFIT);
        ok(&mut game, USE);
        let at = game.revision;
        let action = "profit:place:havana:syndicate:underground";
        let before = game.clone();
        assert!(submit(&mut game, Faction::Government, at, action).is_err());
        assert_eq!(game, before);
        assert!(submit(&mut game, Faction::Syndicate, at + 1, action).is_err());
        assert_eq!(game, before);
        // No 26July Guerrilla is in Havana, nor a second Syndicate holder.
        refuse(&mut game, "profit:place:havana:26july:underground");
        refuse(&mut game, "profit:place:havana:syndicate:underground:1");
        refuse(&mut game, "profit:place:pinar-del-rio:government:troops");
        submit(&mut game, Faction::Syndicate, at, action).unwrap();
        // The same submission again is stale.
        let before = game.clone();
        assert!(submit(&mut game, Faction::Syndicate, at, action).is_err());
        assert_eq!(game, before);
        // The selected row cannot be chosen twice.
        refuse(&mut game, action);
        ok(&mut game, COMMIT);
        refuse(&mut game, COMMIT);
        refuse(&mut game, LEAVE);
    }

    /// Rule fixture: a group whose pieces all hold Cash offers each holder, so a
    /// second Cash joins a chosen holder's stack (R 4.5.2: a piece may hold several).
    #[test]
    fn a_holder_already_holding_cash_can_take_another() {
        let mut game = decision(SPLIT);
        crate::game::cash::fixture::hold(
            &mut game,
            "havana",
            (Faction::Syndicate, Kind::Guerrilla, State::Underground),
            1,
        );
        ok(&mut game, CONSTRUCT_PROFIT);
        ok(&mut game, USE);
        let rows = rows(&game, "havana");
        assert!(rows.contains(&"profit:place:havana:syndicate:underground:1".to_owned()));
        assert!(!rows.contains(&"profit:place:havana:syndicate:underground".to_owned()));
        ok(&mut game, "profit:place:havana:syndicate:underground:1");
        ok(&mut game, COMMIT);
        assert_eq!(
            held(&game),
            [("havana".into(), Faction::Syndicate, Kind::Guerrilla, 2)]
        );
        assert_eq!(game.cash_violation(), None);
    }

    #[test]
    fn placement_actions_round_trip() {
        for action in HAVANA_ROWS
            .iter()
            .map(|a| a.to_string())
            .chain(["profit:place:havana:syndicate:underground:2".to_owned()])
        {
            assert_eq!(CashPlacement::parse(&action).unwrap().action(), action);
        }
        assert!(CashPlacement::parse("profit:place:havana:syndicate:underground:0").is_none());
        assert!(CashPlacement::parse("profit:place:havana:syndicate:base").is_none());
    }
}
