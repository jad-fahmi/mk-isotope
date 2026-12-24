use std::collections::BTreeSet;
use std::fmt;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const MAX_HOOK_RETRIES: u8 = 3;

pub const PROTECTED_PATH_RULES: &[&str] = &[
    ".agents/hooks/",
    ".claude/settings.json",
    "tests/acceptance-hidden/",
    ".oxlintrc.json",
    "tools/oxlint/",
    "clippy.toml",
    "rustfmt.toml",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    InvalidRiskTier(u8),
    InvalidWorktreeBay(u8),
    EmptyField(&'static str),
    DuplicateTicketId(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRiskTier(v) => write!(f, "invalid risk tier {v}; expected 0..=3"),
            Self::InvalidWorktreeBay(v) => write!(f, "invalid worktree bay {v}; expected 1..=3"),
            Self::EmptyField(field) => write!(f, "required field '{field}' must not be empty"),
            Self::DuplicateTicketId(id) => write!(f, "duplicate ticket id '{id}'"),
        }
    }
}

impl std::error::Error for DomainError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RiskTier {
    Tier0 = 0,
    Tier1 = 1,
    Tier2 = 2,
    Tier3 = 3,
}

impl RiskTier {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(value: u8) -> Result<Self, DomainError> {
        match value {
            0 => Ok(Self::Tier0),
            1 => Ok(Self::Tier1),
            2 => Ok(Self::Tier2),
            3 => Ok(Self::Tier3),
            other => Err(DomainError::InvalidRiskTier(other)),
        }
    }
}

impl Serialize for RiskTier {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.as_u8())
    }
}

impl<'de> Deserialize<'de> for RiskTier {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RiskTierVisitor;

        impl Visitor<'_> for RiskTierVisitor {
            type Value = RiskTier;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an integer risk tier between 0 and 3")
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                let narrowed = u8::try_from(value)
                    .map_err(|_| E::custom(format!("risk tier out of range: {value}")))?;
                RiskTier::from_u8(narrowed).map_err(E::custom)
            }
        }

        deserializer.deserialize_u64(RiskTierVisitor)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorktreeBay {
    Bay1 = 1,
    Bay2 = 2,
    Bay3 = 3,
}

impl WorktreeBay {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(value: u8) -> Result<Self, DomainError> {
        match value {
            1 => Ok(Self::Bay1),
            2 => Ok(Self::Bay2),
            3 => Ok(Self::Bay3),
            other => Err(DomainError::InvalidWorktreeBay(other)),
        }
    }
}

impl Serialize for WorktreeBay {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.as_u8())
    }
}

impl<'de> Deserialize<'de> for WorktreeBay {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct WorktreeBayVisitor;

        impl Visitor<'_> for WorktreeBayVisitor {
            type Value = WorktreeBay;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an integer worktree bay between 1 and 3")
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                let narrowed = u8::try_from(value)
                    .map_err(|_| E::custom(format!("worktree bay out of range: {value}")))?;
                WorktreeBay::from_u8(narrowed).map_err(E::custom)
            }
        }

        deserializer.deserialize_u64(WorktreeBayVisitor)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    Todo,
    InProgress,
    Blocked,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskTicket {
    pub id: String,
    pub phase: u8,
    pub title: String,
    pub status: TicketStatus,
    pub risk_tier: RiskTier,
    pub bay: Option<WorktreeBay>,
    pub owner: String,
    pub plan_ref: Option<String>,
    pub acceptance_criteria: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskBoard {
    pub schema_version: String,
    pub project: String,
    pub updated_at: String,
    pub tickets: Vec<TaskTicket>,
}

impl TaskBoard {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.schema_version.trim().is_empty() {
            return Err(DomainError::EmptyField("schema_version"));
        }
        if self.project.trim().is_empty() {
            return Err(DomainError::EmptyField("project"));
        }
        if self.updated_at.trim().is_empty() {
            return Err(DomainError::EmptyField("updated_at"));
        }

        let mut seen = BTreeSet::new();
        for ticket in &self.tickets {
            if ticket.id.trim().is_empty() {
                return Err(DomainError::EmptyField("ticket.id"));
            }
            if ticket.title.trim().is_empty() {
                return Err(DomainError::EmptyField("ticket.title"));
            }
            if !seen.insert(ticket.id.as_str()) {
                return Err(DomainError::DuplicateTicketId(ticket.id.clone()));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensorStatus {
    Pass,
    Fail,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SensorResult {
    pub name: String,
    pub status: SensorStatus,
    pub exit_code: i32,
    pub duration_ms: u64,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TcpacTelemetry {
    pub tokens_input: u64,
    pub tokens_output: u64,
    pub cost_usd: f64,
    pub attempts: u8,
    pub wall_time_ms: u64,
    pub first_pass_verified: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvidencePacket {
    pub schema_version: String,
    pub packet_id: String,
    pub ticket_id: String,
    pub bay: WorktreeBay,
    pub risk_tier: RiskTier,
    pub git_commit_sha: String,
    pub diff_stat_files: u32,
    pub sensors: Vec<SensorResult>,
    pub tcpac: TcpacTelemetry,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DaemonState {
    Nominal,
    Degraded,
    Scram,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthStatus {
    pub service: String,
    pub version: String,
    pub core_version: String,
    pub state: DaemonState,
    pub platform: String,
    pub ipc_endpoint: String,
    pub uptime_ms: u64,
}

pub fn normalize_repo_path(path: &str) -> String {
    let replaced = path.trim().replace('\\', "/");
    replaced.trim_start_matches("./").to_string()
}

pub fn is_protected_path(path: &str) -> bool {
    let normalized = normalize_repo_path(path);
    PROTECTED_PATH_RULES.iter().any(|rule| {
        if rule.ends_with('/') {
            normalized.starts_with(rule) || normalized == rule.trim_end_matches('/')
        } else {
            normalized == *rule
        }
    })
}

pub fn find_protected_violations<I, S>(changed_paths: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut violations = BTreeSet::new();
    for raw in changed_paths {
        let normalized = normalize_repo_path(raw.as_ref());
        if !normalized.is_empty() && is_protected_path(&normalized) {
            violations.insert(normalized);
        }
    }
    violations.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risk_tier_roundtrip_and_bounds() {
        for raw in 0..=3 {
            let tier = RiskTier::from_u8(raw).unwrap();
            let json = serde_json::to_string(&tier).unwrap();
            assert_eq!(json, raw.to_string());
            let decoded: RiskTier = serde_json::from_str(&json).unwrap();
            assert_eq!(decoded, tier);
        }
        assert!(RiskTier::from_u8(4).is_err());
        assert!(serde_json::from_str::<RiskTier>("4").is_err());
    }

    #[test]
    fn worktree_bay_roundtrip_and_bounds() {
        for raw in 1..=3 {
            let bay = WorktreeBay::from_u8(raw).unwrap();
            let json = serde_json::to_string(&bay).unwrap();
            assert_eq!(json, raw.to_string());
            let decoded: WorktreeBay = serde_json::from_str(&json).unwrap();
            assert_eq!(decoded, bay);
        }
        assert!(WorktreeBay::from_u8(0).is_err());
        assert!(WorktreeBay::from_u8(4).is_err());
        assert!(serde_json::from_str::<WorktreeBay>("0").is_err());
    }

    #[test]
    fn task_board_validation_detects_duplicates() {
        let board = TaskBoard {
            schema_version: "1.0.0".to_string(),
            project: "mk-isotope".to_string(),
            updated_at: "2026-12-24T05:20:00Z".to_string(),
            tickets: vec![
                TaskTicket {
                    id: "MKI-001".to_string(),
                    phase: 1,
                    title: "First".to_string(),
                    status: TicketStatus::InProgress,
                    risk_tier: RiskTier::Tier1,
                    bay: Some(WorktreeBay::Bay1),
                    owner: "director".to_string(),
                    plan_ref: None,
                    acceptance_criteria: vec!["passes".to_string()],
                },
                TaskTicket {
                    id: "MKI-001".to_string(),
                    phase: 1,
                    title: "Duplicate".to_string(),
                    status: TicketStatus::Todo,
                    risk_tier: RiskTier::Tier0,
                    bay: None,
                    owner: "director".to_string(),
                    plan_ref: None,
                    acceptance_criteria: vec![],
                },
            ],
        };
        assert_eq!(
            board.validate(),
            Err(DomainError::DuplicateTicketId("MKI-001".to_string()))
        );
    }

    #[test]
    fn evidence_packet_roundtrip() {
        let packet = EvidencePacket {
            schema_version: "1.0.0".to_string(),
            packet_id: "ev-001".to_string(),
            ticket_id: "MKI-002".to_string(),
            bay: WorktreeBay::Bay2,
            risk_tier: RiskTier::Tier2,
            git_commit_sha: "abc123def456".to_string(),
            diff_stat_files: 4,
            sensors: vec![SensorResult {
                name: "cargo-clippy".to_string(),
                status: SensorStatus::Pass,
                exit_code: 0,
                duration_ms: 412,
                summary: "0 warnings".to_string(),
            }],
            tcpac: TcpacTelemetry {
                tokens_input: 12_400,
                tokens_output: 3_100,
                cost_usd: 0.084,
                attempts: 1,
                wall_time_ms: 14_200,
                first_pass_verified: true,
            },
            created_at: "2026-12-24T05:30:00Z".to_string(),
        };
        let encoded = serde_json::to_string(&packet).unwrap();
        let decoded: EvidencePacket = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, packet);
    }

    #[test]
    fn protected_path_detection_handles_windows_and_unix() {
        assert!(is_protected_path(".claude/settings.json"));
        assert!(is_protected_path(".claude\\settings.json"));
        assert!(is_protected_path("./.agents/hooks/guard.sh"));
        assert!(is_protected_path(
            "tests\\acceptance-hidden\\oracle.spec.ts"
        ));
        assert!(is_protected_path(".oxlintrc.json"));
        assert!(is_protected_path("tools/oxlint/mki-anti-slop.mjs"));
        assert!(is_protected_path("clippy.toml"));
        assert!(!is_protected_path("crates/mki-core/src/lib.rs"));
        assert!(!is_protected_path(".agents/state/board.json"));
    }

    #[test]
    fn find_protected_violations_filters_and_deduplicates() {
        let found = find_protected_violations([
            "crates/mki-core/src/lib.rs",
            ".claude\\settings.json",
            "./.claude/settings.json",
            "tests/acceptance-hidden/spec.rs",
        ]);
        assert_eq!(
            found,
            vec![
                ".claude/settings.json".to_string(),
                "tests/acceptance-hidden/spec.rs".to_string(),
            ]
        );
    }
}
