# Next Session Brief

This file is self-contained. Do not rely on conversational memory.

## Project and mission

- Repository: `pzac3799-blip/herzip` (project folder: `herzip`).
- Reference application: Skyfall, currently implemented as a macOS Swift application under `swift/`.
- Target: a fully native **Windows 11 x64 Rust application** under `rust/`.
- The final product must not contain Swift, SwiftUI, AppKit, Objective-C, macOS frameworks, Apple runtime dylibs, or a Swift bridge. The original `swift/` tree stays intact as the behavioural reference only.
- User priority: faithful behavioural migration, not a simplified recreation. Preserve prompts, candidate ID formats, JSON field ordering, safety logic and model-facing contracts. Document anything Windows cannot reproduce identically; never call unfinished work complete.

## Read these first

1. `migration/ARCHITECTURE.md` — Windows-native architecture and full macOS-to-Windows dependency mapping.
2. `migration/MIGRATION_PLAN.md` — ordered phases, workstreams, parity matrix and exit criteria.
3. `migration/DECISIONS.md` — accepted decisions and open technical gates.
4. `migration/MIGRATION_STATUS.md` — exact current state and what is not done.
5. `swift/Package.swift` and the relevant Swift source/tests only after reading the migration docs.

## Current state

- Phase 1 inspection completed.
- Phase 2 Windows migration analysis completed.
- Only the five required documentation files under `migration/` have been created.
- No `rust/` directory, `Cargo.toml`, Rust source, Windows CI workflow or Windows implementation exists yet.
- Original `swift/` files have not been modified.
- No Rust compilation or tests have been run; this chat environment has no local shell.
- Use GitHub Actions with a Windows runner (`windows-latest`) to compile/test once the workflow is added. Real UIA, screen capture, input, audio and tray verification requires an interactive Windows 11 desktop and cannot be proven from compilation alone.

## Non-negotiable constraints

- Work only under `rust/`, `migration/` and new Windows build/CI files in the implementation phases. Do not alter `swift/` unless the user explicitly asks.
- Choose the **windows** crate (or equivalent approved Rust Windows bindings) for Win32/COM/WinRT APIs. No Swift bridge, no WebView2 application shell, no cloud inference fallback.
- Keep prompts, element IDs (`A`–`Z`, `a`–`z` excluding `n`, plus `none`), role vocabulary, route names, `cmd` key-combo tokens, JSON field names/order, and model result contracts byte-compatible.
- Use physical screen pixels as the canonical geometry unit with per-monitor DPI awareness v2.
- Read exact source before porting a module; do not approximate rules from README text.
- No placeholder implementations or fake success. Mark features Adapted / Unsupported and record evidence.
- Keep the migration docs current after every substantial change.
- Commit only coherent, tested changes when the user asks or when the workflow explicitly authorizes commits. Check `git_status` and `git_diff` first.

## First concrete implementation task — T0.1

**Bootstrap the Windows Rust workspace, CI, and the first deterministic contract slice.**

Do not start the full app or UI yet. Exact steps:

1. Create `rust/Cargo.toml` as a workspace (use resolver 2).
2. Create `rust/rust-toolchain.toml` pinning a stable Rust toolchain for Windows MSVC.
3. Create the first real crate, `rust/crates/skyfall-core/`, and implement the ordered JSON value/parser/serializer ported from `swift/Sources/SkyfallCore/JSON.swift`:
   - compact and pretty serialization;
   - optional sorted keys;
   - `serde_json`-style escaping, including `\u00XX` for remaining control characters;
   - non-finite numbers serialized as `null`;
   - parser behavior for strings, escapes, surrogate pairs, arrays, objects, numbers, booleans, null and trailing-data rejection.
4. Add Rust tests mirroring the relevant Swift `JSONValue` behavior and edge cases. Do not introduce a fake app, fake model, or placeholder UI.
5. Add `.github/workflows/rust-windows.yml` running on `windows-latest`:
   - `cargo fmt --all -- --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
   - `cargo build --release`
6. Run the checks through the Windows CI workflow and read the logs. If the environment cannot run them, report that honestly and leave clear instructions.
7. Update `migration/MIGRATION_STATUS.md` and `migration/NEXT_SESSION.md` with the exact result and next task.

### Definition of done for T0.1

- Workspace and `skyfall-core` build on Windows CI.
- JSON tests pass, including key-order control and escaping edge cases.
- No Swift/macOS dependency is introduced.
- CI uses the pin/toolchain correctly and is reproducible.
- Docs show the actual verification state and the next task.

## Next task after T0.1 — Phase 0 inference gate (O-001)

Before porting model-dependent logic, run an inference feasibility spike:

- Determine whether the pinned Gemma 4 E2B Skyfall `.litertlm` model can be loaded and queried on Windows through a Windows LiteRT-LM build or source build.
- Validate at minimum: load, text scoring, generation, streaming, vision/image input, candidate scoring and performance/memory characteristics.
- If it cannot run unchanged, evaluate an ONNX Runtime/DirectML or other conversion path and measure prompt/output/behaviour differences.
- Record the measured outcome in `migration/DECISIONS.md` (D-014/O-001) before selecting a backend. Do not silently substitute a smaller or cloud model.

After the gate, port deterministic core modules (JSON, actions, key combos, grammar, languages, safety, prompts) and their tests before platform-heavy components.

## Windows implementation cautions

- Full UI Automation tree walking can hang on unresponsive apps. Keep UIA work off the UI thread and enforce bounded walks.
- Do not attempt to automate elevated windows; UIPI blocks normal-integrity processes. Refuse with a clear message.
- Stop automation if the input desktop is secure (UAC/logon) or a password prompt is active. Never read password field values.
- Low-level hook injection flags are not as strong as macOS's hardware proof. Keep confirmation controls out of UIA invocation paths and link any strengthening decision to O-003.
- Windows foreground activation is restricted; never report a failed activation as success.
- `Ctrl+Space`, `Alt+Space`, and `Ctrl+Shift+Esc` conflict with Windows/IME behavior. Global shortcut defaults must be configurable and tested.
- `skyfall.exe` and `Skyfall.exe` cannot coexist on Windows. Use `Skyfall.exe` for the GUI and `skyfall-cli.exe` for the console CLI.
- Screen capture, OCR, microphone permission and echo behavior must be tested on a real Windows 11 desktop before being marked verified.

## Environment limitations to remember

- The FreeMilk environment is on an iPhone/iPad with file and GitHub tools, not a local Windows shell.
- Windows compilation/testing happens through GitHub Actions (`windows-latest`) or a user-provided Windows machine.
- Hardware-dependent validation requires an interactive Windows session and explicit gated tests:
  - `SKYFALL_REAL_MODEL=1` for real inference;
  - `SKYFALL_LIVE_TESTS=1` for UIA/input/capture fixture tests;
  - `SKYFALL_AUDIO_TESTS=1` for real audio tests.
- Never claim a hardware test passed without its logged result.

## If stopping mid-task

1. Stop starting new work.
2. Leave the build in the best valid state possible; do not commit half-finished placeholder code as complete.
3. Run the available format/lint/test checks.
4. Update `MIGRATION_STATUS.md` with done/not-done and evidence.
5. Update this file with exact files changed, current branch/commit, failing logs, and the next command.
6. Record any new decisions in `DECISIONS.md`.
