#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use clap::{Parser, Subcommand};
use mybestreviews_lib::activation::create_activation_bundle;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "mybestreviews",
    version,
    about = "Storefront Review Showcase & Vector PDF/SVG Poster Generator for Google Maps & Tripadvisor"
)]
struct Cli {
    /// Custom data directory (defaults to ~/MyBestReviews)
    #[arg(long)]
    data_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Admin tools for encrypting your single OpenRouter API key into family activation codes
    Admin {
        #[command(subcommand)]
        action: AdminCommands,
    },
    /// Run a local loopback HTTP preview server (e.g. http://127.0.0.1:8788) without opening a native window
    Serve {
        #[arg(long, default_value_t = 8788)]
        port: u16,
    },
}

#[derive(Subcommand, Debug)]
enum AdminCommands {
    /// Generate an AES-256-GCM encrypted activation_bundle.json from your single OpenRouter API key
    CreateCodes {
        /// Your OpenRouter API key (e.g. sk-or-v1-...)
        #[arg(long)]
        openrouter_key: String,

        /// One or more activation codes (format: "NONNA-2026" or "Nonna Bakery=NONNA-2026")
        #[arg(long = "code", required = true)]
        codes: Vec<String>,

        /// Default Decision Model on OpenRouter
        #[arg(long, default_value = "typesafe/jev-1.14")]
        model: String,

        /// Output JSON path (embed in src-tauri/activation_bundle.json or place in ~/MyBestReviews/activation_bundle.json)
        #[arg(long, default_value = "src-tauri/activation_bundle.json")]
        out: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Admin {
            action:
                AdminCommands::CreateCodes {
                    openrouter_key,
                    codes,
                    model,
                    out,
                },
        }) => {
            match create_activation_bundle(&openrouter_key, &codes, Some(&model)) {
                Ok(bundle) => {
                    let json_str = serde_json::to_string_pretty(&bundle)
                        .expect("Failed to serialize ActivationBundle");
                    if let Some(parent) = out.parent() {
                        if !parent.as_os_str().is_empty() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                    }
                    if let Err(e) = std::fs::write(&out, json_str) {
                        eprintln!("Failed to write '{}': {}", out.display(), e);
                        std::process::exit(1);
                    }
                    println!(
                        "Generated {} encrypted AES-256-GCM activation slot(s) at '{}'.",
                        bundle.slots.len(),
                        out.display()
                    );
                }
                Err(err) => {
                    eprintln!("Error creating activation bundle: {}", err);
                    std::process::exit(1);
                }
            }
        }
        Some(Commands::Serve { port }) => {
            let rt = tokio::runtime::Runtime::new().expect("Failed to start Tokio runtime");
            if let Err(e) = rt.block_on(mybestreviews_lib::run_standalone_http_server(
                cli.data_dir,
                port,
            )) {
                eprintln!("{}", e);
                std::process::exit(1);
            }
        }
        None => {
            #[cfg(all(feature = "desktop", not(test)))]
            mybestreviews_lib::run_tauri_app(cli.data_dir);
            #[cfg(not(all(feature = "desktop", not(test))))]
            eprintln!("MyBestReviews built without desktop feature. Run `mybestreviews serve` or `mybestreviews admin create-codes`.");
        }
    }
}
