//! Mandate lifecycle: `requested → active | declined`, `active → ended`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MandateStatus {
    Requested,
    Active,
    Declined,
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MandateAction {
    Accept,
    Decline,
    End,
}

impl MandateStatus {
    /// The status after `action`, or `None` if the transition is not allowed.
    pub fn apply(self, action: MandateAction) -> Option<MandateStatus> {
        use MandateAction::*;
        use MandateStatus::*;
        match (self, action) {
            (Requested, Accept) => Some(Active),
            (Requested, Decline) => Some(Declined),
            // A Farmer may withdraw a pending request.
            (Requested, End) => Some(Ended),
            (Active, End) => Some(Ended),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{MandateAction::*, MandateStatus::*};

    #[test]
    fn transitions() {
        assert_eq!(Requested.apply(Accept), Some(Active));
        assert_eq!(Requested.apply(Decline), Some(Declined));
        assert_eq!(Requested.apply(End), Some(Ended));
        assert_eq!(Active.apply(End), Some(Ended));
        assert_eq!(Active.apply(Accept), None);
        assert_eq!(Declined.apply(Accept), None);
        assert_eq!(Ended.apply(End), None);
    }
}
