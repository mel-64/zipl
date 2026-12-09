use anyhow::Result;
use std::path::PathBuf;
use ureq::Agent;
use usage_rs::config::{EnvLayer, FileLayer, Format, Layers, XdgBase};
use usage_rs::{Cli, Config, Subcommands};
use zipl_lib::*;

#[derive(Config)]
#[usage(file(path = "zipl.toml", xdg = "config", format = "toml"))]
struct Settings {
    #[usage()]
    token: String,

    #[usage()]
    api_root: String,
}

#[derive(Cli)]
#[usage(bin = "zipl", unknown_flags = "error", config = Settings)]
struct Cli {
    #[usage(subcommand)]
    command: Commands,

    #[usage(long, short, global, setting = "token")]
    token: Option<String>,

    #[usage(long, short, global, setting = "api_root")]
    api_root: Option<String>,
}

#[derive(Subcommands)]
enum Commands {
    /// Upload file
    Upload {
        /// Files to upload
        #[usage(var_min = 1)]
        files: Vec<PathBuf>,
    },
    /// Shorten URL
    Shorten {
        /// Url to shorten
        #[usage()]
        url: String,
    },
}

static USER_AGENT: &str = concat!(
    env!("CARGO_PKG_NAME"),
    "/",
    env!("CARGO_PKG_VERSION"),
    " (source: git.shork.ch/melody/zipl)"
);

fn main() -> Result<()> {
    let (cli, cli_layer) = Cli::parse_with_settings();

    let config_file = FileLayer::xdg(XdgBase::Config, "zipl.toml").as_format(Format::Toml);
    let resolved = usage_rs::config::resolve(
        Cli::SETTINGS_REGISTRY,
        Layers::new()
            .then(&cli_layer)
            .then(&EnvLayer::from_process())
            .then(&config_file),
    )?;
    let settings = Settings::read(&resolved)?;

    let agent: Agent = Agent::config_builder()
        .user_agent(crate::USER_AGENT)
        .https_only(true)
        .build()
        .into();

    match &cli.command {
        Commands::Upload { files } => {
            upload::handle_upload(agent, &settings.token, &settings.api_root, files)?
                .iter()
                .for_each(|f| println!("{}", f.url));
        }
        Commands::Shorten { url } => {
            let res = url::handle_shorten(agent, &settings.token, &settings.api_root, url)?;
            println!("{}", res.url);
        }
    };
    Ok(())
}
