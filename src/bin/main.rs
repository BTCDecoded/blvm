//! BLVM - Bitcoin Low-Level Virtual Machine Node
//!
//! Main entry point for the Bitcoin Commons BLVM node binary.
//! This binary starts a full Bitcoin node using the blvm-node library.

use anyhow::{Context, Result};
use blvm_node::ProtocolVersion;
use blvm_node::config::NodeConfig;
use blvm_node::node::Node as ReferenceNode;
use clap::{Parser, Subcommand, ValueEnum};
use serde_json::{Value, json};
use std::env;
use std::io::Write;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tracing::{error, info, warn};

#[derive(Parser)]
#[command(name = "blvm", version, about = "Bitcoin Commons BLVM — Bitcoin node", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// Network to connect to
    #[arg(short, long, value_enum)]
    network: Option<Network>,

    /// RPC server address (default depends on --network when omitted)
    #[arg(short, long)]
    rpc_addr: Option<SocketAddr>,

    /// P2P listen address (default depends on --network: 8333/18333/18444)
    #[arg(short, long)]
    listen_addr: Option<SocketAddr>,

    /// Data directory (CLI overrides ENV and config; default ./data when not specified)
    #[arg(short, long)]
    data_dir: Option<String>,

    /// Configuration file path (TOML or JSON)
    #[arg(short, long)]
    config: Option<PathBuf>,

    /// Enable verbose logging
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Feature flags (runtime-configurable features)
    #[command(flatten)]
    features: FeatureFlags,

    /// Advanced configuration options
    #[command(flatten)]
    advanced: AdvancedConfig,

    /// Do not auto-migrate from a Bitcoin Core datadir on start
    #[arg(long)]
    no_auto_migrate: bool,

    /// BLVM store path when auto-migrating from Core (default: `<datadir>/blvm`)
    #[arg(long, value_name = "PATH")]
    migrate_destination: Option<String>,

    /// Migrate from Core datadir and exit without starting the node
    #[cfg(feature = "rocksdb")]
    #[arg(long)]
    migrate_core_only: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Start the node (default)
    Start,
    /// Show comprehensive node status
    Status {
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Health check (exit code 0 if healthy)
    Health {
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Show version and build information
    Version,
    /// Show blockchain information
    Chain {
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Show connected peers
    Peers {
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Show network information
    Network {
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Show sync status
    Sync {
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Configuration management
    Config {
        #[command(subcommand)]
        subcommand: ConfigCommand,
    },
    /// Direct RPC call
    Rpc {
        /// RPC method name
        method: String,
        /// RPC parameters (JSON array)
        #[arg(default_value = "[]")]
        params: String,
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Module lifecycle (load, unload, reload, list)
    Module {
        #[command(subcommand)]
        subcommand: ModuleCommand,
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Migration and data conversion tools
    #[cfg(feature = "rocksdb")]
    Migrate {
        #[command(subcommand)]
        subcommand: MigrateCommand,
    },
    /// Print config file path for a module (works offline)
    ConfigPath {
        /// Module name (e.g. datum, stratum-v2, mesh)
        module: String,
    },
    /// Load a module at runtime (node must be running)
    Load {
        /// Module name
        module: String,
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Unload a module at runtime (node must be running)
    Unload {
        /// Module name
        module: String,
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Reload a module at runtime (node must be running)
    Reload {
        /// Module name
        module: String,
        /// RPC server address (overrides config)
        #[arg(long)]
        rpc_addr: Option<SocketAddr>,
    },
    /// Dynamic module commands (e.g. blvm sync-policy list) from getmoduleclispecs
    #[command(external_subcommand)]
    ModuleCli(Vec<String>),
}

#[cfg(feature = "rocksdb")]
#[derive(Subcommand)]
enum MigrateCommand {
    /// Migrate Bitcoin Core data directory to BLVM format
    Core {
        /// Bitcoin Core data directory (default: auto-detect)
        #[arg(short, long)]
        source: Option<String>,
        /// Destination directory for BLVM database
        #[arg(short, long, required = true)]
        destination: String,
        /// Network type (mainnet, testnet, regtest, signet)
        #[arg(short, long, default_value = "mainnet")]
        network: String,
        /// Verify migrated data
        #[arg(short, long)]
        verify: bool,
        /// Verbose output
        #[arg(short, long)]
        verbose: bool,
    },
}

#[derive(Subcommand)]
enum ModuleCommand {
    /// Load a module at runtime (hot load)
    Load {
        /// Module name
        name: String,
    },
    /// Unload a module at runtime (hot unload)
    Unload {
        /// Module name
        name: String,
    },
    /// Reload a module at runtime (hot reload)
    Reload {
        /// Module name
        name: String,
    },
    /// List loaded modules
    List,
}

#[derive(Subcommand)]
enum ConfigCommand {
    /// Show loaded configuration
    Show,
    /// Validate configuration file
    Validate {
        /// Configuration file path
        path: Option<PathBuf>,
    },
    /// Show configuration file path
    Path,
    /// List deployment profiles. `minimal-hardened` is the default. `local` is an overlay and is applied.
    Profiles,
    /// Set config value(s). Use dotted keys for primary and module config.
    /// Examples: storage.data_dir=./data, modules.blvm-stratum-v2.listen_addr=127.0.0.1:3333
    Set {
        /// One or more key=value assignments
        #[arg(required = true, value_name = "KEY=VALUE")]
        assignments: Vec<String>,
    },
    /// Convert Bitcoin Core bitcoin.conf to blvm.toml
    ConvertCore {
        /// Bitcoin Core config file (bitcoin.conf)
        input: PathBuf,
        /// Output path (default: blvm.toml). The node loads blvm.toml, not config.toml.
        #[arg(default_value = "blvm.toml")]
        output: PathBuf,
        /// Verbose output
        #[arg(short, long)]
        verbose: bool,
    },
}

#[derive(Parser, Debug, Clone, Default)]
#[group(id = "features")]
struct FeatureFlags {
    /// Enable Stratum V2 mining (requires compile-time feature)
    #[arg(long)]
    enable_stratum_v2: bool,

    /// Enable BIP158 block filtering (requires compile-time feature)
    #[arg(long)]
    enable_bip158: bool,

    /// Enable Dandelion++ privacy relay (requires compile-time feature)
    #[arg(long)]
    enable_dandelion: bool,

    /// Enable signature operations counting (requires compile-time feature)
    #[arg(long)]
    enable_sigop: bool,

    /// Disable Stratum V2 mining
    #[arg(long)]
    disable_stratum_v2: bool,

    /// Disable BIP158 block filtering
    #[arg(long)]
    disable_bip158: bool,

    /// Disable Dandelion++ privacy relay
    #[arg(long)]
    disable_dandelion: bool,

    /// Disable signature operations counting
    #[arg(long)]
    disable_sigop: bool,
}

/// Advanced configuration options (CLI overrides)
#[derive(Parser, Debug, Clone, Default)]
#[group(id = "advanced")]
struct AdvancedConfig {
    /// Assume-valid: skip script verification for blocks before this height or block hash.
    /// Use -assumevalid=0 or -noassumevalid to disable.
    /// Value: decimal height (e.g. 700000) or 64-char block hash (hex).
    #[arg(long, value_name = "HEIGHT_OR_HASH")]
    assumevalid: Option<String>,

    /// Disable assume-valid (validate all blocks). Same as -assumevalid=0.
    #[arg(long)]
    noassumevalid: bool,

    /// AssumeUTXO: load UTXO snapshot at block hash for fast sync.
    /// Block hash must be 64 hex chars. Snapshot file must exist.
    #[arg(long, value_name = "BLOCKHASH")]
    assumeutxo: Option<String>,

    /// Desired outbound connections. Sets network_timing.target_peer_count
    /// (default 8 once that table exists). This is not the outbound cap:
    /// max_peers defaults to 100, and BLVM_NODE_MAX_PEERS overrides that cap.
    #[arg(long)]
    target_peer_count: Option<usize>,

    /// Async request timeout in seconds (default: 300)
    #[arg(long)]
    async_request_timeout: Option<u64>,

    /// Module max CPU usage percentage (default: 50)
    #[arg(long)]
    module_max_cpu_percent: Option<u32>,

    /// Module max memory in bytes (default: 536870912 = 512MB)
    #[arg(long)]
    module_max_memory_bytes: Option<u64>,

    /// Enable Hashcover (BIP 360 P2MR + OP_CHECKSHRINCS*) starting at this block height.
    /// Defaults to height 1 on Regtest and disabled on other networks; Mainnet also requires --allow-mainnet-experimental.
    #[arg(long, value_name = "HEIGHT")]
    hashcover_activation_height: Option<u64>,

    /// Enable Hashstone (Hashcover + P-521 tapscript CHECKSIG) starting at this block height.
    /// Disabled on every network until set; Mainnet also requires --allow-mainnet-experimental.
    #[arg(long, value_name = "HEIGHT")]
    hashstone_activation_height: Option<u64>,

    /// Enable PANIC (BIP360 + CHECKSIGMUX + SHRINCS flag 0x03) starting at this block height.
    /// Disabled on every network until set; Mainnet also requires --allow-mainnet-experimental.
    #[arg(long, value_name = "HEIGHT")]
    panic_activation_height: Option<u64>,

    /// Explicit opt-in required to activate experimental soft forks (such as Hashcover) on Mainnet.
    #[arg(long)]
    allow_mainnet_experimental: bool,

    /// Maximum standard tapscript witness data item size in bytes (80..=6000, default: 80).
    /// When Hashcover is active, OP_CHECKSHRINCS* tapscripts automatically allow up to 5,778 bytes.
    #[arg(long, value_name = "BYTES")]
    max_standard_tapscript_stack_item_size: Option<usize>,
}

#[derive(Clone, Debug, ValueEnum)]
enum Network {
    /// Regression testing network (default, safe for development)
    Regtest,
    /// Bitcoin test network
    Testnet,
    /// Bitcoin signet (BIP325 test network)
    Signet,
    /// SHRINCSnet custom signet (Hashcover). Not the public signet.
    Shrincsnet,
    /// Bitcoin testnet4 (BIP94)
    Testnet4,
    /// Bitcoin mainnet (use with caution)
    Mainnet,
}

impl From<Network> for ProtocolVersion {
    fn from(network: Network) -> Self {
        match network {
            Network::Regtest => ProtocolVersion::Regtest,
            Network::Signet | Network::Shrincsnet => ProtocolVersion::Signet,
            Network::Testnet4 => ProtocolVersion::Testnet4,
            Network::Testnet => ProtocolVersion::Testnet3,
            Network::Mainnet => ProtocolVersion::BitcoinV1,
        }
    }
}

// Cap Tokio worker threads. IBD is CPU-bound in validation OS threads, not async I/O.
// Default num_cpus() workers share allocator arenas with those threads; under mimalloc
// that produced abandoned pages and large RSS. production builds now default to jemalloc
// (background purge), but extra Tokio workers still add arena/churn cost. 4 threads are
// enough for peer I/O; keep the heavy work on dedicated OS threads.
#[tokio::main(worker_threads = 4)]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Subscriber before build_final_config, which logs while it loads.
    // First pass is the file's [logging] table only. Full merge follows.
    let logging = preview_logging(&cli);
    blvm_node::utils::init_node_logging(logging.as_ref(), cli.verbose);

    // Handle subcommands
    match cli.command {
        Some(Command::Status { rpc_addr }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            handle_status(rpc_addr, &config, &data_dir).await
        }
        Some(Command::Health { rpc_addr }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            handle_health(rpc_addr, &config, &data_dir).await
        }
        Some(Command::Version) => handle_version(),
        Some(Command::Chain { rpc_addr }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            handle_chain(rpc_addr, &config, &data_dir).await
        }
        Some(Command::Peers { rpc_addr }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            handle_peers(rpc_addr, &config, &data_dir).await
        }
        Some(Command::Network { rpc_addr }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            handle_network(rpc_addr, &config, &data_dir).await
        }
        Some(Command::Sync { rpc_addr }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            handle_sync(rpc_addr, &config, &data_dir).await
        }
        Some(Command::Config { ref subcommand }) => match subcommand {
            ConfigCommand::Profiles => handle_config_profiles(),
            other => {
                let (config, _, _, _, _) = build_final_config(&cli)?;
                match other {
                    ConfigCommand::Show => handle_config_show(&config),
                    ConfigCommand::Validate { path } => {
                        handle_config_validate(path.clone(), &cli.config)
                    }
                    ConfigCommand::Path => handle_config_path(&cli.config),
                    ConfigCommand::Set { assignments } => {
                        handle_config_set(&cli.config, assignments)
                    }
                    ConfigCommand::ConvertCore {
                        input,
                        output,
                        verbose,
                    } => {
                        blvm_node::cli::run_config_convert_core(input, output, *verbose)?;
                        Ok(())
                    }
                    ConfigCommand::Profiles => handle_config_profiles(),
                }
            }
        },
        #[cfg(feature = "rocksdb")]
        Some(Command::Migrate { ref subcommand }) => match subcommand {
            MigrateCommand::Core {
                source,
                destination,
                network,
                verify,
                verbose,
            } => {
                use blvm_node::storage::bitcoin_detection::CoreDataNetwork;
                let network_parsed: CoreDataNetwork = network
                    .parse()
                    .map_err(|e: String| anyhow::anyhow!("Invalid network: {e}"))?;
                let source_path = source.as_ref().map(std::path::PathBuf::from);
                blvm_node::cli::run_migrate_core_cli(
                    source_path,
                    std::path::PathBuf::from(destination),
                    network_parsed,
                    *verify,
                    *verbose,
                )?;
                Ok(())
            }
        },
        Some(Command::Rpc {
            ref method,
            ref params,
            rpc_addr,
        }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            let params: Value = serde_json::from_str(params).context("Invalid JSON parameters")?;
            handle_rpc(rpc_addr, method, params, &config, &data_dir).await
        }
        Some(Command::Module {
            ref subcommand,
            rpc_addr,
        }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            handle_module(rpc_addr, subcommand, &config, &data_dir).await
        }
        Some(Command::ConfigPath { ref module }) => {
            let (config, data_dir, _, _, _) = build_final_config(&cli)?;
            handle_module_config_path(module, &config, &data_dir)
        }
        Some(Command::Load {
            ref module,
            rpc_addr,
        }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            handle_module(
                rpc_addr,
                &ModuleCommand::Load {
                    name: module.clone(),
                },
                &config,
                &data_dir,
            )
            .await
        }
        Some(Command::Unload {
            ref module,
            rpc_addr,
        }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            handle_module(
                rpc_addr,
                &ModuleCommand::Unload {
                    name: module.clone(),
                },
                &config,
                &data_dir,
            )
            .await
        }
        Some(Command::Reload {
            ref module,
            rpc_addr,
        }) => {
            let (config, data_dir, _, resolved_rpc, _) = build_final_config(&cli)?;
            let rpc_addr = rpc_addr.unwrap_or(resolved_rpc);
            handle_module(
                rpc_addr,
                &ModuleCommand::Reload {
                    name: module.clone(),
                },
                &config,
                &data_dir,
            )
            .await
        }
        Some(Command::ModuleCli(ref args)) => {
            let (config, data_dir, _, rpc_addr, _) = build_final_config(&cli)?;
            handle_module_cli(rpc_addr, args, &config, &data_dir).await
        }
        None | Some(Command::Start) => {
            // Start node (default behavior)
            let (config, data_dir, listen_addr, rpc_addr, network) = build_final_config(&cli)?;

            #[cfg(feature = "rocksdb")]
            if cli.migrate_core_only {
                let mut config = config;
                use blvm_node::storage::Storage;
                if !blvm_node::storage::bitcoin_detection::BitcoinCoreDetection::is_core_layout_at(
                    std::path::Path::new(&data_dir),
                ) {
                    anyhow::bail!(
                        "--migrate-core-only requires a Bitcoin Core datadir at {data_dir}"
                    );
                }
                if let Some(storage) = config.storage.as_mut() {
                    storage.auto_migrate_core = true;
                } else {
                    config.storage = Some(blvm_node::config::StorageConfig {
                        auto_migrate_core: true,
                        ..Default::default()
                    });
                }
                let protocol_version: ProtocolVersion = network.into();
                let store = Storage::prepare_node_store_from_protocol(
                    &data_dir,
                    protocol_version,
                    config.storage.as_ref(),
                )?;
                info!("Core migration complete. BLVM store at {}", store.display());
                return Ok(());
            }

            let rpc_bind = config.rpc_addr.unwrap_or(rpc_addr);
            info!("Starting Bitcoin Commons BLVM Node");
            for line in blvm_node::config::profiles::operator_start_lines(&config, &data_dir) {
                info!("{line}");
            }

            unsafe {
                std::env::set_var("DATA_DIR", &data_dir);
            }

            let protocol_version: ProtocolVersion = network.into();
            let mut node = match ReferenceNode::with_storage_config(
                &data_dir,
                listen_addr,
                rpc_bind,
                Some(protocol_version),
                config.storage.as_ref(),
            ) {
                Ok(node) => node,
                Err(e) => {
                    error!("Failed to create node: {}", e);
                    return Err(e);
                }
            };

            node = node
                .with_config(config.clone())
                .map_err(|e| anyhow::anyhow!("Failed to apply config: {e}"))?;

            #[cfg(feature = "wasm-modules")]
            {
                node = node.with_wasm_loader(std::sync::Arc::new(blvm_sdk::BlvmSdkWasmLoader));
            }

            // with_modules_from_config takes ownership, so we need to handle it carefully
            node = match node.with_modules_from_config(&config) {
                Ok(n) => n,
                Err(e) => {
                    warn!(
                        "Failed to configure modules: {}. Continuing without modules.",
                        e
                    );
                    // If it fails, we can't recover the node since with_modules_from_config consumes it
                    // We need to return an error - the node has been consumed
                    return Err(anyhow::anyhow!("Failed to configure modules: {e}"));
                }
            };

            // Pin the node future so we can poll it again after a signal without
            // dropping it (dropping would orphan the IBD validation thread and skip the
            // final watermark flush).
            let mut node_fut = std::pin::pin!(node.start());
            let mut shutdown_rx = blvm_node::utils::create_shutdown_receiver();
            let mut shutdown_initiated = false;

            loop {
                if shutdown_initiated {
                    // Signal received: give the node enough time to drain (IBD watermark / LMDB
                    // flush when active, otherwise run-loop exit + storage flush).
                    let shutdown_timeout = shutdown_timeout_duration();
                    match tokio::time::timeout(shutdown_timeout, &mut node_fut).await {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => {
                            // IBD_STOP_REQUESTED causes the validation loop to exit before
                            // reaching `effective_end_height`; that surfaces as an error
                            // with the word "shutdown" or "disconnected".  Treat it as a
                            // clean stop rather than a hard failure.
                            let msg = e.to_string();
                            if msg.contains("shutdown")
                                || msg.contains("disconnected")
                                || msg.contains("Graceful")
                            {
                                info!("Node exited cleanly after shutdown signal");
                            } else {
                                error!("Node error after shutdown: {}", e);
                                return Err(e);
                            }
                        }
                        Err(_elapsed) => {
                            error!(
                                "Graceful shutdown timed out after {} s — forcing non-zero exit",
                                shutdown_timeout.as_secs()
                            );
                            std::process::exit(1);
                        }
                    }
                    break;
                }

                if *shutdown_rx.borrow() {
                    info!("Shutdown signal received — waiting for node to stop…");
                    shutdown_initiated = true;
                    continue;
                }

                tokio::select! {
                    result = &mut node_fut => {
                        if let Err(e) = result {
                            error!("Node error: {}", e);
                            return Err(e);
                        }
                        break;
                    }
                    Ok(()) = shutdown_rx.changed() => {
                        if *shutdown_rx.borrow() {
                            info!("Shutdown signal received — waiting for node to stop…");
                            shutdown_initiated = true;
                        }
                    }
                }
            }

            Ok(())
        }
    }
}

/// Environment variable overrides
#[derive(Debug, Clone, Default)]
struct EnvOverrides {
    data_dir: Option<String>,
    network: Option<String>,
    listen_addr: Option<SocketAddr>,
    rpc_addr: Option<SocketAddr>,
    max_peers: Option<usize>,
    transport: Option<String>,
    // Feature flags
    stratum_v2: Option<bool>,
    dandelion: Option<bool>,
    bip158: Option<bool>,
    sigop: Option<bool>,
    // Network timing config
    target_peer_count: Option<usize>,
    peer_connection_delay: Option<u64>,
    max_addresses_from_dns: Option<usize>,
    // Request timeout config
    async_request_timeout: Option<u64>,
    utxo_commitment_timeout: Option<u64>,
    request_cleanup_interval: Option<u64>,
    pending_request_max_age: Option<u64>,
    // Module resource limits config
    module_max_cpu_percent: Option<u32>,
    module_max_memory_bytes: Option<u64>,
    module_max_file_descriptors: Option<u32>,
    module_max_child_processes: Option<u32>,
    module_startup_wait_millis: Option<u64>,
    module_socket_timeout: Option<u64>,
    module_socket_check_interval: Option<u64>,
    module_socket_max_attempts: Option<usize>,
    /// BIP325 signet challenge script override (hex)
    signet_challenge: Option<String>,
}

impl EnvOverrides {
    /// Load configuration from environment variables
    fn from_env() -> Self {
        Self {
            data_dir: env::var("BLVM_DATA_DIR").ok(),
            network: env::var("BLVM_NETWORK").ok(),
            listen_addr: env::var("BLVM_LISTEN_ADDR")
                .ok()
                .and_then(|s| s.parse().ok()),
            rpc_addr: env::var("BLVM_RPC_ADDR").ok().and_then(|s| s.parse().ok()),
            max_peers: env::var("BLVM_NODE_MAX_PEERS")
                .ok()
                .and_then(|s| s.parse().ok()),
            transport: env::var("BLVM_NODE_TRANSPORT").ok(),
            // Feature flags
            stratum_v2: env::var("BLVM_NODE_FEATURES_STRATUM_V2")
                .ok()
                .and_then(|s| s.parse().ok()),
            dandelion: env::var("BLVM_NODE_FEATURES_DANDELION")
                .ok()
                .and_then(|s| s.parse().ok()),
            bip158: env::var("BLVM_NODE_FEATURES_BIP158")
                .ok()
                .and_then(|s| s.parse().ok()),
            sigop: env::var("BLVM_NODE_FEATURES_SIGOP")
                .ok()
                .and_then(|s| s.parse().ok()),
            // Network timing config
            target_peer_count: blvm_node::config::target_peer_count_from_env(
                env::var("BLVM_NETWORK_TARGET_PEER_COUNT").ok().as_deref(),
                env::var("BLVM_TARGET_OUTBOUND_PEERS").ok().as_deref(),
            ),
            peer_connection_delay: env::var("BLVM_NETWORK_PEER_CONNECTION_DELAY")
                .ok()
                .and_then(|s| s.parse().ok()),
            max_addresses_from_dns: env::var("BLVM_NETWORK_MAX_ADDRESSES_FROM_DNS")
                .ok()
                .and_then(|s| s.parse().ok()),
            // Request timeout config
            async_request_timeout: env::var("BLVM_REQUEST_ASYNC_TIMEOUT")
                .ok()
                .and_then(|s| s.parse().ok()),
            utxo_commitment_timeout: env::var("BLVM_REQUEST_UTXO_COMMITMENT_TIMEOUT")
                .ok()
                .and_then(|s| s.parse().ok()),
            request_cleanup_interval: env::var("BLVM_REQUEST_CLEANUP_INTERVAL")
                .ok()
                .and_then(|s| s.parse().ok()),
            pending_request_max_age: env::var("BLVM_REQUEST_PENDING_MAX_AGE")
                .ok()
                .and_then(|s| s.parse().ok()),
            // Module resource limits config
            module_max_cpu_percent: env::var("BLVM_MODULE_MAX_CPU_PERCENT")
                .ok()
                .and_then(|s| s.parse().ok()),
            module_max_memory_bytes: env::var("BLVM_MODULE_MAX_MEMORY_BYTES")
                .ok()
                .and_then(|s| s.parse().ok()),
            module_max_file_descriptors: env::var("BLVM_MODULE_MAX_FILE_DESCRIPTORS")
                .ok()
                .and_then(|s| s.parse().ok()),
            module_max_child_processes: env::var("BLVM_MODULE_MAX_CHILD_PROCESSES")
                .ok()
                .and_then(|s| s.parse().ok()),
            module_startup_wait_millis: env::var("BLVM_MODULE_STARTUP_WAIT_MILLIS")
                .ok()
                .and_then(|s| s.parse().ok()),
            module_socket_timeout: env::var("BLVM_MODULE_SOCKET_TIMEOUT")
                .ok()
                .and_then(|s| s.parse().ok()),
            module_socket_check_interval: env::var("BLVM_MODULE_SOCKET_CHECK_INTERVAL")
                .ok()
                .and_then(|s| s.parse().ok()),
            module_socket_max_attempts: env::var("BLVM_MODULE_SOCKET_MAX_ATTEMPTS")
                .ok()
                .and_then(|s| s.parse().ok()),
            signet_challenge: env::var("BLVM_SIGNET_CHALLENGE").ok(),
        }
    }
}

/// Find config file in standard locations
fn preview_logging(cli: &Cli) -> Option<blvm_node::config::LoggingConfig> {
    let path = find_config_file(&cli.config)?;
    NodeConfig::from_file(&path).ok()?.logging
}

fn resolve_rpc_addr(
    cli: Option<SocketAddr>,
    env_addr: Option<SocketAddr>,
    file_addr: Option<SocketAddr>,
    network: &Network,
) -> SocketAddr {
    cli.or(env_addr)
        .or(file_addr)
        .unwrap_or_else(|| blvm::default_rpc_addr_for_network(network_from_cli_enum(network)))
}

fn find_config_file(cli_config: &Option<PathBuf>) -> Option<PathBuf> {
    // 1. CLI-specified config file (highest priority)
    if let Some(path) = cli_config {
        if path.exists() {
            return Some(path.clone());
        }
        return None;
    }

    // 2. Current directory
    let current_dir = Path::new("./blvm.toml");
    if current_dir.exists() {
        return Some(current_dir.to_path_buf());
    }

    // 3. User config directory
    if let Ok(home) = env::var("HOME") {
        let user_config = Path::new(&home).join(".config/blvm/blvm.toml");
        if user_config.exists() {
            return Some(user_config);
        }
    }

    // 4. System config directory
    let system_config = Path::new("/etc/blvm/blvm.toml");
    if system_config.exists() {
        return Some(system_config.to_path_buf());
    }

    None
}

/// Build final configuration with hierarchy: CLI > ENV > Config > Defaults
fn network_from_cli_enum(network: &Network) -> &'static str {
    match network {
        Network::Mainnet => "mainnet",
        Network::Testnet => "testnet",
        Network::Testnet4 => "testnet4",
        Network::Regtest => "regtest",
        Network::Signet => "signet",
        Network::Shrincsnet => "shrincsnet",
    }
}

/// `BLVM_NODE_TRANSPORT`. TOML tags (`tcponly`) and the underscored CLI names both work.
fn transport_from_env(name: &str) -> Option<blvm_node::config::TransportPreferenceConfig> {
    use blvm_node::config::TransportPreferenceConfig;
    match name.to_lowercase().as_str() {
        "tcp_only" | "tcp" | "tcponly" => Some(TransportPreferenceConfig::TcpOnly),
        #[cfg(feature = "iroh")]
        "iroh_only" | "iroh" | "irohonly" => Some(TransportPreferenceConfig::IrohOnly),
        #[cfg(feature = "iroh")]
        "hybrid" => Some(TransportPreferenceConfig::Hybrid),
        #[cfg(feature = "quinn")]
        "quinn_only" | "quinn" | "quinnonly" => Some(TransportPreferenceConfig::QuinnOnly),
        #[cfg(all(feature = "quinn", feature = "iroh"))]
        "all" => Some(TransportPreferenceConfig::All),
        _ => None,
    }
}

fn network_from_str(s: &str) -> Option<Network> {
    match blvm::canonical_network_name(s)? {
        "mainnet" => Some(Network::Mainnet),
        "testnet" => Some(Network::Testnet),
        "testnet4" => Some(Network::Testnet4),
        "signet" => Some(Network::Signet),
        "shrincsnet" => Some(Network::Shrincsnet),
        "regtest" => Some(Network::Regtest),
        _ => None,
    }
}

/// Derive a Network from a loaded NodeConfig's `protocol_version`, defaulting to Regtest.
fn network_from_config_or_default(config: &NodeConfig) -> Network {
    config
        .protocol_version
        .as_deref()
        .and_then(network_from_str)
        .unwrap_or(Network::Regtest)
}

fn build_final_config(cli: &Cli) -> Result<(NodeConfig, String, SocketAddr, SocketAddr, Network)> {
    // Every path that continues assigns both. An initial default is never read.
    let mut config;
    let config_loaded_from_file;

    // 2. Load config file (if found)
    if let Some(config_path) = find_config_file(&cli.config) {
        info!("Loading configuration from: {}", config_path.display());
        match NodeConfig::from_file(&config_path) {
            Ok(file_config) => {
                info!("Configuration loaded successfully from file");
                config = file_config; // Config file overrides defaults
                config_loaded_from_file = true;
            }
            Err(e) => {
                return Err(anyhow::anyhow!(
                    "Failed to load config file {}: {e}",
                    config_path.display()
                ));
            }
        }
    } else if cli.config.is_some() {
        return Err(anyhow::anyhow!("Config file specified but not found"));
    } else {
        if Path::new("config.toml").is_file() {
            warn!(
                "./config.toml was not loaded. The node reads blvm.toml. `blvm config convert-core` writes blvm.toml."
            );
        }
        // The minimal binary has no module, iroh, or dandelion features. With no
        // config file, start from the embedded profile instead of the open defaults.
        #[cfg(all(feature = "minimal", not(feature = "dandelion")))]
        {
            info!("No config file found. Loaded the embedded minimal-hardened profile.");
            config = NodeConfig::minimal_hardened().context("embedded minimal-hardened profile")?;
            config_loaded_from_file = true;
        }
        #[cfg(not(all(feature = "minimal", not(feature = "dandelion"))))]
        {
            info!("No config file found. Loaded the embedded local profile.");
            config = NodeConfig::local().context("embedded local profile")?;
            config_loaded_from_file = true;
        }
    }
    let skip_assume_valid_seed = config
        .profile
        .as_deref()
        .is_some_and(blvm_node::config::profiles::skips_assume_valid_seed);

    // 3. Load ENV overrides
    let env_overrides = EnvOverrides::from_env();

    // Apply ENV overrides (ENV overrides config file)
    if let Some(data_dir) = &env_overrides.data_dir {
        info!("Data directory overridden by ENV: {}", data_dir);
    }
    if let Some(network) = &env_overrides.network {
        info!("Network overridden by ENV: {}", network);
        // Will be handled below
    }
    if let Some(listen_addr) = env_overrides.listen_addr {
        info!("Listen address overridden by ENV: {}", listen_addr);
        config.listen_addr = Some(listen_addr);
    }
    if let Some(rpc_addr) = env_overrides.rpc_addr {
        info!("RPC address overridden by ENV: {}", rpc_addr);
    }
    if let Some(max_peers) = env_overrides.max_peers {
        info!("Max peers overridden by ENV: {}", max_peers);
        config.max_outbound_peers = Some(max_peers);
    }
    if let Some(transport) = &env_overrides.transport {
        info!("Transport overridden by ENV: {}", transport);
        // Parse transport preference
        match transport_from_env(transport) {
            Some(preference) => config.transport_preference = preference,
            None => {
                warn!(
                    "Unknown transport preference: {}. Using default.",
                    transport
                );
            }
        }
    }

    // Apply ENV feature flags
    apply_env_feature_flags(&mut config, &env_overrides);

    // Apply ENV overrides for new config options
    apply_env_config_overrides(&mut config, &env_overrides);

    // 4. Determine final values — precedence: CLI explicit > ENV > config file > built-in default

    // Network: CLI explicit → BLVM_NETWORK env → config file protocol_version → regtest
    let network = if let Some(ref cli_net) = cli.network {
        cli_net.clone()
    } else if let Some(network_str) = &env_overrides.network {
        match network_from_str(network_str) {
            Some(net) => net,
            None => {
                warn!(
                    "Unknown network in BLVM_NETWORK: '{}'. Falling back to config/default.",
                    network_str
                );
                network_from_config_or_default(&config)
            }
        }
    } else if config_loaded_from_file {
        network_from_config_or_default(&config)
    } else {
        Network::Regtest
    };

    // data_dir: CLI > ENV > config.storage.data_dir > default
    let data_dir = cli
        .data_dir
        .clone()
        .or_else(|| env_overrides.data_dir.clone())
        .or_else(|| config.storage.as_ref().map(|s| s.data_dir.clone()))
        .unwrap_or_else(|| "./data".to_string());
    if let Some(storage) = config.storage.as_mut() {
        storage.data_dir = data_dir.clone();
    }

    // listen_addr: CLI → ENV → config file (if loaded) → network-aware default
    let default_listen_port = blvm::default_p2p_port_for_network(network_from_cli_enum(&network));
    let listen_addr = cli
        .listen_addr
        .or(env_overrides.listen_addr)
        .or(if config_loaded_from_file {
            config.listen_addr
        } else {
            None
        })
        .unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], default_listen_port)));

    let rpc_addr = resolve_rpc_addr(
        cli.rpc_addr,
        env_overrides.rpc_addr,
        config.rpc_addr,
        &network,
    );

    // Apply resolved values to config so downstream code reads them from one place
    config.listen_addr = Some(listen_addr);
    config.rpc_addr = Some(rpc_addr);
    config.protocol_version = Some(network_from_cli_enum(&network).to_string());
    if matches!(network, Network::Shrincsnet) {
        blvm_node::config::apply_shrincsnet_preset(&mut config);
    }

    // Seed the network height before a hash-only --assumevalid. --noassumevalid
    // and --assumevalid 0 suppress the seed and clear both fields below.
    // `local` and `minimal-hardened` do not set assume-valid, and the seed must not add it.
    if !assume_valid_cli_disables(&cli.advanced)
        && !config.rejects_assume_valid_seed()
        && !skip_assume_valid_seed
    {
        seed_assume_valid_height(&mut config, &network);
    }

    // Apply CLI feature flags (CLI overrides ENV and config file)
    apply_feature_flags(&mut config, &cli.features);

    // Apply CLI advanced config (CLI overrides everything)
    apply_cli_advanced_config(&mut config, &cli.advanced);

    apply_cli_core_migrate_config(&mut config, cli);

    // Validate config before returning (semantic checks: pruning, etc.)
    config.validate().context("Invalid configuration")?;

    Ok((config, data_dir, listen_addr, rpc_addr, network))
}

/// Apply feature flags from environment variables
#[allow(unused_variables)]
fn apply_env_feature_flags(config: &mut NodeConfig, env: &EnvOverrides) {
    // The env no longer writes a node field. A build without the feature still warns.
    if env.stratum_v2 == Some(true) {
        #[cfg(not(feature = "stratum-v2"))]
        warn!("Stratum V2 feature not compiled in. Rebuild with --features stratum-v2 to enable.");
    }

    // Dandelion. Same write as --enable-dandelion / --disable-dandelion.
    if let Some(enabled) = env.dandelion {
        #[cfg(feature = "dandelion")]
        {
            if enabled {
                let relay = config
                    .relay
                    .get_or_insert_with(blvm_node::config::RelayConfig::default);
                relay.enable_dandelion = true;
                info!("Dandelion++ enabled via ENV");
            } else {
                config.dandelion = None;
                let relay = config
                    .relay
                    .get_or_insert_with(blvm_node::config::RelayConfig::default);
                relay.enable_dandelion = false;
                info!("Dandelion++ disabled via ENV");
            }
        }
        #[cfg(not(feature = "dandelion"))]
        {
            if enabled {
                warn!(
                    "Dandelion++ feature not compiled in. Rebuild with --features dandelion to enable."
                );
            }
        }
    }

    // BIP158 (compact block filters; always compiled in, like Bitcoin Core)
    if let Some(enabled) = env.bip158 {
        config.serve_compact_filters = enabled;
        info!(
            "BIP158 block filtering {} via ENV",
            if enabled { "enabled" } else { "disabled" }
        );
    }

    // Sigop. Enabling inserts MempoolPolicyConfig::default() when [mempool] is absent.
    if let Some(enabled) = env.sigop {
        #[cfg(feature = "sigop")]
        {
            let policy = config
                .mempool
                .get_or_insert_with(blvm_node::config::MempoolPolicyConfig::default);
            policy.count_sigops = enabled;
            info!(
                "Signature operations counting {} via ENV",
                if enabled { "enabled" } else { "disabled" }
            );
        }
        #[cfg(not(feature = "sigop"))]
        {
            if enabled {
                warn!("Sigop feature not compiled in. Rebuild with --features sigop to enable.");
            }
        }
    }
}

/// Apply feature flags from CLI to config
#[allow(unused_variables)]
fn apply_feature_flags(config: &mut NodeConfig, features: &FeatureFlags) {
    // The flags no longer write a node field. A build without the feature still warns.
    if features.enable_stratum_v2 || features.disable_stratum_v2 {
        #[cfg(not(feature = "stratum-v2"))]
        warn!("Stratum V2 feature not compiled in. Rebuild with --features stratum-v2 to enable.");
    }

    if features.enable_bip158 {
        config.serve_compact_filters = true;
        info!("BIP158 block filtering enabled via CLI");
    } else if features.disable_bip158 {
        config.serve_compact_filters = false;
        info!("BIP158 block filtering disabled via CLI");
    }

    if features.enable_dandelion || features.disable_dandelion {
        #[cfg(feature = "dandelion")]
        {
            if features.disable_dandelion && !features.enable_dandelion {
                config.dandelion = None;
                let relay = config
                    .relay
                    .get_or_insert_with(blvm_node::config::RelayConfig::default);
                relay.enable_dandelion = false;
                info!("Dandelion++ privacy relay disabled via CLI");
            }
            if features.enable_dandelion {
                let relay = config
                    .relay
                    .get_or_insert_with(blvm_node::config::RelayConfig::default);
                relay.enable_dandelion = true;
                info!("Dandelion++ privacy relay enabled via CLI");
            }
        }
        #[cfg(not(feature = "dandelion"))]
        {
            warn!(
                "Dandelion++ feature not compiled in. Rebuild with --features dandelion to enable."
            );
        }
    }

    if features.enable_sigop || features.disable_sigop {
        #[cfg(feature = "sigop")]
        {
            let policy = config
                .mempool
                .get_or_insert_with(blvm_node::config::MempoolPolicyConfig::default);
            if features.enable_sigop {
                policy.count_sigops = true;
                info!("Signature operations counting enabled via CLI");
            } else if features.disable_sigop {
                policy.count_sigops = false;
                info!("Signature operations counting disabled via CLI");
            }
        }
        #[cfg(not(feature = "sigop"))]
        {
            warn!("Sigop feature not compiled in. Rebuild with --features sigop to enable.");
        }
    }
}

/// Apply environment config overrides (non-feature flags)
/// ENV overrides config file; values are written to config for downstream use.
fn apply_env_config_overrides(config: &mut NodeConfig, env: &EnvOverrides) {
    if let Some(ref challenge) = env.signet_challenge {
        info!("Signet challenge overridden by ENV");
        config.signet_challenge = Some(challenge.clone());
    }

    // Network timing config
    if env.target_peer_count.is_some()
        || env.peer_connection_delay.is_some()
        || env.max_addresses_from_dns.is_some()
    {
        let timing = config
            .network_timing
            .get_or_insert_with(blvm_node::config::NetworkTimingConfig::default);
        if let Some(v) = env.target_peer_count {
            info!("Target peer count overridden by ENV: {}", v);
            timing.target_outbound_peers = v;
        }
        if let Some(v) = env.peer_connection_delay {
            info!("Peer connection delay overridden by ENV: {}", v);
            timing.peer_connection_delay_seconds = v;
        }
        if let Some(v) = env.max_addresses_from_dns {
            info!("Max addresses from DNS overridden by ENV: {}", v);
            timing.max_addresses_from_dns = v;
        }
    }

    // Request timeout config
    if env.async_request_timeout.is_some()
        || env.utxo_commitment_timeout.is_some()
        || env.request_cleanup_interval.is_some()
        || env.pending_request_max_age.is_some()
    {
        let timeouts = config
            .request_timeouts
            .get_or_insert_with(blvm_node::config::RequestTimeoutConfig::default);
        if let Some(v) = env.async_request_timeout {
            info!("Async request timeout overridden by ENV: {}", v);
            timeouts.async_request_timeout_seconds = v;
        }
        if let Some(v) = env.utxo_commitment_timeout {
            info!("UTXO commitment timeout overridden by ENV: {}", v);
            timeouts.utxo_commitment_request_timeout_seconds = v;
        }
        if let Some(v) = env.request_cleanup_interval {
            info!("Request cleanup interval overridden by ENV: {}", v);
            timeouts.request_cleanup_interval_seconds = v;
        }
        if let Some(v) = env.pending_request_max_age {
            info!("Pending request max age overridden by ENV: {}", v);
            timeouts.pending_request_max_age_seconds = v;
        }
    }

    // Module resource limits config
    if env.module_max_cpu_percent.is_some()
        || env.module_max_memory_bytes.is_some()
        || env.module_max_file_descriptors.is_some()
        || env.module_max_child_processes.is_some()
        || env.module_startup_wait_millis.is_some()
        || env.module_socket_timeout.is_some()
        || env.module_socket_check_interval.is_some()
        || env.module_socket_max_attempts.is_some()
    {
        let limits = config
            .module_resource_limits
            .get_or_insert_with(blvm_node::config::ModuleResourceLimitsConfig::default);
        if let Some(v) = env.module_max_cpu_percent {
            info!("Module max CPU percent overridden by ENV: {}", v);
            limits.default_max_cpu_percent = v;
        }
        if let Some(v) = env.module_max_memory_bytes {
            info!("Module max memory bytes overridden by ENV: {}", v);
            limits.default_max_memory_bytes = v;
        }
        if let Some(v) = env.module_max_file_descriptors {
            info!("Module max file descriptors overridden by ENV: {}", v);
            limits.default_max_file_descriptors = v;
        }
        if let Some(v) = env.module_max_child_processes {
            info!("Module max child processes overridden by ENV: {}", v);
            limits.default_max_child_processes = v;
        }
        if let Some(v) = env.module_startup_wait_millis {
            info!("Module startup wait millis overridden by ENV: {}", v);
            limits.module_startup_wait_millis = v;
        }
        if let Some(v) = env.module_socket_timeout {
            info!("Module socket timeout overridden by ENV: {}", v);
            limits.module_socket_timeout_seconds = v;
        }
        if let Some(v) = env.module_socket_check_interval {
            info!("Module socket check interval overridden by ENV: {}", v);
            limits.module_socket_check_interval_millis = v;
        }
        if let Some(v) = env.module_socket_max_attempts {
            info!("Module socket max attempts overridden by ENV: {}", v);
            limits.module_socket_max_attempts = v;
        }
    }
}

/// Apply CLI Core migration options into storage config.
fn apply_cli_core_migrate_config(config: &mut NodeConfig, cli: &Cli) {
    if !cli.no_auto_migrate && cli.migrate_destination.is_none() {
        return;
    }
    let storage = config
        .storage
        .get_or_insert_with(blvm_node::config::StorageConfig::default);
    if cli.no_auto_migrate {
        info!("Core auto-migrate disabled via --no-auto-migrate");
        storage.auto_migrate_core = false;
    }
    if let Some(ref dest) = cli.migrate_destination {
        info!("Core migrate destination set via CLI: {}", dest);
        storage.core_migrate_destination = Some(dest.clone());
    }
}

fn assume_valid_cli_disables(advanced: &AdvancedConfig) -> bool {
    advanced.noassumevalid || advanced.assumevalid.as_deref() == Some("0")
}

fn seed_assume_valid_height(config: &mut NodeConfig, network: &Network) {
    if config.block_validation.is_some() {
        return;
    }
    let network_name = network_from_cli_enum(network);
    let default_height = blvm_node::config::default_assume_valid_height_for_network(network_name);
    if default_height > 0 {
        let hash = blvm_node::config::default_assume_valid_hash_for_network(network_name);
        config.block_validation = Some(blvm_node::config::BlockValidationNodeConfig {
            assume_valid_height: default_height,
            assume_valid_hash: hash,
        });
        if hash.is_some() {
            info!(
                "Assume-valid config seed for {:?}: height {} hash set",
                network, default_height
            );
        } else {
            info!(
                "Assume-valid config seed for {:?}: height {} (script checks still run until a hash is set)",
                network, default_height
            );
        }
    }
}

/// Apply CLI advanced config options
fn apply_cli_advanced_config(config: &mut NodeConfig, advanced: &AdvancedConfig) {
    // Assume-valid: CLI overrides config file (height or hash). A hash keeps the
    // seeded or file height. A height keeps a hash already stored.
    if assume_valid_cli_disables(advanced) {
        config.block_validation = Some(blvm_node::config::BlockValidationNodeConfig {
            assume_valid_height: 0,
            assume_valid_hash: None,
        });
    } else if let Some(ref val) = advanced.assumevalid {
        let is_hex_hash = val.len() == 64 && val.chars().all(|c| c.is_ascii_hexdigit());
        if is_hex_hash {
            match blvm_node::config::assume_valid_hash_from_display_hex(val) {
                Ok(hash) => {
                    let height = config
                        .block_validation
                        .as_ref()
                        .map(|bv| bv.assume_valid_height)
                        .unwrap_or(0);
                    config.block_validation = Some(blvm_node::config::BlockValidationNodeConfig {
                        assume_valid_height: height,
                        assume_valid_hash: Some(hash),
                    });
                }
                Err(err) => {
                    tracing::warn!("Invalid -assumevalid hash: {err}");
                }
            }
        } else if let Ok(height) = val.parse::<u64>() {
            let hash = config
                .block_validation
                .as_ref()
                .and_then(|bv| bv.assume_valid_hash);
            config.block_validation = Some(blvm_node::config::BlockValidationNodeConfig {
                assume_valid_height: height,
                assume_valid_hash: hash,
            });
        } else {
            tracing::warn!(
                "Invalid -assumevalid value '{}'. Use height (e.g. 700000) or 64-char block hash.",
                val
            );
        }
    }

    // AssumeUTXO: -assumeutxo=<64-char block hash>
    if let Some(ref val) = advanced.assumeutxo {
        if val.len() == 64 && val.chars().all(|c| c.is_ascii_hexdigit()) {
            if let Ok(hash) = blvm_node::config::assume_valid_hash_from_display_hex(val) {
                config.assumeutxo_blockhash = Some(hash);
                info!(
                    "AssumeUTXO: will attempt to load snapshot at block hash {}",
                    val
                );
            }
        } else {
            tracing::warn!(
                "Invalid -assumeutxo: use 64 hex chars (block hash). Got: {}",
                val
            );
        }
    }

    // CLI overrides config file and ENV for these options
    if let Some(v) = advanced.target_peer_count {
        info!("Target peer count set via CLI: {}", v);
        let timing = config
            .network_timing
            .get_or_insert_with(blvm_node::config::NetworkTimingConfig::default);
        timing.target_outbound_peers = v;
    }
    if let Some(v) = advanced.async_request_timeout {
        info!("Async request timeout set via CLI: {}", v);
        let timeouts = config
            .request_timeouts
            .get_or_insert_with(blvm_node::config::RequestTimeoutConfig::default);
        timeouts.async_request_timeout_seconds = v;
    }
    if advanced.module_max_cpu_percent.is_some() || advanced.module_max_memory_bytes.is_some() {
        let limits = config
            .module_resource_limits
            .get_or_insert_with(blvm_node::config::ModuleResourceLimitsConfig::default);
        if let Some(v) = advanced.module_max_cpu_percent {
            info!("Module max CPU percent set via CLI: {}", v);
            limits.default_max_cpu_percent = v;
        }
        if let Some(v) = advanced.module_max_memory_bytes {
            info!("Module max memory bytes set via CLI: {}", v);
            limits.default_max_memory_bytes = v;
        }
    }

    if advanced.hashcover_activation_height.is_some()
        || advanced.hashstone_activation_height.is_some()
        || advanced.panic_activation_height.is_some()
        || advanced.allow_mainnet_experimental
    {
        if let Some(height) = advanced.hashstone_activation_height {
            info!("Hashstone activation height set via CLI: {}", height);
            config.set_hashstone_activation_height(Some(height));
        }
        if let Some(height) = advanced.panic_activation_height {
            info!("PANIC activation height set via CLI: {}", height);
            config.set_panic_activation_height(Some(height));
        }
        let activations = config
            .consensus_activations
            .get_or_insert_with(blvm_node::config::ConsensusActivationsConfig::default);
        if let Some(height) = advanced.hashcover_activation_height {
            info!("Hashcover activation height set via CLI: {}", height);
            activations.hashcover = Some(height);
        }
        if advanced.allow_mainnet_experimental {
            activations.allow_mainnet_experimental = true;
        }
    }
    if let Some(max_bytes) = advanced.max_standard_tapscript_stack_item_size {
        info!(
            "Max standard tapscript stack item size set via CLI: {}",
            max_bytes
        );
        config.max_standard_tapscript_stack_item_size = Some(max_bytes);
    }
}

// RPC client helper

fn rpc_connect_failure_hint(rpc_addr: SocketAddr) -> String {
    match rpc_addr.port() {
        18332 => format!(
            "\nHint: CLI default RPC is regtest ({rpc_addr}). For mainnet use --network mainnet (repeat --config if you started with one), or --rpc-addr 127.0.0.1:8332"
        ),
        8332 => format!(
            "\nHint: is the mainnet node running on {rpc_addr}? Start it first with blvm --network mainnet --config …"
        ),
        _ => String::new(),
    }
}

async fn rpc_call(rpc_addr: SocketAddr, method: &str, params: Value) -> Result<Value> {
    rpc_call_with_auth(rpc_addr, method, params, None, None).await
}

/// JSON-RPC to a running node using credentials from the loaded `blvm.toml` (`[rpc_auth]`).
async fn rpc_call_with_config(
    rpc_addr: SocketAddr,
    config: &NodeConfig,
    data_dir: &str,
    method: &str,
    params: Value,
) -> Result<Value> {
    if let Some(auth) = &config.rpc_auth {
        if let Some(token) = auth.admin_tokens.first() {
            return rpc_call_with_bearer(rpc_addr, method, params, token).await;
        }
        if let Some(token) = auth.tokens.first() {
            return rpc_call_with_bearer(rpc_addr, method, params, token).await;
        }
        if let Some(ref password) = auth.password {
            let user = auth.username.as_deref().unwrap_or("btc");
            return rpc_call_with_auth(
                rpc_addr,
                method,
                params,
                Some(user),
                Some(password.as_str()),
            )
            .await;
        }
    }
    // A fresh node writes `{datadir}/.cookie` and requires auth. The password is
    // not copied back into the config the CLI loaded, so status/peers/sync/chain
    // have to read the same file health already reads.
    if let Some((user, password)) = cookie_if_no_configured_secret(config, data_dir) {
        return rpc_call_with_auth(rpc_addr, method, params, Some(&user), Some(&password)).await;
    }
    if config.rpc_auth.as_ref().is_some_and(|auth| auth.required) {
        anyhow::bail!(
            "RPC authentication required: set [rpc_auth].admin_tokens, tokens, or password in the same config file used with --config"
        );
    }
    rpc_call(rpc_addr, method, params).await
}

async fn rpc_call_with_bearer(
    rpc_addr: SocketAddr,
    method: &str,
    params: Value,
    token: &str,
) -> Result<Value> {
    let request = json!({
        "jsonrpc": "2.0",
        "method": method,
        "params": params,
        "id": 1
    });
    let body = serde_json::to_vec(&request).context("Failed to encode RPC request")?;
    let (status, bytes) =
        blvm_node::rpc::local_client::post_json(rpc_addr, body, Some(&format!("Bearer {token}")))
            .await
            .map_err(|e| {
                let hint = rpc_connect_failure_hint(rpc_addr);
                anyhow::anyhow!("Failed to connect to RPC server at {rpc_addr}{hint}: {e}")
            })?;
    if !(200..300).contains(&status) {
        anyhow::bail!("RPC request failed with status: {status}");
    }
    let json: Value = serde_json::from_slice(&bytes).context("Failed to parse RPC response")?;
    if let Some(error) = json.get("error") {
        anyhow::bail!("RPC error: {error}");
    }
    json.get("result")
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("No result in RPC response"))
}

async fn rpc_call_with_auth(
    rpc_addr: SocketAddr,
    method: &str,
    params: Value,
    user: Option<&str>,
    password: Option<&str>,
) -> Result<Value> {
    let request = json!({
        "jsonrpc": "2.0",
        "method": method,
        "params": params,
        "id": 1
    });
    let body = serde_json::to_vec(&request).context("Failed to encode RPC request")?;
    // Only attach credentials when explicitly configured — sending default btc/"" causes 401
    // against localhost nodes in rate-limit-only mode (auth manager present, auth not required).
    let authorization = if user.is_some() || password.is_some() {
        Some(blvm_node::rpc::local_client::basic_authorization(
            user.unwrap_or("btc"),
            password.unwrap_or(""),
        ))
    } else {
        None
    };
    let (status, bytes) =
        blvm_node::rpc::local_client::post_json(rpc_addr, body, authorization.as_deref())
            .await
            .map_err(|e| {
                let hint = rpc_connect_failure_hint(rpc_addr);
                anyhow::anyhow!("Failed to connect to RPC server at {rpc_addr}{hint}: {e}")
            })?;
    if !(200..300).contains(&status) {
        anyhow::bail!("RPC request failed with status: {status}");
    }
    let json: Value = serde_json::from_slice(&bytes).context("Failed to parse RPC response")?;

    if let Some(error) = json.get("error") {
        anyhow::bail!("RPC error: {error}");
    }

    json.get("result")
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("No result in RPC response"))
}

// Subcommand handlers
async fn handle_status(rpc_addr: SocketAddr, config: &NodeConfig, data_dir: &str) -> Result<()> {
    let chain_info =
        rpc_call_with_config(rpc_addr, config, data_dir, "getblockchaininfo", json!([])).await?;
    let network_info =
        rpc_call_with_config(rpc_addr, config, data_dir, "getnetworkinfo", json!([])).await?;
    let peer_info =
        rpc_call_with_config(rpc_addr, config, data_dir, "getpeerinfo", json!([])).await?;

    println!("=== Node Status ===");
    println!(
        "Block Height: {}",
        chain_info
            .get("blocks")
            .and_then(|v| v.as_u64())
            .unwrap_or(0)
    );
    println!(
        "Chain: {}",
        chain_info
            .get("chain")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
    );
    println!(
        "Verification Progress: {:.2}%",
        chain_info
            .get("verificationprogress")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0)
            * 100.0
    );
    println!(
        "Connected Peers: {}",
        peer_info.as_array().map(|a| a.len()).unwrap_or(0)
    );
    println!(
        "Network Active: {}",
        network_info
            .get("networkactive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    );

    Ok(())
}

/// `__cookie__:<secret>` from `{datadir}/.cookie`. A configured password or bearer token wins.
fn cookie_if_no_configured_secret(config: &NodeConfig, data_dir: &str) -> Option<(String, String)> {
    if let Some(auth) = config.rpc_auth.as_ref()
        && (auth.password.is_some() || !auth.tokens.is_empty() || !auth.admin_tokens.is_empty())
    {
        return None;
    }
    let text = std::fs::read_to_string(std::path::Path::new(data_dir).join(".cookie")).ok()?;
    parse_cookie_line(text.lines().next().unwrap_or(""))
}

fn parse_cookie_line(line: &str) -> Option<(String, String)> {
    let (user, password) = line.trim().split_once(':')?;
    if user.is_empty() || password.is_empty() {
        return None;
    }
    Some((user.to_string(), password.to_string()))
}

async fn handle_health(rpc_addr: SocketAddr, config: &NodeConfig, data_dir: &str) -> Result<()> {
    let result = if let Some((user, password)) = cookie_if_no_configured_secret(config, data_dir) {
        rpc_call_with_auth(
            rpc_addr,
            "getblockchaininfo",
            json!([]),
            Some(&user),
            Some(&password),
        )
        .await
    } else {
        rpc_call_with_config(rpc_addr, config, data_dir, "getblockchaininfo", json!([])).await
    };
    match result {
        Ok(_) => {
            println!("✅ Node is healthy");
            Ok(())
        }
        Err(e) => {
            eprintln!("❌ Health check failed: {e}");
            std::process::exit(1);
        }
    }
}

fn handle_version() -> Result<()> {
    println!("blvm {}", env!("CARGO_PKG_VERSION"));
    println!("Repository: {}", env!("CARGO_PKG_REPOSITORY"));

    // Try to get git info if available
    if let Ok(sha) = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        && let Ok(sha_str) = String::from_utf8(sha.stdout)
    {
        println!("Git: {}", sha_str.trim());
    }

    // Show enabled features
    println!("\nFeatures:");
    #[cfg(feature = "utxo-commitments")]
    println!("  ✓ utxo-commitments");
    #[cfg(feature = "dandelion")]
    println!("  ✓ dandelion");
    #[cfg(feature = "ctv")]
    println!("  ✓ ctv");
    #[cfg(feature = "stratum-v2")]
    println!("  ✓ stratum-v2");
    println!("  ✓ bip158 (always on)");
    #[cfg(feature = "sigop")]
    println!("  ✓ sigop");

    Ok(())
}

async fn handle_chain(rpc_addr: SocketAddr, config: &NodeConfig, data_dir: &str) -> Result<()> {
    let info =
        rpc_call_with_config(rpc_addr, config, data_dir, "getblockchaininfo", json!([])).await?;

    println!("=== Blockchain Information ===");
    println!(
        "Chain: {}",
        info.get("chain")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
    );
    println!(
        "Blocks: {}",
        info.get("blocks").and_then(|v| v.as_u64()).unwrap_or(0)
    );
    println!(
        "Headers: {}",
        info.get("headers").and_then(|v| v.as_u64()).unwrap_or(0)
    );
    if let Some(hash) = info.get("bestblockhash").and_then(|v| v.as_str()) {
        println!("Best Block: {hash}");
    }
    if let Some(diff) = info.get("difficulty").and_then(|v| v.as_f64()) {
        println!("Difficulty: {diff:.2}");
    }
    if let Some(progress) = info.get("verificationprogress").and_then(|v| v.as_f64()) {
        println!("Verification Progress: {:.2}%", progress * 100.0);
    }

    Ok(())
}

async fn handle_peers(rpc_addr: SocketAddr, config: &NodeConfig, data_dir: &str) -> Result<()> {
    let peers = rpc_call_with_config(rpc_addr, config, data_dir, "getpeerinfo", json!([])).await?;

    println!("=== Connected Peers ===");
    if let Some(peer_array) = peers.as_array() {
        if peer_array.is_empty() {
            println!("No peers connected");
        } else {
            for (i, peer) in peer_array.iter().enumerate() {
                println!("\nPeer {}:", i + 1);
                if let Some(addr) = peer.get("addr").and_then(|v| v.as_str()) {
                    println!("  Address: {addr}");
                }
                if let Some(version) = peer.get("version").and_then(|v| v.as_u64()) {
                    println!("  Version: {version}");
                }
                if let Some(latency) = peer.get("latency").and_then(|v| v.as_f64()) {
                    println!("  Latency: {:.2}ms", latency * 1000.0);
                }
            }
        }
    }

    Ok(())
}

async fn handle_network(rpc_addr: SocketAddr, config: &NodeConfig, data_dir: &str) -> Result<()> {
    let info =
        rpc_call_with_config(rpc_addr, config, data_dir, "getnetworkinfo", json!([])).await?;

    println!("=== Network Information ===");
    println!(
        "Version: {}",
        info.get("version").and_then(|v| v.as_u64()).unwrap_or(0)
    );
    println!(
        "Subversion: {}",
        info.get("subversion")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
    );
    println!(
        "Network Active: {}",
        info.get("networkactive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    );
    if let Some(connections) = info.get("connections").and_then(|v| v.as_u64()) {
        println!("Connections: {connections}");
    }
    if let Some(local_addrs) = info.get("localaddresses").and_then(|v| v.as_array())
        && !local_addrs.is_empty()
    {
        println!("Local Addresses:");
        for addr in local_addrs {
            if let Some(addr_str) = addr.get("address").and_then(|v| v.as_str()) {
                println!("  {addr_str}");
            }
        }
    }

    Ok(())
}

async fn handle_sync(rpc_addr: SocketAddr, config: &NodeConfig, data_dir: &str) -> Result<()> {
    let info =
        rpc_call_with_config(rpc_addr, config, data_dir, "getblockchaininfo", json!([])).await?;

    let blocks = info.get("blocks").and_then(|v| v.as_u64()).unwrap_or(0);
    let headers = info.get("headers").and_then(|v| v.as_u64()).unwrap_or(0);
    let progress = info
        .get("verificationprogress")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let initial_block_download = info
        .get("initialblockdownload")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    println!("=== Sync Status ===");
    println!("Blocks: {blocks}");
    println!("Headers: {headers}");
    println!("Progress: {:.2}%", progress * 100.0);
    if initial_block_download {
        println!("Initial block download: yes (active IBD)");
    }

    if blocks == headers && progress >= 1.0 {
        println!("Status: ✅ Fully synced");
    } else if headers > blocks {
        println!("Status: ⏳ Syncing ({} blocks behind)", headers - blocks);
    } else if progress < 0.999 && blocks > 0 {
        println!("Status: ⏳ Verifying downloaded blocks");
        println!(
            "Note: During active IBD, node logs (`IBD: <height> / <tip>`) are often ahead of this RPC view."
        );
    } else {
        println!("Status: ⏳ Verifying");
    }

    Ok(())
}

fn handle_config_profiles() -> Result<()> {
    println!("id\tapplication\tsummary");
    for profile in blvm_node::config::profiles::deployment_profiles() {
        let application = match profile.application {
            blvm_node::config::profiles::ProfileApplication::Overlay => "overlay",
            blvm_node::config::profiles::ProfileApplication::Lock => "lock",
            blvm_node::config::profiles::ProfileApplication::NamedOnly => "named",
        };
        println!("{}\t{application}\t{}", profile.id, profile.summary);
    }
    Ok(())
}

fn handle_config_show(config: &NodeConfig) -> Result<()> {
    println!(
        "{}",
        toml::to_string_pretty(config).context("Failed to serialize config")?
    );
    Ok(())
}

fn handle_config_validate(path: Option<PathBuf>, cli_config: &Option<PathBuf>) -> Result<()> {
    let config_path = path
        .or_else(|| cli_config.clone())
        .or_else(|| find_config_file(cli_config));

    match config_path {
        Some(path) => match NodeConfig::from_file(&path) {
            Ok(config) => match config.validate() {
                Ok(()) => {
                    println!("✅ Configuration file is valid: {}", path.display());
                    Ok(())
                }
                Err(e) => {
                    eprintln!("❌ Configuration validation failed: {e}");
                    std::process::exit(1);
                }
            },
            Err(e) => {
                eprintln!("❌ Configuration file is invalid: {e}");
                std::process::exit(1);
            }
        },
        None => {
            eprintln!("❌ No configuration file found");
            std::process::exit(1);
        }
    }
}

fn handle_config_path(cli_config: &Option<PathBuf>) -> Result<()> {
    if let Some(path) = find_config_file(cli_config) {
        println!("{}", path.display());
        Ok(())
    } else {
        println!("No configuration file found");
        Ok(())
    }
}

fn write_config_replacing(path: &Path, content: &str) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut tmp_name = path
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_else(|| std::ffi::OsString::from("blvm.toml"));
    tmp_name.push(format!(
        ".{}.{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let tmp_path = parent.join(tmp_name);
    let write_result = (|| -> std::io::Result<()> {
        let mut file = {
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                std::fs::OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .mode(0o600)
                    .open(&tmp_path)?
            }
            #[cfg(not(unix))]
            {
                std::fs::File::create(&tmp_path)?
            }
        };
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        std::fs::rename(&tmp_path, path)?;
        Ok(())
    })();
    if write_result.is_err() {
        let _ = std::fs::remove_file(&tmp_path);
    }
    write_result.with_context(|| format!("Failed to write config file {}", path.display()))
}

/// Set config value(s) in the config file. Supports dotted keys for primary and module config.
/// Examples: storage.data_dir=./data, modules.blvm-stratum-v2.listen_addr=127.0.0.1:3333
fn handle_config_set(cli_config: &Option<PathBuf>, assignments: &[String]) -> Result<()> {
    let config_path = if let Some(path) = cli_config {
        path.clone()
    } else {
        find_config_file(cli_config)
            .or_else(|| Some(PathBuf::from("./blvm.toml")))
            .ok_or_else(|| anyhow::anyhow!("No config file path"))?
    };

    let mut content = if config_path.exists() {
        std::fs::read_to_string(&config_path).context("Failed to read config file")?
    } else {
        String::new()
    };

    let mut root: toml::Value = if content.trim().is_empty() {
        toml::Value::Table(toml::map::Map::new())
    } else {
        content
            .parse()
            .context("Failed to parse config file as TOML")?
    };

    for assignment in assignments {
        let (key, value_str) = assignment.split_once('=').ok_or_else(|| {
            anyhow::anyhow!("Invalid assignment '{assignment}': expected key=value")
        })?;
        let key = key.trim();
        let value_str = value_str.trim();

        let value = parse_toml_value(value_str)?;
        set_toml_dotted(&mut root, key, value)?;
    }

    content = toml::to_string_pretty(&root).context("Failed to serialize config")?;
    write_config_replacing(&config_path, &content)?;
    println!("Updated {}", config_path.display());
    Ok(())
}

fn parse_toml_value(s: &str) -> Result<toml::Value> {
    let s = s.trim();
    if s == "true" {
        return Ok(toml::Value::Boolean(true));
    }
    if s == "false" {
        return Ok(toml::Value::Boolean(false));
    }
    if let Ok(i) = s.parse::<i64>() {
        return Ok(toml::Value::Integer(i));
    }
    if (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2)
    {
        return Ok(toml::Value::String(s[1..s.len() - 1].to_string()));
    }
    if let Ok(f) = s.parse::<f64>() {
        if !f.is_finite() {
            anyhow::bail!("non-finite float '{s}' is not a valid config value");
        }
        return Ok(toml::Value::Float(f));
    }
    Ok(toml::Value::String(s.to_string()))
}

fn set_toml_dotted(root: &mut toml::Value, key: &str, value: toml::Value) -> Result<()> {
    let parts: Vec<&str> = key.split('.').collect();
    if parts.is_empty() {
        anyhow::bail!("Empty key");
    }

    let mut current = root;
    for (i, part) in parts.iter().enumerate() {
        let is_last = i == parts.len() - 1;
        if is_last {
            if let toml::Value::Table(t) = current {
                t.insert(part.to_string(), value);
                return Ok(());
            }
            anyhow::bail!(
                "Key '{}': expected table at '{}'",
                key,
                parts[..=i].join(".")
            );
        }
        if let toml::Value::Table(t) = current {
            let entry = t
                .entry(part.to_string())
                .or_insert_with(|| toml::Value::Table(toml::map::Map::new()));
            if let toml::Value::Table(_) = entry {
                current = entry;
            } else {
                anyhow::bail!(
                    "Key '{}': '{}' exists but is not a section",
                    key,
                    parts[..=i].join(".")
                );
            }
        } else {
            anyhow::bail!(
                "Key '{}': expected table at '{}'",
                key,
                parts[..=i].join(".")
            );
        }
    }
    Ok(())
}

/// Print config file path for a module (works offline; uses config to resolve path)
fn handle_module_config_path(module: &str, config: &NodeConfig, data_dir: &str) -> Result<()> {
    let modules_data_dir = config
        .modules
        .as_ref()
        .map(|m| PathBuf::from(&m.data_dir))
        .unwrap_or_else(|| PathBuf::from(data_dir).join("modules"));
    let path = modules_data_dir.join(module).join("config.toml");
    println!("{}", path.display());
    Ok(())
}

async fn handle_rpc(
    rpc_addr: SocketAddr,
    method: &str,
    params: Value,
    config: &NodeConfig,
    data_dir: &str,
) -> Result<()> {
    let result = rpc_call_with_config(rpc_addr, config, data_dir, method, params).await?;
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}

async fn handle_module(
    rpc_addr: SocketAddr,
    subcommand: &ModuleCommand,
    config: &NodeConfig,
    data_dir: &str,
) -> Result<()> {
    let (method, params) = match subcommand {
        ModuleCommand::Load { name } => ("loadmodule", json!([name])),
        ModuleCommand::Unload { name } => ("unloadmodule", json!([name])),
        ModuleCommand::Reload { name } => ("reloadmodule", json!([name])),
        ModuleCommand::List => ("listmodules", json!([])),
    };
    let result = rpc_call_with_config(rpc_addr, config, data_dir, method, params).await?;
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}

/// Handle dynamic module CLI (e.g. blvm sync-policy list)
async fn handle_module_cli(
    rpc_addr: SocketAddr,
    args: &[String],
    config: &NodeConfig,
    data_dir: &str,
) -> Result<()> {
    if args.len() < 2 {
        anyhow::bail!(
            "Usage: blvm <module_name> <subcommand> [args...]\n\
             Example: blvm sync-policy list\n\
             Run 'blvm' with no args to see core commands. Module commands require the node to be running."
        );
    }
    let module_name = &args[0];
    let subcommand = &args[1];
    let sub_args: Vec<String> = args[2..].to_vec();
    let params = {
        let mut p = vec![json!(module_name), json!(subcommand)];
        p.extend(sub_args.into_iter().map(Value::from));
        Value::Array(p)
    };
    let result = rpc_call_with_config(rpc_addr, config, data_dir, "runmodulecli", params).await?;
    let stdout = result.get("stdout").and_then(|v| v.as_str()).unwrap_or("");
    let stderr = result.get("stderr").and_then(|v| v.as_str()).unwrap_or("");
    let exit_code = result
        .get("exit_code")
        .and_then(|v| v.as_i64())
        .unwrap_or(1);
    if !stdout.is_empty() {
        print!("{stdout}");
    }
    if !stderr.is_empty() {
        eprint!("{stderr}");
    }
    if exit_code != 0 {
        std::process::exit(exit_code as i32);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_reads_datadir_cookie_when_no_password_is_set() {
        let dir = std::env::temp_dir().join(format!("blvm-cookie-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        std::fs::write(dir.join(".cookie"), "__cookie__:abc\n").expect("cookie");
        let config = NodeConfig::default();
        let (user, password) =
            cookie_if_no_configured_secret(&config, dir.to_str().expect("utf8 path"))
                .expect("cookie credentials");
        assert_eq!(user, "__cookie__");
        assert_eq!(password, "abc");
        assert!(parse_cookie_line("").is_none());
        assert!(parse_cookie_line(":secret").is_none());
        let _ = std::fs::remove_file(dir.join(".cookie"));
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn cookie_is_read_when_auth_is_required_and_no_secret_is_set() {
        let dir = std::env::temp_dir().join(format!("blvm-cookie-required-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        std::fs::write(dir.join(".cookie"), "__cookie__:required-secret\n").expect("cookie");
        let mut config = NodeConfig::default();
        config.rpc_auth = Some(blvm_node::config::RpcAuthConfig::default());
        assert!(config.rpc_auth.as_ref().expect("auth").required);
        let (user, password) =
            cookie_if_no_configured_secret(&config, dir.to_str().expect("utf8 path"))
                .expect("cookie credentials");
        assert_eq!(user, "__cookie__");
        assert_eq!(password, "required-secret");
        let _ = std::fs::remove_file(dir.join(".cookie"));
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn transport_env_accepts_toml_and_cli_spellings() {
        use blvm_node::config::TransportPreferenceConfig;
        assert!(matches!(
            transport_from_env("tcponly"),
            Some(TransportPreferenceConfig::TcpOnly)
        ));
        assert!(matches!(
            transport_from_env("tcp_only"),
            Some(TransportPreferenceConfig::TcpOnly)
        ));
        assert!(matches!(
            transport_from_env("TCP"),
            Some(TransportPreferenceConfig::TcpOnly)
        ));
        assert!(transport_from_env("tcp_lowercase").is_none());
        #[cfg(feature = "iroh")]
        assert!(matches!(
            transport_from_env("irohonly"),
            Some(TransportPreferenceConfig::IrohOnly)
        ));
    }

    #[test]
    fn minimal_hardened_file_does_not_seed_assume_valid() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("node.toml");
        std::fs::write(&path, NodeConfig::minimal_hardened_document()).expect("write profile");
        let cli = Cli::try_parse_from([
            "blvm",
            "--network",
            "mainnet",
            "--config",
            path.to_str().expect("profile path"),
        ])
        .expect("parse hardened profile");
        let (config, _, _, _, _) = build_final_config(&cli).expect("hardened profile loads");
        assert!(config.rejects_assume_valid_seed());
        let seeded = config.block_validation.as_ref().is_some_and(|block| {
            block.assume_valid_height > 0 || block.assume_valid_hash.is_some()
        });
        assert!(!seeded, "hardened profile was given an assume-valid seed");
    }

    #[test]
    fn env_bip158_false_clears_compact_filters() {
        let mut config = NodeConfig::default();
        config.serve_compact_filters = true;
        let env = EnvOverrides {
            bip158: Some(false),
            ..EnvOverrides::default()
        };
        apply_env_feature_flags(&mut config, &env);
        assert!(!config.serve_compact_filters);
    }

    #[cfg(feature = "dandelion")]
    #[test]
    fn env_dandelion_false_clears_section_and_relay() {
        let mut config = NodeConfig::default();
        config.dandelion = Some(blvm_node::config::DandelionConfig::default());
        let env = EnvOverrides {
            dandelion: Some(false),
            ..EnvOverrides::default()
        };
        apply_env_feature_flags(&mut config, &env);
        assert!(config.dandelion.is_none());
        assert!(!config.relay.unwrap().enable_dandelion);
    }

    #[cfg(feature = "sigop")]
    #[test]
    fn env_sigop_true_inserts_mempool_policy() {
        let mut config = NodeConfig::default();
        assert!(config.mempool.is_none());
        let env = EnvOverrides {
            sigop: Some(true),
            ..EnvOverrides::default()
        };
        apply_env_feature_flags(&mut config, &env);
        assert!(config.mempool.unwrap().count_sigops);
    }

    #[test]
    fn seed_mainnet_stores_checked_hash_and_testnet_stays_unset() {
        let mut mainnet = NodeConfig::default();
        seed_assume_valid_height(&mut mainnet, &Network::Mainnet);
        let bv = mainnet.block_validation.expect("mainnet seed");
        assert_eq!(bv.assume_valid_height, 912_683);
        assert_eq!(
            bv.assume_valid_hash,
            blvm_node::config::default_assume_valid_hash_for_network("mainnet")
        );
        assert!(bv.assume_valid_hash.is_some());

        let mut testnet = NodeConfig::default();
        seed_assume_valid_height(&mut testnet, &Network::Testnet);
        let tv = testnet.block_validation.expect("testnet seed");
        assert_eq!(tv.assume_valid_height, 4_550_000);
        assert!(tv.assume_valid_hash.is_none());

        let mut signet = NodeConfig::default();
        seed_assume_valid_height(&mut signet, &Network::Signet);
        let sv = signet.block_validation.expect("signet seed");
        assert_eq!(sv.assume_valid_height, 267_665);
        assert!(sv.assume_valid_hash.is_none());
    }

    #[test]
    fn assumevalid_display_hash_keeps_mainnet_seed_height() {
        const DISPLAY: &str = "0000000002368b1e4ee27e2e85676ae6f9f9e69579b29093e9a82c170bf7cf8a";
        let mut config = NodeConfig::default();
        seed_assume_valid_height(&mut config, &Network::Mainnet);
        apply_cli_advanced_config(
            &mut config,
            &AdvancedConfig {
                assumevalid: Some(DISPLAY.to_string()),
                ..AdvancedConfig::default()
            },
        );
        let bv = config.block_validation.expect("seeded");
        assert_eq!(bv.assume_valid_height, 912_683);
        assert_eq!(
            bv.assume_valid_hash,
            Some(blvm_node::config::assume_valid_hash_from_display_hex(DISPLAY).unwrap())
        );
        assert_ne!(bv.assume_valid_height, 0);
    }

    #[test]
    fn noassumevalid_clears_seed() {
        let mut config = NodeConfig::default();
        let advanced = AdvancedConfig {
            noassumevalid: true,
            ..AdvancedConfig::default()
        };
        if !assume_valid_cli_disables(&advanced) {
            seed_assume_valid_height(&mut config, &Network::Mainnet);
        }
        apply_cli_advanced_config(&mut config, &advanced);
        let bv = config.block_validation.expect("cleared section");
        assert_eq!(bv.assume_valid_height, 0);
        assert!(bv.assume_valid_hash.is_none());
    }

    #[test]
    fn file_rpc_addr_used_when_cli_and_env_unset() {
        let file: SocketAddr = "127.0.0.1:8332".parse().unwrap();
        let resolved = resolve_rpc_addr(None, None, Some(file), &Network::Mainnet);
        assert_eq!(resolved, file);
    }

    #[test]
    fn named_config_file_is_the_file_that_is_loaded_or_written() {
        let missing = PathBuf::from("/tmp/blvm-f66-missing-config.toml");
        let _ = std::fs::remove_file(&missing);
        let cli = Cli::try_parse_from([
            "blvm",
            "--config",
            missing.to_str().unwrap(),
            "config",
            "show",
        ])
        .expect("parse missing --config");
        let loaded = build_final_config(&cli);
        assert!(
            loaded.is_err(),
            "missing --config must not fall through, got {loaded:?}"
        );

        let dir = std::env::temp_dir().join(format!("blvm-f66-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let broken = dir.join("broken.toml");
        std::fs::write(&broken, "protocol_version = ").unwrap();
        let cli = Cli::try_parse_from([
            "blvm",
            "--config",
            broken.to_str().unwrap(),
            "config",
            "show",
        ])
        .expect("parse broken --config");
        let loaded = build_final_config(&cli);
        assert!(
            loaded.is_err(),
            "broken config must not load defaults, got {loaded:?}"
        );

        let cfg = dir.join("blvm.toml");
        let original = "protocol_version = \"mainnet\"\n";
        std::fs::write(&cfg, original).unwrap();
        handle_config_set(&Some(cfg.clone()), &["rpc_addr=127.0.0.1:8332".to_string()])
            .expect("config set in a writable directory");
        let updated = std::fs::read_to_string(&cfg).unwrap();
        assert!(
            updated.contains("protocol_version = \"mainnet\"") || updated.contains("mainnet"),
            "config set must keep protocol_version, body={updated}"
        );
        assert!(
            updated.contains("8332"),
            "config set must write the new key, body={updated}"
        );

        let mut perms = std::fs::metadata(&dir).unwrap().permissions();
        perms.set_readonly(true);
        std::fs::set_permissions(&dir, perms).unwrap();
        let set = handle_config_set(
            &Some(cfg.clone()),
            &["listen_addr=127.0.0.1:8333".to_string()],
        );
        let body = std::fs::read_to_string(&cfg).unwrap_or_default();
        let mut perms = std::fs::metadata(&dir).unwrap().permissions();
        perms.set_readonly(false);
        std::fs::set_permissions(&dir, perms).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            set.is_err(),
            "config set must fail without replacing the file, body={body}"
        );
        assert_eq!(
            body, updated,
            "a failed config set must leave protocol_version readable"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(&cfg, &updated).unwrap();
            std::fs::set_permissions(&cfg, std::fs::Permissions::from_mode(0o644)).unwrap();
            handle_config_set(&Some(cfg.clone()), &["rpc_addr=127.0.0.1:8334".to_string()])
                .expect("config set after widening the dest mode");
            let mode = std::fs::metadata(&cfg).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "config set must keep the replacement at 0600");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn config_set_with_missing_cli_path_writes_that_path() {
        let dir = std::env::temp_dir().join(format!("blvm-cfg-set-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cfg = dir.join("custom.toml");
        handle_config_set(&Some(cfg.clone()), &["rpc_addr=127.0.0.1:8332".to_string()])
            .expect("missing --config path is created");
        let body = std::fs::read_to_string(&cfg).unwrap();
        assert!(body.contains("8332"), "body={body}");
        let fallback = dir.join("blvm.toml");
        assert!(
            !fallback.exists(),
            "config set --config must not write ./blvm.toml"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Configs a fresh install actually starts from. `enabled = false` here is how
    /// getdescriptorinfo stayed a module-required error on the website download.
    #[test]
    fn shipped_configs_keep_default_modules() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for name in [
            "blvm-mainnet-ibd.toml.example",
            "blvm-mainnet-core.toml.example",
            "blvm.toml.example",
        ] {
            let path = root.join(name);
            let config =
                NodeConfig::from_file(&path).unwrap_or_else(|e| panic!("{name} must parse: {e}"));
            let modules = config
                .modules
                .unwrap_or_else(|| panic!("{name} must keep the module system"));
            assert!(
                modules.enabled,
                "{name} disables modules; getdescriptorinfo and analyzepsbt then have no verdict"
            );
            let defaults = blvm_node::config::ModuleConfig::default();
            assert!(
                !defaults.enabled_modules.is_empty(),
                "a fresh node enables no modules"
            );
            for (module, constraint) in &defaults.enabled_modules {
                assert!(
                    !modules.disabled_modules.iter().any(|n| n == module),
                    "{name} disables {module}"
                );
                let pinned = modules
                    .enabled_modules
                    .get(module)
                    .unwrap_or_else(|| panic!("{name} drops default module {module}"));
                assert!(
                    !pinned.trim().is_empty(),
                    "{name} pins {module} to an empty constraint"
                );
                assert_eq!(
                    pinned, constraint,
                    "{name} pins {module} to {pinned}; the built-in default is {constraint}"
                );
                assert!(
                    blvm_node::module::github_release_install::builtin_default_module_repo(module)
                        .is_some(),
                    "{module} is a default module with no bootstrap repository"
                );
            }
        }
    }

    /// Highest `0.1.*` GitHub release for each default module, checked the way
    /// bootstrap installs it: tag manifest version, then `sha256sums.txt` for
    /// every platform this release ships.
    #[cfg(feature = "governance")]
    #[test]
    #[ignore = "contacts GitHub; CI runs this before a release tag"]
    fn default_modules_have_installable_releases() {
        use blvm_node::module::github_release_install::{
            artifact_name, builtin_default_module_repo, default_module_toml_raw_url,
            manifest_version_for_release, parse_github_release_versions, release_download_url,
            release_tag, sha256_from_checksums,
        };
        use blvm_node::module::version_constraint::{
            matches_version_constraint, select_highest_matching_version,
        };

        let platforms = ["x86_64-linux", "aarch64-linux", "x86_64-windows"];
        let mut failures = Vec::new();
        for (module, constraint) in blvm_node::config::ModuleConfig::default().enabled_modules {
            let Some(repo) = builtin_default_module_repo(&module) else {
                failures.push(format!("{module}: no bootstrap repository"));
                continue;
            };
            let releases_url = format!("https://api.github.com/repos/{repo}/releases?per_page=100");
            let releases_json = match http_get(&releases_url) {
                Ok(body) => body,
                Err(e) => {
                    failures.push(format!("{module}: {e}"));
                    continue;
                }
            };
            let versions = match parse_github_release_versions(releases_json.as_bytes()) {
                Ok(v) => v,
                Err(e) => {
                    failures.push(format!("{module}: {e}"));
                    continue;
                }
            };
            let version = match select_highest_matching_version(&versions, &constraint) {
                Ok(v) => v,
                Err(e) => {
                    failures.push(format!("{module}: {e}"));
                    continue;
                }
            };
            let tag = release_tag(&version);
            let manifest_url = default_module_toml_raw_url(repo, &tag);
            let manifest = match http_get(&manifest_url) {
                Ok(body) => body,
                Err(e) => {
                    failures.push(format!("{module}: {e}"));
                    continue;
                }
            };
            let Some(toml_version) = root_toml_string(&manifest, "version") else {
                failures.push(format!("{module}: {tag} module.toml has no root version"));
                continue;
            };
            let installed = manifest_version_for_release(&toml_version, Some(&version));
            if installed != version || !matches_version_constraint(&installed, &constraint) {
                failures.push(format!(
                    "{module}: tag {tag} module.toml says {toml_version}; bootstrap would install {installed}, which does not satisfy {constraint}"
                ));
                continue;
            }
            let sums_url = release_download_url(repo, &tag, "sha256sums.txt");
            let sums = match http_get(&sums_url) {
                Ok(body) => body,
                Err(e) => {
                    failures.push(format!("{module}: {e}"));
                    continue;
                }
            };
            for platform in platforms {
                let artifact = match artifact_name(&module, platform) {
                    Ok(name) => name,
                    Err(e) => {
                        failures.push(format!("{module}: {e}"));
                        continue;
                    }
                };
                if let Err(e) = sha256_from_checksums(&sums, &artifact) {
                    failures.push(format!("{module} {tag}: {e}"));
                    continue;
                }
                let asset_url = release_download_url(repo, &tag, &artifact);
                if let Err(e) = http_head(&asset_url) {
                    failures.push(format!("{module} {tag}: {e}"));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "default modules are not installable before release:\n{}",
            failures.join("\n")
        );
    }

    #[cfg(feature = "governance")]
    fn root_toml_string(toml: &str, key: &str) -> Option<String> {
        for line in toml.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') {
                break;
            }
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let (found, rest) = trimmed.split_once('=')?;
            if found.trim() != key {
                continue;
            }
            return Some(rest.trim().trim_matches('"').trim_matches('\'').to_string());
        }
        None
    }

    #[cfg(feature = "governance")]
    fn http_get(url: &str) -> Result<String, String> {
        let output = std::process::Command::new("curl")
            .args([
                "-fsSL",
                "--retry",
                "2",
                "--max-time",
                "60",
                "-A",
                "blvm-default-modules-test",
                url,
            ])
            .output()
            .map_err(|e| format!("curl {url}: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "GET {url} failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        String::from_utf8(output.stdout).map_err(|e| format!("GET {url} is not UTF-8: {e}"))
    }

    #[cfg(feature = "governance")]
    fn http_head(url: &str) -> Result<(), String> {
        let output = std::process::Command::new("curl")
            .args([
                "-fsIL",
                "--retry",
                "2",
                "--max-time",
                "60",
                "-o",
                "/dev/null",
                "-A",
                "blvm-default-modules-test",
                url,
            ])
            .output()
            .map_err(|e| format!("curl {url}: {e}"))?;
        if output.status.success() {
            Ok(())
        } else {
            Err(format!(
                "HEAD {url} failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    }

    #[test]
    fn shutdown_timeout_defaults_to_300s_and_parses_env_override() {
        assert_eq!(
            super::shutdown_timeout_from_env(None),
            std::time::Duration::from_secs(300)
        );
        assert_eq!(
            super::shutdown_timeout_from_env(Some("120")),
            std::time::Duration::from_secs(120)
        );
        assert_eq!(
            super::shutdown_timeout_from_env(Some(" 45 ")),
            std::time::Duration::from_secs(45)
        );
        assert_eq!(
            super::shutdown_timeout_from_env(Some("0")),
            std::time::Duration::from_secs(300)
        );
        assert_eq!(
            super::shutdown_timeout_from_env(Some("not-a-number")),
            std::time::Duration::from_secs(300)
        );
    }

    #[test]
    fn cli_hashcover_flags_enforce_mainnet_guardrail_and_tapscript_bounds() {
        let dir = tempfile::tempdir().unwrap();
        let cfg_path = dir.path().join("blvm.toml");
        std::fs::write(&cfg_path, "").unwrap();

        // Mainnet without --allow-mainnet-experimental must fail validation.
        let cli_fail = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "mainnet",
            "--hashcover-activation-height",
            "950000",
        ])
        .unwrap();
        assert!(build_final_config(&cli_fail).is_err());

        // Mainnet with --allow-mainnet-experimental passes.
        let cli_ok = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "mainnet",
            "--hashcover-activation-height",
            "950000",
            "--allow-mainnet-experimental",
            "--max-standard-tapscript-stack-item-size",
            "6000",
        ])
        .unwrap();
        let (cfg, _, _, _, _) = build_final_config(&cli_ok).unwrap();
        assert_eq!(cfg.hashcover_activation_height(), Some(950_000));
        assert_eq!(cfg.effective_max_standard_tapscript_stack_item_size(), 6000);

        // Regtest works without --allow-mainnet-experimental.
        let cli_regtest = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "regtest",
            "--hashcover-activation-height",
            "100",
        ])
        .unwrap();
        let (reg_cfg, _, _, _, _) = build_final_config(&cli_regtest).unwrap();
        assert_eq!(reg_cfg.hashcover_activation_height(), Some(100));
    }

    #[test]
    fn cli_hashstone_flags_enforce_mainnet_guardrail_and_stay_off_by_default() {
        let dir = tempfile::tempdir().unwrap();
        let cfg_path = dir.path().join("blvm.toml");
        std::fs::write(&cfg_path, "").unwrap();

        let cli_default = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "regtest",
        ])
        .unwrap();
        let (default_cfg, _, _, _, _) = build_final_config(&cli_default).unwrap();
        assert_eq!(default_cfg.hashstone_activation_height(), None);

        let cli_fail = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "mainnet",
            "--hashstone-activation-height",
            "950000",
        ])
        .unwrap();
        assert!(build_final_config(&cli_fail).is_err());

        let cli_ok = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "mainnet",
            "--hashstone-activation-height",
            "950000",
            "--allow-mainnet-experimental",
        ])
        .unwrap();
        let (cfg, _, _, _, _) = build_final_config(&cli_ok).unwrap();
        assert_eq!(cfg.hashstone_activation_height(), Some(950_000));

        let cli_regtest = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "regtest",
            "--hashstone-activation-height",
            "100",
        ])
        .unwrap();
        let (reg_cfg, _, _, _, _) = build_final_config(&cli_regtest).unwrap();
        assert_eq!(reg_cfg.hashstone_activation_height(), Some(100));
    }

    #[test]
    fn cli_panic_flags_enforce_mainnet_guardrail_and_stay_off_by_default() {
        let dir = tempfile::tempdir().unwrap();
        let cfg_path = dir.path().join("blvm.toml");
        std::fs::write(&cfg_path, "").unwrap();

        let cli_default = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "regtest",
        ])
        .unwrap();
        let (default_cfg, _, _, _, _) = build_final_config(&cli_default).unwrap();
        assert_eq!(default_cfg.panic_activation_height(), None);

        let cli_fail = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "mainnet",
            "--panic-activation-height",
            "950000",
        ])
        .unwrap();
        assert!(build_final_config(&cli_fail).is_err());

        let cli_ok = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "mainnet",
            "--panic-activation-height",
            "950000",
            "--allow-mainnet-experimental",
        ])
        .unwrap();
        let (cfg, _, _, _, _) = build_final_config(&cli_ok).unwrap();
        assert_eq!(cfg.panic_activation_height(), Some(950_000));

        let cli_regtest = Cli::try_parse_from([
            "blvm",
            "--config",
            cfg_path.to_str().unwrap(),
            "--network",
            "regtest",
            "--panic-activation-height",
            "100",
        ])
        .unwrap();
        let (reg_cfg, _, _, _, _) = build_final_config(&cli_regtest).unwrap();
        assert_eq!(reg_cfg.panic_activation_height(), Some(100));
    }
}

/// Default graceful shutdown drain budget (seconds) before forced non-zero exit.
/// Large enough for an active IBD watermark/LMDB flush to complete cleanly.
const DEFAULT_SHUTDOWN_TIMEOUT_SECS: u64 = 300;

fn shutdown_timeout_from_env(raw: Option<&str>) -> Duration {
    let secs = raw
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|&s| s > 0)
        .unwrap_or(DEFAULT_SHUTDOWN_TIMEOUT_SECS);
    Duration::from_secs(secs)
}

fn shutdown_timeout_duration() -> Duration {
    shutdown_timeout_from_env(std::env::var("BLVM_SHUTDOWN_TIMEOUT_SECS").ok().as_deref())
}
