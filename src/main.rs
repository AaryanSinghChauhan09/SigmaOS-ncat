// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::{path::PathBuf, process::ExitCode};

use sigmaos_ncat::{connect, listen, receive_file, send_file, NcatConfig, NcatError};
use tracing_subscriber::EnvFilter;

fn usage(msg: &str) -> ExitCode {
    eprintln!("sigmaos-ncat: {msg}");
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  sigmaos-ncat listen [--port <PORT>] [--host <HOST>] [--timeout <ms>] [--udp]");
    eprintln!(
        "  sigmaos-ncat connect <HOST> <PORT> [--timeout <ms>] [--udp] [--tls] [--tls-insecure]"
    );
    eprintln!("  sigmaos-ncat send <HOST> <PORT> <FILE>");
    eprintln!("  sigmaos-ncat receive [--port <PORT>] [--out <FILE>]");
    ExitCode::from(2)
}

fn error(err: NcatError) -> ExitCode {
    eprintln!("sigmaos-ncat: {err}");
    ExitCode::from(1)
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("failed to create tokio runtime")
}

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_env("SIGMAOS_LOG"))
        .with_writer(std::io::stderr)
        .init();

    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        return usage("subcommand required");
    }

    match args[1].as_str() {
        "listen" => cmd_listen(&args[2..]),
        "connect" => cmd_connect(&args[2..]),
        "send" => cmd_send(&args[2..]),
        "receive" => cmd_receive(&args[2..]),
        other => usage(&format!("unknown subcommand '{other}'")),
    }
}

fn cmd_listen(args: &[String]) -> ExitCode {
    let mut cfg = NcatConfig::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                i += 1;
                if i >= args.len() {
                    return usage("--port requires a value");
                }
                match args[i].parse::<u16>() {
                    Ok(p) => cfg.port = p,
                    Err(_) => return usage("--port must be a valid port number"),
                }
            }
            "--host" => {
                i += 1;
                if i >= args.len() {
                    return usage("--host requires a value");
                }
                cfg.host = args[i].clone();
            }
            "--timeout" => {
                i += 1;
                if i >= args.len() {
                    return usage("--timeout requires a value");
                }
                match args[i].parse::<u64>() {
                    Ok(t) => cfg.timeout_ms = t,
                    Err(_) => return usage("--timeout must be milliseconds"),
                }
            }
            "--udp" => cfg.udp = true,
            other => return usage(&format!("unexpected argument '{other}'")),
        }
        i += 1;
    }

    runtime().block_on(async move {
        match listen(&cfg).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => error(e),
        }
    })
}

fn cmd_connect(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        return usage("connect requires HOST and PORT");
    }
    let host = args[0].clone();
    let port = match args[1].parse::<u16>() {
        Ok(p) => p,
        Err(_) => return usage("PORT must be a valid port number"),
    };

    let mut cfg = NcatConfig {
        host,
        port,
        ..Default::default()
    };

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--timeout" => {
                i += 1;
                if i >= args.len() {
                    return usage("--timeout requires a value");
                }
                match args[i].parse::<u64>() {
                    Ok(t) => cfg.timeout_ms = t,
                    Err(_) => return usage("--timeout must be milliseconds"),
                }
            }
            "--udp" => cfg.udp = true,
            "--tls" => cfg.tls = true,
            "--tls-insecure" => {
                cfg.tls = true;
                cfg.tls_insecure = true;
            }
            other => return usage(&format!("unexpected argument '{other}'")),
        }
        i += 1;
    }

    runtime().block_on(async move {
        match connect(&cfg).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => error(e),
        }
    })
}

fn cmd_send(args: &[String]) -> ExitCode {
    if args.len() < 3 {
        return usage("send requires HOST PORT FILE");
    }
    let host = args[0].clone();
    let port = match args[1].parse::<u16>() {
        Ok(p) => p,
        Err(_) => return usage("PORT must be a valid port number"),
    };
    let path = PathBuf::from(&args[2]);

    let cfg = NcatConfig {
        host,
        port,
        ..Default::default()
    };

    runtime().block_on(async move {
        match send_file(&cfg, &path).await {
            Ok(n) => {
                println!("sent {n} bytes");
                ExitCode::SUCCESS
            }
            Err(e) => error(e),
        }
    })
}

fn cmd_receive(args: &[String]) -> ExitCode {
    let mut cfg = NcatConfig::default();
    let mut out_path: Option<PathBuf> = None;
    let mut i = 0;

    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                i += 1;
                if i >= args.len() {
                    return usage("--port requires a value");
                }
                match args[i].parse::<u16>() {
                    Ok(p) => cfg.port = p,
                    Err(_) => return usage("--port must be a valid port number"),
                }
            }
            "--out" => {
                i += 1;
                if i >= args.len() {
                    return usage("--out requires a value");
                }
                out_path = Some(PathBuf::from(&args[i]));
            }
            other => return usage(&format!("unexpected argument '{other}'")),
        }
        i += 1;
    }

    runtime().block_on(async move {
        match receive_file(&cfg, out_path.as_deref()).await {
            Ok(n) => {
                println!("received {n} bytes");
                ExitCode::SUCCESS
            }
            Err(e) => error(e),
        }
    })
}
