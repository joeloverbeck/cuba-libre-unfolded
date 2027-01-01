//! Syndicate's Bribe (R 4.1, 4.5.4; #559).
//!
//! For 3 Resources, in one space, it removes up to 2 Government cubes, removes or flips up
//! to 2 Guerrillas of any faction, or removes another faction's Base. No Control, terrain,
//! Support or Syndicate presence is needed. It accompanies Rally, March, Terror or Construct
//! once, before, between or after executed spaces, in Profit's or Muscle's place, and never a
//! Limited Operation (R 2.3.5). [`SyndicateActivity`] holds its state in the open Operation.
use super::*;
use super::{
    cash::{CashMoved, CashRemoval, cash_words},
    reprisal::face_word,
    results::pieces,
};

/// Opens Bribe mode from Rally's, March's, Terror's or Construct's menu.
pub(crate) const USE: &str = "bribe";
/// Selects one piece to remove: `bribe:remove:<space>:<piece>`, with `:cash:<n>` after it for one
/// that holds `n` Cash.
pub(crate) const REMOVE: &str = "bribe:remove:";
/// Selects one Guerrilla to flip: `bribe:flip:<space>:<piece>`, with the same end.
pub(crate) const FLIP: &str = "bribe:flip:";
/// Takes a selected row out: `bribe:drop:remove:<piece>` or `bribe:drop:flip:<piece>`, the piece
/// as its own choice names it.
pub(crate) const DROP: &str = "bribe:drop:";
/// Clears the selection, so that any space can be chosen.
pub(crate) const CLEAR: &str = "bribe:clear";
pub(crate) const COMMIT: &str = "bribe:commit";
pub(crate) const LEAVE: &str = "bribe:leave";

const SYNDICATE: Faction = Faction::Syndicate;
const GOVERNMENT: Faction = Faction::Government;
const RULE: &str = "R 4.1, 4.5.4";
/// What Bribe costs, the only Special Activity with a cost (R 4.5.4).
pub(crate) const COST: u8 = 3;
/// Bribe takes up to 2 cubes or 2 Guerrillas (R 4.5.4).
const MAX_PIECES: u8 = 2;
/// The remedy for a row that the present selection keeps out.
const CLEAR_REMEDY: &str = "Clear Bribe's selection";
/// The remedy for one piece that cannot commit alone.
const SECOND_REMEDY: &str = "Choose a second piece for Bribe";
/// The last part of the commit's explanation: the Special Activity is then used.
const USED: &str = "Bribe is then used for this action (R 4.1, 4.5.4)";

/// What Bribe does to a piece: removes it to Available Forces, or turns a Guerrilla over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BribeEffect {
    Remove,
    Flip,
}

/// Pieces of one faction, kind and face that each hold the same Cash, as they stand before
/// Bribe, and what it does to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BribedPieces {
    pub faction: Faction,
    pub kind: Kind,
    pub state: State,
    /// The Cash that each of them holds. It stays with one that flips (R 4.5.2).
    pub cash: u8,
    pub effect: BribeEffect,
    pub count: u8,
}

impl BribedPieces {
    /// Whether `other` is the same group with the same effect, in any number.
    fn same_row(&self, other: &Self) -> bool {
        self.same_group(other) && self.effect == other.effect
    }

    /// Whether `other` could be the same piece.
    fn same_group(&self, other: &Self) -> bool {
        self.group() == other.group() && self.cash == other.cash
    }

    /// The face these pieces stand on afterwards.
    pub(crate) fn after(&self) -> State {
        match (self.effect, self.state) {
            (BribeEffect::Flip, State::Underground) => State::Active,
            (BribeEffect::Flip, State::Active) => State::Underground,
            (_, state) => state,
        }
    }

    /// "1 Underground 26July Guerrilla", "1 Active Syndicate Guerrilla holding 2 Cash".
    fn words(&self) -> String {
        let pieces = pieces(self.faction, self.kind, self.state, self.count);
        match (self.cash, self.count) {
            (0, _) => pieces,
            (cash, 1) => format!("{pieces} holding {}", cash_words(cash)),
            (cash, _) => format!("{pieces} each holding {}", cash_words(cash)),
        }
    }

    /// "Remove 1 Government Troop", "Flip 1 Active 26July Guerrilla".
    fn label(&self) -> String {
        let verb = match self.effect {
            BribeEffect::Remove => "Remove",
            BribeEffect::Flip => "Flip",
        };
        format!("{verb} {}", self.words())
    }

    /// What Bribe does to them, as DONE and the commit state it: "1 Government Troop
    /// removed", "1 Underground 26July Guerrilla flipped to Active".
    fn result(&self) -> String {
        match self.effect {
            BribeEffect::Remove => format!("{} removed", self.words()),
            BribeEffect::Flip => {
                format!("{} flipped to {}", self.words(), face_word(self.after()))
            }
        }
    }

    /// What Bribe did to them in `space`, as a line of pieces.
    fn line(&self, space: &str) -> PieceLine {
        let piece = (self.faction, self.kind);
        match self.effect {
            BribeEffect::Remove => {
                let removed = Shown::pieces(self.faction, self.kind, self.state, self.count);
                PieceLine::new(space, [removed]).say("removed")
            }
            BribeEffect::Flip => {
                PieceLine::turned(space, piece, [self.state, self.after()], self.count)
            }
        }
        .say("Bribe")
    }

    /// The end of its choices: "troops", "26july-underground", "syndicate-active:cash:2",
    /// "directorio-base".
    fn slug(&self) -> String {
        let piece = match self.kind {
            Kind::Troops => "troops".into(),
            Kind::Police => "police".into(),
            Kind::Base | Kind::Casino => format!("{}-base", self.faction.slug()),
            Kind::Guerrilla => format!(
                "{}-{}",
                self.faction.slug(),
                if self.state == State::Active {
                    "active"
                } else {
                    "underground"
                }
            ),
        };
        match self.cash {
            0 => piece,
            cash => format!("{piece}:cash:{cash}"),
        }
    }

    /// The choice that selects one of them in `space`.
    fn select_action(&self, space: &str) -> String {
        let prefix = match self.effect {
            BribeEffect::Remove => REMOVE,
            BribeEffect::Flip => FLIP,
        };
        format!("{prefix}{space}:{}", self.slug())
    }

    fn group(&self) -> cash::Piece {
        (self.faction, self.kind, self.state)
    }

    fn effect_slug(&self) -> &'static str {
        match self.effect {
            BribeEffect::Remove => "remove",
            BribeEffect::Flip => "flip",
        }
    }
}

/// One Bribe: its space and the pieces it affects there, in the order the space lists them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bribe {
    pub space: String,
    pub pieces: Vec<BribedPieces>,
}

impl Bribe {
    /// The rows that `effect` happens to.
    fn of(&self, effect: BribeEffect) -> impl Iterator<Item = &BribedPieces> {
        self.pieces.iter().filter(move |row| row.effect == effect)
    }

    fn total(&self) -> u8 {
        self.pieces.iter().map(|row| row.count).sum()
    }

    /// How many pieces of `piece`'s group are selected, whatever happens to them.
    fn taken(&self, piece: &BribedPieces) -> u8 {
        self.pieces
            .iter()
            .filter(|row| row.same_group(piece))
            .map(|row| row.count)
            .sum()
    }

    /// `selected` with one more `piece`, or a new selection of that piece alone in `space`.
    /// So a selection always holds a piece.
    fn adding(selected: Option<&Self>, space: &str, piece: &BribedPieces) -> Self {
        selected.map_or_else(
            || Self {
                space: space.to_owned(),
                pieces: vec![BribedPieces { count: 1, ..*piece }],
            },
            |selected| selected.with(piece),
        )
    }

    /// This selection with one more `piece`.
    fn with(&self, piece: &BribedPieces) -> Self {
        let mut more = self.clone();
        if let Some(row) = more.pieces.iter_mut().find(|row| row.same_row(piece)) {
            row.count += 1;
        } else {
            more.pieces.push(BribedPieces { count: 1, ..*piece });
        }
        more
    }

    /// Puts its rows in the order in which `space` lists them.
    fn sort(&mut self, space: &Space) {
        let order = targets(space);
        self.pieces
            .sort_by_key(|row| order.iter().position(|target| target.same_row(row)));
    }

    /// Keeps the pieces that it selected once Cash has moved in its `space`. Those that hold the
    /// same Cash are alike, so the piece that Cash left or came to is one of the selected only
    /// where too few others are there.
    fn follow(&mut self, moved: &CashMoved, space: &Space) {
        // The space with the Cash on its way: gone from its holder, and not yet with another.
        let mut between = space.clone();
        let taker = moved.taker(space).map(|to| {
            let had = between.take_cash(&to) - moved.cash;
            if had > 0 {
                between.give_cash(&space.placement(to.piece(), None), had);
            }
            (to.piece(), had)
        });
        let had_from = moved.remained + moved.cash;
        let stays = (!moved.left).then_some(moved.remained);
        self.recount(&between, (moved.from.piece(), had_from), stays);
        if let Some((piece, had)) = taker {
            self.recount(space, (piece, had), Some(had + moved.cash));
        }
        self.sort(space);
    }

    /// Where fewer pieces in `space` than it selected are alike `piece` and hold the Cash `held`,
    /// one of them holds `now` instead, or has left.
    fn recount(&mut self, space: &Space, (piece, held): (cash::Piece, u8), now: Option<u8>) {
        let same = |row: &&BribedPieces| row.group() == piece && row.cash == held;
        let selected: u8 = self.pieces.iter().filter(same).map(|row| row.count).sum();
        if selected <= holding(space, piece, held) {
            return;
        }
        let Some(row) = self.pieces.iter_mut().find(|row| same(&&**row)) else {
            return;
        };
        let one = *row;
        row.count -= 1;
        self.pieces.retain(|row| row.count > 0);
        if let Some(cash) = now {
            *self = self.with(&BribedPieces { cash, ..one });
        }
    }
}

/// Bribe in the Operation it accompanies: choosing its first piece, which settles the
/// space, then holding a selection of one or two pieces, or done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BribeState {
    SelectingSpace,
    SelectingPieces(Bribe),
    /// Paid for and its Guerrillas flipped, while the Cash of the pieces that it removes is asked
    /// about (R 4.5.2).
    Resolving(PaidBribe),
    Committed {
        paid: PaidBribe,
        /// Where the Cash of the pieces that it removed went.
        cash: Vec<CashDisposition>,
    },
}

/// A Bribe that Syndicate has paid for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaidBribe {
    pub bribe: Bribe,
    /// Syndicate's Resources before it paid.
    pub before: u8,
}

/// What the table and the seats read of Bribe.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BribeView {
    /// Whether Bribe mode is open: the Operation waits while Syndicate chooses.
    pub mode: bool,
    pub committed: bool,
    pub space: Option<String>,
    /// The selected or affected pieces, as they stood before Bribe.
    pub pieces: Vec<BribedPieces>,
    /// Where the Cash of the pieces that it removed went.
    pub cash: Vec<CashDisposition>,
    /// Syndicate's Resources before it paid for a committed Bribe, and after.
    #[serde(skip_serializing)]
    pub(crate) paid: Option<(u8, u8)>,
    /// What to choose from, while nothing is selected.
    pub unselected: Option<String>,
    /// What the committed Bribe did, as DONE lists it.
    pub done: Vec<ResultItem>,
}

impl BribeView {
    /// The selection once it holds the most that one Bribe may take: 1 Base, or 2 cubes or
    /// Guerrillas (R 4.5.4).
    #[cfg(feature = "tabletop")]
    pub(crate) fn full_selection(&self) -> Option<String> {
        if self.pieces.iter().any(|row| row.kind == Kind::Base) {
            return Some("1 Base".to_owned());
        }
        let count: u8 = self.pieces.iter().map(|row| row.count).sum();
        (count >= MAX_PIECES).then(|| format!("{count} pieces"))
    }

    /// Whether `action` selects a piece that the selection already holds.
    #[cfg(feature = "tabletop")]
    pub(crate) fn selects(&self, action: &str) -> bool {
        self.space.as_deref().is_some_and(|space| {
            self.pieces
                .iter()
                .any(|row| row.select_action(space) == action)
        })
    }
}

/// The kinds Bribe tells apart: cubes, Guerrillas and Bases are never combined (R 4.5.4).
fn class(kind: Kind) -> &'static str {
    match kind {
        Kind::Troops | Kind::Police => "cubes",
        Kind::Guerrilla => "Guerrillas",
        Kind::Base | Kind::Casino => "a Base",
    }
}

/// Every piece Bribe could affect in `space`, one row for each group and effect, whether or
/// not it may be selected now: cubes, then each faction's Guerrillas, then the other
/// factions' Bases. A Casino is none of them (R 4.5.4). A group has a row for each
/// amount of Cash that one of its pieces holds.
fn targets(space: &Space) -> Vec<BribedPieces> {
    let mut rows = vec![];
    let mut group = |piece: cash::Piece, effect| {
        if space.count(piece) == 0 {
            return;
        }
        let ways = Pick::ways(space, piece, 1);
        let mut held: Vec<u8> = ways.iter().map(|way| way.cash(space)).collect();
        held.sort_unstable();
        let (faction, kind, state) = piece;
        rows.extend(held.into_iter().map(|cash| BribedPieces {
            faction,
            kind,
            state,
            cash,
            effect,
            count: 1,
        }));
    };
    for kind in [Kind::Troops, Kind::Police] {
        group((GOVERNMENT, kind, State::Ordinary), BribeEffect::Remove);
    }
    for faction in Faction::ALL {
        for state in [State::Underground, State::Active] {
            for effect in [BribeEffect::Remove, BribeEffect::Flip] {
                group((faction, Kind::Guerrilla, state), effect);
            }
        }
    }
    // "an enemy Base" (R 4.5.4): Syndicate's own are its Casinos.
    for faction in Faction::ALL {
        if faction != SYNDICATE {
            group((faction, Kind::Base, State::Ordinary), BribeEffect::Remove);
        }
    }
    rows
}

/// How many pieces in `space` are alike `piece` and each hold as much as `cash`.
fn holding(space: &Space, piece: cash::Piece, cash: u8) -> u8 {
    match cash {
        0 => space.free(piece),
        _ => {
            let held = space.holders_of(piece).into_iter();
            held.filter(|&held| held == cash).count() as u8
        }
    }
}

/// Why one Bribe may not take both `first` and `second`, or `None` where it may.
///
/// Once it has targeted an enemy faction, it turns to another only where the first has no other
/// piece that it could take (R 1.4.1, 3.1; developer clarification, #845). Syndicate chooses which
/// it targets first, so the two may go together where either faction has no other. Its own pieces
/// are no enemy's, and every cube is Government's, so only two enemy Guerrillas are refused.
fn split_refusal(space: &Space, first: &BribedPieces, second: &BribedPieces) -> Option<String> {
    let has_another = |piece: &BribedPieces| total(&space.pieces, piece.faction, piece.kind) > 1;
    let bound = |piece: &BribedPieces| piece.faction != SYNDICATE && has_another(piece);
    (first.faction != second.faction && bound(first) && bound(second)).then(|| {
        format!(
            "{} and {} each have another Guerrilla in {}. Once Bribe has targeted a faction, it takes what it can of it before another faction's (R 1.4.1, 3.1; developer clarification, #845).",
            first.faction.name(),
            second.faction.name(),
            space.name
        )
    })
}

/// Why `piece` cannot join `selected` under the rules, with whether clearing the selection
/// would change that; `None` where it can. The early-commit policy is not read here.
fn selection_refusal(
    space: &Space,
    selected: Option<&Bribe>,
    piece: &BribedPieces,
) -> Option<(String, bool)> {
    let alike = holding(space, piece.group(), piece.cash);
    if alike == 0 {
        return Some((
            format!("{} has no such piece for Bribe (R 4.5.4).", space.name),
            false,
        ));
    }
    let selected = selected?;
    let chosen = &selected.pieces[0];
    let reason = if selected.space != space.id {
        "Bribe occurs in 1 space, and a piece in another space is selected (R 4.5.4).".to_owned()
    } else if class(chosen.kind) != class(piece.kind) {
        format!(
            "Bribe affects cubes, Guerrillas or a Base, never two of these, and {} selected (R 4.5.4).",
            match chosen.kind {
                Kind::Base | Kind::Casino => "a Base is",
                Kind::Guerrilla => "a Guerrilla is",
                Kind::Troops | Kind::Police => "a cube is",
            }
        )
    } else if piece.kind == Kind::Base {
        "Bribe removes 1 Base, and one is selected (R 4.5.4).".to_owned()
    } else if selected.total() >= MAX_PIECES {
        format!(
            "Bribe affects at most {MAX_PIECES} {}, and {MAX_PIECES} are selected (R 4.5.4).",
            class(piece.kind)
        )
    } else if selected.taken(piece) >= alike {
        if piece.cash > 0 {
            "Selected for Bribe, and no other here holds the same Cash."
        } else if space.count(piece.group()) > alike {
            "Selected for Bribe, and every other here holds Cash."
        } else {
            "Selected for Bribe, and it has no other here."
        }
        .to_owned()
    } else {
        split_refusal(space, chosen, piece)?
    };
    Some((reason, true))
}

impl Game {
    fn bribe(&self) -> Option<&BribeState> {
        match self.syndicate_activity()? {
            SyndicateActivity::Bribe(state) => Some(state),
            _ => None,
        }
    }

    /// Where the Cash of the pieces that the committed Bribe removed went.
    pub(super) fn bribed_cash(&self) -> &[CashDisposition] {
        match self.bribe() {
            Some(BribeState::Committed { cash, .. }) => cash,
            _ => &[],
        }
    }

    /// Whether Bribe mode is open: the Operation is paused while Syndicate chooses.
    pub(crate) fn bribe_mode(&self) -> bool {
        self.activity_operation_open()
            && matches!(
                self.bribe(),
                Some(BribeState::SelectingSpace | BribeState::SelectingPieces(_))
            )
    }

    pub(super) fn bribe_selection(&self) -> Option<&Bribe> {
        match self.bribe()? {
            BribeState::SelectingPieces(bribe) if self.bribe_mode() => Some(bribe),
            _ => None,
        }
    }

    /// Keeps Bribe's open selection with the pieces that it chose once Cash has moved in its
    /// space.
    pub(in crate::game) fn bribe_follows(&mut self, moved: &CashMoved) {
        let Some(mut bribe) = self.bribe_selection().cloned() else {
            return;
        };
        if bribe.space != moved.from.space {
            return;
        }
        bribe.follow(moved, self.space_named(&bribe.space));
        self.set_syndicate_activity(SyndicateActivity::Bribe(if bribe.pieces.is_empty() {
            BribeState::SelectingSpace
        } else {
            BribeState::SelectingPieces(bribe)
        }));
    }

    pub(super) fn bribe_view(&self) -> Option<BribeView> {
        // Kept once the Operation finishes, so the card's result can state it.
        let state = match self.syndicate_activity()? {
            SyndicateActivity::Unused => None,
            SyndicateActivity::Bribe(state) => Some(state),
            _ => return None,
        };
        let (bribe, paid, cash) = match state {
            Some(BribeState::SelectingPieces(bribe)) => (Some(bribe), None, None),
            Some(BribeState::Resolving(paid)) => (Some(&paid.bribe), None, None),
            Some(BribeState::Committed { paid, cash }) => (
                Some(&paid.bribe),
                Some((paid.before, paid.before - COST)),
                Some(cash),
            ),
            _ => (None, None, None),
        };
        let committed = cash.is_some();
        let mode = self.bribe_mode();
        Some(BribeView {
            mode,
            committed,
            space: bribe.map(|bribe| bribe.space.clone()),
            pieces: bribe.map_or(vec![], |bribe| bribe.pieces.clone()),
            cash: cash.cloned().unwrap_or_default(),
            paid,
            unselected: (mode && bribe.is_none()).then(|| {
                "Selected · none yet. In 1 space: up to 2 cubes, up to 2 Guerrillas, or 1 Base of another faction (R 4.5.4).".to_owned()
            }),
            done: bribe
                .zip(cash)
                .map(|(bribe, cash)| self.bribe_done(bribe, cash))
                .unwrap_or_default(),
        })
    }

    /// The committed Bribe's DONE items: its space and what it paid, then each piece's
    /// result and where its Cash went, short enough for one line of the panel.
    fn bribe_done(&self, bribe: &Bribe, cash: &[CashDisposition]) -> Vec<ResultItem> {
        let space = &self.space_named(&bribe.space).name;
        let paid = ResultItem::new(format!("Bribe in {space} · paid {}", resources(COST)));
        let mut done = vec![paid];
        done.extend(bribe.pieces.iter().map(|row| {
            ResultItem::new(format!("Bribe · {}", row.result())).drawn(row.line(space))
        }));
        done.extend(cash.iter().map(CashDisposition::done));
        done
    }

    /// Each piece's result, then the space: "1 Government Troop removed and 1 Government
    /// Police cube removed in Camagüey City".
    fn bribe_sentence(&self, bribe: &Bribe) -> String {
        let results: Vec<String> = bribe.pieces.iter().map(BribedPieces::result).collect();
        format!(
            "{} in {}",
            results::either_and(&results),
            self.space_named(&bribe.space).name
        )
    }

    /// The position after `bribe`, without committing it, and with the Cash of the pieces that it
    /// removes left out: where that goes is not known yet, and it costs no Operation anything.
    fn after_bribe(&self, bribe: &Bribe) -> Result<Game, String> {
        let mut after = self.clone();
        let removal = after.pay_bribe(bribe)?;
        for pick in removal.iter().flat_map(|removal| &removal.picks) {
            let mut spaces = after.spaces.iter_mut();
            let space = spaces.find(|space| space.id == bribe.space);
            let left = space.and_then(|space| space.take(&pick.as_pick()));
            left.ok_or("Unknown Bribe choice (R 4.5.4).")?;
            after.add_available(pick.faction, pick.kind, pick.count);
        }
        after.update_march_after_bribe(bribe);
        Ok(after)
    }

    /// Why `bribe` cannot commit now, or `None` where it can: an unpaid Operation keeps a space
    /// it can pay for after Bribe's cost and effect (local policy, #559).
    fn bribe_commit_refusal(&self, bribe: &Bribe) -> Option<Said> {
        match self.after_bribe(bribe) {
            Ok(after) => self.early_activity_refusal(&after, SpecialActivity::Bribe),
            Err(refusal) => Some(refusal.into()),
        }
    }

    /// Why neither `bribe` nor any Bribe of it and a second piece can commit; `None` where one can.
    fn completed_refusal(&self, bribe: &Bribe) -> Option<Said> {
        let space = self.space_named(&bribe.space);
        let mut refusal = self.bribe_commit_refusal(bribe);
        for second in targets(space) {
            if refusal.is_none() {
                break;
            }
            if selection_refusal(space, Some(bribe), &second).is_none() {
                refusal = self.bribe_commit_refusal(&bribe.with(&second));
            }
        }
        refusal
    }

    /// Why `piece` in `space` cannot join the selection now, with whether clearing it would
    /// change that; `None` where a Bribe that includes it can commit.
    fn piece_refusal(
        &self,
        selected: Option<&Bribe>,
        space: &Space,
        piece: &BribedPieces,
    ) -> Option<(Said, bool)> {
        if let Some((reason, clearing_helps)) = selection_refusal(space, selected, piece) {
            return Some((
                reason.into(),
                clearing_helps && self.piece_refusal(None, space, piece).is_none(),
            ));
        }
        let refusal = self.completed_refusal(&Bribe::adding(selected, &space.id, piece))?;
        Some((refusal, false))
    }

    /// Whether some piece on the map can begin a Bribe that commits.
    fn bribe_is_possible(&self) -> bool {
        self.spaces.iter().any(|space| {
            targets(space)
                .iter()
                .any(|piece| self.piece_refusal(None, space, piece).is_none())
        })
    }

    /// Why Bribe cannot be used now, with whether a Resource transfer would change that.
    fn bribe_refusal(&self) -> Option<(Said, bool)> {
        if self.transfer.is_some() {
            return Some(("Finish the Resource transfer first.".into(), false));
        }
        let early = self.activity_before_payment();
        let needed = COST + if early { self.activity_cost() } else { 0 };
        let balance = self.resources[SYNDICATE.index()];
        let max_balance = self.balance_after_transfers(SYNDICATE);
        if balance < needed {
            let funded = self.syndicate_funded();
            let helps = max_balance >= needed && funded.bribe_refusal().is_none();
            let reason = if early {
                Said::words(format!(
                    "Syndicate has {} and needs {}: {COST} for Bribe (R 4.5.4), then {} for {}'s first space.",
                    resources(balance),
                    resources(needed),
                    self.activity_cost(),
                    self.activity_operation().name(),
                ))
                .then(self.early_activity_policy(SpecialActivity::Bribe))
            } else {
                Said::words(format!(
                    "Bribe costs {}, and Syndicate has {} (R 4.5.4).",
                    resources(COST),
                    resources(balance)
                ))
            };
            return Some((reason, helps));
        }
        if self.bribe_is_possible() {
            return None;
        }
        if early && max_balance > balance {
            let funded = self.syndicate_funded();
            if funded.bribe_is_possible() {
                return Some((
                    self.early_activity_policy(SpecialActivity::Bribe).into(),
                    true,
                ));
            }
        }
        // Some piece is refused for a reason of its own, or none is on the map.
        let reason = self
            .spaces
            .iter()
            .find_map(|space| {
                let piece = *targets(space).first()?;
                self.piece_refusal(None, space, &piece)
            })
            .map_or_else(
                || "No cube, Guerrilla or Base of another faction is on the map (R 4.5.4).".into(),
                |(reason, _)| reason,
            );
        Some((reason, false))
    }

    /// "Use Bribe", while the Operation that carries it is open and has used no Special
    /// Activity.
    pub(super) fn use_bribe_choice(&self) -> Option<Choice> {
        if !self.syndicate_may_use(SpecialActivity::Bribe) {
            return None;
        }
        if let Some(refused) = self.closed_by_launder(USE, "Use Bribe") {
            return Some(refused);
        }
        let refusal = self.bribe_refusal();
        let mut choice = self.offer(
            USE,
            "Use Bribe",
            refusal.is_none(),
            RULE,
            refusal.as_ref().map_or_else(
                || {
                    Said::words(format!(
                        "Open Bribe mode: {} pauses while Syndicate chooses on the map, then resumes. In 1 space, for {COST} Resources, remove up to 2 cubes, remove or flip up to 2 Guerrillas, or remove another faction's Base.",
                        self.activity_operation().name()
                    ))
                    .cites()
                    .then("Leaving Bribe mode does nothing and costs nothing.")
                },
                |(refusal, _)| refusal.clone(),
            ),
        )
        .refused_as(Refusal::Rules);
        if refusal.is_some_and(|(_, transfer_helps)| transfer_helps) {
            choice.needs_transfer();
        }
        Some(choice)
    }

    /// Bribe's row in a Limited Operation, which takes no Special Activity (R 2.3.5).
    pub(super) fn limited_bribe_choice(&self) -> Choice {
        self.offer(
            USE,
            "Use Bribe",
            false,
            "R 2.3.5, 4.1, 4.5.4",
            NO_LIMITED_ACTIVITY,
        )
        .refused_as(Refusal::Rules)
    }

    /// Bribe mode's choices: every piece it could affect on the map, the selection, the
    /// commit and the ways out.
    pub(super) fn bribe_choices(&self) -> Vec<Choice> {
        let selected = self.bribe_selection();
        let mut choices: Vec<Choice> = self
            .spaces
            .iter()
            .flat_map(|space| {
                targets(space)
                    .into_iter()
                    .map(move |piece| self.piece_choice(selected, space, &piece))
            })
            .collect();
        if let Some(bribe) = selected {
            for row in &bribe.pieces {
                choices.push(self.offer(
                    &format!("{DROP}{}:{}", row.effect_slug(), row.slug()),
                    format!("{} ×", row.label()),
                    true,
                    RULE,
                    format!(
                        "Take {} out of Bribe's selection. Nothing changes until the commit.",
                        row.words()
                    ),
                ));
            }
            choices.push(self.bribe_commit_choice(bribe));
            choices.push(self.offer(
                CLEAR,
                "Clear selection",
                true,
                RULE,
                "Choose again in any space. Nothing is paid or changed.",
            ));
        }
        choices.push(self.offer(
            LEAVE,
            "Leave Bribe mode · nothing done",
            true,
            RULE,
            format!(
                "Return to {} with nothing paid or changed. Bribe stays unused.",
                self.activity_operation().name()
            ),
        ));
        choices
    }

    fn piece_choice(
        &self,
        selected: Option<&Bribe>,
        space: &Space,
        piece: &BribedPieces,
    ) -> Choice {
        let refusal = self.piece_refusal(selected, space, piece);
        // What tells it from the others of its group, where some hold Cash.
        let words = if piece.cash > 0 {
            Some(format!("holding {}", cash_words(piece.cash)))
        } else {
            let some_hold = space.free(piece.group()) < space.count(piece.group());
            some_hold.then(|| "no Cash".to_owned())
        };
        let mut choice = self
            .offer(
                &piece.select_action(&space.id),
                BribedPieces { cash: 0, ..*piece }.label(),
                refusal.is_none(),
                RULE,
                refusal.as_ref().map_or_else(
                    || {
                        let effect = match piece.effect {
                            BribeEffect::Remove => "to Available Forces".to_owned(),
                            BribeEffect::Flip => format!("to {}", face_word(piece.after())),
                        };
                        Said::words(format!(
                            "Select {} in {} to {} {effect} (R 4.5.4). Commit Bribe in the panel.",
                            piece.words(),
                            space.name,
                            piece.effect_slug()
                        ))
                    },
                    |(refusal, _)| refusal.clone(),
                ),
            )
            .picking(words.as_deref())
            .at(&space.id, true);
        if refusal.is_some_and(|(_, clearing_helps)| clearing_helps) {
            choice.remedies.push(CLEAR_REMEDY.to_owned());
        }
        choice
    }

    fn bribe_commit_choice(&self, bribe: &Bribe) -> Choice {
        let label = format!(
            "Bribe · Pay {COST} in {}",
            self.space_named(&bribe.space).name
        );
        if let Some(refusal) = self.bribe_commit_refusal(bribe) {
            if self.completed_refusal(bribe).is_none() {
                return self
                    .offer(COMMIT, label, false, RULE, refusal)
                    .after_step(SECOND_REMEDY);
            }
            let blocked = self.offer(COMMIT, label, false, RULE, refusal);
            return if self.bribe_is_possible() {
                blocked.after_step(CLEAR_REMEDY)
            } else {
                blocked
            };
        }
        // Who is asked about the Cash of the pieces that leave, then what the Operation still owes.
        let mut paid = self.clone();
        let removal = paid.pay_bribe(bribe).ok().flatten();
        let asked = removal.and_then(|removal| removal.foretold(paid.space_named(&bribe.space)));
        let owed = self
            .activity_before_payment()
            .then(|| self.activity_owed_note());
        let notes: Vec<String> = asked.into_iter().chain(owed).collect();
        let mut choice = self.offer(
            COMMIT,
            label,
            true,
            RULE,
            format!(
                "At once, for {}: {}. {USED}. {}",
                resources(COST),
                self.bribe_sentence(bribe),
                notes.join(" ")
            )
            .trim_end(),
        );
        choice.rule_notes = notes;
        choice
    }

    /// Pays for `bribe` and flips its Guerrillas, checked whole before anything changes, and gives
    /// the removal of its other pieces, where it has any. A Guerrilla flips with its Cash (R 4.5.2),
    /// before anyone is asked where the Cash of a removed piece goes.
    fn pay_bribe(&mut self, bribe: &Bribe) -> Result<Option<CashRemoval>, String> {
        let index = self
            .spaces
            .iter()
            .position(|space| space.id == bribe.space)
            .ok_or("Unknown Bribe space.")?;
        let mut checked: Option<Bribe> = None;
        for row in &bribe.pieces {
            for _ in 0..row.count {
                let space = &self.spaces[index];
                if let Some((refusal, _)) = selection_refusal(space, checked.as_ref(), row) {
                    return Err(refusal);
                }
                checked = Some(Bribe::adding(checked.as_ref(), &space.id, row));
            }
        }
        if checked.is_none() {
            return Err("Choose a piece for Bribe on the map (R 4.5.4).".into());
        }
        let paid = self.resources[SYNDICATE.index()]
            .checked_sub(COST)
            .ok_or_else(|| format!("Bribe costs {} (R 4.5.4).", resources(COST)))?;
        let mut changed = self.spaces[index].clone();
        let named = |row: &BribedPieces| (row.group(), row.count, row.cash);
        for row in bribe.of(BribeEffect::Flip) {
            for taken in Pick::merged(&changed, [named(row)]) {
                changed.turn(&taken, row.after())?;
            }
        }
        let picks = Pick::merged(&changed, bribe.of(BribeEffect::Remove).map(named));
        let removal = (!picks.is_empty()).then(|| {
            CashRemoval::new(&changed, CashQuestionAction::Bribe, Some(SYNDICATE), &picks)
        });
        self.spaces[index] = changed;
        self.resources[SYNDICATE.index()] = paid;
        Ok(removal)
    }

    /// Finishes the open Bribe once its pieces have left with their Cash settled.
    pub(super) fn finish_bribe(&mut self, cash: Vec<CashDisposition>) -> Result<(), String> {
        let Some(BribeState::Resolving(paid)) = self.bribe().cloned() else {
            return Err("No Bribe is being resolved.".into());
        };
        self.update_march_after_bribe(&paid.bribe);
        self.operations.mark_side_effect();
        let done = BribeState::Committed { paid, cash };
        self.set_syndicate_activity(SyndicateActivity::Bribe(done));
        Ok(())
    }

    pub(super) fn apply_bribe(&mut self, action: &str) -> Result<(), String> {
        if action == USE {
            if self.use_bribe_choice().is_none_or(|c| !c.supported) {
                return Err("Bribe cannot be used now.".into());
            }
            self.set_syndicate_activity(SyndicateActivity::Bribe(BribeState::SelectingSpace));
            return Ok(());
        }
        if !self.bribe_mode() {
            return Err("Bribe mode is not open.".into());
        }
        let selection = self.bribe_selection().cloned();
        let state = match (action, selection) {
            (LEAVE, _) => SyndicateActivity::Unused,
            (CLEAR, Some(_)) => SyndicateActivity::Bribe(BribeState::SelectingSpace),
            (COMMIT, Some(bribe)) => {
                if let Some(refusal) = self.bribe_commit_refusal(&bribe) {
                    return Err(refusal.words_alone());
                }
                let before = self.resources[SYNDICATE.index()];
                let removal = self.pay_bribe(&bribe)?;
                let paid = PaidBribe { bribe, before };
                let resolving = SyndicateActivity::Bribe(BribeState::Resolving(paid));
                self.set_syndicate_activity(resolving);
                return match removal {
                    Some(removal) => self.remove_pieces(removal),
                    None => self.finish_bribe(vec![]),
                };
            }
            (_, Some(mut bribe)) if let Some(row) = action.strip_prefix(DROP) => {
                let before = bribe.pieces.len();
                bribe
                    .pieces
                    .retain(|piece| format!("{}:{}", piece.effect_slug(), piece.slug()) != row);
                if bribe.pieces.len() == before {
                    return Err("That piece is not in Bribe's selection.".into());
                }
                SyndicateActivity::Bribe(if bribe.pieces.is_empty() {
                    BribeState::SelectingSpace
                } else {
                    BribeState::SelectingPieces(bribe)
                })
            }
            (_, selected) => {
                let (effect, rest) = [(REMOVE, BribeEffect::Remove), (FLIP, BribeEffect::Flip)]
                    .into_iter()
                    .find_map(|(prefix, effect)| Some((effect, action.strip_prefix(prefix)?)))
                    .ok_or("Unsupported Bribe decision.")?;
                let (id, slug) = rest
                    .split_once(':')
                    .ok_or("Unknown Bribe choice (R 4.5.4).")?;
                let space = self
                    .spaces
                    .iter()
                    .find(|space| space.id == id)
                    .ok_or("Unknown Bribe space.")?;
                let piece = targets(space)
                    .into_iter()
                    .find(|piece| piece.effect == effect && piece.slug() == slug)
                    .ok_or_else(|| {
                        format!("{} has no such piece for Bribe (R 4.5.4).", space.name)
                    })?;
                if let Some((refusal, _)) = self.piece_refusal(selected.as_ref(), space, &piece) {
                    return Err(refusal.words_alone());
                }
                let mut bribe = Bribe::adding(selected.as_ref(), id, &piece);
                bribe.sort(space);
                SyndicateActivity::Bribe(BribeState::SelectingPieces(bribe))
            }
        };
        self.set_syndicate_activity(state);
        Ok(())
    }

    /// Whether `action` is one of Bribe's decisions.
    pub(super) fn is_bribe_action(action: &str) -> bool {
        matches!(action, USE | LEAVE | COMMIT | CLEAR)
            || [REMOVE, FLIP, DROP]
                .iter()
                .any(|prefix| action.starts_with(prefix))
    }

    /// Why each space is in its map state in Bribe mode (#170).
    pub(super) fn bribe_reason(&self, space: &Space) -> String {
        let targets = targets(space);
        match self.bribe_selection() {
            Some(bribe) if bribe.space == space.id => {
                format!(
                    "Selected · {}",
                    match bribe.total() {
                        1 => "1 piece".to_owned(),
                        n => format!("{n} pieces"),
                    }
                )
            }
            Some(_) => "Bribe is in another space".into(),
            None if targets.is_empty() => "Nothing to Bribe (R 4.5.4)".into(),
            None if targets
                .iter()
                .all(|piece| self.piece_refusal(None, space, piece).is_some()) =>
            {
                "Bribe cannot commit here".into()
            }
            None => "Bribe can act here".into(),
        }
    }

    /// The pieces that the selected Bribe returns at its commit and those that it flips, for the
    /// commit's preview. It returns none yet where `after` asks about their Cash first. A
    /// space's counts alone cannot tell one Guerrilla removed and one flipped from two
    /// removed.
    pub(super) fn bribe_changes(&self, after: &Game) -> (Vec<Returned>, Vec<Flip>) {
        let (mut removed, mut flips): (Vec<Returned>, Vec<Flip>) = (vec![], vec![]);
        for (space, row) in self
            .bribe_selection()
            .into_iter()
            .flat_map(|bribe| bribe.pieces.iter().map(|row| (&bribe.space, row)))
        {
            match row.effect {
                BribeEffect::Remove if after.cash_removal.is_some() => {}
                BribeEffect::Remove => removed.push(Returned {
                    space: space.clone(),
                    faction: row.faction,
                    kind: row.kind,
                    state: row.state,
                    count: row.count,
                }),
                // The Guerrillas of a group that hold different Cash have a row each, and turn
                // as one.
                BribeEffect::Flip => match flips.last_mut() {
                    Some(flip) if (flip.faction, flip.from) == (row.faction, row.state) => {
                        flip.count += row.count;
                    }
                    _ => flips.push(Flip {
                        space: space.clone(),
                        faction: row.faction,
                        kind: row.kind,
                        from: row.state,
                        to: row.after(),
                        count: row.count,
                    }),
                },
            }
        }
        (removed, flips)
    }

    /// The commit's notes: what Bribe did, and whether the Operation still owes a space.
    pub(super) fn bribe_notes(&self, after: &Game) -> Vec<String> {
        let Some(bribe) = self.bribe_selection() else {
            return vec![];
        };
        let mut notes = vec![format!(
            "Syndicate pays {}: {} (R 4.5.4).",
            resources(COST),
            self.bribe_sentence(bribe)
        )];
        if after.activity_owing_space().is_some() {
            notes.push(self.activity_owed_note());
        }
        notes
    }
}

#[cfg(test)]
mod tests;
