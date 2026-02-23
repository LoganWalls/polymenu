# Bugs
- dmenu example is now broken outside of example scripts because of src path

# Features
- Maybe switch to yarn as default installer
- Minimal example / template
- Error message when app missing (with reminder to run `--compile`)
- Don't assume input is list (update code and don't forget to update readme)
- fuzzy find endpoint
- Docs
  - "Building your app" (explain keymaps, can maybe generate API docs?)
- Launcher example
    - Maybe comment more
- Support vim-style normal mode keybinds on frontend (right now can only do single keys + mods).
- Support YAML and TOML input formats

# Refactors
- Remove `once_cell` (can use std::sync::LazyLock)
- Might be cleaner to have separate CLI Opts  (clap) and Config (serde)
    - Already a bit messy because of `options` and `mounts`
    - Could drop the `derive` crate, make repo cleaner
- Make helper for calling commands + error handling?

# Stretch
- Replicate: https://github.com/newmanls/rofi-themes-collection
- Serve files? (maybe needs security?) Maybe needed for images.
- Docs + Logo

# Security
- Check how symlinks are handled by `ServeDir`
  - Seems like no special handling, but this may be desirable (nix store, etc.)
  - Still won't serve paths with `..` so maybe it's fine?
  - Also behind auth, and only accepts connections from localhost (enforced at
    OS level)

# Notes
- How to fix piping stdin for utf8 on windows: https://stackoverflow.com/questions/49476326/displaying-unicode-in-powershell/49481797#49481797
