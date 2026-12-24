use clap::{Parser, Subcommand};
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
        if let Some(filter) = level {
            match logging::store_level(*filter) {
                Ok(p) => println!("log level set to {filter} in {}", p.display()),
                Err(e) => {
                    eprintln!("printfarm: {e}");
                    return ExitCode::FAILURE;
                }
            }
            return ExitCode::SUCCESS;
        }
        if *path {
            println!("{}", logging::log_path().display());
            return ExitCode::SUCCESS;
        }
        if let Err(e) = logging::init() {
            eprintln!("printfarm: {e}");
            return ExitCode::FAILURE;
        }
        println!("{}", logging::tail(*lines));
        logging::shutdown();
        return ExitCode::SUCCESS;
    }
    logging::install_crash_hook();
    let mut startup_error = None;
    let config = printfarm::config::Config::load(&printfarm::config::config_path()).unwrap_or_else(|e| {
        startup_error = Some(e);
        printfarm::config::Config::default()
    });
    if let Err(e) = logging::init() {
        eprintln!("printfarm: {e}");
    }
    if let Some(e) = &startup_error {
        log::error!("config: {e}");
    }
    logging::startup(&config);
    let cli_result = match cli.command {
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
        Some(Command::Demo { printers }) => {
            #[cfg(unix)]
            let r = printfarm::demo::run(printers);
            #[cfg(not(unix))]
            let r = Err(format!("the demo farm needs a Unix system ({printers} printers)"));
            r
        }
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
        Some(Command::Log { .. }) => Ok(()),
    };
    match cli_result {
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
