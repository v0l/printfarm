use flexi_logger::{
    Age, Cleanup, Criterion, Duplicate, ErrorChannel, FileSpec, Logger, LoggerHandle, Naming,
    WriteMode,
};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

pub use log::LevelFilter;

pub const LEVEL_VAR: &str = "PRINTFARM_LOG";
const DEFAULT_LEVEL: LevelFilter = LevelFilter::Info;
const FILE_STEM: &str = "printfarm";
const FILE_INFIX: &str = "rCURRENT";

static HANDLE: OnceLock<Mutex<Option<LoggerHandle>>> = OnceLock::new();

pub fn log_dir() -> PathBuf {
    crate::config::data_dir().join("log")
}

pub fn log_path() -> PathBuf {
    log_dir().join(format!("{FILE_STEM}_{FILE_INFIX}.log"))
}

pub fn level_from_env() -> LevelFilter {
    if let Ok(v) = std::env::var(LEVEL_VAR)
        && let Ok(f) = v.trim().parse::<LevelFilter>()
    {
        return f;
    }
    stored_level().unwrap_or(DEFAULT_LEVEL)
}

pub fn level_path() -> PathBuf {
    crate::config::data_dir().join("log.level")
}

pub fn stored_level() -> Option<LevelFilter> {
    std::fs::read_to_string(level_path()).ok()?.trim().parse().ok()
}

pub fn store_level(filter: LevelFilter) -> Result<PathBuf, String> {
    let path = level_path();
    crate::config::write_atomic(&path, format!("{filter}\n").as_bytes())?;
    Ok(path)
}

pub fn level() -> LevelFilter {
    HANDLE
        .get()
        .and_then(|h| h.lock().ok())
        .and_then(|g| g.as_ref().and_then(|h| h.current_max_level().ok()))
        .unwrap_or_else(level_from_env)
}

pub fn set_level(filter: LevelFilter) {
    let slot = HANDLE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = slot.lock()
        && let Some(handle) = guard.as_ref()
    {
        handle.set_new_spec(filter.into());
    }
    log::set_max_level(filter);
}

pub fn rotation_bytes() -> u64 {
    const BLOCK: u64 = 4096;
    const BYTES: u64 = 4 * 1024 * 1024;
    let block = BLOCK.max(dir_block(&log_dir()));
    BYTES.div_ceil(block) * block
}

#[cfg(unix)]
fn dir_block(dir: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    let _ = std::fs::create_dir_all(dir);
    std::fs::metadata(dir).map(|m| m.blksize()).unwrap_or(0)
}

#[cfg(not(unix))]
fn dir_block(_dir: &Path) -> u64 {
    0
}

pub fn redact(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (i, word) in text.split_whitespace().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        if let Some((scheme, rest)) = word.split_once("://")
            && let Some((userinfo, host)) = rest.rsplit_once('@')
        {
            let user = userinfo.split_once(':').map(|(u, _)| u).unwrap_or(userinfo);
            out.push_str(scheme);
            out.push_str("://");
            out.push_str(user);
            out.push_str(":<redacted>@");
            out.push_str(host);
            continue;
        }
        let (name, sep, value) = match word.find(['=', ':']) {
            Some(i) => (&word[..i], &word[i..i + 1], &word[i + 1..]),
            None => {
                out.push_str(word);
                continue;
            }
        };
        let lower = name.to_lowercase();
        let secret = matches!(
            lower.trim_matches('"'),
            "token"
                | "secret"
                | "password"
                | "passwd"
                | "key"
                | "api_key"
                | "apikey"
                | "api-key"
                | "credential"
                | "credentials"
                | "authorization"
                | "bearer"
                | "private_key"
        );
        out.push_str(name);
        out.push_str(sep);
        out.push_str(if secret { "<redacted>" } else { value });
    }
    out
}

fn format(
    write: &mut dyn std::io::Write,
    now: &mut flexi_logger::DeferredNow,
    record: &log::Record,
) -> std::io::Result<()> {
    let message = redact(&format!("{}", record.args()));
    writeln!(
        write,
        "{} {:<5} {} {}",
        now.format("%Y-%m-%d %H:%M:%S%.3f"),
        record.level(),
        record.target(),
        message
    )
}

pub fn init() -> Result<(), String> {
    let handle = build()?;
    let slot = HANDLE.get_or_init(|| Mutex::new(None));
    let mut guard = slot.lock().unwrap_or_else(|e| e.into_inner());
    drop(guard.replace(handle));
    Ok(())
}

fn build() -> Result<LoggerHandle, String> {
    Logger::with(level_from_env())
        .log_to_file(
            FileSpec::default()
                .directory(log_dir())
                .basename(FILE_STEM)
                .suppress_timestamp()
                .suffix("log"),
        )
        .append()
        .rotate(
            Criterion::AgeOrSize(Age::Day, rotation_bytes()),
            Naming::TimestampsCustomFormat {
                current_infix: Some(FILE_INFIX),
                format: "r%Y-%m-%d_%H-%M-%S",
            },
            Cleanup::KeepLogFiles(7),
        )
        .write_mode(WriteMode::Direct)
        .format(format)
        .duplicate_to_stderr(Duplicate::Warn)
        .error_channel(ErrorChannel::DevNull)
        .panic_if_error_channel_is_broken(false)
        .start()
        .map_err(|e| e.to_string())
}

pub fn flush() {
    let slot = HANDLE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = slot.lock()
        && let Some(handle) = guard.as_ref()
    {
        handle.flush();
    }
}

pub fn shutdown() {
    let slot = HANDLE.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = slot.lock() {
        if let Some(handle) = guard.as_mut() {
            handle.shutdown();
        }
        *guard = None;
    }
}

fn platform_name() -> &'static str {
    if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        std::env::consts::OS
    }
}

fn revision() -> &'static str {
    let built = env!("VERGEN_GIT_DESCRIBE");
    if built.is_empty() { "unknown" } else { built }
}

pub fn startup_lines(config: &crate::config::Config) -> Vec<String> {
    let mut lines = vec![
        format!(
            "printfarm {} revision {} starting, {} {} {}, level {}, log {}",
            env!("CARGO_PKG_VERSION"),
            revision(),
            platform_name(),
            std::env::consts::OS,
            std::env::consts::ARCH,
            level_from_env(),
            log_path().display()
        ),
        format!(
            "paths config {} data {} queue {} history {}",
            crate::config::config_path().display(),
            crate::farm::queue_path().parent().map(|p| p.display().to_string()).unwrap_or_default(),
            crate::farm::queue_path().display(),
            crate::farm::history_path().display()
        ),
    ];
    lines.push(format!("printers configured {}", config.printers.len()));
    for p in &config.printers {
        lines.push(format!(
            "printer {} tag {} name {} link {} camera {} filament {}",
            p.id,
            p.tag,
            p.name,
            redact(&p.link.summary()),
            if p.camera.is_some() { "yes" } else { "no" },
            p.filament.as_deref().unwrap_or("-")
        ));
    }
    lines
}

pub fn startup(config: &crate::config::Config) {
    for line in startup_lines(config) {
        log::info!("{line}");
    }
    flush();
}

fn panic_message(info: &std::panic::PanicHookInfo) -> String {
    if let Some(s) = info.payload().downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = info.payload().downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown payload".into()
    }
}

pub fn install_crash_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info
            .location()
            .map(|l| format!("{}:{} {}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown place".into());
        let message = redact(&panic_message(info));
        let backtrace = std::backtrace::Backtrace::force_capture();
        log::error!("crash at {}: {}", location, message);
        log::error!("backtrace:\n{}", redact(&backtrace.to_string()));
        flush();
        previous(info);
    }));
}

pub fn tail(lines: usize) -> String {
    let path = log_path();
    let Ok(text) = std::fs::read_to_string(&path) else {
        return format!("no log yet at {}", path.display());
    };
    let keep: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    if keep.is_empty() {
        return format!("the log is empty at {}", path.display());
    }
    let start = keep.len().saturating_sub(lines);
    keep[start..].join("\n")
}
