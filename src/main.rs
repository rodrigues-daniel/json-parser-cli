use clap::{Parser, Subcommand};
use colored::*;
use serde_json::{to_string_pretty, Value};
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "jsonp")]
#[command(about = "Uma ferramenta CLI para parsear e manipular JSON", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Valida se o JSON é válido
    Validate {
        /// Caminho do arquivo JSON (use '-' para stdin)
        #[arg(value_name = "FILE")]
        file: String,
    },

    /// Formata o JSON de forma legível
    Pretty {
        /// Caminho do arquivo JSON (use '-' para stdin)
        #[arg(value_name = "FILE")]
        file: String,

        /// Arquivo de saída (opcional)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Minifica o JSON removendo espaços
    Minify {
        /// Caminho do arquivo JSON (use '-' para stdin)
        #[arg(value_name = "FILE")]
        file: String,

        /// Arquivo de saída (opcional)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Extrai um valor usando um caminho (ex: "user.name")
    Get {
        /// Caminho do arquivo JSON (use '-' para stdin)
        #[arg(value_name = "FILE")]
        file: String,

        /// Caminho para o valor (ex: "user.name" ou "items[0]")
        #[arg(value_name = "PATH")]
        path: String,
    },

    /// Mostra informações sobre o JSON
    Info {
        /// Caminho do arquivo JSON (use '-' para stdin)
        #[arg(value_name = "FILE")]
        file: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Validate { file } => match read_json(&file) {
            Ok(_) => println!("{}", "✓ JSON válido!".green()),
            Err(e) => {
                eprintln!("{} {}", "✗ JSON inválido:".red(), e);
                std::process::exit(1);
            }
        },

        Commands::Pretty { file, output } => match read_json(&file) {
            Ok(json) => {
                let pretty = to_string_pretty(&json).unwrap();
                match output {
                    Some(path) => {
                        fs::write(&path, &pretty).expect("Erro ao escrever arquivo");
                        println!(
                            "{} {}",
                            "✓ JSON formatado salvo em:".green(),
                            path.display()
                        );
                    }
                    None => println!("{}", pretty),
                }
            }
            Err(e) => {
                eprintln!("{} {}", "Erro:".red(), e);
                std::process::exit(1);
            }
        },

        Commands::Minify { file, output } => match read_json(&file) {
            Ok(json) => {
                let minified = json.to_string();
                match output {
                    Some(path) => {
                        fs::write(&path, &minified).expect("Erro ao escrever arquivo");
                        println!(
                            "{} {}",
                            "✓ JSON minificado salvo em:".green(),
                            path.display()
                        );
                    }
                    None => println!("{}", minified),
                }
            }
            Err(e) => {
                eprintln!("{} {}", "Erro:".red(), e);
                std::process::exit(1);
            }
        },

        Commands::Get { file, path } => match read_json(&file) {
            Ok(json) => match get_value(&json, &path) {
                Some(value) => println!("{}", to_string_pretty(&value).unwrap()),
                None => {
                    eprintln!("{} Caminho '{}' não encontrado", "✗".red(), path);
                    std::process::exit(1);
                }
            },
            Err(e) => {
                eprintln!("{} {}", "Erro:".red(), e);
                std::process::exit(1);
            }
        },

        Commands::Info { file } => match read_json(&file) {
            Ok(json) => print_info(&json),
            Err(e) => {
                eprintln!("{} {}", "Erro:".red(), e);
                std::process::exit(1);
            }
        },
    }
}

fn read_json(file: &str) -> Result<Value, String> {
    let content = if file == "-" {
        let mut buffer = String::new();
        io::stdin()
            .read_to_string(&mut buffer)
            .map_err(|e| format!("Erro ao ler stdin: {}", e))?;
        buffer
    } else {
        fs::read_to_string(file).map_err(|e| format!("Erro ao ler arquivo: {}", e))?
    };

    serde_json::from_str(&content).map_err(|e| format!("Erro ao parsear JSON: {}", e))
}

fn get_value<'a>(json: &'a Value, path: &str) -> Option<&'a Value> {
    let parts: Vec<&str> = path.split('.').collect();
    let mut current = json;

    for part in parts {
        if let Some(idx_start) = part.find('[') {
            let key = &part[..idx_start];
            let idx_end = part.find(']')?;
            let index: usize = part[idx_start + 1..idx_end].parse().ok()?;

            current = current.get(key)?.get(index)?;
        } else {
            current = current.get(part)?;
        }
    }

    Some(current)
}

fn print_info(json: &Value) {
    println!("{}", "Informações do JSON:".cyan().bold());
    println!("{}: {}", "Tipo".yellow(), get_type(json));

    match json {
        Value::Object(map) => {
            println!("{}: {}", "Número de chaves".yellow(), map.len());
            println!("\n{}:", "Chaves".cyan());
            for key in map.keys() {
                let val_type = get_type(&map[key]);
                println!("  • {} ({})", key.green(), val_type);
            }
        }
        Value::Array(arr) => {
            println!("{}: {}", "Tamanho do array".yellow(), arr.len());
            if !arr.is_empty() {
                println!("{}: {}", "Tipo dos elementos".yellow(), get_type(&arr[0]));
            }
        }
        _ => {}
    }

    let json_str = json.to_string();
    println!("\n{}: {} bytes", "Tamanho".yellow(), json_str.len());
}

fn get_type(value: &Value) -> &str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}
