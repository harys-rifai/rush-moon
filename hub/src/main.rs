use clap::Parser;
use tokio::net::TcpListener;
use tokio::spawn;
use std::net::SocketAddr;

#[derive(Parser)]
#[command(name = "moonlight-hub")]
struct Cli {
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
    /// Health check
    Health {
        #[arg(long = "url")]
        url: String,
    },
    /// Update command
    Update,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    if cli.version {
        println!("moonlight-hub{}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if cli.help {
        println!("Usage: moonlight-hub [command] [flags]");
        println!("");
        println!("Commands:");
        println!("  health   Check health of running hub");
        println!("  update   Update to the latest version");
        println!("");
        println!("Flags:");
        println!("  -u, --url     Base URL");
        println!("  -t, --token   Token for authentication");
        return;
    }

    match &cli.command {
        Some(Command::Health { url }) => {
            // Health check
            let client = tokio::spawn(async move {
                let http_client = tokio::spawn(async {
                    let addr = format!("{}/api/health", url);
                    let mut client = reqwest::Client::new();
                    let resp = client.get(&addr).await;
                    resp
                }).await;
                if let Ok(resp) = resp {
                    if resp.status() == 200 {
                        println!("ok");
                    } else {
                        eprintln!("Hub returned status: {}", resp.status());
                    }
                }
            });
            let _ = client.await;
        }
        Some(Command::Update) => {
            println!("Update command - would check for updates");
            // In production: would implement update check logic
        }
        None => {
            println!("Moonlight Hub starting...");
            println!("Version: {}", env!("CARGO_PKG_VERSION"));
            println!("Use --help for available commands");
        }
    }
}
