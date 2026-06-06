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

    pub fn can_manage_config(self) -> bool {
        matches!(self, Self::Admin | Self::Owner)
    }

    #[allow(dead_code)] // wired up when device decommission endpoint lands
    pub fn can_decommission_device(self) -> bool {
        matches!(self, Self::Admin | Self::Owner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_canonical_names() {
        assert_eq!(Role::parse("viewer"), Some(Role::Viewer));
        assert_eq!(Role::parse("operator"), Some(Role::Operator));
        assert_eq!(Role::parse("admin"), Some(Role::Admin));
        assert_eq!(Role::parse("owner"), Some(Role::Owner));
    }

    #[test]
    fn rejects_unknown_role() {
        assert_eq!(Role::parse("root"), None);
        assert_eq!(Role::parse(""), None);
        assert_eq!(
            Role::parse("Admin"),
            None,
            "must be case sensitive — DB enum is lowercase"
        );
    }

    #[test]
    fn viewer_cannot_issue_commands_or_manage() {
        let r = Role::Viewer;
        assert!(!r.can_issue_commands());
        assert!(!r.can_manage_users());
        assert!(!r.can_decommission_device());
    }

    #[test]
    fn operator_can_issue_commands_only() {
        let r = Role::Operator;
        assert!(r.can_issue_commands());
        assert!(!r.can_manage_users());
        assert!(!r.can_decommission_device());
    }

    #[test]
    fn admin_and_owner_can_do_everything() {
        for r in [Role::Admin, Role::Owner] {
            assert!(r.can_issue_commands(), "{r:?}");
            assert!(r.can_manage_users(), "{r:?}");
            assert!(r.can_decommission_device(), "{r:?}");
        }
    }
}
