use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// The role a user picks at onboarding. Admin is a flag, not a role.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Farmer,
    Agent,
    Buyer,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Farmer => "farmer",
            Role::Agent => "agent",
            Role::Buyer => "buyer",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "farmer" => Some(Role::Farmer),
            "agent" => Some(Role::Agent),
            "buyer" => Some(Role::Buyer),
            _ => None,
        }
    }
}
