Written agent main.rs
sha2::{Sha256, Digest};
use hex::FromHex;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct SshPublicKey {
    key_type: String,
    key_data: Vec<u8>,
    comment: String,
}

impl SshPublicKey {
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
        let key_data = match general_purpose::Encoding::standard().decode(key_data_b64) {
            Ok(bytes) => bytes,
            Err(e) => return Err(format!("Base64 decode error: {}", e)),
        };
        Ok(SshPublicKey {
            key_type,
            key_data,
            comment,
        })
    }

    pub fn key_type(&self) -> &str { &self.key_type }
    pub fn fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(&self.key_data);
        let result = hasher.finalize();
        hex::encode(result)
    }
    pub fn comment(&self) -> &str { &self.comment }
}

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

pub fn get_address(listen: &str) -> String { listen.to_string() }

pub fn get_data_dir() -> String {
    dirs::home_dir()
        .map(|d| d.join(".moonlight-agent").to_string_lossy().to_string())
        .unwrap_or_else(|| ".moonlight-agent".to_string())
}

pub fn generate_fingerprint(key_blob: &str) -> Result<String, String> {
    let key = SshPublicKey::from_blob(key_blob)?;
    Ok(key.fingerprint())
}

pub fn reset_fingerprint(data_dir: &Path) -> Result<(), String> {
    let fp_file = data_dir.join("fingerprint");
    if fp_file.exists() {
        fs::remove_file(&fp_file).map_err(|e| format!("Failed to remove fingerprint: {}", e))?;
    }
    Ok(())
}

pub fn has_fingerprint(data_dir: &Path) -> bool {
    data_dir.join("fingerprint").exists()
}

pub fn read_stored_fingerprint(data_dir: &Path) -> Result<String, String> {
    let fp_file = data_dir.join("fingerprint");
    if fp_file.exists() {
        fs::read_to_string(&fp_file).map_err(|e| format!("Failed to read fingerprint: {}", e))
    } else {
        Err("No fingerprint file found".to_string())
    }
}

pub fn store_fingerprint(data_dir: &Path, fingerprint: &str) -> Result<(), String> {
    fs::create_dir_all(data_dir).map_err(|e| format!("Failed to create data dir: {}", e))?;
    let fp_file = data_dir.join("fingerprint");
    fs::write(&fp_file, fingerprint).map_err(|e| format!("Failed to write fingerprint: {}", e))?;
    Ok(())
}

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
    #[arg(subcommand)]
    command: Option<Command>,
}

#[derive(clap::Subcommand)]
enum Command {
    #[arg(alias = "view")]
    Fingerprint { view: String, #[arg(long = "reset")] reset: bool },
    Health,
    Update,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    match &cli.command {
        Some(Command::Fingerprint { view: _, reset }) => {
            let data_dir = dirs::home_dir().expect("home dir");
            let _ = reset_fingerprint(&data_dir);
            println!("Fingerprint reset. A new one will be generated on next start.");
        }
        Some(Command::Health) => println!("ok"),
        Some(Command::Update) => println!("Update command"),
        None => {
            let version = env!("CARGO_PKG_VERSION");
            if cli.version { println!("moonlight-agent{}", version); }
            else if cli.help { println!("Usage printed by clap"); }
            else {
                let env_key = std::env::var("KEY").ok();
                let key_file = std::env::var("KEY_FILE").ok();
                let _ = (env_key, key_file);
                println!("Would load keys and start agent");
            }
        }
    }
}
