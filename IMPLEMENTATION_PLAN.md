# RetroHub implementation plan

## Product architecture
RetroHub is an offline-first native desktop product organized as a hexagonal Rust workspace. Frontends (`retrohub-gtk`, `retrohub-cli`) call application/domain APIs; adapters implement SQLite, passive detection and external runners. The three security phases—**scan**, **plan**, **execute**—remain separate. Scanning never starts discovered content, plans are typed and inspectable, and execution always requires explicit consent.

## Stack and dependencies
- Rust stable (MSRV 1.85), Cargo workspace, typed errors (`thiserror`) and structured logs (`tracing`).
- GTK 4 without libadwaita, preserving Mint/Cinnamon system theming. GTK is a build feature so core and CI tests remain usable on headless builders.
- SQLite through `rusqlite`, initially bundled for deterministic developer builds; Debian packaging links the produced native application.
- Serde JSON/TOML/YAML (TOML/YAML added when their first persisted format lands), UUID identifiers and XDG directories.
- UDisks2 over D-Bus in the media milestone; runtimes are subprocesses behind the `Runner` trait, never shell commands.

## Modules
- `retrohub-core`: stable domain model and application contracts.
- `retrohub-database`: migrations, repositories, transactions, backup/restore.
- `retrohub-detector`: passive folder/media/executable inspection and confidence evidence.
- `retrohub-runners`: runtime descriptors and lifecycle contract.
- `retrohub-cli`: automation and QA frontend using the same libraries as GTK.
- `retrohub-gtk`: native, accessible desktop frontend; background job integration follows in M1.
- Planned focused crates: media, archive security, manifests, jobs, installer, Wine, DOSBox, ScummVM, saves, diagnostics and platform adapters.

## Principal risks and mitigations
| Risk | Mitigation |
| --- | --- |
| Hostile archives/media | Bounded parsing, no link following, extraction quotas, fuzzing, staging directories. |
| GTK availability differs across Mint releases | Target documented Mint baseline, CI package matrix, no libadwaita, optional headless build. |
| Old DRM cannot run legally | Detect and explain; preserve the install; never acquire or apply cracks. |
| Runtime updates regress games | Immutable versioned runner descriptors and per-game isolation. |
| Installation interruption | Journaled job state, staging, resumable checkpoints, rollback. |
| Metadata outage/privacy | Local cache, opt-in network providers, offline launch path. |
| Scope growth | Vertical milestones with acceptance gates and synthetic fixtures. |

## Roadmap and milestones
0. **Foundation (current):** workspace, GTK folder scan, CLI, SQLite schema/migration, runner API, documentation, CI and Debian skeleton.
1. **Reliable ingestion:** asynchronous jobs, XDG paths, ZIP security, PE/NE parser, executable/installer reports, confidence evidence, GUI result page.
2. **Media:** ISO/BIN-CUE inspection and UDisks2 read-only optical discovery with multi-disc identity.
3. **Windows vertical slice:** installation plan/transaction, isolated Wine prefix, supervised launch, play session and a redistributable test program.
4. **Specialized runtimes:** ScummVM first-choice detection, DOSBox/DOSBox-X templates and UMU adapter.
5. **Library product:** profiles, search/filter, game page, saves, import/export and artwork cache.
6. **Diagnostics and repair:** doctor, crash classification, reversible compatibility snapshots and legal DRM reporting.
7. **Legacy environments:** old installer extraction and user-supplied Windows media workflow.
8. **Release hardening:** performance, accessibility, French/English gettext, fuzzing, signed compatibility updates and complete `.deb`.

## Test strategy
- Unit: domain validation, score arithmetic, PE/NE parsing, safe paths, manifest schema, repositories and planner.
- Integration: synthetic directory, ZIP, ISO, fake optical media, installers, runner selection, migration upgrades and rollback.
- Security: fuzz archive/executable/manifest/metadata parsers; decompression and file-count limits.
- UI: GTK action tests plus a Mint Cinnamon smoke test under X11 and Wayland.
- CI gates: formatting, Clippy with warnings denied, all workspace tests, audit and release build.

Each milestone is complete only when code, typed failures, tests, connected UI, documentation and a successful clean build exist.
