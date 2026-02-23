use anyhow::{Context, Result};
use clap::Parser;
use gpui::prelude::*;
use gpui::{
    px, size, Application, Bounds, WindowBackgroundAppearance, WindowBounds, WindowOptions,
};

mod app;
mod command;
mod config;
mod expansion;
mod io;
pub mod polymenu;

use config::{CliArgs, Config};
use io::{infer_format, DataParser, DataSourceKind};
use polymenu::Polymenu;

fn main() -> Result<()> {
    let cli = CliArgs::parse();

    let mut config = if let Some(ref path) = cli.config {
        Config::from_file(path)?
    } else {
        let default_path = Config::default_path();
        if default_path.exists() {
            Config::from_file(&default_path).unwrap_or_default()
        } else {
            Config::default()
        }
    };

    config.apply_cli(&cli)?;

    // Parse input synchronously (need a small tokio runtime for command sources)
    let format = infer_format(config.format, config.file.as_ref());
    let kind = if let Some(ref path) = config.file {
        DataSourceKind::File(path.clone())
    } else {
        DataSourceKind::StdIn
    };
    let parser = DataParser::new(kind, format, config.headers.clone());

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("failed to initialize tokio runtime")?;
    let input = rt.block_on(parser.parse(None, None))?;

    let pm = Polymenu {
        input,
        options: config.options.clone(),
        commands: config.commands.clone(),
    };

    let win_cfg = config.window;

    Application::new().run(move |cx| {
        gpui_component::init(cx);
        app::bind_keys(cx);

        let win_size = size(
            px(win_cfg.width.unwrap_or(600) as f32),
            px(win_cfg.height.unwrap_or(400) as f32),
        );
        let bounds = Bounds::centered(None, win_size, cx);

        let window_opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            focus: true,
            show: true,
            window_background: if win_cfg.opaque {
                WindowBackgroundAppearance::Opaque
            } else {
                WindowBackgroundAppearance::Transparent
            },
            titlebar: None,
            ..Default::default()
        };

        cx.open_window(window_opts, |window, cx| {
            let app_view = cx.new(|cx| app::AppView::new(pm, window, cx));
            cx.new(|cx| gpui_component::Root::new(app_view, window, cx))
        })
        .expect("failed to open window");
    });

    Ok(())
}
