//! Lifecycle shared by Inspection Requests, Pre-orders and inquiries.
//!
//! `pending → accepted | rejected | cancelled`, `accepted → completed | cancelled`.
//! The Listing side accepts, rejects and completes; the sender cancels.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestStatus {
    Pending,
    Accepted,
    Rejected,
    Completed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestAction {
    Accept,
    Reject,
    Complete,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The user who sent the request.
    Sender,
    /// A manager of the Listing.
    Listing,
}

impl RequestStatus {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "pending" => Self::Pending,
            "accepted" => Self::Accepted,
            "rejected" => Self::Rejected,
            "completed" => Self::Completed,
            "cancelled" => Self::Cancelled,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }

    /// Phone numbers are exchanged once the Listing side accepts.
    pub fn reveals_contact(self) -> bool {
        matches!(self, Self::Accepted | Self::Completed)
    }

    pub fn apply(self, action: RequestAction, by: Side) -> Option<Self> {
        use RequestAction::*;
        use RequestStatus::*;
        match (self, action, by) {
            (Pending, Accept, Side::Listing) => Some(Accepted),
            (Pending, Reject, Side::Listing) => Some(Rejected),
            (Accepted, Complete, Side::Listing) => Some(Completed),
            (Pending | Accepted, Cancel, Side::Sender) => Some(Cancelled),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{RequestAction::*, RequestStatus::*, Side::*};

    #[test]
    fn transitions() {
        assert_eq!(Pending.apply(Accept, Listing), Some(Accepted));
        assert_eq!(Pending.apply(Reject, Listing), Some(Rejected));
        assert_eq!(Accepted.apply(Complete, Listing), Some(Completed));
        assert_eq!(Pending.apply(Cancel, Sender), Some(Cancelled));
        assert_eq!(Accepted.apply(Cancel, Sender), Some(Cancelled));
        // Wrong side or wrong state.
        assert_eq!(Pending.apply(Accept, Sender), None);
        assert_eq!(Pending.apply(Cancel, Listing), None);
        assert_eq!(Pending.apply(Complete, Listing), None);
        assert_eq!(Rejected.apply(Accept, Listing), None);
        assert_eq!(Completed.apply(Cancel, Sender), None);
    }

    #[test]
    fn contact_revealed_only_after_acceptance() {
        assert!(!Pending.reveals_contact());
        assert!(Accepted.reveals_contact());
        assert!(Completed.reveals_contact());
        assert!(!Rejected.reveals_contact());
    }
}
