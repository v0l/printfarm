use std::path::Path;
use std::process::Command;

#[test]
fn udev_rules_verify_and_are_installed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rules_path = root.join("packaging/linux/60-printfarm.rules");
    let rules = std::fs::read_to_string(&rules_path).unwrap();
    let lines: Vec<&str> =
        rules.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    assert!(!lines.is_empty());
    for line in &lines {
        if line.starts_with("SUBSYSTEM==") {
            assert!(line.ends_with("TAG+=\"uaccess\""), "{line}");
        }
    }
    let ids: Vec<(String, String)> = rules
        .split("ATTRS{idVendor}==\"")
        .skip(1)
        .map(|rest| {
            let vid = rest.split('"').next().unwrap().to_string();
            let pid = rest
                .split("ATTRS{idProduct}==\"")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .unwrap()
                .to_string();
            (vid, pid)
        })
        .collect();
    assert!(ids.len() >= 10, "expected the serial chip ids, got {ids:?}");
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate ids");

    if cfg!(target_os = "linux") {
        if let Ok(out) = Command::new("udevadm").args(["verify", "--help"]).output() {
            if out.status.success() {
                let v = Command::new("udevadm")
                    .args(["verify", "--no-style"])
                    .arg(&rules_path)
                    .output()
                    .unwrap();
                assert!(
                    v.status.success(),
                    "udevadm verify failed: {}",
                    String::from_utf8_lossy(&v.stdout)
                );
            }
        }
    }

    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("60-printfarm.rules"), "deb assets lack the rules");
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    assert!(readme.contains("60-printfarm.rules"), "README lacks the rules");
}
