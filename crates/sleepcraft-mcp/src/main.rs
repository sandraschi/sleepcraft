#![forbid(unsafe_code)]

mod mcp;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use sleepcraft_core::bus::{Command, dispatch};
use sleepcraft_core::default_db_path;
use sleepcraft_core::store::SleepStore;

#[derive(Parser)]
#[command(
    name = "sleepcraft-mcp",
    version,
    about = "SleepCraft CLI and MCP 2026-07-28 stdio server"
)]
struct Cli {
    #[arg(long, global = true)]
    db: Option<PathBuf>,

    #[arg(long, global = true, default_value_t = false)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch MCP 2026-07-28 stdio server
    Mcp,
    /// Seed a 02:00 AM Goliath demo sleep cycle with taint quarantine and REM insights
    Demo,
    /// List recent sleep cycles
    Cycles {
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Show hypnogram stages for a cycle_id
    Hypnogram { cycle_id: String },
    /// Show Morning Dream Digest proposals
    Digest {
        #[arg(long, default_value_t = 100)]
        limit: usize,
    },
    /// Human-only approval/rejection of a Morning Dream Digest proposal
    Decide {
        proposal_id: String,
        #[arg(long)]
        approve: bool,
        #[arg(long, default_value = "sandra")]
        reviewer: String,
    },
    /// Show aggregate status
    Status,
    /// Export atomic SQLite VACUUM INTO snapshot (LifeboatCraft)
    Backup { dest: PathBuf },
    /// Inspect or export bundled Agent Skills
    Skills {
        #[command(subcommand)]
        action: SkillAction,
    },
}

#[derive(Subcommand)]
enum SkillAction {
    List,
    Show {
        name: String,
    },
    Export {
        #[arg(long)]
        to: PathBuf,
        #[arg(long, default_value_t = false)]
        force: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let db_path = cli.db.unwrap_or_else(default_db_path);
    let mut store = match SleepStore::open(&db_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!(
                "[sleepcraft-mcp] failed to open db {}: {e}",
                db_path.display()
            );
            return ExitCode::FAILURE;
        }
    };

    if matches!(cli.command, Commands::Mcp) {
        return match mcp::run_mcp_stdio(&mut store) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("[sleepcraft-mcp] stdio error: {e}");
                ExitCode::FAILURE
            }
        };
    }

    let cmd = match cli.command {
        Commands::Demo => Command::SeedDemo,
        Commands::Cycles { limit } => Command::ListCycles { limit: Some(limit) },
        Commands::Hypnogram { cycle_id } => Command::GetHypnogram { cycle_id },
        Commands::Digest { limit } => Command::GetDigest { limit: Some(limit) },
        Commands::Decide {
            proposal_id,
            approve,
            reviewer,
        } => Command::DecideProposal {
            proposal_id,
            approve,
            reviewer,
            is_human: true,
        },
        Commands::Status => Command::Status,
        Commands::Backup { dest } => Command::BackupSnapshot {
            dest_path: dest.to_string_lossy().to_string(),
        },
        Commands::Skills { action } => match action {
            SkillAction::List => Command::SkillRead { name: None },
            SkillAction::Show { name } => Command::SkillRead { name: Some(name) },
            SkillAction::Export { to, force } => {
                match sleepcraft_core::skills::export_skills(&to, force) {
                    Ok(paths) => {
                        for p in paths {
                            println!("{p}");
                        }
                        return ExitCode::SUCCESS;
                    }
                    Err(e) => {
                        eprintln!("[sleepcraft-mcp] skills export failed: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
        },
        Commands::Mcp => return ExitCode::SUCCESS,
    };

    let res = dispatch(&mut store, cmd);
    let has_err = res.get("error").is_some();
    let rendered = if cli.json {
        serde_json::to_string(&res)
    } else {
        serde_json::to_string_pretty(&res)
    };
    match rendered {
        Ok(s) => println!("{s}"),
        Err(e) => {
            eprintln!("[sleepcraft-mcp] format error: {e}");
            return ExitCode::FAILURE;
        }
    }
    if has_err {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
