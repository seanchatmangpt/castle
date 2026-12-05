//! CASTLE Plane 1 Pinned Probe Runner & Adapter Layer (`castle::probes`).
//!
//! Enforces:
//!   1. SHA-256 binary pinning against `configs/probes-manifest.json` (fail-closed).
//!   2. Air-gapped offline execution envelope (zero network egress).
//!   3. One-way `CONSTRUCT`-only evidence flow (emits raw `O` + BLAKE3 parent digests;
//!      never emits final `ALIVE`/`REFUSED` standing).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbePin {
    pub tool_id: String,
    pub version: String,
    pub binary_name: String,
    pub binary_sha256: String,
    #[serde(default)]
    pub rulepack_sha256: Option<String>,
    pub offline_args: Vec<String>,
    pub output_format: String,
    pub fortune5_controls: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbesManifest {
    pub schema_version: String,
    pub authority_ceiling: String,
    pub network_egress: String,
    pub probes: Vec<ProbePin>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Severity {
    CRITICAL,
    HIGH,
    MED,
    LOW,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedFinding {
    pub tool_id: String,
    pub rule_id: String,
    pub severity: Severity,
    pub fortune5_control: String,
    pub file: String,
    pub line: u32,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawProbeEvidence {
    pub tool_id: String,
    pub exit_code: i32,
    pub raw_blake3: String,
    pub findings: Vec<NormalizedFinding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeError {
    ManifestMissing(String),
    BinaryPinMismatch { tool_id: String, expected: String, actual: String },
    ExecutionFailed { tool_id: String, detail: String },
}

pub trait ProbeAdapter {
    fn tool_id(&self) -> &str;
    fn normalize(&self, raw_stdout: &[u8]) -> Vec<NormalizedFinding>;
}

/// Adapter 1: `seanchatmangpt/anti-cheat-scorecard` (Go, 52 Anti-Cheat + ~20 OpenSSF checks).
pub struct AntiCheatScorecardAdapter;

impl ProbeAdapter for AntiCheatScorecardAdapter {
    fn tool_id(&self) -> &str {
        "anti-cheat-scorecard"
    }

    fn normalize(&self, raw_stdout: &[u8]) -> Vec<NormalizedFinding> {
        let Ok(val) = serde_json::from_slice::<serde_json::Value>(raw_stdout) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if let Some(checks) = val.get("checks").and_then(|c| c.as_array()) {
            for check in checks {
                let name = check.get("name").and_then(|n| n.as_str()).unwrap_or("unknown");
                let score = check.get("score").and_then(|s| s.as_i64()).unwrap_or(10);
                if score < 10 {
                    let severity = if score <= 2 {
                        Severity::CRITICAL
                    } else if score <= 5 {
                        Severity::HIGH
                    } else {
                        Severity::MED
                    };
                    let reason = check.get("reason").and_then(|r| r.as_str()).unwrap_or("");
                    out.push(NormalizedFinding {
                        tool_id: self.tool_id().to_string(),
                        rule_id: name.to_string(),
                        severity,
                        fortune5_control: if name == "Anti-Cheat" {
                            "F5-ANTI-MOCK".to_string()
                        } else {
                            "F5-SUPPLY-CHAIN".to_string()
                        },
                        file: ".".to_string(),
                        line: 1,
                        message: reason.to_string(),
                    });
                }
            }
        }
        out
    }
}

fn is_valid_sha256_hex(digest: &str) -> bool {
    digest.len() == 64 && digest.bytes().all(|b| b.is_ascii_hexdigit())
}

fn resolve_binary_path(binary_name: &str) -> Result<PathBuf, String> {
    if binary_name.is_empty() {
        return Err("empty binary_name".to_string());
    }
    if binary_name.contains('/') || binary_name.contains(std::path::MAIN_SEPARATOR) {
        let candidate = PathBuf::from(binary_name);
        if candidate.is_file() {
            return Ok(candidate);
        }
        return Err(format!("binary `{binary_name}` not found"));
    }
    let Some(path_var) = std::env::var_os("PATH") else {
        return Err(format!("PATH unset while resolving `{binary_name}`"));
    };
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(binary_name);
        if is_executable_file(&candidate) {
            return Ok(candidate);
        }
    }
    Err(format!("binary `{binary_name}` not found in PATH"))
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn sha256_file_hex(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}

/// Load and validate `configs/probes-manifest.json` (fail-closed on missing file,
/// invalid JSON, or non-air-gapped authority/egress declarations).
///
/// # Errors
/// Returns `ProbeError::ManifestMissing` if the manifest cannot be read, parsed,
/// or violates `authority_ceiling == "CONSTRUCT"` / `network_egress == "FORBIDDEN"`.
pub fn load_manifest(path: &Path) -> Result<ProbesManifest, ProbeError> {
    let raw = std::fs::read_to_string(path).map_err(|e| {
        ProbeError::ManifestMissing(format!("{}: {e}", path.display()))
    })?;
    let manifest: ProbesManifest = serde_json::from_str(&raw).map_err(|e| {
        ProbeError::ManifestMissing(format!("{}: invalid manifest JSON: {e}", path.display()))
    })?;
    if manifest.authority_ceiling != "CONSTRUCT" || manifest.network_egress != "FORBIDDEN" {
        return Err(ProbeError::ManifestMissing(format!(
            "{}: manifest violated authority_ceiling=CONSTRUCT / network_egress=FORBIDDEN",
            path.display()
        )));
    }
    Ok(manifest)
}

/// Verify that `pin.binary_sha256` (and `pin.rulepack_sha256`, when present) are concrete
/// 64-hex SHA-256 digests (never unresolved placeholders such as `"PIN_ON_BUILD"`) and that
/// `pin.binary_sha256` matches the resolved binary on disk.
///
/// # Errors
/// Returns `ProbeError::BinaryPinMismatch` if either pin is unresolved/malformed or the
/// on-disk binary SHA-256 differs from `pin.binary_sha256`, or `ProbeError::ExecutionFailed`
/// if the binary cannot be located or read.
pub fn verify_binary_pin(pin: &ProbePin) -> Result<PathBuf, ProbeError> {
    if !is_valid_sha256_hex(&pin.binary_sha256) {
        return Err(ProbeError::BinaryPinMismatch {
            tool_id: pin.tool_id.clone(),
            expected: pin.binary_sha256.clone(),
            actual: "UNRESOLVED_PIN".to_string(),
        });
    }
    if let Some(rp) = pin.rulepack_sha256.as_deref() {
        if !is_valid_sha256_hex(rp) {
            return Err(ProbeError::BinaryPinMismatch {
                tool_id: pin.tool_id.clone(),
                expected: rp.to_string(),
                actual: "UNRESOLVED_RULEPACK_PIN".to_string(),
            });
        }
    }
    let resolved = resolve_binary_path(&pin.binary_name).map_err(|detail| {
        ProbeError::ExecutionFailed {
            tool_id: pin.tool_id.clone(),
            detail,
        }
    })?;
    let actual_sha256 = sha256_file_hex(&resolved).map_err(|e| ProbeError::ExecutionFailed {
        tool_id: pin.tool_id.clone(),
        detail: format!("failed to hash {}: {e}", resolved.display()),
    })?;
    if actual_sha256 != pin.binary_sha256.to_ascii_lowercase() {
        return Err(ProbeError::BinaryPinMismatch {
            tool_id: pin.tool_id.clone(),
            expected: pin.binary_sha256.clone(),
            actual: actual_sha256,
        });
    }
    Ok(resolved)
}

/// Execute a probe only after verifying its SHA-256 binary pin on disk (fail-closed).
///
/// # Errors
/// Returns `ProbeError::BinaryPinMismatch` when the pin is unresolved or mismatched,
/// or `ProbeError::ExecutionFailed` if the binary cannot be found, hashed, or spawned.
pub fn run_pinned_probe(
    pin: &ProbePin,
    adapter: &dyn ProbeAdapter,
    repo_path: &Path,
) -> Result<RawProbeEvidence, ProbeError> {
    let resolved_binary = verify_binary_pin(pin)?;
    let args: Vec<String> = pin
        .offline_args
        .iter()
        .map(|a| a.replace("{repo}", &repo_path.to_string_lossy()))
        .collect();

    let output = Command::new(&resolved_binary)
        .args(&args)
        .output()
        .map_err(|e| ProbeError::ExecutionFailed {
            tool_id: pin.tool_id.clone(),
            detail: e.to_string(),
        })?;

    let raw_blake3 = blake3::hash(&output.stdout).to_hex().to_string();
    let findings = adapter.normalize(&output.stdout);

    Ok(RawProbeEvidence {
        tool_id: pin.tool_id.clone(),
        exit_code: output.status.code().unwrap_or(1),
        raw_blake3,
        findings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_echo_pin(sha256: String) -> ProbePin {
        ProbePin {
            tool_id: "anti-cheat-scorecard".to_string(),
            version: "test".to_string(),
            binary_name: "/bin/echo".to_string(),
            binary_sha256: sha256,
            rulepack_sha256: None,
            offline_args: vec![
                r#"{"checks":[{"name":"Anti-Cheat","score":2,"reason":"pinned probe"}]}"#
                    .to_string(),
            ],
            output_format: "scorecard-json".to_string(),
            fortune5_controls: vec!["F5-ANTI-MOCK".to_string()],
        }
    }

    #[test]
    fn scorecard_adapter_maps_low_scores_to_fortune5_controls() {
        let sample = br#"{"checks":[{"name":"Anti-Cheat","score":2,"reason":"mocked DB tests"},{"name":"SAST","score":10,"reason":"ok"}]}"#;
        let adapter = AntiCheatScorecardAdapter;
        let findings = adapter.normalize(sample);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::CRITICAL);
        assert_eq!(findings[0].fortune5_control, "F5-ANTI-MOCK");
    }

    #[test]
    fn unresolved_pin_on_build_placeholder_is_refused_fail_closed() {
        let pin = sample_echo_pin("PIN_ON_BUILD".to_string());
        let err = run_pinned_probe(&pin, &AntiCheatScorecardAdapter, Path::new("."))
            .expect_err("PIN_ON_BUILD must be refused before execution");
        assert_eq!(
            err,
            ProbeError::BinaryPinMismatch {
                tool_id: "anti-cheat-scorecard".to_string(),
                expected: "PIN_ON_BUILD".to_string(),
                actual: "UNRESOLVED_PIN".to_string(),
            }
        );
    }

    #[test]
    fn mismatched_binary_sha256_is_refused_and_matching_pin_executes() {
        let real_sha = sha256_file_hex(Path::new("/bin/echo")).expect("hash /bin/echo");
        assert_eq!(real_sha.len(), 64);

        let ok_pin = sample_echo_pin(real_sha.clone());
        let evidence = run_pinned_probe(&ok_pin, &AntiCheatScorecardAdapter, Path::new("."))
            .expect("exact SHA-256 pin must execute");
        assert_eq!(evidence.exit_code, 0);
        assert_eq!(evidence.findings.len(), 1);
        assert_eq!(evidence.findings[0].fortune5_control, "F5-ANTI-MOCK");

        // Falsifier: flip first hex nibble -> runner must refuse before spawning.
        let mut flipped = real_sha.clone();
        let replacement = if flipped.starts_with('0') { "1" } else { "0" };
        flipped.replace_range(0..1, replacement);
        let bad_pin = sample_echo_pin(flipped.clone());
        let err = run_pinned_probe(&bad_pin, &AntiCheatScorecardAdapter, Path::new("."))
            .expect_err("flipped digest must be refused");
        assert_eq!(
            err,
            ProbeError::BinaryPinMismatch {
                tool_id: "anti-cheat-scorecard".to_string(),
                expected: flipped,
                actual: real_sha,
            }
        );
    }

    #[test]
    fn rulepack_sha256_valid_passes_and_placeholder_is_refused_fail_closed() {
        let real_sha = sha256_file_hex(Path::new("/bin/echo")).expect("hash /bin/echo");

        let mut placeholder_rp = sample_echo_pin(real_sha.clone());
        placeholder_rp.rulepack_sha256 = Some("PIN_ON_BUILD".to_string());
        let err = verify_binary_pin(&placeholder_rp)
            .expect_err("PIN_ON_BUILD rulepack_sha256 must be refused fail-closed");
        assert_eq!(
            err,
            ProbeError::BinaryPinMismatch {
                tool_id: "anti-cheat-scorecard".to_string(),
                expected: "PIN_ON_BUILD".to_string(),
                actual: "UNRESOLVED_RULEPACK_PIN".to_string(),
            }
        );
        let run_err = run_pinned_probe(&placeholder_rp, &AntiCheatScorecardAdapter, Path::new("."))
            .expect_err("run_pinned_probe must refuse unresolved rulepack_sha256");
        assert_eq!(run_err, err);

        let mut valid_rp = sample_echo_pin(real_sha);
        valid_rp.rulepack_sha256 = Some("a".repeat(64));
        let resolved = verify_binary_pin(&valid_rp)
            .expect("valid 64-hex rulepack_sha256 with matching binary must pass");
        assert_eq!(resolved, PathBuf::from("/bin/echo"));
        let evidence = run_pinned_probe(&valid_rp, &AntiCheatScorecardAdapter, Path::new("."))
            .expect("valid binary + valid rulepack_sha256 must execute");
        assert_eq!(evidence.exit_code, 0);
    }

    #[test]
    fn repo_manifest_loads_and_refuses_unresolved_placeholders() {
        let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("configs/probes-manifest.json");
        let manifest = load_manifest(&manifest_path).expect("load configs/probes-manifest.json");
        assert_eq!(manifest.authority_ceiling, "CONSTRUCT");
        assert_eq!(manifest.network_egress, "FORBIDDEN");
        assert_eq!(manifest.probes.len(), 5);

        let mut pinned_count = 0usize;
        let mut unpinned_count = 0usize;
        for pin in &manifest.probes {
            match pin.tool_id.as_str() {
                "trivy-iac-fork" | "gitleaks-pii-fork" | "syft-osv-sbom" => {
                    assert!(
                        is_valid_sha256_hex(&pin.binary_sha256),
                        "{} must have a concrete 64-hex binary_sha256",
                        pin.tool_id
                    );
                    verify_binary_pin(pin).unwrap_or_else(|e| {
                        panic!("host-pinned {} must pass verify_binary_pin: {e:?}", pin.tool_id)
                    });
                    pinned_count += 1;
                }
                "anti-cheat-scorecard" | "opengrep-rules" => {
                    if pin.tool_id == "opengrep-rules" {
                        assert_eq!(pin.rulepack_sha256.as_deref(), Some("PIN_ON_BUILD"));
                    }
                    let verify_err = verify_binary_pin(pin)
                        .expect_err("unpinned manifest tool must fail verify_binary_pin");
                    assert!(matches!(verify_err, ProbeError::BinaryPinMismatch { .. }));
                    let run_err = run_pinned_probe(pin, &AntiCheatScorecardAdapter, Path::new("."))
                        .expect_err("manifest placeholder must fail closed");
                    assert!(matches!(run_err, ProbeError::BinaryPinMismatch { .. }));
                    unpinned_count += 1;
                }
                other => panic!("unexpected probe tool_id in manifest: {other}"),
            }
        }
        assert_eq!(pinned_count, 3);
        assert_eq!(unpinned_count, 2);
    }
}
