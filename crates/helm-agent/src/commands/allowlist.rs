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
