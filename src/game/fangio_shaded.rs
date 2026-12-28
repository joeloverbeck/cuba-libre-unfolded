//! The shaded Event of Fangio (card 21): "In 2 spaces with any Casinos, open a closed
//! Casino or place 1 Cash with a Guerrilla or cube." The faction that executes it
//! (R 2.3.4, 5.2) chooses one effect in each of up to two distinct spaces
//! containing any Casino (open or closed), to the extent possible under R 5.1.3.
//!
//! Each selection is an authority-persisted decision (`fangio:shaded:open:<space>`,
//! `fangio:shaded:cash:<space>:<faction>:<group>[:<n>]`, or
//! `fangio:shaded:unselect:<space>`), so editing changes no pieces, Cash, Control or
//! standings and exact replay (ADR 0003) restores pending selections on restart. One
//! commit (`fangio:shaded:commit`) applies every selected effect atomically, awards no
//! Profit income and records the Event.
use super::construct::cash_holders;
use super::*;

pub(super) const OPEN: &str = "fangio:shaded:open:";
pub(super) const CASH: &str = "fangio:shaded:cash:";
pub(super) const UNSELECT: &str = "fangio:shaded:unselect:";
pub(crate) const COMMIT: &str = "fangio:shaded:commit";
/// The rule each selection step falls under: executing the Event (R 5.1).
const STEP_RULE: &str = "R 5.1";
/// The rules the commit falls under: opening a closed Casino (1.4.4), placing Cash
/// (4.5.2) and an Event that resolves as far as it can (5.1.3).
const COMMIT_RULE: &str = "R 1.4.4, 4.5.2, 5.1.3";
const MAX_SPACES: usize = 2;

/// The shaded Event once a faction selects it on card 21. Until committed,
/// `selections` holds the editable pending choices and `obsolete` records any space
/// whose selected Cash holder was removed during mid-Event voluntary removal; once
/// committed, `selections` records what the single commit carried out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FangioShaded {
    pub selections: Vec<ShadedEffect>,
    pub obsolete: Vec<String>,
    pub committed: bool,
}

/// One space's chosen effect for shaded Fangio (Card 21; R 1.4.4, 4.5.2, 5.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum ShadedEffect {
    /// Open one existing closed Casino in `space` for free (0 Resources, no Available
    /// Casino spent; updates Syndicate Open Casinos and space Control under R 1.4.4, 1.7).
    OpenCasino { space: String },
    /// Place 1 Available Cash marker with a specific Guerrilla or cube of any faction
    /// in `space` (R 4.5.2; holder's faction owns it; awards no Profit income).
    PlaceCash(CashPlacement),
}

impl ShadedEffect {
    pub fn space(&self) -> &str {
        match self {
            Self::OpenCasino { space } => space,
            Self::PlaceCash(placement) => &placement.space,
        }
    }

    pub fn is_cash(&self) -> bool {
        matches!(self, Self::PlaceCash(_))
    }

    /// The action that selects this effect: `fangio:shaded:open:<space>` or
    /// `fangio:shaded:cash:<space>:<faction>:<group>[:<n>]`.
    pub fn action(&self) -> String {
        match self {
            Self::OpenCasino { space } => format!("{OPEN}{space}"),
            Self::PlaceCash(placement) => format!("{CASH}{}:{}", placement.space, placement.slug()),
        }
    }

    pub fn parse(action: &str) -> Option<Self> {
        if let Some(space) = action.strip_prefix(OPEN) {
            return (!space.is_empty() && !space.contains(':')).then(|| Self::OpenCasino {
                space: space.to_owned(),
            });
        }
        let (space, slug) = action.strip_prefix(CASH)?.split_once(':')?;
        CashPlacement::from_slug(space, slug).map(Self::PlaceCash)
    }

    /// How the space popover labels this row.
    pub fn row_label(&self) -> String {
        match self {
            Self::OpenCasino { .. } => "Open 1 closed Casino".into(),
            Self::PlaceCash(placement) => placement.row_label(),
        }
    }

    /// Short phrase for panel rows and space tags.
    pub fn verb_phrase(&self) -> String {
        match self {
            Self::OpenCasino { .. } => "open 1 closed Casino".into(),
            Self::PlaceCash(placement) => format!("1 Cash {}", placement.under()),
        }
    }

    /// What it did, as the record's item.
    fn done(&self, space_name: &str) -> ResultItem {
        let line = match self {
            Self::OpenCasino { .. } => {
                let casinos = (Faction::Syndicate, Kind::Casino);
                PieceLine::turned(space_name, casinos, [State::Closed, State::Open], 1)
                    .say("opened")
            }
            Self::PlaceCash(at) => PieceLine::cash_under(space_name, 1, at),
        };
        ResultItem::new(self.sentence(space_name)).drawn(line)
    }

    /// Full sentence for the record, previews and reports.
    pub fn sentence(&self, space_name: &str) -> String {
        match self {
            Self::OpenCasino { .. } => format!("{space_name}: 1 closed Casino opened"),
            Self::PlaceCash(placement) => placement.sentence(space_name),
        }
    }
}

/// One offered effect row in a Casino space's popover while shaded Fangio is open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FangioShadedRow {
    pub action: String,
    pub effect: ShadedEffect,
    pub selected: bool,
}

/// What the observation and faction seats report of shaded Fangio on card 21.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FangioShadedView {
    pub open: bool,
    pub committed: bool,
    /// Maximum number of distinct Casino spaces that can carry out an effect (0, 1 or 2; R 5.1.3).
    pub max_effects: usize,
    pub selections: Vec<ShadedEffect>,
    /// Selected spaces whose pending effect is no longer legal after a board change.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub obsolete: Vec<String>,
    pub reach: Vec<String>,
    pub refused: Vec<SpaceReason>,
    pub rows: Vec<FangioShadedRow>,
    pub unselected: Option<String>,
    /// What the commit did, one item for each space.
    pub record: Vec<ResultItem>,
}

/// Whether `space` contains any Casino, open or closed (Card 21 shaded text).
pub(crate) fn has_any_casino(space: &Space) -> bool {
    space
        .pieces
        .iter()
        .any(|p| p.kind == Kind::Casino && p.count > 0)
}

fn can_open_casino(space: &Space) -> bool {
    space.casino_count(State::Closed) > 0
}

fn can_place_cash_on_board(space: &Space) -> bool {
    !cash_holders(space).is_empty()
}

fn spaces_word(count: usize) -> &'static str {
    if count == 1 { "space" } else { "spaces" }
}

/// Whether `action` is one of shaded Fangio's decisions.
pub(super) fn is_action(action: &str) -> bool {
    action == COMMIT
        || action.starts_with(OPEN)
        || action.starts_with(CASH)
        || action.starts_with(UNSELECT)
}

impl Game {
    pub(crate) fn fangio_shaded_open(&self) -> bool {
        self.fangio_shaded
            .as_ref()
            .is_some_and(|event| !event.committed)
    }

    /// Maximum number of distinct Casino spaces that can carry out a legal effect on
    /// the current board, accounting for shared Cash Available (R 4.5.2, 5.1.3).
    pub(crate) fn fangio_shaded_max_effects(&self) -> usize {
        struct SpaceEffects {
            can_open: bool,
            can_cash: bool,
        }
        let cash_avail = usize::from(self.cash_available());
        let eligible: Vec<SpaceEffects> = self
            .spaces
            .iter()
            .filter(|space| has_any_casino(space))
            .filter_map(|space| {
                let can_open = can_open_casino(space);
                let can_cash = cash_avail >= 1 && can_place_cash_on_board(space);
                (can_open || can_cash).then_some(SpaceEffects { can_open, can_cash })
            })
            .collect();
        for i in 0..eligible.len() {
            for j in (i + 1)..eligible.len() {
                let first = &eligible[i];
                let second = &eligible[j];
                let feasible = (first.can_open && second.can_open)
                    || (cash_avail >= 1
                        && ((first.can_open && second.can_cash)
                            || (first.can_cash && second.can_open)))
                    || (cash_avail >= 2 && first.can_cash && second.can_cash);
                if feasible {
                    return MAX_SPACES;
                }
            }
        }
        usize::from(!eligible.is_empty())
    }

    /// Whether `candidate` (distinct spaces, each effect board-legal, total Cash <=
    /// Available) can be extended to `fangio_shaded_max_effects()` distinct spaces.
    fn fangio_shaded_can_extend(&self, candidate: &[ShadedEffect]) -> bool {
        let max = self.fangio_shaded_max_effects();
        let cash_avail = usize::from(self.cash_available());
        let cash_used = candidate.iter().filter(|e| e.is_cash()).count();
        if candidate.len() > max || cash_used > cash_avail {
            return false;
        }
        if candidate.len() == max || candidate.is_empty() {
            return true;
        }
        // `max == 2` and `candidate.len() == 1`: check whether another distinct Casino
        // space can offer a legal second effect with the remaining Cash Available.
        let used_space = candidate[0].space();
        let rem_cash = cash_avail - cash_used;
        self.spaces
            .iter()
            .filter(|space| has_any_casino(space) && space.id != used_space)
            .any(|space| {
                can_open_casino(space) || (rem_cash >= 1 && can_place_cash_on_board(space))
            })
    }

    /// Whether a single effect is legal on the current board (ignoring other selections
    /// and shared Cash Available).
    fn fangio_shaded_effect_on_board(&self, effect: &ShadedEffect) -> bool {
        let Some(space) = self.spaces.iter().find(|s| s.id == effect.space()) else {
            return false;
        };
        if !has_any_casino(space) {
            return false;
        }
        match effect {
            ShadedEffect::OpenCasino { .. } => can_open_casino(space),
            ShadedEffect::PlaceCash(placement) => cash_holders(space).contains(placement),
        }
    }

    /// Why a Casino space cannot carry out any effect right now, or `None` if it can.
    fn fangio_shaded_space_refusal(&self, space: &Space) -> Option<&'static str> {
        let open = can_open_casino(space);
        let has_holder = can_place_cash_on_board(space);
        let has_cash = self.cash_available() > 0;
        if open || (has_holder && has_cash) {
            return None;
        }
        Some(match (has_holder, has_cash) {
            (false, _) => "No closed Casino and no Guerrilla or cube",
            (true, false) => "No closed Casino; no Cash Available (R 4.5.2)",
            (true, true) => unreachable!("checked above"),
        })
    }

    fn fangio_shaded_reach(&self) -> Vec<&Space> {
        self.spaces
            .iter()
            .filter(|space| {
                has_any_casino(space) && self.fangio_shaded_space_refusal(space).is_none()
            })
            .collect()
    }

    /// Hypothetical selection obtained by selecting `effect` (replacing any prior effect
    /// in the same space, never duplicating a space).
    fn fangio_shaded_with(&self, effect: &ShadedEffect) -> Vec<ShadedEffect> {
        let current = self
            .fangio_shaded
            .as_ref()
            .map_or(&[][..], |event| event.selections.as_slice());
        let mut next = Vec::with_capacity(current.len() + 1);
        let mut replaced = false;
        for existing in current {
            if existing.space() == effect.space() {
                next.push(effect.clone());
                replaced = true;
            } else {
                next.push(existing.clone());
            }
        }
        if !replaced {
            next.push(effect.clone());
        }
        next
    }

    /// Updates or invalidates any pending shaded Fangio selection in `space_id` after a
    /// Cash holder (1-based `removed_k` among holders of `(faction, kind, state)`) was
    /// removed by mid-Event voluntary removal (R 1.4.1, 4.5.2).
    pub(in crate::game) fn on_holder_removed(
        &mut self,
        space_id: &str,
        faction: Faction,
        kind: Kind,
        state: State,
        removed_k: u8,
    ) {
        let Some(event) = self.fangio_shaded.as_mut().filter(|event| !event.committed) else {
            return;
        };
        for effect in &mut event.selections {
            let ShadedEffect::PlaceCash(placement) = effect else {
                continue;
            };
            if placement.space != space_id || placement.piece() != (faction, kind, state) {
                continue;
            }
            match placement.holder {
                Some(k) if k == removed_k => {
                    if !event.obsolete.iter().any(|s| s == space_id) {
                        event.obsolete.push(space_id.to_owned());
                    }
                }
                Some(j) if j > removed_k => {
                    placement.holder = Some(j - 1);
                }
                _ => {}
            }
        }
    }

    /// Keeps each pending placement with the piece it names while a Cash owner's transfer moves
    /// the Cash of that piece or of one like it (R 4.5.2): the pieces of a group are told apart
    /// only by whether they hold Cash, and then by their order.
    pub(in crate::game) fn fangio_follows_transfer(&mut self, moved: &CashTransfer) {
        let Some(event) = self.fangio_shaded.as_mut().filter(|event| !event.committed) else {
            return;
        };
        let space = self.spaces.iter().find(|s| s.id == moved.from.space);
        let space = space.expect("the transfer's space");
        for effect in &mut event.selections {
            let ShadedEffect::PlaceCash(placement) = effect else {
                continue;
            };
            if placement.space != space.id {
                continue;
            }
            let piece = placement.piece();
            if piece == moved.from.piece()
                && let (Some(selected), Some(emptied)) = (placement.holder, moved.from.holder)
            {
                placement.holder = match selected.cmp(&emptied) {
                    std::cmp::Ordering::Less => Some(selected),
                    // The selected piece now holds none.
                    std::cmp::Ordering::Equal => None,
                    std::cmp::Ordering::Greater => Some(selected - 1),
                };
            }
        }
        let (space, piece) = (space.id.clone(), moved.to.piece());
        self.fangio_follows_cash(&space, piece);
    }

    /// Keeps a pending placement with the piece it names once Cash has come to `piece` in
    /// `space_id`. With every piece of the group holding Cash now, the selected one that held none
    /// is the one that took it, last in their order.
    pub(in crate::game) fn fangio_follows_cash(
        &mut self,
        space_id: &str,
        piece: (Faction, Kind, State),
    ) {
        let Some(event) = self.fangio_shaded.as_mut().filter(|event| !event.committed) else {
            return;
        };
        let space = self.spaces.iter().find(|s| s.id == space_id);
        let space = space.expect("the space of the Cash");
        let held = space.cash.iter().filter(|held| held.piece() == piece);
        let holders = held.count();
        let group = space.pieces.iter().filter(|group| group.piece() == piece);
        let pieces: u8 = group.map(|group| group.count).sum();
        if holders != usize::from(pieces) {
            return;
        }
        for effect in &mut event.selections {
            if let ShadedEffect::PlaceCash(placement) = effect
                && placement.space == space_id
                && placement.piece() == piece
                && placement.holder.is_none()
            {
                placement.holder = u8::try_from(holders).ok();
            }
        }
    }

    /// Voids each pending choice whose piece a return took, until its space is chosen again. The
    /// board alone would forget it: Cash that moves later can make another piece look like the one
    /// that left.
    pub(in crate::game) fn void_lost_fangio_choices(&mut self) {
        let Some(event) = self.fangio_shaded.as_ref().filter(|event| !event.committed) else {
            return;
        };
        let lost = event.selections.iter().filter(|effect| {
            !self.fangio_shaded_effect_on_board(effect)
                && !event.obsolete.iter().any(|space| space == effect.space())
        });
        let lost: Vec<String> = lost.map(|effect| effect.space().to_owned()).collect();
        let event = self.fangio_shaded.as_mut().expect("the Event is open");
        event.obsolete.extend(lost);
    }

    /// Whether a pending shaded Fangio selection is obsolete after a mid-Event board
    /// change: either the effect is no longer on the board, or its selected Cash holder
    /// was explicitly removed (even if another holder shifted into the same ordinal).
    pub(in crate::game) fn fangio_shaded_effect_is_obsolete(&self, effect: &ShadedEffect) -> bool {
        !self.fangio_shaded_effect_on_board(effect)
            || self
                .fangio_shaded
                .as_ref()
                .is_some_and(|e| e.obsolete.iter().any(|s| s == effect.space()))
    }

    /// Notes for the executor's voluntary-removal preview when removing pieces would make
    /// a pending shaded Fangio selection obsolete.
    pub(in crate::game) fn fangio_removal_notes(&self, after: &Game) -> Vec<String> {
        let Some(event) = after.fangio_shaded.as_ref().filter(|e| !e.committed) else {
            return vec![];
        };
        event
            .selections
            .iter()
            .filter(|effect| {
                !self.fangio_shaded_effect_is_obsolete(effect)
                    && after.fangio_shaded_effect_is_obsolete(effect)
            })
            .map(|effect| {
                format!(
                    "After Done, your pending Fangio selection in {} ({}) will be obsolete and must be replaced or removed.",
                    after.space_named(effect.space()).name,
                    effect.verb_phrase()
                )
            })
            .collect()
    }

    /// Why selecting `effect` is refused right now, or `None` when it is legal.
    fn fangio_shaded_choice_refusal(&self, effect: &ShadedEffect) -> Option<String> {
        let selections = self
            .fangio_shaded
            .as_ref()
            .map_or(&[][..], |event| event.selections.as_slice());
        if selections.contains(effect) && !self.fangio_shaded_effect_is_obsolete(effect) {
            return Some("Selected for Fangio. Remove it in the panel to choose again.".into());
        }
        if effect.is_cash() && self.cash_available() == 0 {
            return Some("No Cash Available (R 4.5.2).".into());
        }
        let max = self.fangio_shaded_max_effects();
        let replacing = selections.iter().any(|e| e.space() == effect.space());
        if !replacing && selections.len() >= max {
            return Some(format!(
                "Fangio acts in at most {max} {} here. Remove a selected space in the panel first (R 5.1.3).",
                spaces_word(max)
            ));
        }
        let next = self.fangio_shaded_with(effect);
        if next.len() > max {
            return Some(format!(
                "Only {max} {} can now resolve (R 5.1.3). Remove an obsolete or extra selected space in the panel first.",
                spaces_word(max)
            ));
        }
        let cash_needed = next.iter().filter(|e| e.is_cash()).count();
        if cash_needed > usize::from(self.cash_available()) {
            let other = selections
                .iter()
                .find(|e| e.is_cash() && e.space() != effect.space())
                .map(|e| self.space_named(e.space()).name.as_str())
                .unwrap_or("another space");
            return Some(format!(
                "Only {} Cash Available, already selected in {other} (R 4.5.2). Switch or remove {other} first.",
                self.cash_available()
            ));
        }
        if !self.fangio_shaded_can_extend(&next) {
            return Some(
                "Choosing Cash here uses the last Available Cash and leaves no legal effect in another Casino space. Two spaces can resolve (R 5.1.3)."
                    .into(),
            );
        }
        None
    }

    /// Why committing `selections` is refused right now, or `None` when ready to commit.
    fn fangio_shaded_commit_refusal(&self, selections: &[ShadedEffect]) -> Option<String> {
        for (i, effect) in selections.iter().enumerate() {
            if selections[..i].iter().any(|e| e.space() == effect.space()) {
                return Some("Fangio acts in two distinct spaces: one effect per space.".into());
            }
            if self.fangio_shaded_effect_is_obsolete(effect) {
                let space = &self.space_named(effect.space()).name;
                return Some(format!(
                    "{space}: {} is no longer legal after the board changed. Replace or remove {space} before committing (R 5.1.3).",
                    effect.verb_phrase()
                ));
            }
        }
        let max = self.fangio_shaded_max_effects();
        if selections.len() > max {
            return Some(format!(
                "Fangio acts in at most {max} {} here (R 5.1.3).",
                spaces_word(max)
            ));
        }
        let cash_used = selections.iter().filter(|e| e.is_cash()).count();
        if cash_used > usize::from(self.cash_available()) {
            return Some("Not enough Cash Available (R 4.5.2).".into());
        }
        if selections.len() < max {
            return Some(if selections.is_empty() {
                format!(
                    "Choose {} distinct Casino {} on the map ({max} can resolve, R 5.1.3).",
                    max,
                    spaces_word(max)
                )
            } else {
                "Choose a second distinct Casino space on the map: 2 spaces can resolve (R 5.1.3)."
                    .into()
            });
        }
        None
    }

    /// The position after applying `selections`, without marking committed.
    fn fangio_shaded_apply_effects(&mut self, selections: &[ShadedEffect]) {
        for effect in selections {
            let space = self
                .spaces
                .iter_mut()
                .find(|s| s.id == effect.space())
                .expect("A checked Fangio Casino space");
            match effect {
                ShadedEffect::OpenCasino { .. } => {
                    space.open_casinos(1).expect("A checked closed Casino");
                }
                ShadedEffect::PlaceCash(placement) => space.give_cash(placement, 1),
            }
        }
    }

    fn fangio_shaded_sentences(&self, selections: &[ShadedEffect]) -> Vec<String> {
        selections
            .iter()
            .map(|effect| effect.sentence(&self.space_named(effect.space()).name))
            .collect()
    }

    pub(crate) fn fangio_shaded_view(&self) -> Option<FangioShadedView> {
        let event = self.fangio_shaded.as_ref()?;
        let open = !event.committed;
        let max_effects = if open {
            self.fangio_shaded_max_effects()
        } else {
            event.selections.len()
        };
        let reach: Vec<String> = if open {
            self.fangio_shaded_reach()
                .iter()
                .map(|space| space.id.clone())
                .collect()
        } else {
            vec![]
        };
        let refused: Vec<SpaceReason> = if open {
            self.spaces
                .iter()
                .filter(|space| has_any_casino(space))
                .filter_map(|space| {
                    Some(SpaceReason {
                        space: space.id.clone(),
                        reason: self.fangio_shaded_space_refusal(space)?.into(),
                    })
                })
                .collect()
        } else {
            vec![]
        };
        let mut rows = vec![];
        if open {
            for space in self.fangio_shaded_reach() {
                if can_open_casino(space) {
                    let effect = ShadedEffect::OpenCasino {
                        space: space.id.clone(),
                    };
                    rows.push(FangioShadedRow {
                        action: effect.action(),
                        selected: event.selections.contains(&effect)
                            && !self.fangio_shaded_effect_is_obsolete(&effect),
                        effect,
                    });
                }
                for placement in cash_holders(space) {
                    let effect = ShadedEffect::PlaceCash(placement);
                    rows.push(FangioShadedRow {
                        action: effect.action(),
                        selected: event.selections.contains(&effect)
                            && !self.fangio_shaded_effect_is_obsolete(&effect),
                        effect,
                    });
                }
            }
        }
        let unselected = if open && event.selections.is_empty() {
            Some(match max_effects {
                0 => "No Casino space can open a closed Casino or place Available Cash (R 5.1.3)."
                    .into(),
                1 => "Selected · 1 space: none yet. Only 1 Casino space can resolve (R 5.1.3)."
                    .into(),
                _ => "Selected · 2 spaces: none yet. Open a closed Casino or place 1 Cash in each; nothing changes until the commit."
                    .into(),
            })
        } else {
            None
        };
        let committed = event.selections.iter().filter(|_| event.committed);
        let record = committed
            .map(|effect| effect.done(&self.space_named(effect.space()).name))
            .collect();
        let obsolete: Vec<String> = if open {
            event
                .selections
                .iter()
                .filter(|effect| self.fangio_shaded_effect_is_obsolete(effect))
                .map(|effect| effect.space().to_owned())
                .collect()
        } else {
            vec![]
        };
        Some(FangioShadedView {
            open,
            committed: event.committed,
            max_effects,
            selections: event.selections.clone(),
            obsolete,
            reach,
            refused,
            rows,
            unselected,
            record,
        })
    }

    /// The choices offered while a faction executes shaded Fangio on card 21.
    pub(super) fn fangio_shaded_choices(&self) -> Vec<Choice> {
        let Some(event) = self.fangio_shaded.as_ref().filter(|event| !event.committed) else {
            return vec![];
        };
        let mut choices = vec![];
        for space in self.fangio_shaded_reach() {
            if can_open_casino(space) {
                let effect = ShadedEffect::OpenCasino {
                    space: space.id.clone(),
                };
                let refusal = self.fangio_shaded_choice_refusal(&effect);
                choices.push(
                    self.offer(
                        &effect.action(),
                        effect.row_label(),
                        refusal.is_none(),
                        STEP_RULE,
                        refusal.unwrap_or_else(|| {
                            format!(
                                "{} · open 1 closed Casino for free (0 Resources, R 1.4.4, 5.1). Commit Fangio in the panel.",
                                space.name
                            )
                        }),
                    )
                    .at(&space.id, true),
                );
            }
            for placement in cash_holders(space) {
                let effect = ShadedEffect::PlaceCash(placement.clone());
                let refusal = self.fangio_shaded_choice_refusal(&effect);
                choices.push(
                    self.offer(
                        &effect.action(),
                        effect.row_label(),
                        refusal.is_none(),
                        STEP_RULE,
                        refusal.unwrap_or_else(|| {
                            format!(
                                "{} · place 1 Cash {}: {} owns it; no Profit income (R 4.5.2, 5.1). Commit Fangio in the panel.",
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
        for effect in &event.selections {
            let name = &self.space_named(effect.space()).name;
            let obsolete = self.fangio_shaded_effect_is_obsolete(effect);
            let label = if obsolete {
                format!("{name} · obsolete selection ×")
            } else {
                format!("{name} · {} ×", effect.verb_phrase())
            };
            let explanation = if obsolete {
                format!(
                    "{name}: {} is no longer legal after the board changed. Remove {name} from Fangio's selection, or pick another effect in {name} on the map.",
                    effect.verb_phrase()
                )
            } else {
                format!("Remove {name} from Fangio's selection. Nothing changes until the commit.")
            };
            choices.push(self.offer(
                &format!("{UNSELECT}{}", effect.space()),
                label,
                true,
                STEP_RULE,
                explanation,
            ));
        }
        choices.push(self.fangio_shaded_commit_choice(&event.selections));
        choices
    }

    fn fangio_shaded_commit_choice(&self, selections: &[ShadedEffect]) -> Choice {
        let max = self.fangio_shaded_max_effects();
        let refusal = self.fangio_shaded_commit_refusal(selections);
        let opens = selections
            .iter()
            .filter(|e| matches!(e, ShadedEffect::OpenCasino { .. }))
            .count();
        let cash = selections.iter().filter(|e| e.is_cash()).count();
        let label = if max == 0 {
            "Resolve Fangio · no effect".to_owned()
        } else if refusal.is_some() {
            "Resolve Fangio · shaded".to_owned()
        } else {
            let mut parts = vec![];
            if opens > 0 {
                parts.push(format!(
                    "Open {opens} {}",
                    if opens == 1 { "Casino" } else { "Casinos" }
                ));
            }
            if cash > 0 {
                parts.push(format!("Place {cash} Cash"));
            }
            format!("Fangio · {}", parts.join(", "))
        };
        if let Some(refusal) = refusal {
            return self
                .offer(COMMIT, label, false, COMMIT_RULE, refusal)
                .refused_as(Refusal::EarlierStep);
        }
        let sentences = self.fangio_shaded_sentences(selections);
        let mut notes = vec![];
        if max == 0 {
            notes.push(
                "No Casino space can open a closed Casino or place Available Cash; the Event resolves with no effect (R 5.1.3)."
                    .to_owned(),
            );
        } else if max == 1 {
            notes.push(
                "Only 1 Casino space can resolve; the Event implements what it can (R 5.1.3)."
                    .to_owned(),
            );
        }
        if cash > 0 {
            notes.push("Cash placed by Fangio earns no Profit income (R 4.5.2, 5.1).".to_owned());
        }
        notes.push(self.after_event_note());
        let explanation = if sentences.is_empty() {
            notes.join(" ")
        } else {
            format!("At once: {}. {}", sentences.join("; "), notes.join(" "))
        };
        let mut choice = self.offer(COMMIT, label, true, COMMIT_RULE, explanation);
        choice.rule_notes = notes;
        choice
    }

    /// Cash placement items added to `fangio:shaded:commit`'s ON COMMIT list (matching
    /// Profit's exact wording so the result-list oracle verifies every Cash change).
    pub(in crate::game) fn fangio_shaded_cash_items(&self, after: &Game) -> Vec<ResultItem> {
        let Some(event) = self.fangio_shaded.as_ref().filter(|e| !e.committed) else {
            return vec![];
        };
        let mut items: Vec<ResultItem> = event
            .selections
            .iter()
            .filter_map(|effect| match effect {
                ShadedEffect::PlaceCash(p) => Some(self.held_cash_item(p)),
                ShadedEffect::OpenCasino { .. } => None,
            })
            .collect();
        if after.cash_available() != self.cash_available() {
            items.push(results::cash_available_item(
                self.cash_available(),
                after.cash_available(),
            ));
        }
        items
    }

    /// Preview notes for `fangio:shaded:commit`: each effect's sentence, Cash Available,
    /// R 5.1.3 explanation when fewer than 2 spaces can resolve, and what follows the Event.
    pub(in crate::game) fn fangio_shaded_notes(&self, after: &Game) -> Vec<String> {
        let Some(event) = self.fangio_shaded.as_ref().filter(|e| !e.committed) else {
            return vec![];
        };
        let max = self.fangio_shaded_max_effects();
        let mut notes: Vec<String> = self
            .fangio_shaded_sentences(&event.selections)
            .into_iter()
            .map(|sentence| format!("{sentence}."))
            .collect();
        if after.cash_available() != self.cash_available() {
            notes.push(format!(
                "Cash Available {} → {}.",
                self.cash_available(),
                after.cash_available()
            ));
        }
        if event.selections.iter().any(ShadedEffect::is_cash) {
            notes.push("No Profit income is awarded (R 4.5.2, 5.1).".into());
        }
        if max == 0 {
            notes.push(
                "No Casino space can open a closed Casino or place Available Cash; the Event resolves with no effect (R 5.1.3)."
                    .into(),
            );
        } else if max == 1 {
            notes.push(
                "Only 1 Casino space can resolve; the Event implements what it can (R 5.1.3)."
                    .into(),
            );
        }
        notes.push(self.after_event_note());
        notes
    }

    /// Applies a shaded Fangio selection, removal or single atomic commit.
    pub(super) fn apply_fangio_shaded(&mut self, action: &str) -> Result<(), String> {
        if !self.fangio_shaded_open() || self.transfer.is_some() || self.removal.is_some() {
            return Err("Fangio's shaded Event is not open.".into());
        }
        if action == COMMIT {
            let selections = self
                .fangio_shaded
                .as_ref()
                .expect("shaded Fangio is open")
                .selections
                .clone();
            if let Some(refusal) = self.fangio_shaded_commit_refusal(&selections) {
                return Err(refusal);
            }
            self.fangio_shaded_apply_effects(&selections);
            let event = self.fangio_shaded.as_mut().expect("shaded Fangio is open");
            event.obsolete.clear();
            event.committed = true;
            return Ok(());
        }
        if let Some(space) = action.strip_prefix(UNSELECT) {
            let event = self.fangio_shaded.as_mut().expect("shaded Fangio is open");
            let before = event.selections.len();
            event.selections.retain(|e| e.space() != space);
            if event.selections.len() == before {
                return Err("That space is not selected for Fangio.".into());
            }
            event.obsolete.retain(|s| s != space);
            return Ok(());
        }
        let effect = ShadedEffect::parse(action).ok_or("Unsupported Fangio decision.")?;
        if !self.fangio_shaded_effect_on_board(&effect) {
            return Err("That Casino or holder is not available in this space.".into());
        }
        if let Some(refusal) = self.fangio_shaded_choice_refusal(&effect) {
            return Err(refusal);
        }
        let next = self.fangio_shaded_with(&effect);
        let event = self.fangio_shaded.as_mut().expect("shaded Fangio is open");
        event.obsolete.retain(|s| s != effect.space());
        event.selections = next;
        Ok(())
    }

    /// Why `space` is in its map state while a faction executes shaded Fangio (#170).
    pub(super) fn fangio_shaded_reason(&self, space: &Space) -> String {
        let selections = self
            .fangio_shaded
            .as_ref()
            .map_or(&[][..], |event| event.selections.as_slice());
        if let Some(selected) = selections.iter().find(|e| e.space() == space.id) {
            if self.fangio_shaded_effect_is_obsolete(selected) {
                return "Selected · holder gone".into();
            }
            return match selected {
                ShadedEffect::OpenCasino { .. } => "Selected · Open Casino".into(),
                ShadedEffect::PlaceCash(_) => "Selected · 1 Cash".into(),
            };
        }
        if !has_any_casino(space) {
            return "No Casino here (Card 21)".into();
        }
        if self.fangio_shaded_space_refusal(space).is_some() {
            return if !can_place_cash_on_board(space) {
                "No closed Casino or piece".into()
            } else {
                "No closed Casino; no Cash".into()
            };
        }
        match (
            can_open_casino(space),
            self.cash_available() > 0 && can_place_cash_on_board(space),
        ) {
            (true, true) => "Open Casino or place Cash".into(),
            (true, false) => "Open 1 closed Casino here".into(),
            (false, true) => "Place 1 Cash here".into(),
            (false, false) => "No legal Fangio effect here".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::the_twelve::HAVANA_TIE_ACTIONS;

    const SPLIT: &str = "the-twelve:remove:havana:directorio-underground-1,syndicate-underground-1";

    fn card_21_after(extra: &[&str]) -> Game {
        let mut game = Game::opening_with_seed(crate::save::Session::KIDNAP_ROLLS_1);
        for action in HAVANA_TIE_ACTIONS
            .iter()
            .copied()
            .chain(["event:shaded", SPLIT])
            .chain(extra.iter().copied())
            .chain(["end-construct", "advance-card"])
        {
            while action == "advance-card" && game.observe().cash_ask.is_some() {
                game.apply("keep-cash").unwrap();
            }
            game.apply(action)
                .unwrap_or_else(|e| panic!("{action}: {e}"));
        }
        assert_eq!(game.current_card(), 21);
        game
    }

    fn plain_card_21() -> Game {
        card_21_after(&["syndicate:construct", "construct:las-villas:place"])
    }

    fn profit_cash_card_21() -> Game {
        card_21_after(&[
            "syndicate:construct",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:syndicate:underground",
            "profit:commit",
        ])
    }

    fn profit_close_card_21() -> Game {
        card_21_after(&[
            "syndicate:construct",
            "profit",
            "profit:side:close",
            "profit:close:la-habana:casino:1",
            "profit:commit",
            "construct:las-villas:place",
        ])
    }

    fn offered(game: &Game, action: &str) -> Choice {
        game.observe()
            .choices
            .into_iter()
            .find(|c| c.action() == action)
            .unwrap_or_else(|| panic!("{action} is not offered"))
    }

    fn refuse(game: &mut Game, owner: Faction, revision: u64, action: &str) -> String {
        let before = game.clone();
        let err = game
            .submit(owner, revision, &format!("{revision}:{action}"))
            .expect_err(&format!("{action} was accepted"));
        assert_eq!(*game, before, "{action} mutated state on refusal");
        err
    }

    fn open_casinos(game: &Game) -> u8 {
        game.spaces
            .iter()
            .map(|s| s.casino_count(State::Open))
            .sum()
    }

    fn closed_casinos(game: &Game, space: &str) -> u8 {
        game.space_named(space).casino_count(State::Closed)
    }

    fn open_casinos_in(game: &Game, space: &str) -> u8 {
        game.space_named(space).casino_count(State::Open)
    }

    fn standing(game: &Game, faction: Faction) -> (i16, i16) {
        let s = game
            .standings()
            .into_iter()
            .find(|s| s.faction == faction)
            .unwrap();
        (s.score, s.margin)
    }

    fn clear_casinos_except(game: &mut Game, keep: &[&str]) {
        for space in &mut game.spaces {
            if keep.contains(&space.id.as_str()) {
                continue;
            }
            for piece in space.pieces.iter_mut().filter(|p| p.kind == Kind::Casino) {
                game.available
                    .iter_mut()
                    .find(|a| a.faction == Faction::Syndicate && a.kind == Kind::Casino)
                    .unwrap()
                    .count += piece.count;
                piece.count = 0;
            }
            space.pieces.retain(|p| p.count > 0);
        }
    }

    fn place_fixture_cash(game: &mut Game, space: &str, count: u8) {
        let holder = cash_holders(game.space_named(space)).remove(0);
        let s = game.spaces.iter_mut().find(|s| s.id == space).unwrap();
        s.give_cash(&holder, count);
    }

    /// Mixed pair on the played route: open closed Casino in Las Villas (closed-only Casino
    /// space with holders) and place 1 Cash under Directorio's Guerrilla in Havana.
    /// Verifies free opening, ownership, Cash Available, no Profit income, editing without
    /// mutation, single commit, Control, standings, Event box and Directorio 2nd Eligible handoff.
    #[test]
    fn mixed_pair_opens_closed_only_casino_and_places_cash_for_directorio() {
        let mut game = plain_card_21();
        assert!(offered(&game, "event:shaded").supported);
        assert!(offered(&game, "event:unshaded").supported);
        assert_eq!(closed_casinos(&game, "las-villas"), 1);
        assert_eq!(open_casinos_in(&game, "las-villas"), 0);
        assert_eq!(open_casinos(&game), 3);
        assert_eq!(game.cash_available(), 4);
        let resources_before = game.resources;
        let available_before = game.available.clone();

        game.apply("event:shaded").unwrap();
        let open_view = game.observe();
        assert_eq!(open_view.owner, Faction::Government);
        assert_eq!(open_view.executing, Some(Faction::Government));
        assert_eq!(open_view.event_executor, Some(Faction::Government));
        let fs = open_view.fangio_shaded.as_ref().unwrap();
        assert!(fs.open && !fs.committed);
        assert_eq!(fs.max_effects, 2);
        assert_eq!(fs.reach, ["havana", "las-villas"]);
        let refused: Vec<(&str, &str)> = fs
            .refused
            .iter()
            .map(|r| (r.space.as_str(), r.reason.as_str()))
            .collect();
        assert_eq!(
            refused,
            [
                ("pinar-del-rio", "No closed Casino and no Guerrilla or cube"),
                ("la-habana", "No closed Casino and no Guerrilla or cube"),
            ]
        );

        // Closed-only Las Villas offers BOTH opening its closed Casino and placing Cash with Troops.
        assert!(offered(&game, "fangio:shaded:open:las-villas").supported);
        assert!(offered(&game, "fangio:shaded:cash:las-villas:government:troops").supported);
        // Incomplete commit refused while 0 of 2 selected.
        let rev = game.revision;
        assert!(
            refuse(&mut game, Faction::Government, rev, COMMIT).contains("2"),
            "0/2 commit must be refused"
        );

        // Select Open in Las Villas: editing changes NO pieces, Cash, Resources, or standings.
        game.apply("fangio:shaded:open:las-villas").unwrap();
        assert_eq!(closed_casinos(&game, "las-villas"), 1);
        assert_eq!(open_casinos(&game), 3);
        assert_eq!(game.cash_available(), 4);
        assert_eq!(game.resources, resources_before);

        // Duplicate space: selecting Cash in Las Villas REPLACES Open (still 1 space, never 2!).
        game.apply("fangio:shaded:cash:las-villas:government:troops")
            .unwrap();
        assert_eq!(game.fangio_shaded.as_ref().unwrap().selections.len(), 1);
        let rev = game.revision;
        assert!(
            refuse(&mut game, Faction::Government, rev, COMMIT).contains("second"),
            "1/2 commit must be refused"
        );

        // Replace back to Open in Las Villas, then remove it, then re-select mixed pair.
        game.apply("fangio:shaded:open:las-villas").unwrap();
        game.apply("fangio:shaded:unselect:las-villas").unwrap();
        assert!(game.fangio_shaded.as_ref().unwrap().selections.is_empty());

        game.apply("fangio:shaded:open:las-villas").unwrap();
        game.apply("fangio:shaded:cash:havana:directorio:underground")
            .unwrap();

        // Still no board mutation before single commit!
        assert_eq!(closed_casinos(&game, "las-villas"), 1);
        assert_eq!(game.cash_available(), 4);
        assert!(HeldCash::on(&game.spaces).is_empty());

        // Inspect combined ON COMMIT list.
        let commit_choice = offered(&game, COMMIT);
        assert!(commit_choice.supported);
        assert_eq!(commit_choice.label, "Fangio · Open 1 Casino, Place 1 Cash");
        let on_commit: Vec<&str> = commit_choice
            .on_commit()
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        assert!(
            on_commit.contains(&"Las Villas: 1 Syndicate Casino closed → open"),
            "{on_commit:?}"
        );
        assert!(
            on_commit.contains(&"Directorio holds 1 Cash in Havana"),
            "{on_commit:?}"
        );
        assert!(on_commit.contains(&"Cash Available 4 → 3"), "{on_commit:?}");
        assert!(
            on_commit.contains(&"Records Event (R 2.3.4)"),
            "{on_commit:?}"
        );
        assert!(
            on_commit.contains(&"Government becomes Ineligible for card 22"),
            "{on_commit:?}"
        );

        // Wrong seat and stale revision are refused without mutation.
        let rev = game.revision;
        refuse(&mut game, Faction::Directorio, rev, COMMIT);
        refuse(&mut game, Faction::Government, rev - 1, COMMIT);

        // Single atomic commit.
        game.apply(COMMIT).unwrap();
        assert_eq!(closed_casinos(&game, "las-villas"), 0);
        assert_eq!(open_casinos_in(&game, "las-villas"), 1);
        assert_eq!(open_casinos(&game), 4);
        assert_eq!(game.resources, resources_before); // 0 cost, 0 Profit income!
        assert_eq!(game.available, available_before); // No Available Casino spent!
        assert_eq!(game.cash_available(), 3);
        let held = HeldCash::on(&game.spaces);
        assert_eq!(held.len(), 1);
        assert_eq!(
            (
                held[0].space.as_str(),
                held[0].owner,
                held[0].kind,
                held[0].cash
            ),
            ("havana", Faction::Directorio, Kind::Guerrilla, 1)
        );
        assert_eq!(standing(&game, Faction::Syndicate).0, 4);

        // Directorio 2nd Eligible handoff.
        let done = game.observe();
        assert_eq!(done.owner, Faction::Directorio);
        assert_eq!(done.executing, None);
        assert_eq!(done.eligibility.government_box, Some(SequenceBox::Event));
        let next = done.next.as_ref().unwrap();
        assert_eq!(next.faction, Faction::Directorio);
        assert_eq!(next.role, "2nd Eligible");
        assert_eq!(
            done.choices
                .iter()
                .map(|c| (c.action(), c.supported))
                .collect::<Vec<_>>(),
            [
                ("directorio:pass", true),
                ("directorio:rally", true),
                ("directorio:march", true),
                ("directorio:attack", false),
                ("directorio:terror", true),
                ("directorio:subvert", false),
                ("directorio:ambush", false),
                ("directorio:assassinate", false),
                (
                    "cash-transfer:havana:directorio:underground:1:to:government:troops",
                    true
                ),
                (
                    "cash-transfer:havana:directorio:underground:1:to:government:police",
                    true
                ),
                (
                    "cash-transfer:havana:directorio:underground:1:to:syndicate:underground",
                    true
                ),
            ]
        );

        // Repeated commit refused without mutation.
        let rev = game.revision;
        refuse(&mut game, Faction::Government, rev, COMMIT);
        refuse(&mut game, Faction::Directorio, rev, COMMIT);
    }

    /// Both same-effect pairs: Open + Open (La Habana + Las Villas after card 20 Profit Close,
    /// flipping La Habana Control from none -> Syndicate Control and Open Casinos 2 -> 4),
    /// and Cash + Cash (Havana + Las Villas).
    #[test]
    fn both_same_effect_pairs_and_control_change_resolve_cleanly() {
        // Open + Open: La Habana (closed by card 20 Profit) + Las Villas (placed closed by Construct).
        let mut open_pair = profit_close_card_21();
        assert_eq!(open_pair.space_named("la-habana").control(), None);
        assert_eq!(open_casinos(&open_pair), 2);
        open_pair.apply("event:shaded").unwrap();
        open_pair.apply("fangio:shaded:open:la-habana").unwrap();
        open_pair.apply("fangio:shaded:open:las-villas").unwrap();
        let commit_choice = offered(&open_pair, COMMIT);
        assert_eq!(commit_choice.label, "Fangio · Open 2 Casinos");
        let on_commit: Vec<&str> = commit_choice
            .on_commit()
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        assert!(
            on_commit.contains(&"La Habana: none → Syndicate Control"),
            "{on_commit:?}"
        );
        open_pair.apply(COMMIT).unwrap();
        assert_eq!(
            open_pair.space_named("la-habana").control(),
            Some(Faction::Syndicate)
        );
        assert_eq!(open_casinos(&open_pair), 4);
        assert_eq!(open_pair.cash_available(), 4);

        // Cash + Cash: Havana (Directorio) + Las Villas (Government Troops).
        let mut cash_pair = plain_card_21();
        cash_pair.apply("event:shaded").unwrap();
        cash_pair
            .apply("fangio:shaded:cash:havana:directorio:underground")
            .unwrap();
        cash_pair
            .apply("fangio:shaded:cash:las-villas:government:troops")
            .unwrap();
        assert_eq!(offered(&cash_pair, COMMIT).label, "Fangio · Place 2 Cash");
        cash_pair.apply(COMMIT).unwrap();
        assert_eq!(cash_pair.cash_available(), 2);
        let held = HeldCash::on(&cash_pair.spaces);
        assert_eq!(held.len(), 2);
        assert_eq!(held[0].owner, Faction::Directorio);
        assert_eq!(held[1].owner, Faction::Government);
    }

    /// Stacked Cash: card 20 Profit places 1 Cash on Syndicate's Guerrilla in Havana; shaded
    /// Fangio stacks a 2nd Cash onto that same holder (`:1`) while opening Las Villas.
    #[test]
    fn stacked_cash_accounts_for_existing_holder_and_four_marker_limit() {
        let mut game = profit_cash_card_21();
        assert_eq!(game.cash_available(), 3);
        game.apply("event:shaded").unwrap();
        let stack_id = "fangio:shaded:cash:havana:syndicate:underground:1";
        let choice = offered(&game, stack_id);
        assert!(choice.supported, "{}", choice.explanation);
        assert!(choice.label.contains("holding Cash"), "{}", choice.label);
        game.apply(stack_id).unwrap();
        game.apply("fangio:shaded:open:las-villas").unwrap();
        game.apply(COMMIT).unwrap();
        assert_eq!(game.cash_available(), 2);
        let held = HeldCash::on(&game.spaces);
        assert_eq!(held.len(), 1);
        assert_eq!(
            (held[0].space.as_str(), held[0].owner, held[0].cash),
            ("havana", Faction::Syndicate, 2)
        );
        assert_eq!(game.cash_violation(), None);
    }

    /// Subtle 1-Cash global R 5.1.3 feasibility (rule fixture):
    /// Only Havana (open Casino + holders) and Las Villas (closed Casino + holders) have
    /// Casinos, and only 1 Cash remains Available. Two effects are feasible ONLY as
    /// (Havana: Cash, Las Villas: Open). Choosing Cash in Las Villas must be refused
    /// because it would consume the last Cash and leave Havana unable to act.
    #[test]
    fn one_cash_global_feasibility_refuses_dead_end_and_incomplete_commit() {
        let mut game = plain_card_21();
        clear_casinos_except(&mut game, &["havana", "las-villas"]);
        // Spend 3 Cash so only 1 Cash remains Available (4-marker limit).
        place_fixture_cash(&mut game, "havana", 3);
        assert_eq!(game.cash_available(), 1);

        game.apply("event:shaded").unwrap();
        assert_eq!(game.fangio_shaded_max_effects(), 2);

        // Las Villas Cash is refused upfront: spending the last Cash there leaves Havana dead.
        let lv_cash = offered(&game, "fangio:shaded:cash:las-villas:government:troops");
        assert!(!lv_cash.supported);
        assert!(
            lv_cash.explanation.contains("R 5.1.3"),
            "{}",
            lv_cash.explanation
        );
        let rev = game.revision;
        refuse(
            &mut game,
            Faction::Government,
            rev,
            "fangio:shaded:cash:las-villas:government:troops",
        );

        // Havana Cash and Las Villas Open are both supported!
        assert!(offered(&game, "fangio:shaded:cash:havana:government:troops").supported);
        assert!(offered(&game, "fangio:shaded:open:las-villas").supported);

        // Selecting Havana Cash leaves Commit refused until Las Villas Open is also selected.
        game.apply("fangio:shaded:cash:havana:government:troops")
            .unwrap();
        let rev = game.revision;
        refuse(&mut game, Faction::Government, rev, COMMIT);

        game.apply("fangio:shaded:open:las-villas").unwrap();
        game.apply(COMMIT).unwrap();
        assert_eq!(game.cash_available(), 0);
        assert_eq!(open_casinos_in(&game, "las-villas"), 1);
    }

    /// Rule fixtures for exhausted Cash Available, deliberate 1-effect completion, and
    /// deliberate 0-effect completion under R 5.1.3.
    #[test]
    fn exhausted_cash_available_and_one_or_zero_effect_completions_under_r513() {
        // Case A: 0 Cash Available, only Las Villas has a closed Casino -> max_effects == 1.
        let mut one_open = plain_card_21();
        place_fixture_cash(&mut one_open, "havana", 4);
        assert_eq!(one_open.cash_available(), 0);
        one_open.apply("event:shaded").unwrap();
        assert_eq!(one_open.fangio_shaded_max_effects(), 1);
        assert!(!offered(&one_open, "fangio:shaded:cash:las-villas:government:troops").supported);
        assert!(offered(&one_open, "fangio:shaded:open:las-villas").supported);
        one_open.apply("fangio:shaded:open:las-villas").unwrap();
        let commit_choice = offered(&one_open, COMMIT);
        assert!(commit_choice.supported);
        assert_eq!(commit_choice.label, "Fangio · Open 1 Casino");
        assert!(
            commit_choice
                .rule_notes
                .iter()
                .any(|n| n.contains("R 5.1.3")),
            "{:?}",
            commit_choice.rule_notes
        );
        one_open.apply(COMMIT).unwrap();
        assert_eq!(open_casinos_in(&one_open, "las-villas"), 1);
        assert_eq!(one_open.owner(), Faction::Directorio);

        // Case B: 0 Cash Available AND no closed Casino anywhere -> max_effects == 0.
        let mut zero_eff = plain_card_21();
        clear_casinos_except(&mut zero_eff, &["havana", "pinar-del-rio", "la-habana"]);
        place_fixture_cash(&mut zero_eff, "havana", 4);
        assert_eq!(zero_eff.cash_available(), 0);
        zero_eff.apply("event:shaded").unwrap();
        assert_eq!(zero_eff.fangio_shaded_max_effects(), 0);
        let commit_choice = offered(&zero_eff, COMMIT);
        assert!(commit_choice.supported);
        assert_eq!(commit_choice.label, "Resolve Fangio · no effect");
        assert!(
            commit_choice
                .rule_notes
                .iter()
                .any(|n| n.contains("R 5.1.3")),
            "{:?}",
            commit_choice.rule_notes
        );
        zero_eff.apply(COMMIT).unwrap();
        assert_eq!(zero_eff.owner(), Faction::Directorio);
        assert_eq!(
            zero_eff.eligibility().government_box,
            Some(SequenceBox::Event)
        );
    }

    /// Opening a closed Casino changes Directorio's Control and victory standing (R 1.4.4, 1.7, 7.2).
    #[test]
    fn opening_closed_casino_flips_directorio_control_and_updates_both_standings() {
        let mut game = plain_card_21();
        // Rule fixture: Matanzas (Pop 1, empty) receives 1 Directorio Guerrilla (giving
        // Directorio Control) and 1 closed Syndicate Casino. Opening the Casino ties
        // pieces 1-to-1 -> Control flips Directorio -> none, lowering Directorio's score
        // and margin by 1 while raising Syndicate's Open Casinos by 2 (with Las Villas).
        crate::game::the_twelve::fixture::deploy(
            &mut game,
            "matanzas",
            Faction::Directorio,
            Kind::Guerrilla,
            State::Underground,
            1,
        );
        crate::game::the_twelve::fixture::deploy(
            &mut game,
            "matanzas",
            Faction::Syndicate,
            Kind::Casino,
            State::Closed,
            1,
        );
        assert_eq!(
            game.space_named("matanzas").control(),
            Some(Faction::Directorio)
        );
        let dr_before = standing(&game, Faction::Directorio);
        let syn_before = standing(&game, Faction::Syndicate);

        game.apply("event:shaded").unwrap();
        game.apply("fangio:shaded:open:matanzas").unwrap();
        game.apply("fangio:shaded:open:las-villas").unwrap();
        let commit_choice = offered(&game, COMMIT);
        let on_commit: Vec<&str> = commit_choice
            .on_commit()
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        assert!(
            on_commit.contains(&"Matanzas: Directorio Control → none"),
            "{on_commit:?}"
        );
        game.apply(COMMIT).unwrap();
        assert_eq!(game.space_named("matanzas").control(), None);
        assert_eq!(
            standing(&game, Faction::Directorio),
            (dr_before.0 - 1, dr_before.1 - 1)
        );
        assert_eq!(standing(&game, Faction::Syndicate).0, syn_before.0 + 2);
    }

    /// Played route (#402): Profit places 1 Cash under Government's Troop in Havana on
    /// card 20, carrying it into card 21. During shaded Fangio, Government selects that
    /// Troop (plus Las Villas Open Casino), interrupts with voluntary removal, returns
    /// the Troop with R 4.5.2 disposition, and returns to Fangio: the obsolete Havana
    /// selection is refused on commit without any partial Event effect, and replacing or
    /// removing it lets Fangio complete.
    #[test]
    fn removing_selected_cash_holder_during_shaded_fangio_applies_r452_and_refuses_obsolete_commit()
    {
        let mut game = card_21_after(&[
            "syndicate:construct",
            "construct:las-villas:place",
            "profit",
            "profit:place:havana:government:troops",
            "profit:commit",
        ]);
        assert_eq!(game.cash_available(), 3);
        game.apply("event:shaded").unwrap();
        // Side decisions and inspection-only voluntary Cash transfer are offered while
        // Fangio is open.
        assert!(
            game.choices()
                .iter()
                .any(|c| c.action() == "transfer" && c.supported)
        );
        assert!(
            game.choices()
                .iter()
                .any(|c| c.action() == "remove" && c.supported)
        );

        // Select Las Villas Open Casino and Havana's Government Troop Cash holder.
        game.apply("fangio:shaded:open:las-villas").unwrap();
        game.apply("fangio:shaded:cash:havana:government:troops:1")
            .unwrap();
        assert!(offered(&game, COMMIT).supported);

        // Interrupt with voluntary removal; remove the Government Troop holding Cash and
        // transfer its Cash to Government Police under R 4.5.2.
        game.apply("remove").unwrap();
        let holder_lead = "remove:havana:troops:1:holder:1";
        assert!(!offered(&game, holder_lead).supported);
        let to_police = format!("{holder_lead}:cash:government:police");
        assert!(offered(&game, &to_police).supported);
        game.apply(&to_police).unwrap();
        game.apply("done-removal").unwrap();

        // Cash moved to Government Police (still 1 Cash on board, 3 Available).
        assert_eq!(game.cash_available(), 3);
        assert_eq!(
            HeldCash::on(&game.spaces)
                .into_iter()
                .map(|h| (h.space, h.owner, h.kind, h.cash))
                .collect::<Vec<_>>(),
            [("havana".into(), Faction::Government, Kind::Police, 1)]
        );

        // Obsolete Havana selection refuses commit with zero partial Event effect:
        // Las Villas's Casino stays closed!
        let commit = offered(&game, COMMIT);
        assert!(!commit.supported, "obsolete selection must refuse commit");
        let before = game.clone();
        let rev = game.revision;
        assert!(
            game.submit(Faction::Government, rev, &format!("{rev}:{COMMIT}"))
                .is_err()
        );
        assert_eq!(game, before);
        assert_eq!(
            game.space_named("las-villas").casino_count(State::Closed),
            1
        );

        // Replacing Havana with the new Police Cash holder (stacking a 2nd Cash) makes
        // commit legal and resolves cleanly.
        game.apply("fangio:shaded:cash:havana:government:police:1")
            .unwrap();
        assert!(offered(&game, COMMIT).supported);
        game.apply(COMMIT).unwrap();
        assert_eq!(game.space_named("las-villas").casino_count(State::Open), 1);
        assert_eq!(game.cash_available(), 2);
        assert_eq!(
            HeldCash::on(&game.spaces)
                .into_iter()
                .map(|h| (h.space, h.owner, h.kind, h.cash))
                .collect::<Vec<_>>(),
            [("havana".into(), Faction::Government, Kind::Police, 2)]
        );
        assert_eq!(game.owner(), Faction::Directorio);
    }

    /// Rule fixture (#402): stacked Cash (2 Cash on one Government Troop) and two
    /// Government Troop holders in Havana. Removing holder 1 (the selected holder) moves
    /// both Cash markers under R 4.5.2 (tested for both transfer onto a piece already
    /// holding Cash and removal to Available) and marks the pending selection obsolete
    /// even though holder 2 shifted into slot 1.
    #[test]
    fn stacked_cash_government_holder_removal_preserves_accounting_and_invalidates_shifted_slot() {
        let mut game = plain_card_21();
        let troops = (Faction::Government, Kind::Troops, State::Ordinary);
        crate::game::cash::fixture::hold(&mut game, "havana", troops, 2);
        crate::game::cash::fixture::hold(&mut game, "havana", troops, 1);
        assert_eq!(game.cash_available(), 1);

        game.apply("event:shaded").unwrap();
        game.apply("fangio:shaded:open:las-villas").unwrap();
        game.apply("fangio:shaded:cash:havana:government:troops:1")
            .unwrap();
        assert!(offered(&game, COMMIT).supported);

        // Branch A: remove holder 1 (2 Cash) and transfer its 2 Cash onto the remaining
        // Troop holder (which already holds 1 Cash -> 3 Cash stacked!).
        let mut stacked = game.clone();
        stacked.apply("remove").unwrap();
        stacked
            .apply("remove:havana:troops:1:holder:1:cash:government:troops:1")
            .unwrap();
        stacked.apply("done-removal").unwrap();
        assert_eq!(stacked.cash_available(), 1);
        assert_eq!(
            HeldCash::on(&stacked.spaces)
                .into_iter()
                .map(|h| (h.space, h.owner, h.kind, h.holder, h.cash))
                .collect::<Vec<_>>(),
            [("havana".into(), Faction::Government, Kind::Troops, 1, 3)]
        );
        assert!(
            !offered(&stacked, COMMIT).supported,
            "removed holder 1 must be obsolete even though holder 2 shifted into slot 1"
        );
        // Re-selecting the remaining holder replaces the obsolete selection cleanly.
        stacked
            .apply("fangio:shaded:cash:havana:government:troops:1")
            .unwrap();
        assert!(offered(&stacked, COMMIT).supported);

        // Branch B: remove holder 1 (2 Cash) and remove its 2 Cash to Available (1 -> 3).
        let mut to_avail = game;
        to_avail.apply("remove").unwrap();
        to_avail
            .apply("remove:havana:troops:1:holder:1:cash:available")
            .unwrap();
        to_avail.apply("done-removal").unwrap();
        assert_eq!(to_avail.cash_available(), 3);
        assert_eq!(
            HeldCash::on(&to_avail.spaces)
                .into_iter()
                .map(|h| (h.space, h.owner, h.kind, h.holder, h.cash))
                .collect::<Vec<_>>(),
            [("havana".into(), Faction::Government, Kind::Troops, 1, 1)]
        );
        assert!(!offered(&to_avail, COMMIT).supported);
    }

    /// Played route (#402): during unshaded Fangio, Government can transfer Resources
    /// (with giver authority: authorize and decline) and remove its own pieces, then
    /// return to unshaded Fangio with all committed side effects preserved.
    #[test]
    fn unshaded_fangio_supports_resource_transfers_and_voluntary_removal() {
        let mut game = plain_card_21();
        game.apply("event:unshaded").unwrap();
        let govt_before = game.observe().resources[Faction::Government.index()];
        let dr_before = game.observe().resources[Faction::Directorio.index()];
        assert!(dr_before >= 2);

        // Ask Directorio for 2 Resources; giver owns the authorization decision.
        game.apply("transfer").unwrap();
        game.apply(&format!("ask:{}:2", Faction::Directorio.index()))
            .unwrap();
        assert_eq!(game.owner(), Faction::Directorio);
        // Government cannot authorize its own request.
        let rev = game.revision;
        assert!(
            game.submit(Faction::Government, rev, &format!("{rev}:authorize:2"))
                .is_err()
        );
        // Directorio authorizes 1 instead of 2 (R 1.5.1).
        game.apply("authorize:1").unwrap();
        assert_eq!(game.owner(), Faction::Government);
        assert_eq!(
            game.observe().resources[Faction::Government.index()],
            govt_before + 1
        );
        assert_eq!(
            game.observe().resources[Faction::Directorio.index()],
            dr_before - 1
        );

        // Ask Syndicate and have Syndicate decline -> nothing moves, returns to unshaded Fangio.
        let syn_before = game.observe().resources[Faction::Syndicate.index()];
        game.apply("transfer").unwrap();
        game.apply(&format!("ask:{}:1", Faction::Syndicate.index()))
            .unwrap();
        assert_eq!(game.owner(), Faction::Syndicate);
        game.apply("decline").unwrap();
        assert_eq!(game.owner(), Faction::Government);
        assert_eq!(
            game.observe().resources[Faction::Syndicate.index()],
            syn_before
        );

        // Remove 1 Government Troop in Havana and return to unshaded Fangio.
        let troops_before: u8 = game
            .space_named("havana")
            .pieces
            .iter()
            .filter(|p| p.faction == Faction::Government && p.kind == Kind::Troops)
            .map(|p| p.count)
            .sum();
        game.apply("remove").unwrap();
        game.apply("remove:havana:troops:1").unwrap();
        game.apply("done-removal").unwrap();
        let troops_after: u8 = game
            .space_named("havana")
            .pieces
            .iter()
            .filter(|p| p.faction == Faction::Government && p.kind == Kind::Troops)
            .map(|p| p.count)
            .sum();
        assert_eq!(troops_after, troops_before - 1);

        // Unshaded Fangio commits with earlier transfer and removal preserved.
        game.apply("fangio:shift:camaguey-city").unwrap();
        assert_eq!(game.owner(), Faction::Directorio);
        assert_eq!(
            game.observe().resources[Faction::Government.index()],
            govt_before + 1
        );
        assert_eq!(
            game.space_named("havana")
                .pieces
                .iter()
                .filter(|p| p.faction == Faction::Government && p.kind == Kind::Troops)
                .map(|p| p.count)
                .sum::<u8>(),
            troops_before - 1
        );
    }

    /// Rule fixture (#402): when two spaces are selected and mid-Event voluntary removal
    /// drops `max_effects` from 2 to 1 (leaving one selected space obsolete while abundant
    /// Cash stays Available), replacing the other selected space refuses with the R 5.1.3
    /// reduced-capacity explanation — never a bogus Cash-exhaustion message — and succeeds
    /// once the obsolete selection is removed.
    #[test]
    fn switching_selected_space_after_max_effects_drops_refuses_with_r513_not_cash_exhaustion() {
        let mut game = plain_card_21();
        // Leave only two Casino spaces able to resolve:
        // - Las Villas: closed Casino + Government Troops
        // - Havana: open Casino + 1 Government Troop (no closed Casino, no other holders)
        clear_casinos_except(&mut game, &["havana", "las-villas"]);
        let havana = game.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        for piece in &mut havana.pieces {
            if !matches!(piece.kind, Kind::Troops | Kind::Police | Kind::Guerrilla) {
                continue;
            }
            let keep = u8::from(piece.faction == Faction::Government && piece.kind == Kind::Troops);
            let removed = piece.count.saturating_sub(keep);
            if removed > 0 {
                game.available
                    .iter_mut()
                    .find(|a| a.faction == piece.faction && a.kind == piece.kind)
                    .unwrap()
                    .count += removed;
                piece.count = keep;
            }
        }
        havana.pieces.retain(|p| p.count > 0);
        assert_eq!(game.cash_available(), 4);

        game.apply("event:shaded").unwrap();
        assert_eq!(game.fangio_shaded_max_effects(), 2);
        game.apply("fangio:shaded:cash:las-villas:government:troops")
            .unwrap();
        game.apply("fangio:shaded:cash:havana:government:troops")
            .unwrap();
        assert!(offered(&game, COMMIT).supported);

        // Remove the lone Government Troop in Havana -> Havana has only an open Casino and
        // no holders, so `max_effects` drops from 2 to 1 with all 4 Cash still Available!
        game.apply("remove").unwrap();
        game.apply("remove:havana:troops:1").unwrap();
        game.apply("done-removal").unwrap();
        assert_eq!(game.fangio_shaded_max_effects(), 1);
        assert_eq!(game.cash_available(), 4);

        // Switching Las Villas (`replacing == true`) to Open Casino must refuse citing
        // R 5.1.3 reduced capacity, NOT bogus Cash exhaustion.
        let open_lv = offered(&game, "fangio:shaded:open:las-villas");
        assert!(!open_lv.supported);
        assert!(
            open_lv.explanation.contains("Only 1 space can now resolve")
                && open_lv.explanation.contains("R 5.1.3")
                && open_lv.explanation.contains("Remove"),
            "{}",
            open_lv.explanation
        );
        assert!(
            !open_lv.explanation.contains("last Available Cash"),
            "must not blame Cash exhaustion: {}",
            open_lv.explanation
        );

        // Unselecting obsolete Havana allows switching Las Villas to Open Casino and committing.
        game.apply("fangio:shaded:unselect:havana").unwrap();
        assert!(offered(&game, "fangio:shaded:open:las-villas").supported);
        game.apply("fangio:shaded:open:las-villas").unwrap();
        assert!(offered(&game, COMMIT).supported);
        game.apply(COMMIT).unwrap();
        assert_eq!(game.space_named("las-villas").casino_count(State::Open), 1);
        assert_eq!(game.owner(), Faction::Directorio);
    }
}
