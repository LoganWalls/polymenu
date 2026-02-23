# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Polymenu is a cross-platform (Wayland, X11, macOS) tool for creating personalized ephemeral GUI interfaces for CLI tools. Similar to `rofi`/`dmenu` but cross-platform, with structured input support. Uses a suckless-style model: users edit `src/app.rs` and recompile to customize the UI. The default app is a dmenu-style fuzzy selector built with **gpui** (Zed's GPU-accelerated UI framework).

## Build Commands

```bash
# Build the Rust binary
cargo build

# Install the binary locally
cargo install --path .

# Run with JSON input
echo '["foo","bar","baz"]' | polymenu --format json

# Run with raw text input (one item per line)
printf "foo\nbar\nbaz\n" | polymenu --format raw

# Run with a config file
echo '["a","b","c"]' | polymenu --config gallery/dmenu.toml --format json

# Pass options via CLI
echo '["a","b","c"]' | polymenu --format json --option case_sensitive=true
```

There is no test suite or linter configured. The `gallery/dmenu.toml` config can be used for manual testing.

## Dev Environment

Uses **Nix flakes** with direnv for the development environment (`nix develop` or `direnv allow`). The Nix shell provides: Rust nightly toolchain, nushell, and fd. Platform-specific native deps: Vulkan/Wayland/X11 libs on Linux, libiconv on macOS.

Rust edition is **2024** and requires a **nightly** toolchain (configured in `rust-toolchain.toml`).

The gpui crate uses the `runtime_shaders` feature to compile Metal shaders at runtime, avoiding the need for Xcode's Metal Toolchain in the Nix build environment.

## Architecture

### Single Crate

Single `[package]` crate at the root (no workspace):

- **`src/main.rs`** - Entry point. Parses CLI args (`CliArgs`) and config file (`Config`), parses input via a small tokio runtime, constructs a `Polymenu` context, then launches the gpui application with a window wrapping `app::AppView` inside `gpui_component::Root`.
- **`src/app.rs`** - The user-editable UI definition. Default is a dmenu clone with: text input (gpui-component `Input`), virtualized item list (`uniform_list`), substring filtering, multi-select (Tab), submit (Enter), close (Escape). Defines actions (`CursorUp`, `CursorDown`, `Submit`, `Close`, `ToggleSelection`) and keybindings.
- **`src/polymenu.rs`** - `Polymenu` struct holding parsed input, config options, and named commands. Provides `option::<T>(key)`, `option_or::<T>(key, default)`, `run_command(name, args, stdin)` methods. Free functions `print(values)` and `close(cx)` for output and quitting.
- **`src/config.rs`** - Separate `CliArgs` (clap `Parser`) and `Config` (serde `Deserialize`) structs. `Config::apply_cli(&mut self, cli)` merges CLI overrides. `WindowConfig` stores raw `u32` values converted to gpui types in `main.rs`.
- **`src/io.rs`** - Input parsing. Handles Raw, JSON, JSONLines, CSV, and headless CSV formats from stdin, files, or command output. `DataParser` with `DataSourceKind` enum. `infer_format()` helper for file-extension-based format detection.
- **`src/command.rs`** - Async CLI command execution with `$var` argument templating via `shellexpand`. Uses tokio process spawning.
- **`src/expansion.rs`** - Shell/path expansion (`~`, `$ENV_VAR`) for config paths.

### Key Dependencies

- **gpui** (0.2.2) - GPU-accelerated UI framework from Zed. Handles windowing, rendering, layout (Tailwind-style fluent API), actions, keybindings.
- **gpui-component** (0.5.1) - UI component library on top of gpui. Provides `Input`/`InputState` for text input, `Root` for window root wrapper.
- **clap** - CLI argument parsing.
- **serde** + **toml** - Config file deserialization.
- **tokio** (minimal: `rt`, `process`, `io-util`) - Async runtime for command execution and input parsing.

### Data Flow

CLI input (stdin/file) -> Rust parses to `serde_json::Value` -> `Polymenu` struct holds data -> gpui `AppView` renders items from `Polymenu.input` -> User filters/selects -> `polymenu::print()` writes to stdout -> `polymenu::close()` quits.

### Key Patterns

- **gpui-component Root wrapper**: The window root view must be `gpui_component::Root`, which wraps the user's `AppView`. This is required for gpui-component widgets (Input, etc.) to function.
- **Config precedence**: TOML file values are overridden by CLI arguments via `Config::apply_cli()`.
- **Input subscription**: `AppView` subscribes to `InputEvent::Change` on the `InputState` entity to refilter items when the search query changes. The `Subscription` must be stored in the struct to stay alive.
- **Action dispatch**: Actions are defined via `actions!()` macro, bound globally in `bind_keys()`, and handled via `on_action(cx.listener(...))` on the focused root div.
- **uniform_list**: Used for virtualized rendering of potentially large item lists. Requires `flex_grow().min_h_0()` directly on the list element for proper layout.
