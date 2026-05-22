//! Compile-time allow-list of permitted commands. A compromised server
//! cannot extend this set without redeploying the agent binary.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Reboot,
    Shutdown,
    RestartService,
    ClearTmp,
    UpdateAgent,
    RotateCert,
    RunScript,
    CollectDiagnostics,
}

impl Kind {
    pub fn from_proto(k: i32) -> Option<Self> {
        match k {
            1 => Some(Self::Reboot),
            2 => Some(Self::Shutdown),
            3 => Some(Self::RestartService),
            4 => Some(Self::ClearTmp),
            5 => Some(Self::UpdateAgent),
            6 => Some(Self::RotateCert),
            7 => Some(Self::RunScript),
            8 => Some(Self::CollectDiagnostics),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helm_proto::v1::CommandKind as Proto;

    #[test]
    fn unspecified_and_out_of_range_are_rejected() {
        // 0 is COMMAND_KIND_UNSPECIFIED — must NOT map to a real command.
        assert_eq!(Kind::from_proto(0), None);
        assert_eq!(Kind::from_proto(-1), None);
        assert_eq!(Kind::from_proto(99), None);
    }

    #[test]
    fn maps_each_known_proto_value() {
        // The proto numeric values are part of the wire format. If they ever
        // change upstream we want a loud failure here, not silent mis-execution.
        assert_eq!(Kind::from_proto(Proto::Reboot as i32), Some(Kind::Reboot));
        assert_eq!(
            Kind::from_proto(Proto::Shutdown as i32),
            Some(Kind::Shutdown)
        );
        assert_eq!(
            Kind::from_proto(Proto::RestartService as i32),
            Some(Kind::RestartService)
        );
        assert_eq!(
            Kind::from_proto(Proto::ClearTmp as i32),
            Some(Kind::ClearTmp)
        );
        assert_eq!(
            Kind::from_proto(Proto::UpdateAgent as i32),
            Some(Kind::UpdateAgent)
        );
        assert_eq!(
            Kind::from_proto(Proto::RotateCert as i32),
            Some(Kind::RotateCert)
        );
        assert_eq!(
            Kind::from_proto(Proto::RunScript as i32),
            Some(Kind::RunScript)
        );
        assert_eq!(
            Kind::from_proto(Proto::CollectDiagnostics as i32),
            Some(Kind::CollectDiagnostics)
        );
    }
}
