//! Authorization rules. Callers load the facts (ownership, mandates) and ask `can`.

use uuid::Uuid;

use crate::Role;

#[derive(Clone, Debug)]
pub struct Actor {
    pub user_id: Uuid,
    pub role: Option<Role>,
    pub admin_level: u8,
    pub blocked: bool,
}

impl Actor {
    pub fn is_admin(&self) -> bool {
        self.admin_level >= 1
    }
}

/// What is known about a Farmer profile when deciding access to it.
#[derive(Clone, Debug)]
pub struct FarmerFacts {
    /// The Farmer's own login, if any.
    pub user_id: Option<Uuid>,
    pub created_by_agent_id: Option<Uuid>,
    /// Agent holding the active Mandate, if any.
    pub active_agent_id: Option<Uuid>,
}

impl FarmerFacts {
    /// The Farmer themself, or an Agent allowed to act for them.
    fn manages(&self, actor: &Actor) -> bool {
        if self.user_id == Some(actor.user_id) {
            return true;
        }
        if actor.role != Some(Role::Agent) {
            return false;
        }
        self.active_agent_id == Some(actor.user_id)
            // Profiles an Agent created for a Farmer without a login stay theirs.
            || (self.user_id.is_none() && self.created_by_agent_id == Some(actor.user_id))
    }
}

#[derive(Clone, Debug)]
pub struct ListingFacts {
    pub owner_user_id: Uuid,
    pub farmer: Option<FarmerFacts>,
}

impl ListingFacts {
    /// A Farmer's Listing follows the Farmer's access (so an Agent loses it
    /// when the Mandate ends); any other Listing belongs to its owner.
    fn manages(&self, actor: &Actor) -> bool {
        match &self.farmer {
            Some(f) => f.manages(actor),
            None => self.owner_user_id == actor.user_id,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Action<'a> {
    /// Create a Farmer profile on behalf of someone without a login.
    CreateFarmerProfile,
    EditFarmerProfile(&'a FarmerFacts),
    /// Post a Listing; `for_farmer` when posting a Crop Offer for a Farmer.
    CreateListing {
        for_farmer: Option<&'a FarmerFacts>,
    },
    EditListing(&'a ListingFacts),
    /// Accept, reject or complete a request made on a Listing.
    DecideRequest(&'a ListingFacts),
    /// Send a Pre-order, Inspection Request or inquiry on someone else's Listing.
    SendRequest(&'a ListingFacts),
    RequestMandate(&'a FarmerFacts),
    ModerateListings,
    ManageUsers,
    ManageAdmins,
}

pub fn can(actor: &Actor, action: &Action) -> bool {
    use Action::*;
    if actor.blocked {
        return false;
    }
    match action {
        ModerateListings | ManageUsers => actor.is_admin(),
        ManageAdmins => actor.admin_level >= 2,
        _ if actor.role.is_none() => false, // onboarding not finished
        CreateFarmerProfile => actor.role == Some(Role::Agent),
        EditFarmerProfile(f) => f.manages(actor),
        CreateListing { for_farmer: None } => true,
        CreateListing {
            for_farmer: Some(f),
        } => f.manages(actor),
        EditListing(l) | DecideRequest(l) => l.manages(actor),
        SendRequest(l) => !l.manages(actor),
        RequestMandate(f) => f.user_id == Some(actor.user_id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }
    fn actor(n: u128, role: Option<Role>) -> Actor {
        Actor {
            user_id: id(n),
            role,
            admin_level: 0,
            blocked: false,
        }
    }

    const FARMER: u128 = 1;
    const AGENT: u128 = 2;
    const OTHER_AGENT: u128 = 3;
    const BUYER: u128 = 4;
    const ADMIN: u128 = 5;

    fn farmer_with_login(agent: Option<u128>) -> FarmerFacts {
        FarmerFacts {
            user_id: Some(id(FARMER)),
            created_by_agent_id: None,
            active_agent_id: agent.map(id),
        }
    }
    fn farmer_without_login(created_by: u128, active: Option<u128>) -> FarmerFacts {
        FarmerFacts {
            user_id: None,
            created_by_agent_id: Some(id(created_by)),
            active_agent_id: active.map(id),
        }
    }
    fn crop(farmer: FarmerFacts, owner: u128) -> ListingFacts {
        ListingFacts {
            owner_user_id: id(owner),
            farmer: Some(farmer),
        }
    }
    fn plain(owner: u128) -> ListingFacts {
        ListingFacts {
            owner_user_id: id(owner),
            farmer: None,
        }
    }

    #[test]
    fn policy_table() {
        let farmer = actor(FARMER, Some(Role::Farmer));
        let agent = actor(AGENT, Some(Role::Agent));
        let other_agent = actor(OTHER_AGENT, Some(Role::Agent));
        let buyer = actor(BUYER, Some(Role::Buyer));
        let admin = Actor {
            admin_level: 1,
            ..actor(ADMIN, Some(Role::Buyer))
        };
        let super_admin = Actor {
            admin_level: 2,
            ..actor(ADMIN, None)
        };
        let blocked_farmer = Actor {
            blocked: true,
            ..farmer.clone()
        };
        let onboarding = actor(9, None);

        let f_self = farmer_with_login(None);
        let f_mandated = farmer_with_login(Some(AGENT));
        let f_created = farmer_without_login(AGENT, None);
        let f_created_mandate_moved = farmer_without_login(AGENT, Some(OTHER_AGENT));
        let f_claimed = FarmerFacts {
            user_id: Some(id(FARMER)),
            created_by_agent_id: Some(id(AGENT)),
            active_agent_id: None,
        };

        let crop_by_agent = crop(f_mandated.clone(), AGENT);
        let crop_after_mandate_ended = crop(f_self.clone(), AGENT);
        let land_by_buyer = plain(BUYER);

        use Action::*;
        let cases: Vec<(&str, &Actor, Action, bool)> = vec![
            (
                "farmer edits own profile",
                &farmer,
                EditFarmerProfile(&f_self),
                true,
            ),
            (
                "agent edits unrelated farmer",
                &agent,
                EditFarmerProfile(&f_self),
                false,
            ),
            (
                "mandated agent edits farmer",
                &agent,
                EditFarmerProfile(&f_mandated),
                true,
            ),
            (
                "other agent edits mandated farmer",
                &other_agent,
                EditFarmerProfile(&f_mandated),
                false,
            ),
            (
                "creator agent edits loginless farmer",
                &agent,
                EditFarmerProfile(&f_created),
                true,
            ),
            (
                "other agent edits loginless farmer",
                &other_agent,
                EditFarmerProfile(&f_created),
                false,
            ),
            (
                "new mandate agent edits loginless farmer",
                &other_agent,
                EditFarmerProfile(&f_created_mandate_moved),
                true,
            ),
            (
                "creator loses access once farmer claims profile",
                &agent,
                EditFarmerProfile(&f_claimed),
                false,
            ),
            (
                "buyer edits farmer",
                &buyer,
                EditFarmerProfile(&f_self),
                false,
            ),
            (
                "agent creates farmer profile",
                &agent,
                CreateFarmerProfile,
                true,
            ),
            (
                "farmer creates farmer profile",
                &farmer,
                CreateFarmerProfile,
                false,
            ),
            (
                "buyer creates farmer profile",
                &buyer,
                CreateFarmerProfile,
                false,
            ),
            (
                "farmer posts own crop",
                &farmer,
                CreateListing {
                    for_farmer: Some(&f_self),
                },
                true,
            ),
            (
                "mandated agent posts crop",
                &agent,
                CreateListing {
                    for_farmer: Some(&f_mandated),
                },
                true,
            ),
            (
                "unmandated agent posts crop",
                &other_agent,
                CreateListing {
                    for_farmer: Some(&f_mandated),
                },
                false,
            ),
            (
                "buyer posts wanted listing",
                &buyer,
                CreateListing { for_farmer: None },
                true,
            ),
            (
                "user still onboarding cannot post",
                &onboarding,
                CreateListing { for_farmer: None },
                false,
            ),
            (
                "blocked farmer cannot post",
                &blocked_farmer,
                CreateListing {
                    for_farmer: Some(&f_self),
                },
                false,
            ),
            (
                "agent edits crop it posted under mandate",
                &agent,
                EditListing(&crop_by_agent),
                true,
            ),
            (
                "farmer edits crop agent posted for them",
                &farmer,
                EditListing(&crop_by_agent),
                true,
            ),
            (
                "other agent edits crop",
                &other_agent,
                EditListing(&crop_by_agent),
                false,
            ),
            (
                "agent loses edit when mandate ends",
                &agent,
                EditListing(&crop_after_mandate_ended),
                false,
            ),
            (
                "farmer edits crop after mandate ends",
                &farmer,
                EditListing(&crop_after_mandate_ended),
                true,
            ),
            (
                "buyer edits own land listing",
                &buyer,
                EditListing(&land_by_buyer),
                true,
            ),
            (
                "farmer edits buyer's listing",
                &farmer,
                EditListing(&land_by_buyer),
                false,
            ),
            (
                "farmer decides pre-order on own crop",
                &farmer,
                DecideRequest(&crop_by_agent),
                true,
            ),
            (
                "mandated agent decides pre-order",
                &agent,
                DecideRequest(&crop_by_agent),
                true,
            ),
            (
                "buyer decides pre-order on others' crop",
                &buyer,
                DecideRequest(&crop_by_agent),
                false,
            ),
            (
                "buyer sends pre-order",
                &buyer,
                SendRequest(&crop_by_agent),
                true,
            ),
            (
                "farmer cannot request own crop",
                &farmer,
                SendRequest(&crop_by_agent),
                false,
            ),
            (
                "agent cannot request crop it manages",
                &agent,
                SendRequest(&crop_by_agent),
                false,
            ),
            (
                "farmer inquires on buyer's wanted listing",
                &farmer,
                SendRequest(&land_by_buyer),
                true,
            ),
            (
                "blocked user cannot send requests",
                &blocked_farmer,
                SendRequest(&land_by_buyer),
                false,
            ),
            (
                "farmer requests own mandate",
                &farmer,
                RequestMandate(&f_self),
                true,
            ),
            (
                "agent requests mandate for farmer",
                &agent,
                RequestMandate(&f_self),
                false,
            ),
            ("admin moderates", &admin, ModerateListings, true),
            ("farmer moderates", &farmer, ModerateListings, false),
            ("admin manages users", &admin, ManageUsers, true),
            ("admin cannot manage admins", &admin, ManageAdmins, false),
            (
                "super admin manages admins",
                &super_admin,
                ManageAdmins,
                true,
            ),
            (
                "super admin without role still moderates",
                &super_admin,
                ModerateListings,
                true,
            ),
        ];
        let mut failures = vec![];
        for (name, actor, action, expected) in &cases {
            if can(actor, action) != *expected {
                failures.push(*name);
            }
        }
        assert!(failures.is_empty(), "policy cases failed: {failures:#?}");
        assert!(cases.len() >= 30);
    }
}
