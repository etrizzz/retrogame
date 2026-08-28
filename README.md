# RetroHub

RetroHub is a native, offline-first Linux application intended to bridge legally owned classic PC game media and a reproducible playable environment. It is early foundation software: the current vertical slice passively scans a folder through either the GTK application or CLI and initializes the versioned SQLite catalogue.

RetroHub never distributes games, proprietary operating systems, BIOS files, cracks or DRM bypasses. A scan does not execute discovered files.

## Build and test
```bash
cargo build --workspace
cargo test --workspace
cargo run -p retrohub-cli -- scan /path/to/game --json
cargo run -p retrohub-cli -- database --path /tmp/retrohub.db
```

The container-independent GTK build needs GTK 4 development files:
```bash
cargo run -p retrohub-gtk --features gui
```
On Debian/Mint install `libgtk-4-dev` and `pkg-config` first. Without the feature the binary prints a precise dependency/build instruction rather than pretending to provide a GUI.

See [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) and the architecture decisions under `docs/architecture/`.
