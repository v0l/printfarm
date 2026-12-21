const REQUIRED: [&str; 11] = [
    "gcc-libs",
    "libglvnd",
    "libx11",
    "libxcb",
    "libxcursor",
    "libxi",
    "libxkbcommon",
    "libxkbcommon-x11",
    "systemd-libs",
    "vulkan-icd-loader",
    "wayland",
];

#[test]
fn aur_depends_lists_every_window_library_loaded_at_run_time() {
    let pkgbuild = include_str!("../packaging/aur/PKGBUILD.in");
    let line = pkgbuild
        .lines()
        .find(|l| l.starts_with("depends="))
        .expect("depends line");
    let declared: Vec<&str> = line
        .trim_start_matches("depends=(")
        .trim_end_matches(')')
        .split_whitespace()
        .map(|s| s.trim_matches('\''))
        .collect();
    let missing: Vec<&str> = REQUIRED
        .iter()
        .copied()
        .filter(|r| !declared.contains(r))
        .collect();
    assert!(missing.is_empty(), "depends lacks {missing:?}");
}
