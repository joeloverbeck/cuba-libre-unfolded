//! Cash on pieces that another faction's action removes (R 4.5.2).
//!
//! Before such a piece leaves, the owner of its Cash chooses for each marker: under another
//! Guerrilla or cube that stays in the space, of any faction, or let go. The pieces that the same
//! action removes are no destination.
//!
//! What the owner lets go goes where the action says ([`Taking`]). Government places it with a
//! cube there by Seizure, and an insurgent places it with a Guerrilla of its own there: 26July and
//! Directorio by Captured Goods or Commandeer. Syndicate may place it with any Guerrilla or cube
//! there by Contraband. Where the action names nobody, or the taker has no such piece there, it
//! returns to Available.
//!
//! [`Game::remove_pieces`] starts a removal and [`Game::answer_cash_question`] takes the answers.
//! A step with only one outcome is not asked.
use super::{
    holder::{CashPlacement, Piece, cash_holders},
    leaving::{CashDestination, cash_words},
    pick::Pick,
};
use crate::game::*;

const CASH_TRANSFER: &str = "cash:transfer:";
const CASH_REMOVE: &str = "cash:remove";
/// Before the piece with which Government places seized Cash, and an insurgent what it takes.
const SEIZE: &str = "seize:";
const TAKE: &str = "take:";
/// Shared explanation suffix for Assault and Garrison free Assault plans that remove Cash holders.
pub(in crate::game) const SEIZE_CASH_NOTE: &str = " Before removal, its owner chooses where each Cash marker goes or lets Government seize it (R 3.2.4, 4.5.2).";

/// How a faction takes the Cash that an owner lets go, as the rules name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Taking {
    /// Government's Assault: with a cube in the space (R 3.2.4).
    Seizure,
    /// An Attack or Ambush: with a Guerrilla of the attacker in the space (R 3.3.3).
    CapturedGoods,
    /// Infiltrate and Assassinate: with a 26July or Directorio Guerrilla in the space
    /// (R 4.3.1, 4.4.3).
    Commandeer,
    /// Bribe: Syndicate may place it with any Guerrilla or cube in the space (R 4.5.4).
    Contraband,
}

impl Taking {
    pub fn name(self) -> &'static str {
        match self {
            Self::Seizure => "Seizure",
            Self::CapturedGoods => "Captured Goods",
            Self::Commandeer => "Commandeer",
            Self::Contraband => "Contraband",
        }
    }

    /// Who placed the Cash with the piece `to`.
    fn taker(self, to: &CashPlacement) -> Faction {
        match self {
            Self::Contraband => Faction::Syndicate,
            _ => to.faction,
        }
    }
}

/// Some pieces that the action removes, naming which Cash holders are among them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemovedPick {
    pub faction: Faction,
    pub kind: Kind,
    pub state: State,
    pub count: u8,
    /// 1-based holder ordinals within this `(faction, kind, state)` group in the space.
    pub holders: Vec<u8>,
}

impl RemovedPick {
    fn from_pick(pick: &Pick) -> Self {
        let (faction, kind, state) = pick.piece;
        Self {
            faction,
            kind,
            state,
            count: pick.count,
            holders: pick.holders.clone(),
        }
    }

    pub(in crate::game) fn piece(&self) -> Piece {
        (self.faction, self.kind, self.state)
    }

    pub(in crate::game) fn as_pick(&self) -> Pick {
        Pick {
            piece: (self.faction, self.kind, self.state),
            count: self.count,
            holders: self.holders.clone(),
        }
    }
}

/// One marker's choice by its owner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum MarkerChoice {
    /// The owner transferred it to a piece that stays in the space.
    Transfer(CashPlacement),
    /// The owner let it go.
    LetGo,
}

/// Where Cash of a removed piece went, recorded on the action's outcome for DONE, ON COMMIT and
/// Action reports (R 4.5.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashDisposition {
    /// Display name of the space.
    pub space: String,
    /// The faction whose removed piece held the Cash.
    pub owner: Faction,
    pub cash: u8,
    pub destination: CashDestination,
    /// How a faction took it after the owner let it go, or None where the owner transferred it or
    /// it returned to Available.
    #[serde(deserialize_with = "Option::deserialize")]
    pub taking: Option<Taking>,
}

impl CashDisposition {
    /// Single-line description used in DONE and ON COMMIT items.
    pub fn sentence(&self) -> String {
        format!("{}: {}", self.space, self.moved())
    }

    /// How much Cash went where: "Seizure · 1 Cash placed under Government's Police, Government
    /// owns it", "1 Cash goes back to Available".
    fn moved(&self) -> String {
        let (cash, to) = (cash_words(self.cash), self.destination.words());
        match self.taking {
            Some(taking) => format!("{} · {cash} placed {to}", taking.name()),
            None => format!("{cash} goes {to}"),
        }
    }

    /// As a drawn result item (D · Pieces first).
    pub fn done(&self) -> ResultItem {
        let mut line = PieceLine::cash(&self.space, self.cash, &self.destination);
        if let Some(taking) = self.taking {
            line = line.say(taking.name());
        }
        ResultItem::new(self.sentence()).drawn(line)
    }

    /// Sentence for Action reports / newspaper articles.
    pub fn report_sentence(&self) -> String {
        let cash = cash_words(self.cash);
        match (&self.destination, self.taking) {
            (CashDestination::Available, _) => {
                format!(
                    "{cash} of {}'s Cash returned to Available.",
                    self.owner.name()
                )
            }
            (CashDestination::Holder(to), Some(taking)) => {
                let taker = taking.taker(to);
                let owns = match to.faction == taker {
                    true => String::new(),
                    false => format!(", {} owns it", to.faction.name()),
                };
                format!(
                    "{}: {} placed {cash} {}{owns}.",
                    taking.name(),
                    taker.name(),
                    to.under()
                )
            }
            (CashDestination::Holder(to), None) => format!(
                "{} transferred {cash} {}, {} owns it.",
                self.owner.name(),
                to.under(),
                to.faction.name()
            ),
        }
    }
}

/// Which action removes the pieces whose Cash is asked about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CashQuestionAction {
    Assault,
    GarrisonAssault,
    AirStrike,
    Attack,
    Ambush,
    Infiltrate,
    Assassinate,
    Bribe,
    TheTwelve,
}

impl CashQuestionAction {
    const ALL: [Self; 9] = [
        Self::Assault,
        Self::GarrisonAssault,
        Self::AirStrike,
        Self::Attack,
        Self::Ambush,
        Self::Infiltrate,
        Self::Assassinate,
        Self::Bribe,
        Self::TheTwelve,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Assault => "Assault",
            Self::GarrisonAssault => "Garrison's free Assault",
            Self::AirStrike => "Air Strike",
            Self::Attack => "Attack",
            Self::Ambush => "Ambush",
            Self::Infiltrate => "Infiltrate",
            Self::Assassinate => "Assassinate",
            Self::Bribe => "Bribe",
            Self::TheTwelve => "The Twelve",
        }
    }

    pub fn rule(self) -> &'static str {
        match self {
            Self::Assault => "R 3.2.4, 4.5.2",
            Self::GarrisonAssault => "R 3.2.2, 3.2.4, 4.5.2",
            Self::AirStrike => "R 4.2.2, 4.5.2",
            Self::Attack => "R 3.3.3, 4.5.2",
            Self::Ambush => "R 3.3.3, 4.3.2, 4.5.2",
            Self::Infiltrate => "R 4.3.1, 4.5.2",
            Self::Assassinate => "R 4.4.3, 4.5.2",
            Self::Bribe => "R 4.5.2, 4.5.4",
            Self::TheTwelve => "R 4.5.2, 5.1",
        }
    }

    /// How a faction takes the Cash that is let go, or None where the action names nobody.
    pub fn taking(self) -> Option<Taking> {
        match self {
            Self::Assault | Self::GarrisonAssault => Some(Taking::Seizure),
            Self::Attack | Self::Ambush => Some(Taking::CapturedGoods),
            Self::Infiltrate | Self::Assassinate => Some(Taking::Commandeer),
            Self::Bribe => Some(Taking::Contraband),
            Self::AirStrike | Self::TheTwelve => None,
        }
    }

    /// What the ids of the question's answers begin with.
    fn prefix(self) -> &'static str {
        match self {
            Self::Assault => "assault:",
            Self::GarrisonAssault => garrison::ASSAULT_PREFIX,
            Self::AirStrike => "air-strike:",
            Self::Attack | Self::Ambush => attack::PREFIX,
            Self::Infiltrate => "infiltrate:",
            Self::Assassinate => terror::ASSASSINATE_PREFIX,
            Self::Bribe => "bribe:",
            Self::TheTwelve => "the-twelve:",
        }
    }
}

/// Which stage the open Cash question is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CashQuestionPhase {
    /// The owner keeps a marker in the space or lets it go.
    Owner,
    /// Government chooses the cube that receives one let go.
    Seize,
    /// An insurgent chooses the piece that receives one let go.
    Take,
}

/// Public observation view of an open Cash question (R 4.5.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CashQuestionView {
    pub space: String,
    pub action: CashQuestionAction,
    pub phase: CashQuestionPhase,
    /// How a faction takes what the owner lets go, or None where it returns to Available.
    pub taking: Option<Taking>,
    /// 1-based number of the marker being decided, of this owner's or of those let go.
    pub marker: u8,
    /// How many this owner has, or how many were let go.
    pub total: u8,
}

impl CashQuestionView {
    /// What the taker is asked, without its rule: "Choose your Guerrilla in Havana that receives
    /// the Cash".
    pub fn receiver_words(&self, space: &str) -> String {
        match self.taking {
            Some(Taking::Contraband) => format!(
                "Choose a Guerrilla or cube in {space} that receives the Cash, or leave it in Available"
            ),
            _ => format!("Choose your Guerrilla in {space} that receives the Cash"),
        }
    }

    /// What `taker` does next, told of it: "Government chooses a cube in Havana to receive
    /// seized Cash (R 3.2.4, 4.5.2)."
    pub fn taker_note(&self, taker: &str, space: &str) -> String {
        let rule = self.action.rule();
        match self.taking {
            Some(Taking::Seizure) => {
                format!("{taker} chooses a cube in {space} to receive seized Cash ({rule}).")
            }
            _ => format!("{taker} chooses who receives the Cash let go in {space} ({rule})."),
        }
    }

    /// Which marker is decided, where there are several: " (marker 1 of 2)".
    pub fn marker_words(&self) -> String {
        match self.total {
            0 | 1 => String::new(),
            total => format!(" (marker {} of {total})", self.marker),
        }
    }
}

/// Pieces that another faction's action removes, and what becomes of their Cash.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashRemoval {
    pub space: String,
    pub action: CashQuestionAction,
    /// Who takes the Cash that is let go, or None where nobody may.
    #[serde(deserialize_with = "Option::deserialize")]
    pub taker: Option<Faction>,
    pub picks: Vec<RemovedPick>,
    /// A piece that the action places in the space. The taker may place Cash with it, but it is
    /// not there yet when an owner is asked.
    #[serde(deserialize_with = "Option::deserialize")]
    pub arriving: Option<Piece>,
    /// One entry for each Cash marker on `picks`, in canonical order.
    pub owners: Vec<Faction>,
    /// The owners' decisions so far, for the first of `owners`.
    pub decisions: Vec<MarkerChoice>,
    /// Where each marker let go went, so far.
    pub taken: Vec<CashDestination>,
}

/// The pieces in `walked` that `filter` lets receive Cash: one without Cash and one for each
/// amount held, of each group.
fn distinct_destinations(
    walked: &Space,
    filter: impl Fn(&CashPlacement) -> bool,
) -> Vec<(CashPlacement, u8)> {
    let mut out = Vec::new();
    let mut seen: Vec<(Piece, u8)> = Vec::new();
    for to in cash_holders(walked) {
        if !filter(&to) {
            continue;
        }
        let holds = walked.held_by(&to);
        let key = (to.piece(), holds);
        if !seen.contains(&key) {
            seen.push(key);
            out.push((to, holds));
        }
    }
    out
}

/// Concise piece label for Cash-disposal panel rows and commit buttons (fits one line at
/// `COMMIT_SIZE` as well as `LABEL_SIZE`, #849).
pub(in crate::game) fn destination_words(to: &CashPlacement, holds: u8) -> String {
    format!("{} {}", to.faction.name(), own_words(to, holds))
}

/// The same, where its faction is named already: "Underground (1 Cash)".
pub(in crate::game) fn own_words(to: &CashPlacement, holds: u8) -> String {
    let piece = match (to.kind, to.state) {
        (Kind::Troops, _) => "Troop",
        (Kind::Police, _) => "Police",
        (Kind::Guerrilla, State::Active) => "Active",
        (Kind::Guerrilla, _) => "Underground",
        _ => unreachable!("cash_holders only yields Guerrillas or Government cubes"),
    };
    match holds {
        0 => piece.to_owned(),
        holds => format!("{piece} ({holds} Cash)"),
    }
}

/// Whether `action`, without its revision, answers a Cash question.
pub(in crate::game) fn answers_cash_question(action: &str) -> bool {
    CashQuestionAction::ALL.into_iter().any(|asked| {
        action.strip_prefix(asked.prefix()).is_some_and(|rest| {
            rest == CASH_REMOVE
                || [CASH_TRANSFER, SEIZE, TAKE]
                    .iter()
                    .any(|answer| rest.starts_with(answer))
        })
    })
}

impl CashRemoval {
    /// The removal of `picks` from `space` by `action`, whose Cash `taker` takes when it is let
    /// go.
    pub(in crate::game) fn new(
        space: &Space,
        action: CashQuestionAction,
        taker: Option<Faction>,
        picks: &[Pick],
    ) -> Self {
        let held = picks
            .iter()
            .flat_map(|pick| vec![pick.piece.0; usize::from(pick.cash(space))]);
        Self {
            space: space.id.clone(),
            action,
            taker,
            owners: held.collect(),
            picks: picks.iter().map(RemovedPick::from_pick).collect(),
            arriving: None,
            decisions: Vec::new(),
            taken: Vec::new(),
        }
    }

    /// The same, where the action also places `piece` in the space.
    pub(in crate::game) fn with_arriving(mut self, piece: Option<Piece>) -> Self {
        self.arriving = piece;
        self
    }

    /// What a choice says of the Cash that its removal meets: who is asked about it before the
    /// pieces leave, or where it goes when nobody is. None where they hold none.
    pub(in crate::game) fn foretold(&self, space: &Space) -> Option<String> {
        if self.owners.is_empty() {
            return None;
        }
        let mut ahead = self.clone();
        ahead.auto_advance(space);
        let rule = self.action.rule();
        if ahead.is_ready() {
            let went = ahead.dispositions(space);
            let went = went.iter().map(CashDisposition::moved);
            return Some(format!(
                "Nobody is asked about its Cash: {} ({rule}).",
                went.collect::<Vec<_>>().join("; ")
            ));
        }
        let name = &space.name;
        if ahead.asked_owner().is_none() {
            let by = ahead.owner().name();
            return Some(format!(
                "{by} then chooses who receives its Cash in {name} ({rule})."
            ));
        }
        // Syndicate places its own by Contraband, and is not asked as their owner.
        let mut asked = ahead.owners[ahead.decisions.len()..].to_vec();
        asked.retain(|&owner| !ahead.places_its_own(owner));
        let mut owners: Vec<&str> = asked.iter().map(|owner| owner.name()).collect();
        owners.dedup();
        let by = owners.join(" and ");
        let (_, let_go) = ahead.let_go_words(name, &ahead.walked_space(space));
        Some(format!(
            "Before removal, {by} may transfer each Cash to another piece in {name}, or {let_go} ({rule})."
        ))
    }

    fn let_go_count(&self) -> usize {
        self.decisions
            .iter()
            .filter(|choice| matches!(choice, MarkerChoice::LetGo))
            .count()
    }

    /// Whether every marker has its destination.
    fn is_ready(&self) -> bool {
        self.decisions.len() == self.owners.len() && self.taken.len() == self.let_go_count()
    }

    /// The owner whose marker is decided now, or None once each owner has answered.
    fn asked_owner(&self) -> Option<Faction> {
        self.owners.get(self.decisions.len()).copied()
    }

    /// Where the taker may place a marker let go, with the Cash that the piece holds. It returns
    /// to Available where there is no such piece, or where Syndicate leaves it.
    fn taker_destinations(&self, walked: &Space) -> Vec<(CashDestination, u8)> {
        let contraband = self.action.taking() == Some(Taking::Contraband);
        let mut there = walked.clone();
        if let Some(piece) = self.arriving {
            there.put(piece, 1, &[]);
        }
        let takes =
            |to: &CashPlacement| self.taker.is_some_and(|by| contraband || to.faction == by);
        let mut to: Vec<_> = distinct_destinations(&there, takes)
            .into_iter()
            .map(|(to, holds)| (CashDestination::Holder(to), holds))
            .collect();
        if contraband || to.is_empty() {
            to.push((CashDestination::Available, 0));
        }
        to
    }

    /// Whether `owner` is the Syndicate of a Bribe, which may place what it lets go anywhere itself.
    fn places_its_own(&self, owner: Faction) -> bool {
        self.action.taking() == Some(Taking::Contraband) && self.taker == Some(owner)
    }

    /// Whether the owner's answer about the next marker changes nothing: no piece that stays can
    /// hold it, or the only one that can is where the taker would place it, or Syndicate owns what
    /// it may then place anywhere itself.
    fn owner_has_one_outcome(&self, owner: Faction, walked: &Space) -> bool {
        if self.places_its_own(owner) {
            return true;
        }
        match distinct_destinations(walked, |_| true).as_slice() {
            [] => true,
            [(to, _)] => {
                let taker = self.taker_destinations(walked);
                let [(CashDestination::Holder(by), _)] = taker.as_slice() else {
                    return false;
                };
                let last = self.decisions.len() + 1 == self.owners.len();
                let one = self.arriving.is_none() && walked.count(to.piece()) == 1;
                to == by && (last || one)
            }
            _ => false,
        }
    }

    /// Takes each step that has only one outcome.
    fn auto_advance(&mut self, space: &Space) {
        while !self.is_ready() {
            let walked = self.walked_space(space);
            if let Some(owner) = self.asked_owner() {
                if !self.owner_has_one_outcome(owner, &walked) {
                    return;
                }
                self.decisions.push(MarkerChoice::LetGo);
            } else {
                let mut to = self.taker_destinations(&walked);
                if to.len() > 1 {
                    return;
                }
                let (only, _) = to.pop().expect("Available at least");
                self.taken.push(only);
            }
        }
    }

    /// The space without the pieces that leave.
    fn without_the_removed(&self, space: &Space) -> Space {
        let mut after = space.clone();
        for pick in &self.picks {
            after
                .take(&pick.as_pick())
                .expect("the removed pieces are in the space");
        }
        after
    }

    /// The space without the pieces that leave, and with the Cash that has been placed so far.
    pub(in crate::game) fn walked_space(&self, space: &Space) -> Space {
        let mut after = self.without_the_removed(space);
        for to in self.placed() {
            after.give_cash(to, 1);
        }
        after
    }

    /// The pieces with which owners and then the taker have placed a marker, in that order.
    fn placed(&self) -> impl Iterator<Item = &CashPlacement> {
        let transferred = self.decisions.iter().filter_map(|decision| match decision {
            MarkerChoice::Transfer(to) => Some(to),
            MarkerChoice::LetGo => None,
        });
        let taken = self.taken.iter().filter_map(|to| match to {
            CashDestination::Holder(to) => Some(to),
            CashDestination::Available => None,
        });
        transferred.chain(taken)
    }

    /// Who decides now.
    pub(in crate::game) fn owner(&self) -> Faction {
        self.asked_owner()
            .or(self.taker)
            .expect("an open question has a faction to answer it")
    }

    /// Public view of the current question.
    pub(in crate::game) fn view(&self) -> CashQuestionView {
        let (phase, marker, total) = match self.asked_owner() {
            Some(owner) => {
                let of = |owners: &[Faction]| owners.iter().filter(|&&f| f == owner).count();
                let before = of(&self.owners[..self.decisions.len()]);
                (CashQuestionPhase::Owner, before + 1, of(&self.owners))
            }
            None => {
                let phase = match self.action.taking() {
                    Some(Taking::Seizure) => CashQuestionPhase::Seize,
                    _ => CashQuestionPhase::Take,
                };
                (phase, self.taken.len() + 1, self.let_go_count())
            }
        };
        CashQuestionView {
            space: self.space.clone(),
            action: self.action,
            phase,
            taking: self.action.taking(),
            marker: marker as u8,
            total: total as u8,
        }
    }

    /// The choices of the current question.
    pub(in crate::game) fn choices(&self, game: &Game) -> Vec<Choice> {
        let space = game.space_named(&self.space);
        let walked = self.walked_space(space);
        let name = &space.name;
        let (prefix, rule) = (self.action.prefix(), self.action.rule());
        let marker = self.view().marker_words();
        let offer = |answer: String, label: String, said: String| {
            let id = format!("{prefix}{answer}");
            game.offer(
                &id,
                label,
                true,
                rule,
                format!("{name}{marker}: {said} ({rule})."),
            )
        };
        let Some(owner) = self.asked_owner() else {
            let taking = self.action.taking();
            let to = self.taker_destinations(&walked).into_iter();
            return to
                .map(|(to, holds)| self.taking_choice(taking, to, holds, offer))
                .collect();
        };
        let mut choices: Vec<Choice> = distinct_destinations(&walked, |_| true)
            .into_iter()
            .map(|(to, holds)| {
                let owns = match to.faction == owner {
                    true => format!("{} still owns it", owner.name()),
                    false => format!("{} owns it", to.faction.name()),
                };
                offer(
                    format!("{CASH_TRANSFER}{}", to.slug()),
                    format!("Transfer Cash to {}", destination_words(&to, holds)),
                    format!(
                        "transfer 1 Cash {}{}, {owns}, before {} removes the piece",
                        to.under(),
                        to.face_parenthetical(),
                        self.action.name()
                    ),
                )
            })
            .collect();
        let (label, said) = self.let_go_words(name, &walked);
        choices.push(offer(CASH_REMOVE.to_owned(), label, said));
        choices
    }

    /// The owner's choice to let a marker go: its label, and what becomes of the marker.
    fn let_go_words(&self, name: &str, walked: &Space) -> (String, String) {
        let taker = self.taker.filter(|_| {
            let to = self.taker_destinations(walked);
            to.iter().any(|(to, _)| *to != CashDestination::Available)
        });
        let Some((taker, taking)) = taker.zip(self.action.taking()) else {
            return (
                "Remove Cash to Available".into(),
                "let 1 Cash go; it returns to Cash Available".into(),
            );
        };
        let by = taker.name();
        match taking {
            Taking::Seizure => (
                "Let Cash go · Government seizes it".into(),
                format!(
                    "let 1 Cash go; Government places it with a Government cube in {name} by Seizure"
                ),
            ),
            Taking::Contraband => (
                format!("Let Cash go · {by} may place it"),
                format!(
                    "let 1 Cash go; {by} may place it with any Guerrilla or cube in {name} by Contraband"
                ),
            ),
            Taking::CapturedGoods | Taking::Commandeer => (
                format!("Let Cash go · {by} takes it"),
                format!(
                    "let 1 Cash go; {by} places it with a {by} Guerrilla in {name} by {}",
                    taking.name()
                ),
            ),
        }
    }

    /// The taker's choice to place a marker at `to`.
    fn taking_choice(
        &self,
        taking: Option<Taking>,
        to: CashDestination,
        holds: u8,
        offer: impl Fn(String, String, String) -> Choice,
    ) -> Choice {
        let answer = match taking {
            Some(Taking::Seizure) => format!("{SEIZE}{}", to.slug()),
            _ => format!("{TAKE}{}", to.slug()),
        };
        let CashDestination::Holder(piece) = to else {
            let label = "Leave Cash in Available".to_owned();
            return offer(answer, label, "leave 1 Cash in Cash Available".into());
        };
        let words = destination_words(&piece, holds);
        let (under, owner) = (piece.under(), piece.faction.name());
        let (label, said) = match taking {
            Some(Taking::Seizure) => (
                format!("Seize Cash with {words}"),
                format!("place 1 seized Cash {under}; Government owns it"),
            ),
            Some(Taking::Contraband) => (
                format!("Place Cash with {words}"),
                format!(
                    "place 1 Cash {under}{} by Contraband; {owner} owns it",
                    piece.face_parenthetical()
                ),
            ),
            _ => (
                format!("Take Cash with {words}"),
                format!(
                    "place 1 Cash {under}{} by {}; {owner} owns it",
                    piece.face_parenthetical(),
                    taking.map_or("", Taking::name)
                ),
            ),
        };
        offer(answer, label, said)
    }

    /// Records one answer, and each step after it that has only one outcome.
    fn answer(&mut self, space: &Space, action: &str) -> Result<(), String> {
        let rest = action
            .strip_prefix(self.action.prefix())
            .ok_or("Unknown Cash choice.")?;
        let walked = self.walked_space(space);
        if self.asked_owner().is_some() {
            if rest == CASH_REMOVE {
                self.decisions.push(MarkerChoice::LetGo);
            } else {
                let slug = rest
                    .strip_prefix(CASH_TRANSFER)
                    .ok_or("Choose where the Cash goes, or let it go (R 4.5.2).")?;
                let target = CashPlacement::from_slug(&self.space, slug);
                let to = distinct_destinations(&walked, |to| Some(to) == target.as_ref()).pop();
                let (to, _) = to.ok_or(
                    "That piece is not a surviving Guerrilla or cube offered to receive the Cash (R 4.5.2).",
                )?;
                self.decisions.push(MarkerChoice::Transfer(to));
            }
        } else {
            let slug = rest.strip_prefix(SEIZE).or(rest.strip_prefix(TAKE));
            let target = slug.and_then(|slug| CashDestination::parse(&self.space, slug));
            let to = self.taker_destinations(&walked).into_iter();
            let to = to.map(|(to, _)| to).find(|to| Some(to) == target.as_ref());
            self.taken
                .push(to.ok_or("That piece is not offered to receive the Cash (R 4.5.2).")?);
        }
        self.auto_advance(space);
        Ok(())
    }

    /// Where each marker went, in the order decided: the owners' transfers, then what was let go.
    /// What one owner's markers do alike one after another, to one piece or to Available, is one
    /// item.
    fn dispositions(&self, space: &Space) -> Vec<CashDisposition> {
        let mut went = Vec::new();
        let mut let_go = Vec::new();
        for (&owner, decision) in self.owners.iter().zip(&self.decisions) {
            match decision {
                MarkerChoice::Transfer(to) => {
                    went.push((owner, CashDestination::Holder(to.clone()), None));
                }
                MarkerChoice::LetGo => let_go.push(owner),
            }
        }
        for (owner, to) in let_go.into_iter().zip(&self.taken) {
            let taking = match to {
                CashDestination::Available => None,
                CashDestination::Holder(_) => self.action.taking(),
            };
            went.push((owner, to.clone(), taking));
        }
        let mut after = self.without_the_removed(space);
        let mut outcomes: Vec<CashDisposition> = Vec::new();
        let mut last = None;
        for (owner, destination, taking) in went {
            // The piece that gets the marker, which is its group's last holder from then on if it
            // held none.
            let receiver = match &destination {
                CashDestination::Available => None,
                CashDestination::Holder(to) => {
                    let piece = (to.faction, to.kind, to.state);
                    after.give_cash(to, 1);
                    let newest = after.holders_of(piece).len() as u8;
                    Some((piece, to.holder.unwrap_or(newest)))
                }
            };
            let this = (owner, receiver, taking);
            match outcomes.last_mut().filter(|_| last == Some(this)) {
                Some(outcome) => outcome.cash += 1,
                None => outcomes.push(CashDisposition {
                    space: space.name.clone(),
                    owner,
                    cash: 1,
                    destination,
                    taking,
                }),
            }
            last = Some(this);
        }
        outcomes
    }
}

impl Game {
    /// Returns the pieces of `removal` to Available, and its action goes on. Where somebody is asked
    /// about their Cash, both wait for the last answer ([`Self::answer_cash_question`]).
    pub(in crate::game) fn remove_pieces(
        &mut self,
        mut removal: CashRemoval,
    ) -> Result<(), String> {
        removal.auto_advance(self.space_named(&removal.space));
        if removal.is_ready() {
            return self.finish_removal(&removal);
        }
        self.cash_removal = Some(removal);
        Ok(())
    }

    /// Takes the pieces out of the space, returns them to Available and moves their Cash. What
    /// `removal` says is arriving is the action's to place.
    fn take_removed(&mut self, removal: &CashRemoval) -> Result<Vec<CashDisposition>, String> {
        let space = self.spaces.iter_mut().find(|s| s.id == removal.space);
        let space = space.ok_or("Unknown space.")?;
        let dispositions = removal.dispositions(space);
        *space = removal.walked_space(space);
        for pick in &removal.picks {
            let state = match pick.kind {
                Kind::Guerrilla => State::Underground,
                _ => State::Ordinary,
            };
            let count = i16::from(pick.count);
            rally::adjust(&mut self.available, pick.faction, pick.kind, state, count)?;
        }
        self.march_received(&removal.space, &dispositions);
        Ok(dispositions)
    }

    /// Takes one answer to the open Cash question. After the last, the pieces leave and the action
    /// that removes them goes on.
    pub(in crate::game) fn answer_cash_question(&mut self, action: &str) -> Result<(), String> {
        let removal = self.cash_removal.clone();
        let mut removal = removal.ok_or("No Cash question is open.")?;
        removal.answer(self.space_named(&removal.space), action)?;
        if !removal.is_ready() {
            self.cash_removal = Some(removal);
            return Ok(());
        }
        self.cash_removal = None;
        self.finish_removal(&removal)
    }

    /// Removes the pieces, every marker decided, and goes on with the action that removes them.
    fn finish_removal(&mut self, removal: &CashRemoval) -> Result<(), String> {
        let cash = self.take_removed(removal)?;
        match removal.action {
            CashQuestionAction::Assault => self.finish_pending_assault(cash),
            CashQuestionAction::GarrisonAssault => self.finish_pending_garrison_assault(cash),
            CashQuestionAction::AirStrike => {
                self.finish_air_strike_on_guerrilla(removal, cash);
                Ok(())
            }
            CashQuestionAction::Attack | CashQuestionAction::Ambush => {
                self.finish_attack_removal(removal, cash)
            }
            CashQuestionAction::Infiltrate => self.finish_infiltrate(removal, cash),
            CashQuestionAction::Assassinate => {
                self.finish_assassinate(removal, cash);
                Ok(())
            }
            CashQuestionAction::Bribe => self.finish_bribe(cash),
            CashQuestionAction::TheTwelve => {
                self.finish_twelve_removal(removal, cash);
                self.record_event_if_complete();
                Ok(())
            }
        }
    }
}

/// What the open question asks, in the words of each reader.
impl Game {
    /// Where the play stands while the question of `removal` is open.
    pub(in crate::game) fn cash_question_status(&self, removal: &CashRemoval) -> String {
        let space = &self.space_named(&removal.space).name;
        let (owner, action) = (removal.owner().name(), removal.action.name());
        match removal.view().phase {
            CashQuestionPhase::Owner => {
                format!("{owner} chooses where Cash in {space} goes before {action}")
            }
            CashQuestionPhase::Seize => {
                format!("Government chooses a cube for Seizure in {space} during {action}")
            }
            CashQuestionPhase::Take => {
                format!("{owner} chooses who receives the Cash let go in {space} during {action}")
            }
        }
    }

    /// The rule note of a commit that opens the question of `removal`, or goes on to its next
    /// marker.
    pub(in crate::game) fn cash_question_note(&self, removal: &CashRemoval) -> String {
        let space = &self.space_named(&removal.space).name;
        let (owner, rule) = (removal.owner().name(), removal.action.rule());
        let question = removal.view();
        match question.phase {
            CashQuestionPhase::Owner => format!(
                "Before removal, {owner} chooses where Cash in {space} goes or lets it go ({rule})."
            ),
            CashQuestionPhase::Seize | CashQuestionPhase::Take => question.taker_note(owner, space),
        }
    }
}
