use anyhow::Result;
use gpui::App;
use serde_json::Value;
use std::collections::HashMap;

use crate::command::Command;
use crate::io::{DataParser, DataSourceKind};

/// Core state passed to the user's app view.
///
/// Holds parsed input data, config options, and named commands.
/// This is plain data — not a gpui Entity.
pub struct Polymenu {
    pub input: Value,
    pub options: HashMap<String, Value>,
    pub commands: HashMap<String, Command>,
}

impl Polymenu {
    /// Get a typed option value by key, returning None if missing or wrong type.
    pub fn option<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        self.options
            .get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    /// Get a typed option value by key, falling back to a default.
    pub fn option_or<T: serde::de::DeserializeOwned>(&self, key: &str, default: T) -> T {
        self.option(key).unwrap_or(default)
    }

    /// Execute a named command asynchronously, returning parsed output.
    pub async fn run_command(
        &self,
        name: &str,
        args: Option<&HashMap<String, String>>,
        stdin: Option<Vec<String>>,
    ) -> Result<Value> {
        let cmd = self
            .commands
            .get(name)
            .ok_or_else(|| anyhow::anyhow!("command not found: {name}"))?;
        let parser = DataParser::new(
            DataSourceKind::Command(cmd.clone()),
            cmd.output_format,
            None,
        );
        parser.parse(args, stdin).await
    }
}

/// Print values to stdout (the output mechanism for polymenu).
pub fn print(values: &[&str]) {
    for v in values {
        println!("{v}");
    }
}

/// Quit the application.
pub fn close(cx: &mut App) {
    cx.quit();
}
