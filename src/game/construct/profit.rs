//! Syndicate's Profit with Rally, March or Construct (R 4.1, 4.5.1–4.5.2). The open Operation carries its state. "Use Profit" opens Profit mode,
//! which pauses that Operation. Profit takes one side or the other: Place Cash
//! puts one Cash under a chosen holder in each of one or two spaces with an open Casino;
//! Close closes chosen open Casinos and removes chosen Syndicate Cash for +3 Resources
//! each, to at most 49. Syndicate selects, then commits the whole selection at one
//! moment, or leaves with nothing done. Each selection is a decision, so a restart in
//! Profit mode resumes it exactly.
use super::*;
use crate::game::pile_facts::ordinal;

pub(in crate::game) const USE: &str = "profit";
const PLACE: &str = "profit:place:";
const UNSELECT: &str = "profit:unselect:";
const CLOSE: &str = "profit:close:";
const SIDE: &str = "profit:side:";
pub(in crate::game) const COMMIT: &str = "profit:commit";
const LEAVE: &str = "profit:leave";
/// Profit places Cash in 1 or 2 spaces (R 4.5.1).
const PROFIT_SPACES: usize = 2;
/// The remedy for a Cash row refused while Profit has a selection, because the
/// selection is full or the row is itself selected: removing a selected space frees a
/// space and Cash Available for the row, or lets the row be chosen again (#525, honest
/// hints).
const UNSELECT_REMEDY: &str = "Remove a space from Profit's selection";
/// The remedy for an empty Place selection's commit.
const PLACE_REMEDY: &str = "Choose a piece to hold the Cash";
/// The remedy for an empty Close selection's commit when one item makes it available.
const CLOSE_REMEDY: &str = "Choose a Casino or Cash to close";

/// The Close remedy that names how many more items the commit needs, with `chosen`
/// already selected.
fn close_remedy(chosen: usize, needed: usize) -> String {
    match (chosen, needed) {
        (0, 1) => CLOSE_REMEDY.to_owned(),
        (_, 1) => "Choose another Casino or Cash to close".to_owned(),
        (0, n) => format!("Choose {n} Casinos or Cash to close"),
        (_, n) => format!("Choose {n} more Casinos or Cash to close"),
    }
}
/// Each Casino closed and each Cash removed adds 3 Resources (R 4.5.1).
const CLOSE_GAIN: u8 = 3;
/// The rules every step of Profit mode falls under: a Special Activity (4.1), Profit
/// (4.5.1).
const PROFIT_RULE: &str = "R 4.1, 4.5.1";
/// The last ON COMMIT item of Profit's commit: the Special Activity is then used.
const USED: &str = "Profit is then used for this action (R 4.1, 4.5.1)";
/// What Profit mode says while nothing is selected on `side`.
fn unselected(side: ProfitSide) -> &'static str {
    match side {
        ProfitSide::Place => "Selected · 1 or 2 spaces: none yet. One piece per space (R 4.5.1).",
        ProfitSide::Close => {
            "Selected: none yet. Each open Casino or Syndicate Cash is +3 (R 4.5.1)."
        }
    }
}
/// Why an empty Close is refused: it would do only what leaving Profit mode does.
const EMPTY_CLOSE: &str = "Choose a +3 tag on the map. Profit closes at least one Casino or Cash; to do nothing, leave Profit mode (local policy).";

/// The name of a piece kind that can hold Cash, as Profit's rows and records say it.
pub(in crate::game) fn holder_kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Troops | Kind::Police => super::super::muscle::kind_name(kind),
        _ => "Guerrilla",
    }
}

/// Profit's two sides (R 4.5.1): it takes one or the other, never both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProfitSide {
    Place,
    Close,
}

impl ProfitSide {
    /// Both sides, in the switch's order.
    pub const ALL: [Self; 2] = [Self::Place, Self::Close];

    fn id(self) -> &'static str {
        match self {
            Self::Place => "place",
            Self::Close => "close",
        }
    }

    /// The mode switch's action for this side: `profit:side:place`.
    pub fn action(self) -> String {
        format!("{SIDE}{}", self.id())
    }
}

/// Profit in the Operation it accompanies (R 4.1): selecting in Profit mode,
/// which pauses the Operation, or committed at its one moment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProfitState {
    Selecting(Selection),
    Committed(Selection),
}

/// What Profit selects: one side's items (R 4.5.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Selection {
    Place(Vec<CashPlacement>),
    Close(Vec<CloseItem>),
}

impl Selection {
    fn new(side: ProfitSide) -> Self {
        match side {
            ProfitSide::Place => Self::Place(vec![]),
            ProfitSide::Close => Self::Close(vec![]),
        }
    }

    pub fn side(&self) -> ProfitSide {
        match self {
            Self::Place(_) => ProfitSide::Place,
            Self::Close(_) => ProfitSide::Close,
        }
    }

    fn is_empty(&self) -> bool {
        match self {
            Self::Place(placements) => placements.is_empty(),
            Self::Close(items) => items.is_empty(),
        }
    }

    fn placements(&self) -> &[CashPlacement] {
        match self {
            Self::Place(placements) => placements,
            Self::Close(_) => &[],
        }
    }

    fn closings(&self) -> &[CloseItem] {
        match self {
            Self::Close(items) => items,
            Self::Place(_) => &[],
        }
    }
}

/// Whether `action` places Cash, by Profit or by *Fangio*'s shaded Event, under a piece that
/// already holds some.
#[cfg(feature = "tabletop")]
pub(crate) fn places_under_a_holder(action: &str) -> bool {
    CashPlacement::parse(action)
        .or_else(|| match ShadedEffect::parse(action)? {
            ShadedEffect::PlaceCash(placement) => Some(placement),
            ShadedEffect::OpenCasino { .. } => None,
        })
        .is_some_and(|placement| placement.holder.is_some())
}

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
    pub fn action(&self) -> String {
        format!("{PLACE}{}:{}", self.space, self.slug())
    }

    fn parse(action: &str) -> Option<Self> {
        let (space, slug) = action.strip_prefix(PLACE)?.split_once(':')?;
        Self::from_slug(space, slug)
    }

    /// The receiving piece as choice ids name it: `<faction>:<group>`, with `:<n>` for
    /// the group's n-th holder (`syndicate:underground`, `government:troops:1`).
    pub(in crate::game) fn slug(&self) -> String {
        let mut slug = format!(
            "{}:{}",
            self.faction.slug(),
            removal_group(self.kind, self.state)
        );
        if let Some(n) = self.holder {
            slug.push_str(&format!(":{n}"));
        }
        slug
    }

    /// The piece in `space` that `slug` names, as [`Self::slug`] writes it.
    pub(in crate::game) fn from_slug(space: &str, slug: &str) -> Option<Self> {
        let mut parts = slug.split(':');
        let word = parts.next()?;
        let faction = Faction::ALL.into_iter().find(|f| f.slug() == word)?;
        let (kind, state) = removal_piece(parts.next()?)
            .filter(|(kind, _)| matches!(kind, Kind::Troops | Kind::Police | Kind::Guerrilla))?;
        let holder = match parts.next() {
            None => None,
            Some(n) => Some(n.parse().ok().filter(|n| *n > 0)?),
        };
        parts.next().is_none().then(|| Self {
            space: space.to_owned(),
            faction,
            kind,
            state,
            holder,
        })
    }

    /// The receiving piece's faction (the Cash's owner), kind and face.
    pub fn piece(&self) -> (Faction, Kind, State) {
        (self.faction, self.kind, self.state)
    }

    /// The piece, as a holder row names it: "Syndicate Guerrilla · Underground", or,
    /// for a piece already holding Cash, "… · holding Cash" and from the group's 2nd
    /// such piece "… · 2nd holding Cash".
    pub fn row_label(&self) -> String {
        let face = match (self.kind, self.state) {
            (Kind::Guerrilla, State::Active) => " · Active",
            (Kind::Guerrilla, _) => " · Underground",
            _ => "",
        };
        let held = self
            .holder
            .map_or(String::new(), |n| format!(" · {}holding Cash", nth(n)));
        format!(
            "{} {}{face}{held}",
            self.faction.name(),
            holder_kind(self.kind)
        )
    }

    /// Single-line row label for compact panel rows and commit buttons (such as
    /// Government Train's Base-exchange Cash transfer), preserving Guerrilla face
    /// (`Active` / `Underground`) and `GLOSSARY.md`'s plain-first, ordinal-later Cash
    /// holder naming (#550 retrospective).
    pub fn compact_row_label(&self) -> String {
        let kind = match self.kind {
            Kind::Troops => "Troop",
            Kind::Police => "Police",
            Kind::Guerrilla => "Guerrilla",
            Kind::Base => "Base",
            Kind::Casino => "Casino",
        };
        let face = match (self.kind, self.state) {
            (Kind::Guerrilla, State::Active) => " · Active",
            (Kind::Guerrilla, _) => " · Underground",
            _ => "",
        };
        let held = match self.holder {
            None => String::new(),
            Some(1) => {
                if self.kind == Kind::Guerrilla {
                    " · Cash".into()
                } else {
                    " · holding Cash".into()
                }
            }
            Some(n) => {
                if self.kind == Kind::Guerrilla {
                    format!(" · {}Cash", nth(n))
                } else {
                    format!(" · {}holding Cash", nth(n))
                }
            }
        };
        format!("{} {kind}{face}{held}", self.faction.name())
    }

    /// Parenthetical Guerrilla face suffix (`" (Active)"` / `" (Underground)"`) for
    /// explanations alongside [`Self::under`], empty for non-Guerrillas.
    pub fn face_parenthetical(&self) -> &'static str {
        match (self.kind, self.state) {
            (Kind::Guerrilla, State::Active) => " (Active)",
            (Kind::Guerrilla, _) => " (Underground)",
            _ => "",
        }
    }

    /// The piece under which the Cash goes: "under Syndicate's Guerrilla", "under
    /// Syndicate's Guerrilla holding Cash", "under Syndicate's 2nd Guerrilla holding Cash".
    pub fn under(&self) -> String {
        let held = self
            .holder
            .map_or(String::new(), |_| " holding Cash".to_owned());
        format!(
            "under {}'s {}{}{held}",
            self.faction.name(),
            self.holder.map_or(String::new(), nth),
            holder_kind(self.kind)
        )
    }

    /// The Cash it places and who owns it, as the preview, the panel's record and the
    /// report state it: "Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it".
    pub fn sentence(&self, space: &str) -> String {
        format!(
            "{space}: 1 Cash {}, {} owns it",
            self.under(),
            self.faction.name()
        )
    }
}

/// What a +3 item of Profit's Close side takes (R 4.5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CloseTarget {
    /// An open Casino, which closes.
    Casino,
    /// A Cash marker Syndicate owns, held by the space's `holder`-th Syndicate
    /// Guerrilla of this face holding Cash, which returns to Available.
    Cash { state: State, holder: u8 },
}

/// One open Casino or Syndicate Cash marker Profit's Close side can take for +3
/// Resources: the `n`-th of its space's open Casinos, or of its holder's Cash.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseItem {
    pub space: String,
    pub target: CloseTarget,
    pub n: u8,
}

impl CloseItem {
    /// The Resources that each item adds, before the cap (R 4.5.1).
    pub const GAIN: u8 = CLOSE_GAIN;

    /// The action that toggles it: `profit:close:la-habana:casino:1`, or
    /// `profit:close:havana:cash:underground:<holder>:<n>`.
    pub fn action(&self) -> String {
        match self.target {
            CloseTarget::Casino => format!("{CLOSE}{}:casino:{}", self.space, self.n),
            CloseTarget::Cash { state, holder } => format!(
                "{CLOSE}{}:cash:{}:{holder}:{}",
                self.space,
                removal_group(Kind::Guerrilla, state),
                self.n
            ),
        }
    }

    fn parse(action: &str) -> Option<Self> {
        let mut parts = action.strip_prefix(CLOSE)?.split(':');
        let space = parts.next()?.to_owned();
        let number = |part: Option<&str>| part?.parse::<u8>().ok().filter(|n| *n > 0);
        let target = match parts.next()? {
            "casino" => CloseTarget::Casino,
            "cash" => {
                let (kind, state) = removal_piece(parts.next()?)?;
                if kind != Kind::Guerrilla {
                    return None;
                }
                CloseTarget::Cash {
                    state,
                    holder: number(parts.next())?,
                }
            }
            _ => return None,
        };
        let n = number(parts.next())?;
        parts.next().is_none().then_some(Self { space, target, n })
    }

    /// "Casino" or "Cash", and for its space's or its holder's 2nd or later one "2nd Casino"
    /// or "2nd Cash".
    fn piece(&self) -> String {
        let piece = match self.target {
            CloseTarget::Casino => "Casino",
            CloseTarget::Cash { .. } => "Cash",
        };
        match self.n {
            1 => piece.to_owned(),
            n => format!("{} {piece}", ordinal(n)),
        }
    }

    /// Whose Cash it removes, where its row and tag must say so among the Cash in `space`:
    /// "Underground holder's" where both faces of Syndicate's Guerrillas there hold Cash,
    /// and "2nd Underground holder's" for a face's 2nd or later holder.
    fn whose(&self, space: &Space) -> Option<String> {
        debug_assert_eq!(self.space, space.id, "an item is named by its own space");
        let CloseTarget::Cash { state, holder } = self.target else {
            return None;
        };
        let holds = |state| {
            let guerrilla = (SYNDICATE, Kind::Guerrilla, state);
            space.cash.iter().any(|held| held.piece() == guerrilla)
        };
        let both_faces = holds(State::Underground) && holds(State::Active);
        (holder > 1 || both_faces).then(|| format!("{}{} holder's", nth(holder), face(state)))
    }

    /// What it does in `space`, its own, as its panel row says: "close the Casino", "remove
    /// Syndicate's Cash" ("close the 2nd Casino" and "remove Syndicate's 2nd Cash" for a
    /// further one), or, where [`Self::whose`] names the holder, "remove the Underground
    /// holder's Cash".
    pub fn verb_phrase(&self, space: &Space) -> String {
        let piece = self.piece();
        match (self.target, self.whose(space)) {
            (CloseTarget::Casino, _) => format!("close the {piece}"),
            (_, None) => format!("remove Syndicate's {piece}"),
            (_, Some(whose)) => format!("remove the {whose} {piece}"),
        }
    }

    /// What its +3 tag on the map says it takes in `space`, its own: "Casino +3", "Cash +3", "2nd
    /// Casino +3", "2nd Cash +3", or, where [`Self::whose`] names the holder, "Underground
    /// holder's Cash +3".
    pub fn tag_words(&self, space: &Space) -> String {
        let piece = self.piece();
        match self.whose(space) {
            None => format!("{piece} +{CLOSE_GAIN}"),
            Some(whose) => format!("{whose} {piece} +{CLOSE_GAIN}"),
        }
    }

    /// What it does, as the preview, the panel's record and the report state it:
    /// "La Habana: 1 open Casino closed".
    pub fn sentence(&self, space: &str) -> String {
        match self.target {
            CloseTarget::Casino => format!("{space}: 1 open Casino closed"),
            CloseTarget::Cash { state, holder: 1 } => format!(
                "{space}: 1 Syndicate Cash removed from its {} Guerrilla, to Available",
                face(state)
            ),
            CloseTarget::Cash { state, holder } => format!(
                "{space}: 1 Syndicate Cash removed from its {} {} Guerrilla holding Cash, to Available",
                ordinal(holder),
                face(state)
            ),
        }
    }

    /// What Profit took, as a line of pieces.
    fn line(&self, space: &str) -> PieceLine {
        match self.target {
            CloseTarget::Casino => PieceLine::closed(space, 1),
            CloseTarget::Cash { .. } => PieceLine::cash(space, 1, &CashDestination::Available),
        }
        .say("Profit")
    }
}

/// A holder row of Profit's Place side, as the space's popover lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HolderRow {
    pub action: String,
    pub placement: CashPlacement,
    /// Whether it is the space's selection.
    pub selected: bool,
}

/// A +3 tag of Profit's Close side, as the map draws it on its item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CloseTag {
    pub action: String,
    pub item: CloseItem,
    pub selected: bool,
}

/// What the table shows of Profit during Syndicate's Rally, March or Construct.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProfitView {
    /// Whether Profit mode is open: the Operation is paused.
    pub mode: bool,
    pub committed: bool,
    /// The side selected in Profit mode, or committed.
    pub side: Option<ProfitSide>,
    /// The Place side's selection in Profit mode, or its committed placements.
    pub placements: Vec<CashPlacement>,
    /// The Close side's selection in Profit mode, or its committed items.
    pub closings: Vec<CloseItem>,
    /// Each open-Casino space where the Place side cannot place Cash now, and why.
    pub refused: Vec<SpaceReason>,
    /// The spaces where the Place side can place Cash now.
    pub reach: Vec<String>,
    /// The most Resources the Close side can add now, after the cap of 49 (R 4.5.1).
    pub close_up_to: u8,
    /// In Profit mode on the Place side, each holder row the popovers list.
    pub holders: Vec<HolderRow>,
    /// In Profit mode on the Close side, each open Casino's and Syndicate Cash's +3 tag.
    pub tags: Vec<CloseTag>,
    /// In Profit mode with nothing selected, what the selection is to hold:
    /// "Selected: none yet. Each open Casino or Syndicate Cash is +3 (R 4.5.1)."
    pub unselected: Option<String>,
    /// Each committed item, as the record states it. Cash that has left the piece Profit
    /// chose is "placed 1 Cash under Government's Police, since moved".
    pub record: Vec<String>,
    /// Each committed item as a done result: "Profit · Havana: 1 Cash under
    /// Syndicate's Guerrilla, Syndicate owns it", one per Cash placed, Casino closed or
    /// Cash removed.
    pub done: Vec<ResultItem>,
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

/// Every open Casino and every Syndicate Cash marker in `space`, each a +3 item of the
/// Close side (R 4.5.1).
fn close_items(space: &Space) -> Vec<CloseItem> {
    let item = |target, n| CloseItem {
        space: space.id.clone(),
        target,
        n,
    };
    let mut items: Vec<CloseItem> = (1..=space.casino_count(State::Open))
        .map(|n| item(CloseTarget::Casino, n))
        .collect();
    for (i, held) in space.cash.iter().enumerate() {
        if held.faction != SYNDICATE {
            continue;
        }
        let holder = 1 + space.cash[..i]
            .iter()
            .filter(|other| other.piece() == held.piece())
            .count() as u8;
        let target = CloseTarget::Cash {
            state: held.state,
            holder,
        };
        items.extend((1..=held.cash).map(|n| item(target, n)));
    }
    items
}

/// The Close selections that decide whether any selection of `items` can commit: all
/// of them, and, for each space, all of them but 1 to all of that space's open
/// Casinos. A space's payability depends only on its own pieces and Syndicate's
/// Resources, and every other item only adds Resources, so if some selection leaves a
/// space payable, the candidate that closes the same Casinos there and everything
/// elsewhere does too. Each candidate is non-empty.
fn close_candidates(items: &[CloseItem]) -> Vec<Vec<CloseItem>> {
    let mut candidates = vec![items.to_vec()];
    let mut spaces: Vec<&str> = items.iter().map(|i| i.space.as_str()).collect();
    spaces.dedup();
    for space in spaces {
        let casino = |i: &CloseItem| i.space == space && i.target == CloseTarget::Casino;
        let open = items.iter().filter(|i| casino(i)).count() as u8;
        for closed in 0..open {
            let candidate: Vec<CloseItem> = items
                .iter()
                .filter(|i| !casino(i) || i.n <= closed)
                .cloned()
                .collect();
            if !candidate.is_empty() {
                candidates.push(candidate);
            }
        }
    }
    candidates
}

pub(in crate::game) fn open_casino(space: &Space) -> bool {
    space.casino_count(State::Open) > 0
}

/// A holder's ordinal word, from the 2nd: "" for the 1st, "2nd " for the 2nd.
fn nth(holder: u8) -> String {
    if holder > 1 {
        format!("{} ", ordinal(holder))
    } else {
        String::new()
    }
}

/// A Guerrilla's face, as Profit's rows say it.
fn face(state: State) -> &'static str {
    if state == State::Active {
        "Active"
    } else {
        "Underground"
    }
}

/// "1 space", "2 spaces".
fn spaces(count: usize) -> String {
    format!("{count} {}", if count == 1 { "space" } else { "spaces" })
}

impl Game {
    /// Profit's state in the Operation that carries it: Rally, March or Construct.
    fn profit(&self) -> Option<&ProfitState> {
        match self.syndicate_activity()? {
            SyndicateActivity::Profit(state) => Some(state),
            _ => None,
        }
    }

    /// The selection in Profit mode.
    fn profit_selection(&self) -> Option<&Selection> {
        match self.profit()? {
            ProfitState::Selecting(selection) if self.activity_operation_open() => Some(selection),
            _ => None,
        }
    }

    fn profit_selection_mut(&mut self) -> Option<&mut Selection> {
        if !self.activity_operation_open() {
            return None;
        }
        match self.operations.syndicate_activity_mut()? {
            SyndicateActivity::Profit(ProfitState::Selecting(selection)) => Some(selection),
            _ => None,
        }
    }

    pub(in crate::game) fn profit_mode(&self) -> bool {
        self.profit_selection().is_some()
    }

    fn profit_committed(&self) -> bool {
        matches!(self.profit(), Some(ProfitState::Committed(_)))
    }

    /// Why the Place side cannot place Cash in `space`, which has an open Casino, or
    /// `None` where it can.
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

    /// Every item the Close side can take now, in map order.
    fn closable(&self) -> Vec<CloseItem> {
        self.spaces.iter().flat_map(close_items).collect()
    }

    /// What closing `count` items adds to Syndicate's Resources, after the cap of 49.
    fn close_gain(&self, count: usize) -> u8 {
        let full = (count as u8).saturating_mul(CLOSE_GAIN);
        full.min(RESOURCE_CAP.saturating_sub(self.construct_balance()))
    }

    /// The cap's words where it cuts closing `count` items' gain: "+4 of +9: Resources
    /// stop at 49" (R 4.5.1).
    fn capped_gain(&self, count: usize) -> Option<String> {
        let gain = self.close_gain(count);
        let full = (count as u8).saturating_mul(CLOSE_GAIN);
        (gain < full).then(|| format!("+{gain} of +{full}: Resources stop at {RESOURCE_CAP}"))
    }

    /// "Cash Available 4 → 3", from this position to `after`.
    fn available_change(&self, after: &Game) -> String {
        format!(
            "Cash Available {} → {}",
            self.cash_available(),
            after.cash_available()
        )
    }

    /// The position after `selection`, without committing it.
    fn profit_after(&self, selection: &Selection) -> Game {
        let mut after = self.clone();
        after.apply_selection(selection);
        after
    }

    /// Why a Profit committed now could leave its Operation with no payable space,
    /// while none is paid (R 4.1; local policy), or `None`.
    fn early_refusal(&self, after: &Game) -> Option<Said> {
        self.early_activity_refusal(after, SpecialActivity::Profit)
    }

    /// Whether `side` can lead to a commit now: it has an item, and, before the
    /// Operation's first payment, a space can still be paid after some selection of it.
    fn side_refusal(&self, side: ProfitSide) -> Option<Said> {
        match side {
            ProfitSide::Place => {
                let reach = self.profit_reach();
                if reach.is_empty() {
                    return Some("No space with an open Casino has a Guerrilla or cube, with Cash Available, to place Cash (R 4.5.1).".into());
                }
                if let Some(refusal) = self.early_refusal(self) {
                    return Some(refusal);
                }
                let mut refusal = None;
                for space in reach {
                    for placement in cash_holders(space) {
                        refusal = self
                            .early_refusal(&self.profit_after(&Selection::Place(vec![placement])));
                        refusal.as_ref()?;
                    }
                }
                refusal
            }
            ProfitSide::Close => {
                let items = self.closable();
                if items.is_empty() {
                    return Some(
                        "No open Casino or Syndicate Cash is on the map to close (R 4.5.1).".into(),
                    );
                }
                let mut refusal = None;
                for selection in close_candidates(&items) {
                    refusal = self.early_refusal(&self.profit_after(&Selection::Close(selection)));
                    if refusal.is_none() {
                        break;
                    }
                }
                refusal
            }
        }
    }

    /// The reach each side states on its switch: "Place Cash · 1 space",
    /// "Close · up to +9".
    fn side_label(&self, side: ProfitSide) -> String {
        match side {
            ProfitSide::Place => format!(
                "Place Cash · {}",
                spaces(self.profit_reach().len().min(PROFIT_SPACES))
            ),
            ProfitSide::Close => {
                format!("Close · up to +{}", self.close_gain(self.closable().len()))
            }
        }
    }

    pub(crate) fn profit_view(&self) -> Option<ProfitView> {
        if self.activity_operation() == Operation::Terror {
            return None;
        }
        // Kept once the Operation finishes, so the card's result can state the Profit.
        let state = match self.syndicate_activity()? {
            SyndicateActivity::Unused => None,
            SyndicateActivity::Profit(state) => Some(state),
            SyndicateActivity::Muscle(_) | SyndicateActivity::Bribe(_) => return None,
        };
        let mode = self.profit_mode();
        let selection = state.map(|state| match state {
            ProfitState::Selecting(selection) | ProfitState::Committed(selection) => selection,
        });
        let side = selection.map(Selection::side);
        let holders = if mode && side == Some(ProfitSide::Place) {
            self.profit_reach()
                .into_iter()
                .flat_map(cash_holders)
                .map(|placement| HolderRow {
                    action: placement.action(),
                    selected: selection.is_some_and(|s| s.placements().contains(&placement)),
                    placement,
                })
                .collect()
        } else {
            vec![]
        };
        let tags = if mode && side == Some(ProfitSide::Close) {
            self.closable()
                .into_iter()
                .map(|item| CloseTag {
                    action: item.action(),
                    selected: selection.is_some_and(|s| s.closings().contains(&item)),
                    item,
                })
                .collect()
        } else {
            vec![]
        };
        // What the selection would do is the Profit commit's ON COMMIT list
        // (`Preview::on_commit`), the one list the panel draws (the final review's S2).
        let unselected = match state {
            Some(ProfitState::Selecting(selection)) if selection.is_empty() => {
                Some(unselected(selection.side()).to_owned())
            }
            _ => None,
        };
        let record: Vec<(String, PieceLine)> = match state {
            Some(ProfitState::Committed(Selection::Place(placements))) => {
                placements.iter().map(|p| self.placed_cash(p)).collect()
            }
            Some(ProfitState::Committed(Selection::Close(items))) => items
                .iter()
                .map(|item| {
                    let space = &self.space_named(&item.space).name;
                    (item.sentence(space), item.line(space))
                })
                .collect(),
            _ => vec![],
        };
        let done = record
            .iter()
            .map(|(said, line)| ResultItem::new(format!("Profit · {said}")).drawn(line.clone()))
            .collect();
        let record = record.into_iter().map(|(said, _)| said).collect();
        Some(ProfitView {
            mode,
            committed: self.profit_committed(),
            side,
            placements: selection.map_or(vec![], |s| s.placements().to_vec()),
            closings: selection.map_or(vec![], |s| s.closings().to_vec()),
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
            close_up_to: self.close_gain(self.closable().len()),
            holders,
            tags,
            unselected,
            record,
            done,
        })
    }

    /// "Use Profit", while the Operation that carries Profit is open and Profit is unused.
    pub(in crate::game) fn use_profit_choice(&self) -> Option<Choice> {
        if !self.syndicate_may_use(SpecialActivity::Profit) {
            return None;
        }
        let place = self.side_refusal(ProfitSide::Place);
        let close = self.side_refusal(ProfitSide::Close);
        let refusal: Option<Said> = if self.transfer.is_some() {
            Some("Finish the Resource transfer first.".into())
        } else if let (Some(place), Some(close)) = (&place, &close) {
            Some(if place == close {
                place.clone()
            } else {
                let cash_blocks = place.part_of(Gist::CashBlocks).is_some()
                    || close.part_of(Gist::CashBlocks).is_some();
                let said = Said::words(format!(
                    "Place Cash: {} Close: {}",
                    place.words_alone(),
                    close.words_alone()
                ));
                if cash_blocks {
                    said.gist(Gist::CashBlocks)
                } else {
                    said
                }
            })
        } else {
            None
        };
        let mut choice = self.offer(
            USE,
            "Use Profit",
            refusal.is_none(),
            PROFIT_RULE,
            refusal.unwrap_or_else(|| {
                Said::words(format!(
                    "Open Profit mode: {} pauses while Syndicate chooses on the map, then resumes. {}; {}. Profit takes one side or the other.",
                    self.activity_operation().name(),
                    self.side_label(ProfitSide::Place),
                    self.side_label(ProfitSide::Close)
                ))
                .cites()
                .then("Leaving Profit mode does nothing.")
            }),
        )
        .refused_as(Refusal::Rules);
        // Before the Operation's first payment a side can wait for that cost alone (local
        // policy), which a Resource transfer may cover.
        if !choice.supported && self.transfer.is_none() && self.activity_before_payment() {
            let funded = self.syndicate_funded();
            if ProfitSide::ALL
                .into_iter()
                .any(|side| funded.side_refusal(side).is_none())
            {
                choice.needs_transfer();
            }
        }
        Some(choice)
    }

    /// Profit's row in a Limited Operation, which takes no Special Activity (R 2.3.5).
    pub(in crate::game) fn limited_profit_choice(&self) -> Choice {
        self.offer(
            USE,
            "Use Profit",
            false,
            "R 2.3.5, 4.1, 4.5.1",
            NO_LIMITED_ACTIVITY,
        )
        .refused_as(Refusal::Rules)
    }

    /// The side Profit mode opens on: Place Cash where it can, else Close.
    fn first_side(&self) -> ProfitSide {
        if self.side_refusal(ProfitSide::Place).is_none() {
            ProfitSide::Place
        } else {
            ProfitSide::Close
        }
    }

    /// Why `placement` cannot be chosen now, or `None` where it can.
    fn place_choice_refusal(&self, placement: &CashPlacement) -> Option<Said> {
        let selection = self
            .profit_selection()
            .map_or(&[][..], Selection::placements);
        self.place_choice_refusal_with(selection, placement)
    }

    fn place_choice_refusal_with(
        &self,
        selection: &[CashPlacement],
        placement: &CashPlacement,
    ) -> Option<Said> {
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
            return Some(
                format!("Only {} Cash Available (R 4.5.2).", self.cash_available()).into(),
            );
        }
        if self.activity_before_payment() {
            let mut next = selection.to_vec();
            next.retain(|p| p.space != placement.space);
            next.push(placement.clone());
            if let Some(refusal) = self.early_refusal(&self.profit_after(&Selection::Place(next))) {
                return Some(refusal);
            }
        }
        None
    }

    /// The mode switch: one choice per side, stating its reach (R 4.5.1).
    fn side_choices(&self, current: ProfitSide) -> Vec<Choice> {
        ProfitSide::ALL
            .into_iter()
            .map(|side| {
                let refusal: Option<Said> = if side == current {
                    Some("Profit is on this side. It takes one side or the other, not both (R 4.5.1).".into())
                } else {
                    self.side_refusal(side)
                };
                self.offer(
                    &side.action(),
                    self.side_label(side),
                    refusal.is_none(),
                    PROFIT_RULE,
                    refusal.unwrap_or_else(|| {
                        "Switch Profit to this side. The other side's selection is cleared: Profit takes one side or the other, not both (R 4.5.1).".into()
                    }),
                )
                .refused_as(if side == current {
                    Refusal::Chosen
                } else {
                    Refusal::Rules
                })
            })
            .collect()
    }

    /// Profit mode's choices: the mode switch, the current side's rows on the map and
    /// its selection, the commit and the way out.
    pub(in crate::game) fn profit_choices(&self) -> Vec<Choice> {
        let Some(selection) = self.profit_selection() else {
            return vec![];
        };
        let mut choices = self.side_choices(selection.side());
        match selection {
            Selection::Place(placements) => {
                for space in self.profit_reach() {
                    for placement in cash_holders(space) {
                        let refusal = self.place_choice_refusal(&placement);
                        let remedy = refusal.is_some()
                            && !placements.is_empty()
                            && self.place_choice_refusal_with(&[], &placement).is_none();
                        let mut row =
                            self.offer(
                                &placement.action(),
                                placement.row_label(),
                                refusal.is_none(),
                                PROFIT_RULE,
                                refusal.unwrap_or_else(|| {
                                    format!(
                                        "{} · place 1 Cash {}: {} owns it (R 4.5.1, 4.5.2). Commit Profit in the panel.",
                                        space.name,
                                        placement.under(),
                                        placement.faction.name()
                                    )
                                    .into()
                                }),
                            )
                            .at(&space.id, true);
                        if remedy {
                            row.remedies.push(UNSELECT_REMEDY.to_owned());
                        }
                        choices.push(row);
                    }
                }
                for placement in placements {
                    let name = &self.space_named(&placement.space).name;
                    choices.push(self.offer(
                        &format!("{UNSELECT}{}", placement.space),
                        // The selection, removable (×), as frame "B+ Profit mode merged" lists it.
                        format!("{name} · {} ×", placement.under()),
                        true,
                        PROFIT_RULE,
                        format!(
                            "Remove {name} from Profit's selection. Nothing is placed until the commit."
                        ),
                    ));
                }
            }
            Selection::Close(items) => {
                // Each +3 tag toggles its item (B+); the map draws them, and the panel
                // lists the selected ones, each removable.
                for item in self.closable() {
                    let space = self.space_named(&item.space);
                    let name = &space.name;
                    let does = item.verb_phrase(space);
                    let selected = items.contains(&item);
                    let (label, explanation) = if selected {
                        (
                            format!("{name} · {does} · +{CLOSE_GAIN} ×"),
                            "Drop it from Profit's selection. Nothing closes until the commit."
                                .to_owned(),
                        )
                    } else {
                        (
                            format!("{name} · {does} · +{CLOSE_GAIN}"),
                            format!(
                                "Add it to Profit's selection: {does} for +{CLOSE_GAIN} Resources, to at most {RESOURCE_CAP} (R 4.5.1). Commit Profit in the panel."
                            ),
                        )
                    };
                    choices.push(self.offer(&item.action(), label, true, PROFIT_RULE, explanation));
                }
            }
        }
        choices.push(self.profit_commit_choice(selection));
        choices.push(self.offer(
            LEAVE,
            "Leave Profit mode · nothing done",
            true,
            PROFIT_RULE,
            format!(
                "Return to {} with nothing placed or closed. Profit stays unused.",
                self.activity_operation().name()
            ),
        ));
        choices
    }

    fn profit_commit_choice(&self, selection: &Selection) -> Choice {
        let refusal: Option<Said> = if selection.is_empty() {
            Some(
                match selection.side() {
                    ProfitSide::Place => {
                        "Choose a highlighted space on the map and a piece to hold the Cash."
                    }
                    ProfitSide::Close => EMPTY_CLOSE,
                }
                .into(),
            )
        } else {
            self.early_refusal(&self.profit_after(selection))
        };
        let label = match selection {
            Selection::Place(p) if p.is_empty() => "Profit · Place Cash".to_owned(),
            Selection::Place(p) => format!("Profit · Place {} Cash", p.len()),
            Selection::Close(items) if items.is_empty() => "Profit · Close".to_owned(),
            Selection::Close(items) => {
                let casinos = items
                    .iter()
                    .filter(|i| i.target == CloseTarget::Casino)
                    .count();
                let cash = items.len() - casinos;
                let mut parts = vec![];
                if casinos > 0 {
                    parts.push(format!(
                        "Close {casinos} {}",
                        if casinos == 1 { "Casino" } else { "Casinos" }
                    ));
                }
                if cash > 0 {
                    parts.push(format!("Remove {cash} Cash"));
                }
                format!(
                    "Profit · {} (+{})",
                    parts.join(", "),
                    self.close_gain(items.len())
                )
            }
        };
        let Some(refusal) = refusal else {
            // What the commit does, one effect per item, then that Profit is used; a
            // commit before the Operation's first payment notes what it still owes.
            // The items are the preview's ON COMMIT list (`Game::profit_commit_items`).
            let items = self.selection_items(selection);
            let effects: Vec<&str> = items.iter().map(|item| item.text.as_str()).collect();
            let explanation = format!("At once: {}. {USED}.", effects.join("; "));
            let notes: Vec<String> = self
                .activity_before_payment()
                .then(|| self.activity_owed_note())
                .into_iter()
                .collect();
            let mut choice = self.offer(
                COMMIT,
                label,
                true,
                PROFIT_RULE,
                [explanation]
                    .into_iter()
                    .chain(notes.iter().cloned())
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            choice.rule_notes = notes;
            return choice;
        };
        let mut choice = self
            .offer(COMMIT, label, false, PROFIT_RULE, refusal)
            .refused_as(Refusal::EarlierStep);
        match selection {
            Selection::Place(p) if p.is_empty() => choice.remedies.push(PLACE_REMEDY.to_owned()),
            Selection::Place(_) => {}
            Selection::Close(chosen) => {
                if let Some(needed) = self.close_items_needed(chosen) {
                    choice.remedies.push(close_remedy(chosen.len(), needed));
                }
            }
        }
        choice
    }

    /// The fewest further Close items with which Profit's commit is available, or
    /// `None` when no choice of the remaining items makes it so. Each item adds 3
    /// (R 4.5.1); before the Operation's first payment a space must stay payable after the
    /// Close (local policy).
    fn close_items_needed(&self, chosen: &[CloseItem]) -> Option<usize> {
        let rest: Vec<CloseItem> = self
            .closable()
            .into_iter()
            .filter(|item| !chosen.contains(item))
            .collect();
        // A map holds a handful of open Casinos and Cash; the subsets stay few.
        let subsets = 1u32 << rest.len().min(16);
        (1..subsets)
            .filter(|&mask| {
                let mut selection = chosen.to_vec();
                selection.extend(
                    rest.iter()
                        .enumerate()
                        .filter(|(at, _)| mask & (1 << at) != 0)
                        .map(|(_, item)| item.clone()),
                );
                self.early_refusal(&self.profit_after(&Selection::Close(selection)))
                    .is_none()
            })
            .map(|mask| mask.count_ones() as usize)
            .min()
    }

    /// Each item of `selection`, as the record states it.
    fn selection_sentences(&self, selection: &Selection) -> Vec<String> {
        let name = |space: &str| self.space_named(space).name.clone();
        match selection {
            Selection::Place(p) => p.iter().map(|p| p.sentence(&name(&p.space))).collect(),
            Selection::Close(items) => items.iter().map(|i| i.sentence(&name(&i.space))).collect(),
        }
    }

    /// The record of Cash that Profit placed: who owns it while that piece still holds
    /// Cash, or that it has gone since (R 4.5.2); with its line of pieces.
    fn placed_cash(&self, placement: &CashPlacement) -> (String, PieceLine) {
        let space = self.space_named(&placement.space);
        let piece = (placement.faction, placement.kind, placement.state);
        let line = PieceLine::cash_under(&space.name, 1, placement).say("Profit");
        if space.cash.iter().any(|held| held.piece() == piece) {
            (placement.sentence(&space.name), line)
        } else {
            let under = placement.under();
            let said = format!("{}: placed 1 Cash {under}, since moved", space.name);
            (said, line.say("since moved"))
        }
    }

    /// 1 Cash that a commit would place under a piece: "Directorio holds 1 Cash in Havana".
    pub(in crate::game) fn held_cash_item(&self, placement: &CashPlacement) -> ResultItem {
        let space = &self.space_named(&placement.space).name;
        let faction = placement.faction.name();
        ResultItem::new(format!("{faction} holds 1 Cash in {space}"))
            .drawn(PieceLine::cash_under(space, 1, placement))
    }

    /// What `selection` would do, one effect per item, each starting with a capital
    /// (spec #353): who would hold each Cash and the Cash left Available, or
    /// Syndicate's Resources (and the cap), open Casinos, Cash Available, Control and
    /// standings. Margins print with an ASCII "-", as the standings do.
    /// What Profit's commit does, its preview's ON COMMIT list (`Game::on_commit`):
    /// the selection's outcome, one effect per item, then that Profit is then used.
    /// Empty outside Profit mode.
    pub(in crate::game) fn profit_commit_items(&self) -> Vec<ResultItem> {
        let Some(selection) = self.profit_selection() else {
            return vec![];
        };
        let mut items = self.selection_items(selection);
        if !items.is_empty() {
            items.push(ResultItem::new(USED));
        }
        items
    }

    fn selection_items(&self, selection: &Selection) -> Vec<ResultItem> {
        if selection.is_empty() {
            return vec![];
        }
        let after = self.profit_after(selection);
        let available = self.available_change(&after);
        let Selection::Close(items) = selection else {
            let placed = selection.placements().iter();
            return placed
                .map(|p| self.held_cash_item(p))
                .chain([ResultItem::new(available)])
                .collect();
        };
        let open = |game: &Game| {
            game.spaces
                .iter()
                .map(|space| space.casino_count(State::Open))
                .sum::<u8>()
        };
        let mut parts = vec![format!(
            "Syndicate Resources {} → {}",
            self.construct_balance(),
            after.construct_balance()
        )];
        if let Some(capped) = self.capped_gain(items.len()) {
            parts[0].push_str(&format!(" ({capped}, R 4.5.1)"));
        }
        parts.push(format!("Open Casinos {} → {}", open(self), open(&after)));
        if after.cash_available() != self.cash_available() {
            parts.push(available);
        }
        for (was, is) in self.spaces.iter().zip(&after.spaces) {
            if was.control() != is.control() {
                let control = |c: Option<Faction>| {
                    c.map_or("none".to_owned(), |f| format!("{} Control", f.name()))
                };
                parts.push(format!(
                    "{}: {} → {}",
                    was.name,
                    control(was.control()),
                    control(is.control())
                ));
            }
        }
        for (was, is) in self.standings().into_iter().zip(after.standings()) {
            if was.margin != is.margin {
                parts.push(format!(
                    "{} margin {} → {}",
                    was.faction.name(),
                    was.margin,
                    is.margin
                ));
            }
        }
        parts.into_iter().map(ResultItem::new).collect()
    }

    /// Why Profit cannot commit this selection now (R 4.5.1–4.5.2), checked before
    /// anything moves.
    fn selection_refusal(&self, selection: &Selection) -> Option<Said> {
        match selection {
            Selection::Place(placements) => self
                .placement_refusal(placements)
                .map(Said::from)
                .or_else(|| self.early_refusal(&self.profit_after(selection))),
            Selection::Close(items) => {
                if items.is_empty() {
                    return Some(EMPTY_CLOSE.into());
                }
                let reach = self.closable();
                for (i, item) in items.iter().enumerate() {
                    if items[..i].contains(item) || !reach.contains(item) {
                        return Some("That Casino or Cash is not there to close (R 4.5.1).".into());
                    }
                }
                self.early_refusal(&self.profit_after(selection))
            }
        }
    }

    /// Why Profit cannot place this selection now (R 4.5.1–4.5.2).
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

    /// Applies a checked selection's effects to the map and Syndicate's Resources.
    fn apply_selection(&mut self, selection: &Selection) {
        match selection {
            Selection::Place(placements) => {
                for placement in placements {
                    let space = self
                        .spaces
                        .iter_mut()
                        .find(|s| s.id == placement.space)
                        .expect("A checked Profit space");
                    space.give_cash(placement, 1);
                }
            }
            Selection::Close(items) => {
                let gain = self.close_gain(items.len());
                for space in &mut self.spaces {
                    let id = space.id.clone();
                    let here = items.iter().filter(|i| i.space == id);
                    let closing = here
                        .clone()
                        .filter(|i| i.target == CloseTarget::Casino)
                        .count() as u8;
                    if closing > 0 {
                        space
                            .close_casinos(closing)
                            .expect("Checked Profit Casinos");
                    }
                    // Holder indices are read before any holder leaves the list.
                    let mut removed = vec![0u8; space.cash.len()];
                    for item in here {
                        let CloseTarget::Cash { state, holder } = item.target else {
                            continue;
                        };
                        let piece = (SYNDICATE, Kind::Guerrilla, state);
                        if let Some(i) = space
                            .cash
                            .iter()
                            .enumerate()
                            .filter(|(_, h)| h.piece() == piece)
                            .nth(usize::from(holder) - 1)
                            .map(|(i, _)| i)
                        {
                            removed[i] += 1;
                        }
                    }
                    for (held, removed) in space.cash.iter_mut().zip(removed) {
                        held.cash -= removed;
                    }
                    space.cash.retain(|held| held.cash > 0);
                }
                self.resources[SYNDICATE.index()] += gain;
            }
        }
    }

    pub(in crate::game) fn apply_profit(&mut self, action: &str) -> Result<(), String> {
        match action {
            USE => {
                if self.use_profit_choice().is_none_or(|c| !c.supported) {
                    return Err("Profit cannot be used now.".into());
                }
                let side = self.first_side();
                self.set_syndicate_activity(SyndicateActivity::Profit(ProfitState::Selecting(
                    Selection::new(side),
                )));
            }
            LEAVE => {
                if !self.profit_mode() {
                    return Err("Profit mode is not open.".into());
                }
                self.set_syndicate_activity(SyndicateActivity::Unused);
            }
            COMMIT => {
                let selection = self
                    .profit_selection()
                    .ok_or("Profit mode is not open.")?
                    .clone();
                if let Some(refusal) = self.selection_refusal(&selection) {
                    return Err(refusal.words_alone());
                }
                self.apply_selection(&selection);
                if let Selection::Place(placements) = &selection {
                    self.clear_march_plan_on_cash(placements);
                }
                self.set_syndicate_activity(SyndicateActivity::Profit(ProfitState::Committed(
                    selection,
                )));
                self.operations.mark_side_effect();
            }
            _ if let Some(side) = action.strip_prefix(SIDE) => {
                let side = ProfitSide::ALL
                    .into_iter()
                    .find(|s| s.id() == side)
                    .ok_or("Unsupported Profit decision.")?;
                let current = self
                    .profit_selection()
                    .ok_or("Profit mode is not open.")?
                    .side();
                if side == current {
                    return Err("Profit is already on that side.".into());
                }
                if let Some(refusal) = self.side_refusal(side) {
                    return Err(refusal.words_alone());
                }
                *self.profit_selection_mut().expect("Profit mode is open") = Selection::new(side);
            }
            _ if let Some(space) = action.strip_prefix(UNSELECT) => {
                let Some(Selection::Place(placements)) = self.profit_selection_mut() else {
                    return Err("Profit mode is not placing Cash.".into());
                };
                let before = placements.len();
                placements.retain(|p| p.space != space);
                if placements.len() == before {
                    return Err("That space is not selected for Profit.".into());
                }
            }
            _ if action.starts_with(CLOSE) => {
                let item = CloseItem::parse(action).ok_or("Unsupported Profit decision.")?;
                if !self.closable().contains(&item) {
                    return Err("That Casino or Cash is not there to close (R 4.5.1).".into());
                }
                let Some(Selection::Close(items)) = self.profit_selection_mut() else {
                    return Err("Profit mode is not closing.".into());
                };
                if let Some(i) = items.iter().position(|i| *i == item) {
                    items.remove(i);
                } else {
                    items.push(item);
                }
            }
            _ => {
                let placement =
                    CashPlacement::parse(action).ok_or("Unsupported Profit decision.")?;
                if !matches!(self.profit_selection(), Some(Selection::Place(_))) {
                    return Err("Profit mode is not placing Cash.".into());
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
                    return Err(refusal.words_alone());
                }
                let Some(Selection::Place(placements)) = self.profit_selection_mut() else {
                    unreachable!("Checked above");
                };
                placements.retain(|p| p.space != placement.space);
                placements.push(placement);
            }
        }
        Ok(())
    }

    /// The committed Profit's notes: each item, its owner or gain, the cap, the Cash
    /// left Available, and whether the Operation still owes a space (R 4.1,
    /// 4.5.1–4.5.2).
    pub(in crate::game) fn profit_notes(&self, after: &Game) -> Vec<String> {
        let Some(selection) = self.profit_selection() else {
            return vec![];
        };
        let rule = match selection.side() {
            ProfitSide::Place => "R 4.5.2",
            ProfitSide::Close => "R 4.5.1",
        };
        let mut notes: Vec<String> = self
            .selection_sentences(selection)
            .into_iter()
            .map(|sentence| format!("{sentence} ({rule})."))
            .collect();
        if let Selection::Close(items) = selection {
            notes.push(match self.capped_gain(items.len()) {
                Some(capped) => format!("Syndicate gains {capped} (R 4.5.1)."),
                None => format!(
                    "Syndicate gains +{} Resources (R 4.5.1).",
                    self.close_gain(items.len())
                ),
            });
        }
        if after.cash_available() != self.cash_available() {
            notes.push(format!("{}.", self.available_change(after)));
        }
        if after.activity_owing_space().is_some() {
            notes.push(self.activity_owed_note());
        }
        notes
    }

    /// Whether `action` is one of Profit's decisions.
    pub(in crate::game) fn is_profit_action(action: &str) -> bool {
        matches!(action, USE | LEAVE | COMMIT)
            || [PLACE, UNSELECT, CLOSE, SIDE]
                .iter()
                .any(|prefix| action.starts_with(prefix))
    }

    /// Why each space is in its map state in Profit mode (#170).
    pub(in crate::game) fn profit_reason(&self, space: &Space) -> String {
        match self.profit_selection() {
            Some(Selection::Close(items)) => {
                let here = close_items(space);
                if here.is_empty() {
                    return "Nothing to close here (R 4.5.1)".into();
                }
                let chosen = items.iter().filter(|i| i.space == space.id).count();
                format!("+3 each: {} here, {chosen} selected", here.len())
            }
            selection => {
                let placements = selection.map_or(&[][..], Selection::placements);
                if let Some(placement) = placements.iter().find(|p| p.space == space.id) {
                    // One line of the space's tag holds no more about a piece with Cash.
                    return match placement.holder {
                        None => format!("Selected · {}", placement.under()),
                        Some(n) => format!(
                            "Selected · {}'s {}Cash holder",
                            placement.faction.name(),
                            nth(n)
                        ),
                    };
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
    const CLOSE_SIDE: &str = "profit:side:close";
    const PLACE_SIDE: &str = "profit:side:place";
    const LA_HABANA_CASINO: &str = "profit:close:la-habana:casino:1";
    const HAVANA_CASINO: &str = "profit:close:havana:casino:1";

    fn texts(items: &[ResultItem]) -> Vec<&str> {
        items.iter().map(|item| item.text.as_str()).collect()
    }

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

    /// The commit's ON COMMIT list as the observation states it: its preview's.
    fn commit_items(game: &Game) -> Vec<ResultItem> {
        game.observe()
            .choices
            .into_iter()
            .find(|c| c.action() == COMMIT)
            .and_then(|c| c.preview)
            .map(|p| p.on_commit)
            .unwrap_or_default()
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

    fn space<'a>(game: &'a Game, id: &str) -> &'a Space {
        game.spaces.iter().find(|s| s.id == id).unwrap()
    }

    fn open_casinos(game: &Game) -> u8 {
        game.spaces
            .iter()
            .map(|s| s.casino_count(State::Open))
            .sum()
    }

    fn syndicate(game: &Game) -> u8 {
        game.resources[Faction::Syndicate.index()]
    }

    /// Returns every piece outside `keep` to its owner's Available Forces (a rule
    /// fixture; the position holds no Cash).
    fn empty_all_but(game: &mut Game, keep: &[&str]) {
        assert!(game.spaces.iter().all(|s| s.cash.is_empty()));
        for space in &mut game.spaces {
            if keep.contains(&space.id.as_str()) {
                continue;
            }
            for group in space.pieces.drain(..) {
                game.available
                    .iter_mut()
                    .find(|a| a.faction == group.faction && a.kind == group.kind)
                    .expect("Every piece has an Available box")
                    .count += group.count;
            }
        }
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
        let profit = offered(&game, OPEN);
        assert!(profit.supported);
        assert_eq!(profit.label, "Construct · Operation");
        ok(&mut game, OPEN);
        ok(&mut game, "construct:las-villas:place");
        assert_eq!(syndicate(&game), 11);
        assert!(offered(&game, USE).supported);
        ok(&mut game, USE);
        let view = game.observe().profit.unwrap();
        assert!(view.mode);
        assert_eq!(view.side, Some(ProfitSide::Place));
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
        let view = game.observe().profit.unwrap();
        let chosen: Vec<&str> = view
            .holders
            .iter()
            .filter(|row| row.selected)
            .map(|row| row.action.as_str())
            .collect();
        assert_eq!(chosen, ["profit:place:havana:syndicate:underground"]);
        assert_eq!(
            texts(&commit_items(&game)),
            [
                "Syndicate holds 1 Cash in Havana",
                "Cash Available 4 → 3",
                USED
            ]
        );
        assert_eq!(view.unselected, None);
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
                "Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it (R 4.5.2).",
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
        let seen = game.observe();
        assert_eq!(seen.cash_available, 3);
        assert_eq!(seen.special_activity.as_deref(), Some("Profit"));
        assert_eq!(
            seen.profit.unwrap().record,
            ["Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it"]
        );
        // Profit is used at most once.
        assert!(game.choices().iter().all(|c| c.action() != USE));
        assert!(refuse(&mut game, USE).contains("Stale or unknown"));
        assert_eq!(game.cash_violation(), None);
        ok(&mut game, FINISH);
        let seen = game.observe();
        assert!(seen.card_complete());
        assert_eq!(
            seen.eligibility.syndicate_box,
            Some(SequenceBox::OperationAfterEvent)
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
        ok(&mut game, OPEN);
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
        ok(&mut game, OPEN);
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
        ok(&mut game, OPEN);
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
        // Spec #353: each placement is its own ON COMMIT item, and with no space paid
        // yet the commit notes what Construct still owes.
        let commit = offered(&game, COMMIT);
        let items = [
            "Syndicate holds 1 Cash in Havana",
            "Government holds 1 Cash in La Habana",
            "Cash Available 4 → 2",
            USED,
        ];
        assert_eq!(texts(&commit_items(&game)), items);
        let owed = "Construct must then pay for a space before Finish (R 4.1).";
        assert_eq!(commit.rule_notes, [owed]);
        assert_eq!(
            commit.explanation,
            format!("At once: {}. {USED}. {owed}", items[..3].join("; "))
        );
        assert_eq!(game.cash_available(), 4);
        ok(&mut game, COMMIT);
        // Spec #353, review of #357: each committed placement is its own DONE item.
        let view = game.observe().profit.unwrap();
        assert_eq!(
            texts(&view.done),
            [
                "Profit · Havana: 1 Cash under Syndicate's Guerrilla, Syndicate owns it",
                "Profit · La Habana: 1 Cash under Government's Police, Government owns it",
            ]
        );
        assert!(commit_items(&game).is_empty());
        assert_eq!(
            held(&game),
            [
                ("havana".into(), Faction::Syndicate, Kind::Guerrilla, 1),
                ("la-habana".into(), Faction::Government, Kind::Police, 1)
            ]
        );
        assert_eq!(game.cash_available(), 2);
    }

    /// Spec #353, from the #349 photographs' position (played: the Havana tie, The
    /// Twelve's split return, Santiago de Cuba and Pinar del Río paid, 6 Resources
    /// left): Profit's outcome is one effect per item, each starting with a capital,
    /// with no "At once:" and no doubled full stop. The commit adds that Profit is
    /// then used. The owner's photograph of the Close briefing read "Syndicate
    /// Resources 6 → 15 · open Casinos 3 → 0 · Pinar del Río: Control → none · La
    /// Habana: Control → none · margin -24 → -15.. Profit is then used …".
    #[test]
    fn profit_s_outcome_is_one_item_per_effect_at_the_photographed_position() {
        let mut game = decision(SPLIT);
        ok(&mut game, OPEN);
        ok(&mut game, "construct:santiago:place");
        ok(&mut game, "construct:pinar-del-rio:place");
        assert_eq!(syndicate(&game), 6);
        ok(&mut game, USE);
        let view = game.observe().profit.unwrap();
        assert!(commit_items(&game).is_empty());
        assert_eq!(
            view.unselected.as_deref(),
            Some(unselected(ProfitSide::Place))
        );
        ok(&mut game, "profit:place:havana:syndicate:underground");
        let place = ["Syndicate holds 1 Cash in Havana", "Cash Available 4 → 3"];
        let commit = offered(&game, COMMIT);
        assert_eq!(commit.label, "Profit · Place 1 Cash");
        assert_eq!(texts(&commit_items(&game)), [place[0], place[1], USED]);
        assert!(commit.rule_notes.is_empty());
        assert_eq!(
            commit.explanation,
            "At once: Syndicate holds 1 Cash in Havana; Cash Available 4 → 3. Profit is then used for this action (R 4.1, 4.5.1)."
        );

        ok(&mut game, CLOSE_SIDE);
        for action in [
            LA_HABANA_CASINO,
            "profit:close:pinar-del-rio:casino:1",
            HAVANA_CASINO,
        ] {
            ok(&mut game, action);
        }
        let close = [
            "Syndicate Resources 6 → 15",
            "Open Casinos 3 → 0",
            "Pinar del Río: Syndicate Control → none",
            "La Habana: Syndicate Control → none",
            "Syndicate margin -24 → -15",
        ];
        assert_eq!(texts(&commit_items(&game))[..close.len()], close);
        let commit = offered(&game, COMMIT);
        assert_eq!(commit.label, "Profit · Close 3 Casinos (+9)");
        assert_eq!(texts(&commit_items(&game))[..5], close);
        assert_eq!(texts(&commit_items(&game))[5], USED);
        // The held seats' explanation keeps every fact, with no doubled punctuation.
        for item in close {
            assert!(commit.explanation.contains(item), "{}", commit.explanation);
        }
        assert!(!commit.explanation.contains(".."), "{}", commit.explanation);
        assert!(
            !commit.explanation.contains(" · "),
            "{}",
            commit.explanation
        );
        ok(&mut game, COMMIT);
        assert_eq!(syndicate(&game), 15);
        assert_eq!(
            texts(&game.observe().profit.unwrap().done),
            [
                "Profit · La Habana: 1 open Casino closed",
                "Profit · Pinar del Río: 1 open Casino closed",
                "Profit · Havana: 1 open Casino closed",
            ]
        );
    }

    /// Profit before Construct: committed with no paid space, Finish is refused
    /// until Construct pays for one (R 4.1), and leaving Profit mode places nothing.
    #[test]
    fn profit_first_needs_a_paid_space_before_finish() {
        let mut game = decision(SPLIT);
        ok(&mut game, OPEN);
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
        assert!(game.observe().card_complete());
    }

    /// Stale, duplicate, wrong-seat and absent-holder submissions change nothing.
    #[test]
    fn refused_profit_submissions_leave_no_partial_mutation() {
        let mut game = decision(SPLIT);
        ok(&mut game, OPEN);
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
        // The Close side's decisions wait for its side.
        refuse(&mut game, LA_HABANA_CASINO);
        refuse(&mut game, PLACE_SIDE);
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
        refuse(&mut game, CLOSE_SIDE);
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
        ok(&mut game, OPEN);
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

    /// The mode switch states each side's reach; choosing a side clears the other's
    /// selection (R 4.5.1). On the played route three Casinos are open (Havana, Pinar
    /// del Río and La Habana) and Syndicate owns no Cash, so Close reaches up to
    /// 3 × 3 = +9 from 11 Resources.
    #[test]
    fn the_switch_states_each_side_s_reach_and_one_side_clears_the_other() {
        let mut game = decision(SPLIT);
        ok(&mut game, OPEN);
        ok(&mut game, "construct:las-villas:place");
        assert_eq!(open_casinos(&game), 3);
        ok(&mut game, USE);
        let place = offered(&game, PLACE_SIDE);
        let close = offered(&game, CLOSE_SIDE);
        assert_eq!(place.label, "Place Cash · 1 space");
        assert_eq!(close.label, "Close · up to +9");
        assert!(!place.supported, "Profit opens on its Place side");
        assert!(place.explanation.contains("one side or the other"));
        assert!(close.supported);
        ok(&mut game, "profit:place:havana:syndicate:underground");
        ok(&mut game, CLOSE_SIDE);
        let view = game.observe().profit.unwrap();
        assert_eq!(view.side, Some(ProfitSide::Close));
        assert!(view.placements.is_empty(), "the Place selection is cleared");
        assert!(view.holders.is_empty());
        assert_eq!(view.tags.len(), 3, "one +3 tag per open Casino");
        assert!(
            view.tags
                .iter()
                .all(|t| t.item.target == CloseTarget::Casino)
        );
        // Close mode offers no space rows: its tags are chosen on the map.
        assert!(game.choices().iter().all(|c| c.site.is_none()));
        ok(&mut game, LA_HABANA_CASINO);
        assert_eq!(game.observe().profit.unwrap().closings.len(), 1);
        ok(&mut game, PLACE_SIDE);
        let view = game.observe().profit.unwrap();
        assert!(view.closings.is_empty(), "the Close selection is cleared");
        assert_eq!(view.side, Some(ProfitSide::Place));
        // Nothing moved while switching.
        assert_eq!((syndicate(&game), game.cash_available()), (11, 4));
        assert_eq!(open_casinos(&game), 3);
    }

    /// Closing La Habana's Casino gives +3 and removes Syndicate's Control there, so
    /// Construct then refuses La Habana with the reason (R 1.7, 3.3.5, 4.5.1). The
    /// standings follow: Syndicate's open Casinos 3 → 2 and Resources 11 → 14 move
    /// its margin from min(3 − 7, 11 − 30) = −19 to min(2 − 7, 14 − 30) = −16.
    #[test]
    fn closing_la_habana_s_casino_removes_syndicate_control_there() {
        let mut game = decision(SPLIT);
        ok(&mut game, OPEN);
        ok(&mut game, "construct:las-villas:place");
        assert_eq!(
            space(&game, "la-habana").control(),
            Some(Faction::Syndicate)
        );
        assert!(offered(&game, "construct:la-habana:place").supported);
        ok(&mut game, USE);
        ok(&mut game, CLOSE_SIDE);
        assert!(!offered(&game, COMMIT).supported);
        let tag = offered(&game, LA_HABANA_CASINO);
        assert_eq!(tag.label, "La Habana · close the Casino · +3");
        ok(&mut game, LA_HABANA_CASINO);
        assert_eq!(
            offered(&game, LA_HABANA_CASINO).label,
            "La Habana · close the Casino · +3 ×"
        );
        let view = game.observe().profit.unwrap();
        assert!(
            view.tags
                .iter()
                .any(|t| t.action == LA_HABANA_CASINO && t.selected)
        );
        assert_eq!(
            texts(&commit_items(&game)),
            [
                "Syndicate Resources 11 → 14",
                "Open Casinos 3 → 2",
                "La Habana: Syndicate Control → none",
                "Syndicate margin -19 → -16",
                USED,
            ]
        );
        let commit = offered(&game, COMMIT);
        assert_eq!(commit.label, "Profit · Close 1 Casino (+3)");
        let preview = game
            .observe()
            .choices
            .into_iter()
            .find(|c| c.action() == COMMIT)
            .unwrap()
            .preview
            .unwrap();
        assert_eq!(
            preview
                .resources
                .iter()
                .map(|r| (r.faction, r.from, r.to))
                .collect::<Vec<_>>(),
            [(Faction::Syndicate, 11, 14)]
        );
        assert_eq!(
            preview
                .control
                .iter()
                .map(|c| (c.space.as_str(), c.from, c.to))
                .collect::<Vec<_>>(),
            [("la-habana", Some(Faction::Syndicate), None)]
        );
        let syndicate_standing = preview
            .standings
            .iter()
            .find(|s| s.faction == Faction::Syndicate)
            .unwrap();
        assert_eq!(
            (syndicate_standing.score_from, syndicate_standing.score_to),
            (3, 2)
        );
        assert_eq!(
            (syndicate_standing.margin_from, syndicate_standing.margin_to),
            (-19, -16)
        );
        assert_eq!(
            preview.notes,
            [
                "La Habana: 1 open Casino closed (R 4.5.1).",
                "Syndicate gains +3 Resources (R 4.5.1)."
            ]
        );
        ok(&mut game, COMMIT);
        let la_habana = space(&game, "la-habana");
        assert_eq!(
            (
                la_habana.casino_count(State::Open),
                la_habana.casino_count(State::Closed)
            ),
            (0, 1)
        );
        assert_eq!(la_habana.control(), None);
        assert_eq!(syndicate(&game), 14);
        assert_eq!(
            game.observe().profit.unwrap().record,
            ["La Habana: 1 open Casino closed"]
        );
        // Construct resumes, and refuses La Habana with the reason.
        assert!(
            game.choices()
                .iter()
                .all(|c| c.space() != Some("la-habana"))
        );
        let reason = game
            .observe()
            .space_reasons
            .into_iter()
            .find(|r| r.space == "la-habana")
            .unwrap();
        assert_eq!(
            reason.reason,
            "Needs Government or Syndicate Control (R 3.3.5)."
        );
        ok(&mut game, FINISH);
        assert!(game.observe().card_complete());
    }

    /// Profit between Construct spaces: after Las Villas, closing Havana's Casino
    /// keeps Government Control there, so Construct can then open it again (R 1.7,
    /// 3.3.5, 4.1).
    #[test]
    fn closing_havana_s_casino_between_spaces_lets_construct_open_it_again() {
        let mut game = decision(SPLIT);
        ok(&mut game, OPEN);
        ok(&mut game, "construct:las-villas:place");
        let before = space(&game, "havana");
        let other_pieces: Vec<_> = before
            .pieces
            .iter()
            .filter(|p| p.kind != Kind::Casino)
            .cloned()
            .collect();
        let available = game.available.clone();
        assert_eq!(before.control(), Some(Faction::Government));
        assert_eq!(before.casino_count(State::Open), 1);
        ok(&mut game, USE);
        ok(&mut game, CLOSE_SIDE);
        ok(&mut game, HAVANA_CASINO);
        ok(&mut game, COMMIT);
        let havana = space(&game, "havana");
        assert_eq!(havana.control(), Some(Faction::Government));
        assert_eq!(havana.casino_count(State::Open), 0);
        assert_eq!(havana.casino_count(State::Closed), 1);
        let (casino, rest) = havana.pieces.split_last().unwrap();
        assert_eq!(casino.piece(), (SYNDICATE, Kind::Casino, State::Closed));
        assert_eq!(rest, other_pieces);
        assert_eq!(game.available, available);
        assert_eq!(syndicate(&game), 14);
        let reopen = offered(&game, "construct:havana:open");
        assert!(reopen.supported, "{}", reopen.explanation);
        ok(&mut game, "construct:havana:open");
        let (casino, rest) = space(&game, "havana").pieces.split_last().unwrap();
        assert_eq!(casino.piece(), (SYNDICATE, Kind::Casino, State::Open));
        assert_eq!(casino.count, 1);
        assert_eq!(rest, other_pieces);
        assert_eq!(game.available, available);
        assert_eq!(syndicate(&game), 9);
        let paid: Vec<&str> = game
            .construct_paid()
            .iter()
            .map(|p| p.space.as_str())
            .collect();
        assert_eq!(paid, ["las-villas", "havana"]);
        ok(&mut game, FINISH);
        assert!(game.observe().card_complete());
    }

    /// Rule fixture: Syndicate at 45 Resources closes three Casinos: +9 is capped at
    /// 49, so it gains +4, and the switch, the outcome and the notes say so.
    #[test]
    fn the_resource_cap_of_49_is_applied_and_explained() {
        let mut game = decision(SPLIT);
        game.resources[Faction::Syndicate.index()] = 45;
        ok(&mut game, OPEN);
        ok(&mut game, USE);
        assert_eq!(offered(&game, CLOSE_SIDE).label, "Close · up to +4");
        ok(&mut game, CLOSE_SIDE);
        for action in [
            HAVANA_CASINO,
            LA_HABANA_CASINO,
            "profit:close:pinar-del-rio:casino:1",
        ] {
            ok(&mut game, action);
        }
        assert_eq!(
            offered(&game, COMMIT).label,
            "Profit · Close 3 Casinos (+4)"
        );
        assert_eq!(
            texts(&commit_items(&game))[0],
            "Syndicate Resources 45 → 49 (+4 of +9: Resources stop at 49, R 4.5.1)",
        );
        let notes = game
            .observe()
            .choices
            .into_iter()
            .find(|c| c.action() == COMMIT)
            .unwrap()
            .preview
            .unwrap()
            .notes;
        assert!(
            notes.contains(&"Syndicate gains +4 of +9: Resources stop at 49 (R 4.5.1).".into()),
            "{notes:?}"
        );
        ok(&mut game, COMMIT);
        assert_eq!(syndicate(&game), 49);
    }

    /// Rule fixture: Syndicate's Guerrilla in Havana holds 2 Cash. Each Cash carries
    /// its own +3 tag; removing both returns them to Available, and Syndicate gains
    /// +3 each (R 4.5.1–4.5.2). Cash under another faction's piece is not Syndicate's
    /// and has no tag.
    #[test]
    fn syndicate_cash_is_removed_to_available_for_3_each() {
        let mut game = decision(SPLIT);
        crate::game::cash::fixture::hold(
            &mut game,
            "havana",
            (Faction::Syndicate, Kind::Guerrilla, State::Underground),
            2,
        );
        crate::game::cash::fixture::hold(
            &mut game,
            "havana",
            (Faction::Government, Kind::Troops, State::Ordinary),
            1,
        );
        ok(&mut game, OPEN);
        ok(&mut game, USE);
        ok(&mut game, CLOSE_SIDE);
        let cash: Vec<String> = game
            .observe()
            .profit
            .unwrap()
            .tags
            .into_iter()
            .filter(|t| t.item.target != CloseTarget::Casino)
            .map(|t| t.action)
            .collect();
        assert_eq!(
            cash,
            [
                "profit:close:havana:cash:underground:1:1",
                "profit:close:havana:cash:underground:1:2"
            ]
        );
        for action in &cash {
            ok(&mut game, action);
        }
        assert_eq!(offered(&game, COMMIT).label, "Profit · Remove 2 Cash (+6)");
        assert_eq!(game.cash_available(), 1);
        ok(&mut game, COMMIT);
        assert_eq!(
            held(&game),
            [("havana".into(), Faction::Government, Kind::Troops, 1)]
        );
        assert_eq!(game.cash_available(), 3);
        assert_eq!(syndicate(&game), 22);
        assert_eq!(game.cash_violation(), None);
        // Profit came first: Construct must still pay for a space.
        assert!(!offered(&game, FINISH).supported);
        ok(&mut game, "construct:las-villas:place");
        ok(&mut game, FINISH);
    }

    /// Rule fixture (spec #343, review 4 C2): two Underground Syndicate Guerrillas in
    /// Havana each hold Cash. Their tags, rows and records name them apart without a
    /// seat index: the first plainly, the second as the 2nd holder.
    #[test]
    fn two_syndicate_holders_cash_is_named_apart() {
        let mut game = decision("the-twelve:remove:havana:directorio-underground-2");
        let guerrilla = (Faction::Syndicate, Kind::Guerrilla, State::Underground);
        crate::game::cash::fixture::hold(&mut game, "havana", guerrilla, 1);
        crate::game::cash::fixture::hold(&mut game, "havana", guerrilla, 1);
        ok(&mut game, OPEN);
        ok(&mut game, USE);
        ok(&mut game, CLOSE_SIDE);
        let first = "profit:close:havana:cash:underground:1:1";
        let second = "profit:close:havana:cash:underground:2:1";
        let tags: Vec<String> = game
            .observe()
            .profit
            .unwrap()
            .tags
            .iter()
            .filter(|t| t.item.target != CloseTarget::Casino)
            .map(|t| t.item.tag_words(space(&game, "havana")))
            .collect();
        assert_eq!(tags, ["Cash +3", "2nd Underground holder's Cash +3"]);
        assert_eq!(
            offered(&game, first).label,
            "Havana · remove Syndicate's Cash · +3"
        );
        assert_eq!(
            offered(&game, second).label,
            "Havana · remove the 2nd Underground holder's Cash · +3"
        );
        ok(&mut game, second);
        ok(&mut game, COMMIT);
        let record = game.observe().profit.unwrap().record;
        assert_eq!(
            record,
            [
                "Havana: 1 Syndicate Cash removed from its 2nd Underground Guerrilla holding Cash, to Available"
            ]
        );
        assert!(record.iter().all(|line| !line.contains("holder 2")));
    }

    /// #791: a space's 2nd open Casino, and one holder's 2nd Cash, each close or go by
    /// themselves for +3 (R 4.5.1), so their tags and rows name them apart from the first.
    #[test]
    fn a_2nd_casino_and_a_2nd_cash_are_named_apart_from_the_first() {
        let mut game = decision(SPLIT);
        let guerrilla = (Faction::Syndicate, Kind::Guerrilla, State::Underground);
        crate::game::cash::fixture::hold(&mut game, "havana", guerrilla, 2);
        let casino = |pieces: &mut Vec<Group>, state, delta| {
            rally::adjust(pieces, Faction::Syndicate, Kind::Casino, state, delta).unwrap();
        };
        casino(&mut game.available, State::Open, -1);
        let mut spaces = game.spaces.iter_mut();
        let havana = spaces.find(|space| space.id == "havana").unwrap();
        casino(&mut havana.pieces, State::Open, 1);
        ok(&mut game, OPEN);
        ok(&mut game, USE);
        ok(&mut game, CLOSE_SIDE);
        assert_eq!(
            havana_tags(&game),
            ["Casino +3", "2nd Casino +3", "Cash +3", "2nd Cash +3"]
        );
        for (action, label) in [
            (HAVANA_CASINO, "Havana · close the Casino · +3"),
            (
                "profit:close:havana:casino:2",
                "Havana · close the 2nd Casino · +3",
            ),
            (
                "profit:close:havana:cash:underground:1:1",
                "Havana · remove Syndicate's Cash · +3",
            ),
            (
                "profit:close:havana:cash:underground:1:2",
                "Havana · remove Syndicate's 2nd Cash · +3",
            ),
        ] {
            assert_eq!(offered(&game, action).label, label);
        }
    }

    /// Adds `delta` of `faction`'s Guerrillas of `state` to `pieces`.
    fn guerrillas(pieces: &mut Vec<Group>, faction: Faction, state: State, delta: i16) {
        rally::adjust(pieces, faction, Kind::Guerrilla, state, delta).unwrap();
    }

    /// Rule fixture: Profit's Close side on card 20 with Syndicate's Guerrillas in Havana
    /// holding this much Cash each, one entry per holder. One more of each face there
    /// holds none.
    fn close_side(underground: &[u8], active: &[u8]) -> Game {
        let mut game = decision("the-twelve:remove:havana:directorio-underground-2");
        let syndicate = Faction::Syndicate;
        let on_map = crate::game::garrison::count(
            space(&game, "havana"),
            Faction::Syndicate,
            Kind::Guerrilla,
            State::Underground,
        ) as i16;
        let faces = [(State::Underground, underground), (State::Active, active)];
        let wanted: i16 = faces.iter().map(|(_, held)| held.len() as i16 + 1).sum();
        guerrillas(
            &mut game.available,
            syndicate,
            State::Underground,
            on_map - wanted,
        );
        let havana = game.spaces.iter_mut().find(|s| s.id == "havana").unwrap();
        guerrillas(&mut havana.pieces, syndicate, State::Underground, -on_map);
        for (state, held) in faces {
            guerrillas(&mut havana.pieces, syndicate, state, held.len() as i16 + 1);
        }
        for (state, held) in faces {
            for cash in held {
                let holder = (Faction::Syndicate, Kind::Guerrilla, state);
                crate::game::cash::fixture::hold(&mut game, "havana", holder, *cash);
            }
        }
        ok(&mut game, OPEN);
        ok(&mut game, USE);
        // With no Cash Available, Profit opens on the Close side.
        if game.observe().profit.unwrap().side == Some(ProfitSide::Place) {
            ok(&mut game, CLOSE_SIDE);
        }
        game
    }

    /// The words of Havana's +3 tags, as the table takes them from the position.
    fn havana_tags(game: &Game) -> Vec<String> {
        let tags = game.observe().profit.unwrap().tags;
        tags.iter()
            .filter(|tag| tag.item.space == "havana")
            .map(|tag| tag.item.tag_words(space(game, "havana")))
            .collect()
    }

    /// What Syndicate's Guerrillas of `state` in Havana hold, one entry per holder.
    fn havana_cash(game: &Game, state: State) -> Vec<u8> {
        let holders = space(game, "havana").cash.iter();
        holders
            .filter(|held| held.piece() == (Faction::Syndicate, Kind::Guerrilla, state))
            .map(|held| held.cash)
            .collect()
    }

    /// #817: where Syndicate's Underground and Active Guerrillas in one space both hold
    /// Cash, each row, its explanation and its tag say whose Cash goes, the row and tag
    /// whichever one of them is selected, and the item takes the Cash of the holder it
    /// names (R 4.5.1, 4.5.2).
    #[test]
    fn both_faces_cash_in_one_space_is_named_by_its_holders_face() {
        // Each item, its words, and what the Underground and the Active holders keep.
        type Item = (&'static str, &'static str, &'static [u8], &'static [u8]);
        let positions: [(&[u8], &[u8], &[Item]); 4] = [
            (
                &[1],
                &[1],
                &[
                    ("underground:1:1", "Underground holder's Cash", &[], &[1]),
                    ("active:1:1", "Active holder's Cash", &[1], &[]),
                ],
            ),
            (
                &[1],
                &[2],
                &[
                    ("underground:1:1", "Underground holder's Cash", &[], &[2]),
                    ("active:1:1", "Active holder's Cash", &[1], &[1]),
                    ("active:1:2", "Active holder's 2nd Cash", &[1], &[1]),
                ],
            ),
            (
                &[2, 1],
                &[1],
                &[
                    (
                        "underground:1:1",
                        "Underground holder's Cash",
                        &[1, 1],
                        &[1],
                    ),
                    (
                        "underground:1:2",
                        "Underground holder's 2nd Cash",
                        &[1, 1],
                        &[1],
                    ),
                    (
                        "underground:2:1",
                        "2nd Underground holder's Cash",
                        &[2],
                        &[1],
                    ),
                    ("active:1:1", "Active holder's Cash", &[2, 1], &[]),
                ],
            ),
            (
                &[1],
                &[1, 2],
                &[
                    ("underground:1:1", "Underground holder's Cash", &[], &[1, 2]),
                    ("active:1:1", "Active holder's Cash", &[1], &[2]),
                    ("active:2:1", "2nd Active holder's Cash", &[1], &[1, 1]),
                    ("active:2:2", "2nd Active holder's 2nd Cash", &[1], &[1, 1]),
                ],
            ),
        ];
        let action = |item: &str| format!("profit:close:havana:cash:{item}");
        for (underground, active, items) in positions {
            let game = close_side(underground, active);
            let tags = game.observe().profit.unwrap().tags;
            for (item, words, underground_left, active_left) in items {
                let row = offered(&game, &action(item));
                assert_eq!(row.label, format!("Havana · remove the {words} · +3"));
                assert_eq!(
                    row.explanation,
                    format!(
                        "Add it to Profit's selection: remove the {words} for +3 Resources, to at most 49 (R 4.5.1). Commit Profit in the panel."
                    )
                );
                let tag = tags.iter().find(|tag| tag.action == action(item));
                assert_eq!(
                    tag.unwrap().item.tag_words(space(&game, "havana")),
                    format!("{words} +3")
                );
                let mut chosen = game.clone();
                ok(&mut chosen, &action(item));
                for (other, words, ..) in items {
                    let dropped = if other == item { " ×" } else { "" };
                    assert_eq!(
                        offered(&chosen, &action(other)).label,
                        format!("Havana · remove the {words} · +3{dropped}")
                    );
                }
                assert_eq!(havana_tags(&chosen), havana_tags(&game));
                ok(&mut chosen, COMMIT);
                assert_eq!(havana_cash(&chosen, State::Underground), *underground_left);
                assert_eq!(havana_cash(&chosen, State::Active), *active_left);
            }
        }
    }

    /// #817: a space's only face holding Syndicate's Cash goes unnamed, whether the other
    /// face stands beside it with none, or holds Cash in another space, or holds another
    /// faction's Cash there.
    #[test]
    fn one_faces_cash_in_a_space_is_named_plainly() {
        let mut game = close_side(&[], &[1]);
        let plain = |game: &Game, space_id: &str, name: &str, face: &str| {
            let action = format!("profit:close:{space_id}:cash:{face}:1:1");
            assert_eq!(
                offered(game, &action).label,
                format!("{name} · remove Syndicate's Cash · +3")
            );
            let tags = game.observe().profit.unwrap().tags;
            let tag = tags.iter().find(|tag| tag.action == action).unwrap();
            assert_eq!(tag.item.tag_words(space(game, space_id)), "Cash +3");
        };
        plain(&game, "havana", "Havana", "active");

        for (faction, id) in [
            (Faction::Syndicate, "la-habana"),
            (Faction::Directorio, "havana"),
        ] {
            guerrillas(&mut game.available, faction, State::Underground, -1);
            let there = game.spaces.iter_mut().find(|s| s.id == id).unwrap();
            guerrillas(&mut there.pieces, faction, State::Underground, 1);
            let holder = (faction, Kind::Guerrilla, State::Underground);
            crate::game::cash::fixture::hold(&mut game, id, holder, 1);
        }
        plain(&game, "havana", "Havana", "active");
        plain(&game, "la-habana", "La Habana", "underground");
    }

    /// The Close side's refusals: an item not there, a duplicate, a toggle that drops
    /// its item, and no Finish while Profit mode is open.
    #[test]
    fn close_refusals_leave_no_partial_mutation() {
        let mut game = decision(SPLIT);
        ok(&mut game, OPEN);
        ok(&mut game, USE);
        ok(&mut game, CLOSE_SIDE);
        refuse(&mut game, CLOSE_SIDE);
        refuse(&mut game, COMMIT);
        refuse(&mut game, "profit:close:la-habana:casino:2");
        refuse(&mut game, "profit:close:las-villas:casino:1");
        refuse(&mut game, "profit:close:havana:cash:underground:1:1");
        refuse(&mut game, "profit:unselect:havana");
        refuse(&mut game, FINISH);
        ok(&mut game, LA_HABANA_CASINO);
        // A second toggle drops it.
        ok(&mut game, LA_HABANA_CASINO);
        assert!(game.observe().profit.unwrap().closings.is_empty());
        // An empty Close does nothing that leaving does not (local policy).
        // A refused submission names its remedy (#563).
        assert_eq!(
            refuse(&mut game, COMMIT),
            format!("{EMPTY_CLOSE} Remedies: Choose a Casino or Cash to close.")
        );
        ok(&mut game, LEAVE);
        assert_eq!(syndicate(&game), 16);
        assert_eq!(open_casinos(&game), 3);
    }

    /// Rule fixture: Syndicate at 2 Resources can pay for no space, so the Place side
    /// cannot commit before Construct (local policy), but closing a Casino first funds
    /// one: 2 → 5, and Construct then pays for Las Villas (R 4.1, 4.5.1). From 1
    /// Resource, one Casino (1 → 4) funds no space and is refused; a second (1 → 7)
    /// does.
    #[test]
    fn an_early_close_that_funds_a_space_commits() {
        let mut game = decision(SPLIT);
        game.resources[Faction::Syndicate.index()] = 2;
        ok(&mut game, OPEN);
        assert!(offered(&game, USE).supported);
        ok(&mut game, USE);
        let view = game.observe().profit.unwrap();
        assert_eq!(
            view.side,
            Some(ProfitSide::Close),
            "the Place side cannot commit"
        );
        assert!(!offered(&game, PLACE_SIDE).supported);
        ok(&mut game, LA_HABANA_CASINO);
        assert!(offered(&game, COMMIT).supported);
        ok(&mut game, COMMIT);
        assert_eq!(syndicate(&game), 5);
        ok(&mut game, "construct:las-villas:place");
        assert_eq!(syndicate(&game), 0);
        ok(&mut game, FINISH);

        let mut game = decision(SPLIT);
        game.resources[Faction::Syndicate.index()] = 1;
        ok(&mut game, OPEN);
        ok(&mut game, USE);
        ok(&mut game, LA_HABANA_CASINO);
        let commit = offered(&game, COMMIT);
        assert!(!commit.supported);
        assert!(
            commit.explanation.contains("(R 4.1)"),
            "{}",
            commit.explanation
        );
        refuse(&mut game, COMMIT);
        ok(&mut game, HAVANA_CASINO);
        assert!(offered(&game, COMMIT).supported, "1 → 7 funds a space");
    }

    /// Rule fixture (spec #343, review 4 C1): Syndicate holds 2 Resources, and its only
    /// Control is Pinar del Río's and La Habana's, each by its lone open Casino; every
    /// other space is emptied. Closing both Casinos (2 → 8) leaves no Control to
    /// Construct in, but closing La Habana's alone (2 → 5) leaves Pinar del Río, so the
    /// Close side is open and that smaller commit pays for Pinar del Río.
    #[test]
    fn the_close_side_is_judged_by_its_best_selection() {
        let mut game = decision(SPLIT);
        empty_all_but(&mut game, &["pinar-del-rio", "la-habana"]);
        game.resources[Faction::Syndicate.index()] = 2;
        let pinar = |game: &Game| space(game, "pinar-del-rio").control();
        assert_eq!(pinar(&game), Some(Faction::Syndicate));
        ok(&mut game, OPEN);
        let use_profit = offered(&game, USE);
        assert!(use_profit.supported, "{}", use_profit.explanation);
        ok(&mut game, USE);
        assert_eq!(game.observe().profit.unwrap().side, Some(ProfitSide::Close));

        ok(&mut game, "profit:close:pinar-del-rio:casino:1");
        ok(&mut game, LA_HABANA_CASINO);
        let both = offered(&game, COMMIT);
        assert!(!both.supported, "closing both leaves no Control");
        assert_eq!(
            both.explanation,
            game.early_activity_policy(SpecialActivity::Profit)
        );
        refuse(&mut game, COMMIT);

        ok(&mut game, "profit:close:pinar-del-rio:casino:1");
        ok(&mut game, COMMIT);
        assert_eq!(syndicate(&game), 5);
        assert_eq!(pinar(&game), Some(Faction::Syndicate));
        assert_eq!(space(&game, "la-habana").control(), None);
        ok(&mut game, "construct:pinar-del-rio:place");
        assert_eq!(syndicate(&game), 0);
        ok(&mut game, FINISH);
    }

    /// Rule fixture: Syndicate holds 1 Resource, and only Pinar del Río keeps pieces,
    /// its open Casino and a Government Police. Placing Cash leaves 1 Resource and
    /// closing the Casino 4, so neither side can fund a space: Use Profit states the
    /// early refusal once, not once per side, and no sentence says Profit is committed.
    #[test]
    fn use_profit_states_one_early_refusal_when_both_sides_fail_alike() {
        let mut game = decision(SPLIT);
        empty_all_but(&mut game, &["pinar-del-rio"]);
        game.resources[Faction::Syndicate.index()] = 1;
        deploy(
            &mut game,
            "pinar-del-rio",
            Faction::Government,
            Kind::Police,
            State::Active,
            1,
        );
        ok(&mut game, OPEN);
        let use_profit = offered(&game, USE);
        assert!(!use_profit.supported);
        assert_eq!(
            use_profit.explanation,
            game.early_activity_policy(SpecialActivity::Profit)
        );
        assert!(!use_profit.explanation.contains("is committed"));
        refuse(&mut game, USE);
    }

    #[test]
    fn profit_actions_round_trip() {
        for action in HAVANA_ROWS
            .iter()
            .map(|a| a.to_string())
            .chain(["profit:place:havana:syndicate:underground:2".to_owned()])
        {
            assert_eq!(CashPlacement::parse(&action).unwrap().action(), action);
        }
        assert!(CashPlacement::parse("profit:place:havana:syndicate:underground:0").is_none());
        assert!(CashPlacement::parse("profit:place:havana:syndicate:base").is_none());
        for action in [
            LA_HABANA_CASINO,
            "profit:close:havana:cash:active:2:1",
            "profit:close:havana:cash:underground:1:3",
        ] {
            assert_eq!(CloseItem::parse(action).unwrap().action(), action);
        }
        for bad in [
            "profit:close:havana:casino:0",
            "profit:close:havana:cash:troops:1:1",
            "profit:close:havana:casino:1:1",
            "profit:close:havana:base:1",
        ] {
            assert!(CloseItem::parse(bad).is_none(), "{bad}");
        }
    }
}
