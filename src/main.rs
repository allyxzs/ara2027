//! CLI for ARA 2027: demo, plan, grafico, serve, --version.
use ara2027::grafico::grafico_svg;
use ara2027::json::{analisar, Valor};
use ara2027::nucleo::{demo_texto, payload_json};
use ara2027::web::servir;
use std::process::exit;

const USAGE: &str = "usage: ara2027 [demo|plan <file.json>|grafico [path]|serve|--version] [--lang en|pt|es]";

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|x| x == "--lang") {
        if i + 1 >= args.len() || !["en", "pt", "es"].contains(&args[i + 1].as_str()) {
            eprintln!("{}", USAGE);
            exit(2);
        }
        args.drain(i..=i + 1);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "demo" => println!("{}", demo_texto()),
        "--version" => println!("ara2027 1.0.0"),
        "plan" => {
            if args.len() < 2 {
                eprintln!("{}", USAGE);
                exit(2);
            }
            let texto = std::fs::read_to_string(&args[1]).unwrap_or_else(|e| {
                eprintln!("{}", e);
                exit(1);
            });
            match analisar(&texto) {
                Ok(v) => {
                    let itens = match v.get("items") {
                        Some(Valor::Lista(l)) => l.clone(),
                        _ => Vec::new(),
                    };
                    println!("{}", payload_json(&itens));
                }
                Err(e) => {
                    eprintln!("{}", e);
                    exit(1);
                }
            }
        }
        "grafico" => {
            let svg = grafico_svg(None);
            if args.len() > 1 {
                if let Err(e) = std::fs::write(&args[1], svg) {
                    eprintln!("{}", e);
                    exit(1);
                }
            } else {
                print!("{}", svg);
            }
        }
        "serve" => {
            if let Err(e) = servir() {
                eprintln!("{}", e);
                exit(1);
            }
        }
        _ => {
            eprintln!("{}", USAGE);
            exit(2);
        }
    }
}
