fn main() {
    println!("cargo:rerun-if-changed=packaging/windows/icon.ico");
    revision();
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("packaging/windows/icon.ico");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon not embedded: {e}");
        }
    }
}

fn revision() {
    let value = git(&["describe", "--always", "--dirty"]).unwrap_or_default();
    println!("cargo:rustc-env=VERGEN_GIT_DESCRIBE={value}");
}

fn git(args: &[&str]) -> Option<String> {
    let out = std::process::Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}
