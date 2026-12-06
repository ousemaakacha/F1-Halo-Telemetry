# F1 Halo Telemetry

- Preserve existing changes in the working tree. This repository contains an in-progress Swofty integration.
- Native Rust/Win32 application: there is no web frontend or Node build.
- Read `docs/ARCHITECTURE.md`, `docs/RIE_DESIGN.md` and `docs/PROJECT_STATUS.md` before changing race intelligence.
- Keep UDP parsing, normalized race intelligence and Direct2D rendering separate. Keep new RIE analysis and recorder disk I/O off the UI/UDP threads.
- Missing telemetry stays unavailable. Preserve source, session, timeline and channel age. Synthetic data is never real validation.
- Use documented UDP/Swofty interfaces only. Do not add process memory access, injection or game control.
- Build on Windows with the GNU toolchain and the LLVM tools already in `.cache/build-tools`; see `scripts/Build.ps1`.
- Required checks: formatting, `cargo check`, Clippy with warnings denied, tests, release build and the relevant synthetic benchmark. Record actual results in `docs/PROJECT_STATUS.md`.
- Add no cloud dependency or generative AI before the deterministic foundation has real-session validation.
