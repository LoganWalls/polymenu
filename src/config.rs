use anyhow::{Context, Result};
use clap::{ArgAction, Args, Parser, ValueHint};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

use crate::command::Command;
use crate::expansion::expand_path;
use crate::io::IOFormat;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct CliArgs {
    /// Read a config from a file
    #[arg(short, long, value_name = "FILE", value_hint = ValueHint::FilePath)]
    pub config: Option<PathBuf>,

    /// Read items from a file instead of STDIN
    #[arg(short, long, value_name = "FILE", value_hint = ValueHint::FilePath)]
    pub file: Option<PathBuf>,

    /// Format of STDIN or file input
    #[arg(long, value_enum, value_name = "FORMAT")]
    pub format: Option<IOFormat>,

    /// Name of each field (only used when format is headless-csv)
    #[arg(long, value_name = "COLUMN NAMES", num_args = 1..)]
    pub headers: Option<Vec<String>>,

    /// Window configuration
    #[command(flatten)]
    pub window: WindowCliArgs,

    /// Pass options as KEY=VALUE pairs
    #[arg(long = "option", action = ArgAction::Append, value_name = "KEY=VALUE")]
    pub options_cli: Vec<String>,
}

#[derive(Args, Debug)]
pub struct WindowCliArgs {
    /// Window's width in pixels
    #[arg(long = "window-width", requires = "height")]
    pub width: Option<u32>,

    /// Window's height in pixels
    #[arg(long = "window-height", requires = "width")]
    pub height: Option<u32>,

    /// Window's x coordinate in pixels
    #[arg(long = "window-x", requires = "y")]
    pub x: Option<u32>,

    /// Window's y coordinate in pixels
    #[arg(long = "window-y", requires = "x")]
    pub y: Option<u32>,

    /// Whether or not to use an opaque window (default is transparent)
    #[arg(long = "window-opaque")]
    pub opaque: bool,

    /// Whether or not the window should have decorations
    #[arg(long = "window-decorations")]
    pub decorations: bool,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Config {
    /// Read items from a file instead of STDIN
    pub file: Option<PathBuf>,

    /// Format of STDIN or file input
    pub format: Option<IOFormat>,

    /// Name of each field (only used when format is headless-csv)
    pub headers: Option<Vec<String>>,

    /// Options to be passed to the app at runtime
    #[serde(default)]
    pub options: HashMap<String, Value>,

    /// CLI commands that can be run from the app using their associated key
    #[serde(default)]
    pub commands: HashMap<String, Command>,

    /// Configuration options related to the window
    #[serde(default)]
    pub window: WindowConfig,
}

#[derive(Deserialize, Clone, Copy, Debug, Default)]
pub struct WindowConfig {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub x: Option<u32>,
    pub y: Option<u32>,
    #[serde(default)]
    pub opaque: bool,
    #[serde(default)]
    pub decorations: bool,
}

impl Config {
    pub fn from_file(path: &PathBuf) -> Result<Self> {
        let src = std::fs::read_to_string(expand_path(path)?)
            .with_context(|| format!("Could not read configuration file from: {path:?}"))?;
        Ok(toml::from_str(&src)?)
    }

    pub fn default_path() -> PathBuf {
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        let mut path =
            dirs::config_dir().expect("Could not find config directory for current user");

        #[cfg(target_os = "macos")]
        let mut path = {
            let mut path =
                dirs::home_dir().expect("Could not find home directory for current user");
            path.push(".config");
            path
        };

        path.push("polymenu");
        path.push("config.toml");
        path
    }

    /// Apply CLI argument overrides onto this config.
    pub fn apply_cli(&mut self, cli: &CliArgs) -> Result<()> {
        if let Some(ref file) = cli.file {
            self.file = Some(file.clone());
        }
        if let Some(format) = cli.format {
            self.format = Some(format);
        }
        if let Some(ref headers) = cli.headers {
            self.headers = Some(headers.clone());
        }

        // Window overrides
        if let Some(w) = cli.window.width {
            self.window.width = Some(w);
        }
        if let Some(h) = cli.window.height {
            self.window.height = Some(h);
        }
        if let Some(x) = cli.window.x {
            self.window.x = Some(x);
        }
        if let Some(y) = cli.window.y {
            self.window.y = Some(y);
        }
        if cli.window.opaque {
            self.window.opaque = true;
        }
        if cli.window.decorations {
            self.window.decorations = true;
        }

        // Parse --option KEY=VALUE pairs
        for s in cli.options_cli.iter() {
            let (k, v) = s
                .split_once('=')
                .with_context(|| format!("expected format for options is KEY=VALUE, got: {s}"))?;
            let val: Value = serde_json::from_str(v).unwrap_or_else(|_| Value::String(v.into()));
            self.options.insert(k.to_string(), val);
        }

        Ok(())
    }
}
