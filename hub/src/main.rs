use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use clap::Parser;
use handlebars::Handlebars;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Parser)]
#[command(name = "moonlight-hub")]
struct Cli {
    #[arg(short = 'u', long = "url")]
    url: Option<String>,
    #[arg(short = 't', long = "token")]
    token: Option<String>,
    #[arg(short = 'p', long = "port", default_value_t = 8080)]
    port: u16,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(clap::Subcommand)]
enum Command {
    Health {
        #[arg(long = "url")]
        url: String,
    },
    Update,
}

#[derive(Serialize)]
struct LoginContext {
    error: Option<String>,
}

#[derive(Serialize)]
struct DashboardContext {
    username: String,
    total_agents: i32,
    active_connections: i32,
}

#[derive(Serialize)]
struct MonitoringContext {
    username: String,
    agents: Vec<AgentInfo>,
}

#[derive(Serialize, Clone)]
struct AgentInfo {
    name: String,
    status: String,
    cpu: i32,
    memory: i32,
    last_seen: String,
}

struct AppState {
    handlebars: Mutex<Handlebars<'static>>,
    sessions: Mutex<HashMap<String, String>>,
    agents: Mutex<Vec<AgentInfo>>,
}

#[get("/login")]
async fn login_page(state: web::Data<AppState>) -> impl Responder {
    let hb = state.handlebars.lock().unwrap();
    let ctx = LoginContext { error: None };
    let html = hb.render("login", &ctx).unwrap_or_else(|_| "Login page error".to_string());
    HttpResponse::Ok()
        .content_type("text/html")
        .body(html)
}

#[post("/login")]
async fn login_submit(
    state: web::Data<AppState>,
    form: web::Form<HashMap<String, String>>,
) -> impl Responder {
    let username = form.get("username").cloned().unwrap_or_default();
    let password = form.get("password").cloned().unwrap_or_default();

    if username == "admin" && password == "admin" {
        let session_id = format!("session-{}", uuid::Uuid::new_v4());
        state.sessions.lock().unwrap().insert(session_id.clone(), username.clone());
        HttpResponse::Found()
            .append_header(("Set-Cookie", format!("session_id={}; Path=/;", session_id)))
            .append_header(("Location", "/dashboard"))
            .finish()
    } else {
        let hb = state.handlebars.lock().unwrap();
        let ctx = LoginContext { error: Some("Invalid credentials".to_string()) };
        let html = hb.render("login", &ctx).unwrap_or_else(|_| "Login error".to_string());
        HttpResponse::Ok()
            .content_type("text/html")
            .body(html)
    }
}

#[get("/dashboard")]
async fn dashboard(state: web::Data<AppState>) -> impl Responder {
    let hb = state.handlebars.lock().unwrap();
    let ctx = DashboardContext {
        username: "admin".to_string(),
        total_agents: 3,
        active_connections: 2,
    };
    let html = hb.render("dashboard", &ctx).unwrap_or_else(|_| "Dashboard error".to_string());
    HttpResponse::Ok()
        .content_type("text/html")
        .body(html)
}

#[get("/monitoring")]
async fn monitoring(state: web::Data<AppState>) -> impl Responder {
    let agents_guard = state.agents.lock().unwrap();
    let hb = state.handlebars.lock().unwrap();
    let ctx = MonitoringContext {
        username: "admin".to_string(),
        agents: agents_guard.clone(),
    };
    drop(agents_guard);
    let html = hb.render("monitoring", &ctx).unwrap_or_else(|_| "Monitoring error".to_string());
    HttpResponse::Ok()
        .content_type("text/html")
        .body(html)
}

#[get("/logout")]
async fn logout() -> impl Responder {
    HttpResponse::Found()
        .append_header(("Set-Cookie", "session_id=; Path=/; Max-Age=0"))
        .append_header(("Location", "/login"))
        .finish()
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Command::Health { url }) => {
            println!("Health check: {}", url);
            println!("ok");
            return Ok(());
        }
        Some(Command::Update) => {
            println!("Update command - would check for updates");
            return Ok(());
        }
        None => {}
    }

    let port = cli.port;

    // Initialize Handlebars with templates
    let mut handlebars = Handlebars::new();
    handlebars
        .register_template_file("login", "hub/templates/login.html")
        .expect("Failed to load login template");
    handlebars
        .register_template_file("dashboard", "hub/templates/dashboard.html")
        .expect("Failed to load dashboard template");
    handlebars
        .register_template_file("monitoring", "hub/templates/monitoring.html")
        .expect("Failed to load monitoring template");

    // Initialize mock agents data
    let agents = vec![
        AgentInfo {
            name: "agent-01".to_string(),
            status: "online".to_string(),
            cpu: 42,
            memory: 35,
            last_seen: "2m ago".to_string(),
        },
        AgentInfo {
            name: "agent-02".to_string(),
            status: "online".to_string(),
            cpu: 68,
            memory: 52,
            last_seen: "1m ago".to_string(),
        },
        AgentInfo {
            name: "agent-03".to_string(),
            status: "warning".to_string(),
            cpu: 85,
            memory: 78,
            last_seen: "30s ago".to_string(),
        },
    ];

    let state = web::Data::new(AppState {
        handlebars: Mutex::new(handlebars),
        sessions: Mutex::new(HashMap::new()),
        agents: Mutex::new(agents),
    });

    let server = HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .service(login_page)
            .service(login_submit)
            .service(dashboard)
            .service(monitoring)
            .service(logout)
    })
    .bind(("0.0.0.0", port))?
    .run();

    println!("Moonlight Hub starting on http://0.0.0.0:{}", port);
    println!("Login page: http://localhost:{}/login", port);
    println!("Dashboard: http://localhost:{}/dashboard", port);
    println!("Monitoring: http://localhost:{}/monitoring", port);

    server.await
}
