use clap::Parser;
use sha2::{Sha256, Digest};
use hex;
use base64::{Engine, engine::general_purpose};
use std::fs;
use std::process;

/// SSH Public Key Structure
#[derive(Debug, Clone)]
pub struct SshPublicKey {
    pub key_type: String,
    pub key_data: Vec<u8>,
    pub comment: String,
}

impl SshPublicKey {
    /// Parse SSH key from base64 blob (equivalent to agent.ParseKeys())
    pub fn from_blob(blob: &str) -> Result<Self, String> {
        let parts: Vec<&str> = blob.splitn(3, ' ').collect();
        if parts.len() != 3 {
            return Err(format!("Invalid SSH key blob: {}", blob));
        }
        let key_type = parts[0].to_string();
        let key_data_b64 = parts[1];
        let comment = if parts[2] == "@Z" || parts[2].is_empty() {
            String::new()
        } else {
            parts[2].to_string()
        };
        let key_data = match general_purpose::STANDARD.decode(key_data_b64) {
            Ok(bytes) => bytes,
            Err(e) => return Err(format!("Base64 decode error: {}", e)),
        };
        Ok(SshPublicKey {
            key_type,
            key_data,
            comment,
        })
    }

    /// Get key fingerprint (equivalent to agent.GetFingerprint())
    pub fn fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(&self.key_data);
        let result = hasher.finalize();
        hex::encode(result)
    }

    /// Get key type string
    pub fn key_type_str(&self) -> &str { &self.key_type }
    /// Get key comment string
    pub fn comment_str(&self) -> &str { &self.comment }
}

/// Generate fingerprint from key blob
pub fn generate_fingerprint(key_blob: &str) -> Result<String, String> {
    let key = SshPublicKey::from_blob(key_blob)?;
    Ok(key.fingerprint())
}

/// Parse multiple SSH keys from blobs (equivalent to agent.ParseKeys())
pub fn parse_keys(blobs: &[&str]) -> Result<Vec<SshPublicKey>, String> {
    let mut keys = Vec::new();
    for blob in blobs {
        match SshPublicKey::from_blob(blob) {
            Ok(key) => keys.push(key),
            Err(e) => return Err(format!("Key parse error: {}", e)),
        }
    }
    Ok(keys)
}

/// Single key parse (convenience wrapper)
pub fn parse_single_key(blob: &str) -> Result<SshPublicKey, String> {
    SshPublicKey::from_blob(blob)
}

/// Get data directory (equivalent to agent.GetDataDir)
pub fn get_data_dir() -> String {
    dirs::home_dir()
        .map(|d| d.join(".moonlight-agent").to_string_lossy().to_string())
        .unwrap_or_else(|| ".moonlight-agent".to_string())
}

/// Get address (equivalent to agent.GetAddress)
pub fn get_address(listen: &str) -> String {
    listen.to_string()
}

/// Environment variable helper (equivalent to utils.GetEnv)
pub fn get_env(key: &str, default: Option<&str>) -> Option<String> {
    std::env::var(key).ok().filter(|s| !s.is_empty()).or(default.map(|d| d.to_string()))
}

/// Load public keys from various sources (equivalent to loadPublicKeys)
async fn load_public_keys(
    cli_key: Option<&str>,
    env_key: Option<&str>,
    key_file: Option<&str>,
) -> Result<Vec<SshPublicKey>, String> {
    if let Some(key) = cli_key {
        let keys = parse_keys(&[key])?;
        return Ok(keys);
    }
    if let Some(key) = env_key {
        let keys = parse_keys(&[key])?;
        return Ok(keys);
    }
    if let Some(path) = key_file {
        if let Ok(content) = fs::read_to_string(path) {
            let keys = parse_keys(&[&content])?;
            return Ok(keys);
        }
    }
    Err("no key provided: must set -key flag, KEY env var, or KEY_FILE env var".to_string())
}

// ============================================================
// CLI Structure (equivalent to cmdOptions struct + main)
// ============================================================

#[derive(Parser)]
#[command(name = "moonlight-agent")]
struct Cli {
    #[arg(short = 'k', long = "key")]
    key: Option<String>,
    #[arg(short = 'l', long = "listen")]
    listen: Option<String>,
    #[arg(short = 'u', long = "url")]
    url: Option<String>,
    #[arg(short = 't', long = "token")]
    token: Option<String>,
    #[arg(short = 'v', long = "version")]
    version: bool,
    #[arg(short = 'h', long = "help")]
    help: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(clap::Subcommand)]
enum Command {
    /// View or reset the agent fingerprint
    Fingerprint { view: String, #[arg(long = "reset")] reset: bool },
    Health,
    Update,
}

// ============================================================
// Main Entry Point
// ============================================================

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    // Handle subcommands that don't require full flag parsing
    match &cli.command {
        Some(Command::Fingerprint { view: _, reset }) => {
            let data_dir = dirs::home_dir().expect("home dir");
            if *reset {
                let fp_file = data_dir.join("fingerprint");
                if fp_file.exists() {
                    fs::remove_file(&fp_file).unwrap();
                }
                println!("Fingerprint reset. A new one will be generated on next start.");
            } else {
                // View fingerprint - try to load from env or key file
                let env_key = std::env::var("KEY").ok();
                let key_file = std::env::var("KEY_FILE").ok();
                let key_to_view = cli.key.as_deref()
                    .or(env_key.as_deref())
                    .or_else(|| {
                        dirs::home_dir()
                            .map(|d| d.join(".ssh").join("moonlight_key").to_string_lossy().to_string())
                            .as_deref()
                    });
                match key_to_view {
                    Some(key_blob) => {
                        match generate_fingerprint(key_blob) {
                            Ok(fp) => println!("{}", fp),
                            Err(e) => {
                                eprintln!("Error: {}", e);
                                std::process::exit(1);
                            }
                        }
                    }
                    None => {
                        eprintln!("No key provided. Use -k flag, KEY env var, or KEY_FILE env var");
                        std::process::exit(1);
                    }
                }
            }
        }
        Some(Command::Health) => println!("ok"),
        Some(Command::Update) => println!("Update command"),
        None => {
            let version = env!("CARGO_PKG_VERSION");
            if cli.version { println!("moonlight-agent{}", version); }
            else if cli.help {
                println!("Usage: moonlight-agent [command] [flags]");
                println!("");
                println!("Commands:");
                println!("  fingerprint  View or reset the agent fingerprint");
                println!("  health       Check if the agent is running");
                println!("  update       Update to the latest version");
                println!("");
                println!("Flags:");
                println!("  -k, --key       Public key(s) for SSH authentication: inline key material or path to a key file");
                println!("  -l, --listen    Listen address or port");
                println!("  -u, --url       URL of the Moonlight hub");
                println!("  -t, --token     Token to use for authentication");
            } else {
                let env_key = std::env::var("KEY").ok();
                let key_file = std::env::var("KEY_FILE").ok();
                match load_public_keys(cli.key.as_deref(), env_key.as_deref(), key_file.as_deref()).await {
                    Ok(keys) => {
                        println!("Loaded {} SSH key(s)", keys.len());
                        for key in &keys {
                            println!("  Key type: {}", key.key_type_str());
                            println!("  Fingerprint: {}", key.fingerprint());
                            println!("  Comment: {}", key.comment_str());
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to load public keys: {}", e);
                        if cli.key.is_none() && std::env::var("KEY").is_err() && std::env::var("KEY_FILE").is_err() {
                            eprintln!("(Continuing without keys - some features may be limited)");
                            return;
                        }
                        std::process::exit(1);
                    }
                }
            }
        }
    }
}
