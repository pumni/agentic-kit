use crate::policy::{
    BinaryCapability, CredentialEnvironment, DestructiveCapability, FilesystemCapability,
    PolicySpec, RiskAcknowledgement,
};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PolicyLintReport {
    pub schema_version: u32,
    pub result: LintResult,
    pub findings: Vec<PolicyFinding>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LintResult {
    Passed,
    Failed,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PolicyFinding {
    pub severity: Severity,
    pub code: &'static str,
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

pub fn lint(policy: &PolicySpec) -> PolicyLintReport {
    let mut findings = Vec::new();
    for (id, profile) in &policy.profiles {
        let path = format!("profiles.{id}");
        require_acknowledgement(
            &mut findings,
            profile.filesystem == FilesystemCapability::Full,
            profile
                .risk_acknowledgements
                .contains(&RiskAcknowledgement::FullFilesystem),
            &path,
            "full-filesystem",
            "full filesystem access requires an explicit risk acknowledgement",
        );
        require_acknowledgement(
            &mut findings,
            profile.network == BinaryCapability::Allow,
            profile
                .risk_acknowledgements
                .contains(&RiskAcknowledgement::NetworkAccess),
            &path,
            "broad-network",
            "network access requires an explicit risk acknowledgement",
        );
        require_acknowledgement(
            &mut findings,
            profile.external_write == BinaryCapability::Allow,
            profile
                .risk_acknowledgements
                .contains(&RiskAcknowledgement::ExternalWrite),
            &path,
            "external-write",
            "external write authority requires an explicit risk acknowledgement",
        );
        require_acknowledgement(
            &mut findings,
            profile.destructive_actions == DestructiveCapability::Allow,
            profile
                .risk_acknowledgements
                .contains(&RiskAcknowledgement::DestructiveActions),
            &path,
            "destructive-actions",
            "unconditional destructive actions require an explicit risk acknowledgement",
        );
        require_acknowledgement(
            &mut findings,
            profile.permission_bypass,
            profile
                .risk_acknowledgements
                .contains(&RiskAcknowledgement::PermissionBypass),
            &path,
            "permission-bypass",
            "permission bypass requires an explicit risk acknowledgement",
        );
    }

    for (id, integration) in &policy.integrations {
        let path = format!("integrations.{id}");
        if integration.version.as_deref().is_none_or(str::is_empty) {
            findings.push(error(
                "unpinned-integration",
                &path,
                "plugin, hook and MCP integrations must pin a version or immutable digest",
            ));
        }
        if integration.external_write && !integration.risk_acknowledged {
            findings.push(error(
                "external-write-integration",
                &path,
                "external-write integration requires an explicit risk acknowledgement",
            ));
        }
    }

    for credential in &policy.credentials {
        if credential.environment == CredentialEnvironment::Production {
            findings.push(error(
                "production-credential",
                &format!("credentials.{}", credential.id),
                "coding-agent policy must not grant production credentials",
            ));
        }
    }

    for (id, threat) in &policy.threats {
        let path = format!("threats.{id}");
        if threat.tests.is_empty() {
            findings.push(error(
                "threat-without-test",
                &path,
                "threat controls must have at least one deterministic test",
            ));
        }
        for control in &threat.controls {
            if control.required && control.enforcement.is_none() {
                if threat.residual_risk.is_empty() {
                    findings.push(error(
                        "unenforced-required-control",
                        &format!("{path}.controls.{}", control.id),
                        "required control needs an enforcement mechanism or explicit residual risk",
                    ));
                } else {
                    findings.push(PolicyFinding {
                        severity: Severity::Warning,
                        code: "explicit-residual-risk",
                        path: format!("{path}.controls.{}", control.id),
                        message: format!(
                            "required control is not enforced; accepted residual risk: {}",
                            threat.residual_risk.join(", ")
                        ),
                    });
                }
            }
        }
    }
    findings.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then_with(|| left.code.cmp(right.code))
    });
    let result = if findings
        .iter()
        .any(|finding| finding.severity == Severity::Error)
    {
        LintResult::Failed
    } else {
        LintResult::Passed
    };
    PolicyLintReport {
        schema_version: 1,
        result,
        findings,
    }
}

fn require_acknowledgement(
    findings: &mut Vec<PolicyFinding>,
    enabled: bool,
    acknowledged: bool,
    path: &str,
    code: &'static str,
    message: &str,
) {
    if enabled && !acknowledged {
        findings.push(error(code, path, message));
    }
}

fn error(code: &'static str, path: &str, message: &str) -> PolicyFinding {
    PolicyFinding {
        severity: Severity::Error,
        code,
        path: path.into(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::{
        CapabilityProfile, CredentialAccess, CredentialGrant, Enforcement, Integration,
        IntegrationKind, Threat, ThreatControl,
    };
    use std::collections::BTreeMap;

    fn safe_policy() -> PolicySpec {
        PolicySpec {
            version: 1,
            profiles: BTreeMap::from([(
                "local-coding".into(),
                CapabilityProfile {
                    filesystem: FilesystemCapability::Workspace,
                    network: BinaryCapability::Deny,
                    external_write: BinaryCapability::Deny,
                    destructive_actions: DestructiveCapability::Deny,
                    risk_acknowledgements: Vec::new(),
                    permission_bypass: false,
                },
            )]),
            threats: BTreeMap::new(),
            integrations: BTreeMap::new(),
            credentials: Vec::new(),
        }
    }

    #[test]
    fn broad_capabilities_fail_without_acknowledgement() {
        let mut policy = safe_policy();
        let profile = policy.profiles.get_mut("local-coding").unwrap();
        profile.filesystem = FilesystemCapability::Full;
        profile.network = BinaryCapability::Allow;
        let report = lint(&policy);
        assert_eq!(report.result, LintResult::Failed);
        assert_eq!(report.findings.len(), 2);
    }

    #[test]
    fn required_control_needs_enforcement_or_residual_risk() {
        let mut policy = safe_policy();
        policy.threats.insert(
            "secret-exfiltration".into(),
            Threat {
                assets: vec!["developer-credentials".into()],
                controls: vec![ThreatControl {
                    id: "no-egress".into(),
                    enforcement: None,
                    required: true,
                }],
                tests: vec!["policy/no-egress".into()],
                owner: "platform".into(),
                residual_risk: Vec::new(),
            },
        );
        assert_eq!(lint(&policy).result, LintResult::Failed);
        policy
            .threats
            .get_mut("secret-exfiltration")
            .unwrap()
            .residual_risk
            .push("interpreter-side-channel".into());
        let report = lint(&policy);
        assert_eq!(report.result, LintResult::Passed);
        assert_eq!(report.findings[0].severity, Severity::Warning);
    }

    #[test]
    fn enforced_and_tested_threat_passes() {
        let mut policy = safe_policy();
        policy.threats.insert(
            "generated-drift".into(),
            Threat {
                assets: vec!["generated-config".into()],
                controls: vec![ThreatControl {
                    id: "render-check".into(),
                    enforcement: Some(Enforcement::DeterministicHook),
                    required: true,
                }],
                tests: vec!["policy/render-check".into()],
                owner: "maintainers".into(),
                residual_risk: Vec::new(),
            },
        );
        assert_eq!(lint(&policy).result, LintResult::Passed);
    }

    #[test]
    fn integration_and_production_credential_rules_fail_closed() {
        let mut policy = safe_policy();
        policy.integrations.insert(
            "release-mcp".into(),
            Integration {
                kind: IntegrationKind::Mcp,
                source: "registry.example/release".into(),
                version: None,
                external_write: true,
                risk_acknowledged: false,
            },
        );
        policy.credentials.push(CredentialGrant {
            id: "deploy-token".into(),
            environment: CredentialEnvironment::Production,
            access: CredentialAccess::Write,
        });
        let report = lint(&policy);
        assert_eq!(report.result, LintResult::Failed);
        assert_eq!(report.findings.len(), 3);
    }
}
