//! domlyctl — DomlyOS control-plane CLI & config compiler.
//!
//! This is the binary entry point. It parses CLI arguments and dispatches to
//! the appropriate handler.

use std::path::PathBuf;
use std::process;

use clap::Parser;
use domlyctl::cli::{Cli, Command};
use domlyctl::error::Result;
use domlyctl::orchestrator::{AiManager, DataWorkspace, GpuManager, PodManager, PowerManager, SystemHealth};
use domlyctl::runner::SystemCommandRunner;
use domlyctl::secret::{SecretStore, SopsBackend};
use domlyctl::theme::ThemeCompiler;

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run(cli) {
        eprintln!("error: {e}");
        process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    let runner = SystemCommandRunner;

    match cli.command {
        Command::Data(data_cmd) => match data_cmd {
            domlyctl::cli::DataCommand::Init { root } => {
                let workspace = DataWorkspace::new(root);
                workspace.init()?;
                println!("Initialized data workspace.");
                Ok(())
            }
        },

        Command::Secret(secret_cmd) => match secret_cmd {
            domlyctl::cli::SecretCommand::Init { path } => {
                let runner = SystemCommandRunner;
                let store = SecretStore::new(Box::new(SopsBackend::new(Box::new(runner))), Box::new(SystemCommandRunner), ".sops.yaml");
                store.init(&path)?;
                println!("initialized secret store at {}", path.display());
                Ok(())
            }
            domlyctl::cli::SecretCommand::List { path } => {
                let runner = SystemCommandRunner;
                let store = SecretStore::new(Box::new(SopsBackend::new(Box::new(runner))), Box::new(SystemCommandRunner), ".sops.yaml").with_secret_path(&path);
                let keys = store.list_keys()?;
                for key in keys {
                    println!("{key}");
                }
                Ok(())
            }
            domlyctl::cli::SecretCommand::Rotate { key, path } => {
                let runner = SystemCommandRunner;
                let store = SecretStore::new(Box::new(SopsBackend::new(Box::new(runner))), Box::new(SystemCommandRunner), ".sops.yaml").with_secret_path(&path);
                store.rotate(&key, &path)?;
                println!("rotated secret: {key}");
                Ok(())
            }
            domlyctl::cli::SecretCommand::Exec { command, env, path } => {
                let env_map = Command::parse_env_vars(&env);
                let store = SecretStore::new(Box::new(SopsBackend::new(Box::new(runner))), Box::new(SystemCommandRunner), ".sops.yaml").with_secret_path(path);
                let result = store.exec(&command, &env_map)?;
                if !result.stderr.is_empty() {
                    eprintln!("{}", result.stderr);
                }
                process::exit(result.status.unwrap_or(0));
            }
        },

        Command::Gpu(gpu_cmd) => match gpu_cmd {
            domlyctl::cli::GpuCommand::Claim { index } => {
                let manager = GpuManager::new(Box::new(runner));
                let status = manager.claim(index)?;
                println!("gpu index {index}: claimed ({} MiB VRAM used)", status.used_vram_mib);
                Ok(())
            }
            domlyctl::cli::GpuCommand::Release { index } => {
                let manager = GpuManager::new(Box::new(runner));
                let status = manager.release(index)?;
                println!("gpu index {index}: released ({} MiB VRAM used)", status.used_vram_mib);
                Ok(())
            }
            domlyctl::cli::GpuCommand::Status { index } => {
                let manager = GpuManager::new(Box::new(runner));
                let status = manager.query(index)?;
                println!("gpu index {}: {} ({} MiB used / {} MiB total, {}% utilization)", status.index, status.model, status.used_vram_mib, status.total_vram_mib, status.utilization_percent);
                Ok(())
            }
        },

        Command::Pod(pod_cmd) => match pod_cmd {
            domlyctl::cli::PodCommand::Up { template } => {
                let manager = PodManager::new(Box::new(runner));
                let status = manager.up(&template)?;
                println!("pod {name} started ({ports})", name = status.name, ports = status.ports.iter().map(|p| format!("127.0.0.1:{p}")).collect::<Vec<_>>().join(", "));
                Ok(())
            }
            domlyctl::cli::PodCommand::Down { name } => {
                let manager = PodManager::new(Box::new(runner));
                manager.down(&name)?;
                println!("pod {name} stopped");
                Ok(())
            }
            domlyctl::cli::PodCommand::List => {
                let manager = PodManager::new(Box::new(runner));
                let pods = manager.list()?;
                if pods.is_empty() {
                    println!("no running pods");
                } else {
                    for pod in pods {
                        println!("{} ({})", pod.name, pod.ports.iter().map(|p| format!("127.0.0.1:{p}")).collect::<Vec<_>>().join(", "));
                    }
                }
                Ok(())
            }
        },

        Command::Theme(theme_cmd) => match theme_cmd {
            domlyctl::cli::ThemeCommand::Apply { tokens, output, dry_run } => {
                let token_dir = tokens.unwrap_or_else(|| {
                    dirs::config_dir().unwrap_or_else(|| PathBuf::from("."))
                        .join("domly")
                        .join("themes")
                        .join("active")
                });

                let compiler = ThemeCompiler::new(token_dir, output.unwrap_or_else(|| {
                    dirs::config_dir().unwrap_or_else(|| PathBuf::from("."))
                        .join("domly")
                        .join("generated")
                }));

                let report = compiler.compile()?;
                if dry_run {
                    println!("dry-run mode: no configs written");
                    println!("token directory: {}", report.token_dir);
                    println!("output directory: {}", report.output_dir);
                } else {
                    println!("compiled {} theme configurations", report.written.len());
                }
                Ok(())
            }
        },

        Command::Ai(ai_cmd) => match ai_cmd {
            domlyctl::cli::AiCommand::Recommend => {
                let manager = AiManager::new(Box::new(runner));
                let recommendations = manager.recommend()?;
                if recommendations.is_empty() {
                    println!("no recommendations available");
                } else {
                    println!("recommended models:");
                    for rec in recommendations {
                        println!("  {} ({} quant, {} MiB VRAM, {} GiB RAM min)", rec.model, rec.quant, rec.recommended_vram_mib, rec.min_ram_gib);
                    }
                }
                Ok(())
            }
            domlyctl::cli::AiCommand::Install { model } => {
                let manager = AiManager::new(Box::new(runner));
                let installed = manager.install(&model)?;
                println!("installed model: {}", installed.name);
                println!("quantization: {}", installed.quant);
                println!("path: {}", installed.path);
                Ok(())
            }
            domlyctl::cli::AiCommand::List => {
                let manager = AiManager::new(Box::new(runner));
                let models = manager.list()?;
                if models.is_empty() {
                    println!("no AI models installed");
                } else {
                    println!("installed models:");
                    for model in models {
                        println!("  {} ({} quant, {} MiB)", model.name, model.quant, model.size_bytes / 1_000_000_000);
                    }
                }
                Ok(())
            }
            domlyctl::cli::AiCommand::Remove { model } => {
                let manager = AiManager::new(Box::new(runner));
                manager.remove(&model)?;
                println!("removed model: {model}");
                Ok(())
            }
            domlyctl::cli::AiCommand::Start => {
                let manager = AiManager::new(Box::new(runner));
                manager.start()?;
                println!("AI runtime started");
                Ok(())
            }
            domlyctl::cli::AiCommand::Stop => {
                let manager = AiManager::new(Box::new(runner));
                manager.stop()?;
                println!("AI runtime stopped");
                Ok(())
            }
            domlyctl::cli::AiCommand::Status => {
                let manager = AiManager::new(Box::new(runner));
                let status = manager.status()?;
                println!("AI runtime: {}", if status.supervisor_active { "active" } else { "inactive" });
                println!("models loaded: {}", status.models_loaded);
                Ok(())
            }
            domlyctl::cli::AiCommand::IdleUnload => {
                let manager = AiManager::new(Box::new(runner));
                manager.idle_unload()?;
                println!("idle models unloaded");
                Ok(())
            }
        },

        Command::System(system_cmd) => match system_cmd {
            domlyctl::cli::SystemCommand::Health => {
                let health = SystemHealth::new(Box::new(runner));
                let report = health.health()?;
                println!("system health:");
                println!("  total RAM: {} MiB", report.total_ram_mib);
                println!("  available RAM: {} MiB", report.available_ram_mib);
                println!("  swap used: {} MiB / {} MiB", report.used_swap_mib, report.total_swap_mib);
                println!("  AI supervisor: {}", if report.ai_supervisor_active { "active" } else { "inactive" });
                println!("  GPU claimed: {}", if report.gpu_claimed { "yes" } else { "no" });
                Ok(())
            }

            domlyctl::cli::SystemCommand::Power => {
                let manager = PowerManager::new(Box::new(runner));
                let state = manager.state()?;
                println!("power state:");
                println!("  battery: {}", if state.on_battery { "discharging" } else { "ac" });
                println!("  power-saver: {}", if state.power_saver_active { "active" } else { "inactive" });
                println!("  renderer: {}", if state.software_renderer { "software" } else { "hardware" });
                println!("  active profile: {}", state.active_profile);
                Ok(())
            }
        },
    }
}