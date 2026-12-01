//! Results as items (spec #353): the rules authority states what an action has done,
//! or what a commit will do, one effect per item, in its own words. The interface
//! lists the items under DONE or ON COMMIT; it never splits a sentence into items.
use serde::Serialize;

/// One effect of an action, worded by the rules authority: for example
/// "Santiago de Cuba · paid 5 Resources · placed 1 closed Casino".
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ResultItem {
    pub text: String,
}

impl ResultItem {
    pub(crate) fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}
