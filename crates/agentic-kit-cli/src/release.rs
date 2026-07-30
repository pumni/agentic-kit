use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::Command;

pub fn generate_sbom(root: &Path, output: &Path) -> Result<(), String> {
    let metadata = Command::new("cargo")
        .args(["metadata", "--locked", "--format-version", "1"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !metadata.status.success() {
        return Err(String::from_utf8_lossy(&metadata.stderr).trim().to_owned());
    }
    let metadata: Value = serde_json::from_slice(&metadata.stdout)
        .map_err(|error| format!("invalid cargo metadata: {error}"))?;
    let mut components: Vec<Value> = metadata["packages"]
        .as_array()
        .ok_or_else(|| "cargo metadata has no packages".to_string())?
        .iter()
        .map(|package| {
            let name = package["name"].as_str().unwrap_or("unknown");
            let version = package["version"].as_str().unwrap_or("unknown");
            let purl = format!("pkg:cargo/{name}@{version}");
            let mut component = json!({
                "type": "library",
                "bom-ref": purl,
                "name": name,
                "version": version,
                "purl": purl
            });
            if let Some(license) = package["license"].as_str() {
                component["licenses"] = json!([{"expression": license}]);
            }
            component
        })
        .collect();
    components.sort_by(|left, right| left["bom-ref"].as_str().cmp(&right["bom-ref"].as_str()));
    let document = json!({
        "bomFormat": "CycloneDX",
        "specVersion": "1.6",
        "serialNumber": format!("urn:uuid:{}", deterministic_serial(&components)),
        "version": 1,
        "metadata": {
            "component": {
                "type": "application",
                "name": "agentic-kit",
                "version": env!("CARGO_PKG_VERSION")
            }
        },
        "components": components
    });
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    let mut bytes = serde_json::to_vec_pretty(&document)
        .map_err(|error| format!("cannot serialize SBOM: {error}"))?;
    bytes.push(b'\n');
    fs::write(output, bytes).map_err(|error| format!("cannot write {}: {error}", output.display()))
}

fn deterministic_serial(components: &[Value]) -> String {
    use crate::spec::hex_sha256;
    let digest = hex_sha256(&serde_json::to_vec(components).expect("components serialize"));
    format!(
        "{}-{}-{}-{}-{}",
        &digest[0..8],
        &digest[8..12],
        &digest[12..16],
        &digest[16..20],
        &digest[20..32]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serial_is_deterministic_uuid_shape() {
        let components = vec![json!({"bom-ref": "package"})];
        let first = deterministic_serial(&components);
        assert_eq!(first, deterministic_serial(&components));
        assert_eq!(first.len(), 36);
    }
}
