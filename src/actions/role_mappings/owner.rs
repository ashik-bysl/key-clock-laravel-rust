/// Who holds the mappings: a user or a group, by id.
pub enum Owner {
    User(String),
    Group(String),
}

/// Which roles a route is about: the realm's roles, or the roles of one client (by uuid).
pub enum Level {
    Realm,
    Client(String),
}

impl Owner {
    pub fn table(&self) -> &'static str {
        match self {
            Owner::User(_) => "user_role_mapping",
            Owner::Group(_) => "group_role_mapping",
        }
    }

    pub fn column(&self) -> &'static str {
        match self {
            Owner::User(_) => "user_id",
            Owner::Group(_) => "group_id",
        }
    }

    pub fn id(&self) -> &str {
        match self {
            Owner::User(id) | Owner::Group(id) => id,
        }
    }
}
