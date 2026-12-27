use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use figment::{
    Figment,
    providers::{Env, Format, Serialized, Toml},
};
use serde::{Deserialize, Serialize};
use std::{env, path::PathBuf};
use ureq::Agent;
use zipl_lib::*;

#[derive(Parser, Serialize, Deserialize, Debug)]
#[command(name = "zipl", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Zipline API token
    ///
    /// Set either via config, ENV VAR or cmdline arg
    #[arg(long, default_value_t, required = false, hide_default_value = true)]
    #[serde(skip_serializing_if = "std::string::String::is_empty")]
    token: String,

    /// Zipline instance root URL
    ///
    /// Set either via config, ENV VAR or cmdline arg
    #[arg(long, default_value_t, required = false, hide_default_value = true)]
    #[serde(skip_serializing_if = "std::string::String::is_empty")]
    api_root: String,
}

#[derive(Subcommand, Serialize, Deserialize, Debug)]
enum Commands {
    /// Upload file
    Upload {
        /// Files to upload
        #[arg(num_args(1..))]
        files: Vec<PathBuf>,
    },
    /// Shorten URL
    Shorten {
        /// Url to shorten
        #[arg()]
        url: String,
    },
}

static USER_AGENT: &str = concat!(
    env!("CARGO_PKG_NAME"),
    "/",
    env!("CARGO_PKG_VERSION"),
    " (source: git.shork.ch/melody/zipl)"
);
static CONFIG_NAME: &str = "zipl.toml";

fn main() -> Result<()> {
    let mut cli = Figment::new().merge(Toml::file(CONFIG_NAME));

    if let Ok(config_dir) = env::var("XDG_CONFIG_HOME") {
        cli = cli.merge(Toml::file_exact(format!("{config_dir}/{CONFIG_NAME}")))
    } else if let Ok(home) = env::var("HOME") {
        cli = cli.merge(Toml::file_exact(format!("{home}/.config/{CONFIG_NAME}")))
    };

    let cli: Cli = cli
        .merge(Serialized::defaults(Cli::parse()))
        .merge(Env::prefixed("ZIPL_"))
        .extract().context("Something went wrong. Please doublecheck configuration and cmdargs, if in doubt check out --help.")?;

    let agent: Agent = Agent::config_builder()
        .user_agent(crate::USER_AGENT)
        .https_only(true)
        .http_status_as_error(false)
        .build()
        .into();

    match cli.command {
        Commands::Upload { files } => {
            upload::handle_upload(agent, &cli.token, &cli.api_root, &files)?
                .iter()
                .for_each(|f| println!("{}", f.url));
        }
        Commands::Shorten { url } => {
            let res = url::handle_shorten(agent, &cli.token, &cli.api_root, &url)?;
            println!("{}", res.url);
        }
    };
    Ok(())
}
