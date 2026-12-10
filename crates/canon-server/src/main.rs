//! `canon-server serve | prepare | check | sweep | backup`, each with `--config <file>`. Every subcommand prints one
//! JSON line; `check` exits 1 when a check fails, every subcommand exits 2 when it cannot run.

use std::path::PathBuf;
use std::process::ExitCode;

use canon_server::catalog::Served;
use canon_server::config::Config;
use canon_server::service::Service;
use serde_json::json;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = "usage: canon-server <serve|prepare|check|sweep|backup> --config <file> \
[serve: --listen <host:port>] [prepare: --admin-user <name> --admin-password-file <file>] [backup: --out <dir>]";

struct Args {
    command: String,
    options: Vec<(String, String)>,
}

impl Args {
    fn parse() -> Result<Args, String> {
        let mut raw = std::env::args().skip(1);
        let command = raw.next().ok_or(USAGE)?;
        let mut options = Vec::new();
        while let Some(name) = raw.next() {
            let name = name
                .strip_prefix("--")
                .ok_or_else(|| format!("{name} is not an option; {USAGE}"))?
                .to_string();
            let value = raw
                .next()
                .ok_or_else(|| format!("--{name} takes a value"))?;
            options.push((name, value));
        }
        Ok(Args { command, options })
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.options
            .iter()
            .find(|(held, _)| held == name)
            .map(|(_, value)| value.as_str())
    }

    fn need(&self, name: &str) -> Result<&str, String> {
        self.get(name)
            .ok_or_else(|| format!("{} needs --{name}; {USAGE}", self.command))
    }
}

fn service(config: Config) -> Service {
    Service::new(config, VERSION)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(problem) => {
            println!("{}", json!({"ok": false, "error": problem}));
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let args = Args::parse()?;
    if matches!(args.command.as_str(), "--version" | "version") {
        println!("{}", json!({"ok": true, "version": VERSION}));
        return Ok(ExitCode::SUCCESS);
    }
    let config = Config::load(&PathBuf::from(args.need("config")?)).map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().timestamp();
    let report = match args.command.as_str() {
        "serve" => {
            let listen = args.get("listen").unwrap_or("0.0.0.0:8080").to_string();
            let service = service(config);
            return canon_server::http::serve(&service, &Served::new(VERSION), &listen)
                .map(|()| ExitCode::SUCCESS);
        }
        "prepare" => {
            let user = args.need("admin-user")?;
            let file = args.need("admin-password-file")?;
            let password =
                std::fs::read_to_string(file).map_err(|e| format!("cannot read {file}: {e}"))?;
            canon_server::prepare::prepare(&config, user, password.trim())?
        }
        "check" => {
            let outcomes = canon_server::check::check(&service(config))?;
            let ok = outcomes.iter().all(|outcome| outcome.ok);
            println!(
                "{}",
                json!({"ok": ok, "checks": outcomes.iter().map(canon_server::check::Outcome::value).collect::<Vec<_>>()})
            );
            return Ok(if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        "sweep" => json!({"deleted": service(config).sweep(now).map_err(|e| e.to_string())?}),
        "backup" => {
            canon_server::backup::backup(&service(config), &PathBuf::from(args.need("out")?))?
        }
        other => return Err(format!("{other} is not a subcommand; {USAGE}")),
    };
    println!("{}", json!({"ok": true, "data": report}));
    Ok(ExitCode::SUCCESS)
}
