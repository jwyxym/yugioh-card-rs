#[cfg(not(target_arch = "wasm32"))]
mod native {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use clap::{Parser, Subcommand};
    use std::{
        fs,
        io::{self, Read, Write},
        path::{Path, PathBuf},
    };
    use yugioh_card::{Card, CardKind};

    #[derive(Parser)]
    #[command(version, about)]
    struct Cli {
        #[command(subcommand)]
        command: Command,
    }

    #[derive(Subcommand)]
    enum Command {
        /// List available card templates and their native sizes.
        Types,
        /// List the asset paths a card will load.
        Assets {
            #[arg(long, default_value = "yugioh")]
            kind: CardKind,
            /// Card JSON file, or '-' for stdin.
            #[arg(short, long)]
            input: PathBuf,
        },
        /// Render one card as PNG.
        Render {
            #[arg(long, default_value = "yugioh")]
            kind: CardKind,
            /// Card JSON file, or '-' for stdin.
            #[arg(short, long)]
            input: PathBuf,
            /// PNG output file, or '-' for stdout.
            #[arg(short, long)]
            output: PathBuf,
            /// Prepared resource directory.
            #[arg(long, default_value = "assets")]
            assets: PathBuf,
            /// Artwork file. Overrides the JSON artwork field.
            #[arg(long)]
            artwork: Option<PathBuf>,
            /// Override the JSON renderScale.
            #[arg(long)]
            scale: Option<f32>,
        },
    }

    pub fn run() -> Result<(), String> {
        match Cli::parse().command {
            Command::Types => {
                for kind in CardKind::ALL {
                    let (w, h) = kind.dimensions();
                    println!("{kind}\t{w}x{h}");
                }
            }
            Command::Assets { kind, input } => {
                let card = read_card(kind, &input, None)?;
                for key in card.required_assets()? {
                    println!("{key}");
                }
            }
            Command::Render {
                kind,
                input,
                output,
                assets,
                artwork,
                scale,
            } => {
                let card = read_card(kind, &input, scale)?;
                let art = read_artwork(&card, &input, artwork)?;
                let png = card.render_png(
                    |key| {
                        let path = assets.join(key);
                        fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))
                    },
                    art.as_deref(),
                )?;
                if output == Path::new("-") {
                    io::stdout()
                        .lock()
                        .write_all(&png)
                        .map_err(|error| error.to_string())?;
                } else {
                    fs::write(&output, png)
                        .map_err(|error| format!("{}: {error}", output.display()))?;
                }
            }
        }
        Ok(())
    }

    fn read_card(kind: CardKind, path: &Path, scale: Option<f32>) -> Result<Card, String> {
        let mut json = String::new();
        if path == Path::new("-") {
            io::stdin()
                .lock()
                .read_to_string(&mut json)
                .map_err(|error| format!("stdin: {error}"))?;
        } else {
            json =
                fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        }
        let json = json.trim_start_matches('\u{feff}');
        let mut data: yugioh_card::CardData =
            serde_json::from_str(json).map_err(|error| format!("invalid card JSON: {error}"))?;
        if let Some(scale) = scale {
            data.render_scale = scale;
        }
        Ok(Card { kind, data })
    }

    fn read_artwork(
        card: &Card,
        input: &Path,
        override_path: Option<PathBuf>,
    ) -> Result<Option<Vec<u8>>, String> {
        if !card.uses_artwork() {
            return Ok(None);
        }
        let value = &card.data.artwork;
        let path = match override_path {
            Some(path) => path,
            None if value.is_empty() => return Ok(None),
            None if value.starts_with("data:") => {
                let (header, encoded) = value.split_once(',').ok_or("invalid artwork data URL")?;
                if !matches!(header, "data:image/png;base64" | "data:image/jpeg;base64" | "data:image/webp;base64") {
                    return Err("artwork data URL must contain base64 PNG, JPEG or WebP".into());
                }
                return STANDARD
                    .decode(encoded)
                    .map(Some)
                    .map_err(|error| format!("invalid artwork data URL: {error}"));
            }
            None if value.contains("://") => {
                return Err(
                    "CLI artwork must be a local file or a base64 PNG/JPEG/WebP data URL".into(),
                );
            }
            None => input.parent().unwrap_or(Path::new("")).join(value),
        };
        fs::read(&path)
            .map(Some)
            .map_err(|error| format!("{}: {error}", path.display()))
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    match native::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {}
