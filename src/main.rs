use clap::{Parser, Subcommand};
use printfarm::config::Config;
use printfarm::logging::{self, LevelFilter};
use printfarm::printer::marlin;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(version, about, args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    files: Vec<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    Ports,
    Probe {
        port: String,
    },
    Info {
        file: PathBuf,
    },
    Demo {
        #[arg(long, default_value_t = 12)]
        printers: usize,
    },
    Log {
        #[arg(long, short, default_value_t = 40)]
        lines: usize,
        #[arg(long)]
        path: bool,
        #[arg(long)]
        level: Option<LevelFilter>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(Command::Log { lines, path, level }) = &cli.command {
        return run_log(*lines, *path, *level);
    }
    logging::install_crash_hook();
    if let Some(Command::Demo { printers }) = cli.command {
        return match demo(printers) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("printfarm: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let mut startup_error = None;
    let config = Config::load(&printfarm::config::config_path()).unwrap_or_else(|e| {
        startup_error = Some(e);
        Config::default()
    });
    if let Err(e) = logging::init() {
        eprintln!("printfarm: {e}");
    }
    if let Some(e) = &startup_error {
        log::error!("config: {e}");
    }
    logging::startup(&config);
    let result = match cli.command {
        None => printfarm::app::run(cli.files).map_err(|e| e.to_string()),
        Some(Command::Ports) => {
            for p in marlin::ports() {
                println!("{}  {}", p.path, p.label);
            }
            Ok(())
        }
        Some(Command::Probe { port }) => marlin::detect(&port).map(|d| {
            println!("baud      {}", d.baud);
            println!("firmware  {}", d.firmware.unwrap_or_else(|| "-".into()));
            println!("machine   {}", d.machine.unwrap_or_else(|| "-".into()));
        }),
        Some(Command::Info { file }) => {
            printfarm::gcode::scan(&file).map_err(|e| format!("{}: {e}", file.display())).map(|m| {
                println!("commands  {}", m.commands);
                println!("layers    {}", m.layers);
                if let Some(e) = m.estimate() {
                    println!("estimate  {}", printfarm::app::hms(e));
                }
                if let Some(g) = m.filament_g {
                    println!("filament  {g:.2} g");
                }
                if let Some(s) = m.slicer {
                    println!("slicer    {s}");
                }
            })
        }
        Some(Command::Demo { .. }) | Some(Command::Log { .. }) => Ok(()),
    };
    match result {
        Ok(()) => {
            logging::shutdown();
            ExitCode::SUCCESS
        }
        Err(e) => {
            log::error!("{e}");
            logging::flush();
            eprintln!("printfarm: {e}");
            logging::shutdown();
            ExitCode::FAILURE
        }
    }
}

fn run_log(lines: usize, path: bool, level: Option<LevelFilter>) -> ExitCode {
    if let Some(filter) = level {
        return match logging::store_level(filter) {
            Ok(p) => {
                println!("log level set to {filter} in {}", p.display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("printfarm: {e}");
                ExitCode::FAILURE
            }
        };
    }
    if path {
        println!("{}", logging::log_path().display());
        return ExitCode::SUCCESS;
    }
    if let Err(e) = logging::init() {
        eprintln!("printfarm: {e}");
        return ExitCode::FAILURE;
    }
    println!("{}", logging::tail(lines));
    logging::shutdown();
    ExitCode::SUCCESS
}

fn demo(printers: usize) -> Result<(), String> {
    #[cfg(unix)]
    let r = printfarm::demo::run(printers);
    #[cfg(not(unix))]
    let r = Err(format!("the demo farm needs a Unix system ({printers} printers)"));
    r
}
