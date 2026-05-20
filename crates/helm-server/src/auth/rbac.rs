#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Viewer,
    Operator,
    Admin,
    Owner,
}

impl Role {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "viewer" => Self::Viewer,
            "operator" => Self::Operator,
            "admin" => Self::Admin,
            "owner" => Self::Owner,
            _ => return None,
        })
    }

    pub fn can_issue_commands(self) -> bool {
        matches!(self, Self::Operator | Self::Admin | Self::Owner)
    }

    #[allow(dead_code)] // wired up when user-management endpoints land
    pub fn can_manage_users(self) -> bool {
        matches!(self, Self::Admin | Self::Owner)
    }

    #[allow(dead_code)] // wired up when device decommission endpoint lands
    pub fn can_decommission_device(self) -> bool {
        matches!(self, Self::Admin | Self::Owner)
    }
}
