# Next Session Brief

This file is self-contained. Do not rely on conversational memory.

## Project and mission

- Repository: `pzac3799-blip/herzip` (project folder: `herzip`).
- Reference application: Skyfall, implemented as a macOS Swift application under `swift/`.
- Target: a fully native **Windows 11 x64 Rust application** under `rust/`.
- Final product must not contain Swift, SwiftUI, AppKit, Objective-C, macOS frameworks, Apple runtime dylibs, or a Swift bridge. `swift/` remains intact as the behavioural reference only.
- Priority: faithful behavioural migration. Preserve prompts, candidate ID formats, JSON field ordering, safety logic and model-facing contracts. Document anything Windows cannot reproduce identically; never call unfinished work complete.

## Read these first

1. `migration/ARCHITECTURE.md` — Windows-native architecture, implemented JSON module details and dependency mapping.
2. `migration/MIGRATION_PLAN.md` — ordered phases, workstreams, parity matrix and exit criteria.
3. `migration/DECISIONS.md` — accepted decisions (D-028 to D-033 cover T0.1) and open gates.
4. `migration/MIGRATION_STATUS.md` — exact current state, verified results and outstanding issues.
5. Relevant Swift source/tests only after reading the above.

## Current state (end of T0.1)

- Phase 1 inspection and Phase 2 Windows analysis are complete.
- **T0.1 is complete and verified.** The Rust workspace exists under `rust/` and currently contains one crate: `skyfall-core`.
- Files implemented:
  - `rust/Cargo.toml`, `rust/Cargo.lock`, `rust/rust-toolchain.toml` (Rust 1.85.0, rustfmt + clippy), `rust/rustfmt.toml`.
  - `rust/crates/skyfall-core/Cargo.toml` — zero third-party dependencies, `unsafe_code = "forbid"`.
  - `rust/crates/skyfall-core/src/lib.rs`, `src/error.rs` (`SkyfallError` whose `Display` is the exact message), `src/json.rs` (ordered `JsonValue`, parser, compact/pretty serializer, 10 unit tests).
  - `rust/crates/skyfall-core/tests/swift_json_fixtures.rs` — 3 integration tests against Swift-generated fixtures.
  - `rust/testdata/parity/json_cases.json` — 56 serialization values, 80 parse/error inputs.
  - `rust/testdata/parity/json_swift_expected.json` — authoritative fixture generated from Swift by CI and committed.
  - `rust/tools/swift/JsonParityFixtures.swift` — generator compiled with unmodified `swift/Sources/SkyfallCore/JSON.swift` + `Placeholder.swift`.
  - `.github/workflows/rust-windows.yml` — `swift-json-fixtures` job on `ubuntu-latest` (Swift 6.4.3) plus `workspace` matrix on `windows-latest` and `ubuntu-latest`.
- Verified on commit `5e77626`: GitHub Actions passed `swift-json-fixtures`, `workspace (windows-latest)`, and `workspace (ubuntu-latest)`:
  - `cargo fmt --all -- --check`
  - `cargo check --workspace --all-targets`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace` (10 unit + 3 Swift parity tests, using the freshly generated Swift artifact)
  - `cargo build --release --workspace`
- Original `swift/` files are unchanged. The legacy Swift `CI` workflow on `xcode-27` was queued and is unrelated to T0.1.
- FreeMilk has no local shell; compilation/tests run through GitHub Actions. Do not claim a Windows/hardware check passed unless its logged CI/manual result exists.

## Non-negotiable constraints

- Work only under `rust/`, `migration/`, and Windows CI/build files. Do not modify `swift/` unless explicitly asked.
- No Swift bridge, no macOS runtime dependency, no cloud inference fallback. Windows-native APIs via the `windows` crate (or approved equivalent) for platform work.
- Keep prompts, element IDs (`A`–`Z`, `a`–`z` excluding `n`, plus `none`), role vocabulary, route names, `cmd` key-combo tokens, JSON field names/order and model contracts byte-compatible.
- Use physical screen pixels as canonical geometry with per-monitor DPI awareness v2 (later platform work).
- Read exact Swift source before porting a module; do not approximate rules from README text.
- No placeholder implementations or fake completion. Record Adapted / Replacement / Unsupported items.
- Do not add dependencies without justification; `skyfall-core` currently has none.
- Update migration docs after every substantial change; commit coherent passing work only.

## Next implementation task — T0.2: Phase 0 inference feasibility gate (O-001)

Do not start model-dependent ports before this gate has evidence.

Files to inspect:

- `swift/Sources/SkyfallLiteRT/` (dynamic FFI boundary, C ABI usage, engine/session calls).
- `swift/Sources/SkyfallCore/Model.swift` (prompt contracts, `prepare`, `decide`, `decideShuffled`, `decideShortcuts`, `route`, `generate`/streaming, `answer`, `ground`, `verify`, `judge`, `setSpeculativeDecoding`, base-session caching).
- `config/runtime.lock`, `config/models.lock`, `scripts/fetch_runtime.sh`, `scripts/fetch_models.sh` (or equivalent scripts), `README.md`, `docs/RELEASING.md`.
- Existing CI workflows to see runner/tooling conventions.

Required work:

1. Determine whether a Windows LiteRT-LM build can load and query the pinned Gemma 4 E2B Skyfall `.litertlm` model (pinned in `config/runtime.lock` / `config/models.lock`).
2. Validate at minimum on Windows: model load, text/candidate scoring, route scoring, shortlist scoring, generation/streaming, vision/image grounding, speculative decoding if supported, memory and latency.
3. If the pinned container/runtime cannot run on Windows, evaluate a reproducible conversion path (ONNX Runtime/DirectML or another local runtime) and measure behavioural/output differences. Do not silently substitute a smaller or cloud model; no cloud fallback.
4. Record the measured decision in `migration/DECISIONS.md` D-014/O-001 and update `MIGRATION_STATUS.md` / `NEXT_SESSION.md` with exact evidence, commands, runner details and remaining risks.
5. If model files are multi-gigabyte, keep CI practical (dedicated workflow/opt-in env such as `SKYFALL_REAL_MODEL=1`, checksum verification, caching or documented manual run). Do not commit model binaries.

Exit criteria:

- A written decision names a working Windows inference path or explicitly blocks model-dependent work with evidence.
- Required operations and output-contract checks are measured; differences are documented.
- No placeholder inference backend is presented as complete.

## Following task after T0.2 — W1 deterministic core port

Continue pure core modules in this order, reading each Swift source and porting its tests/fixtures before moving on:

1. `swift/Sources/SkyfallCore/Elements.swift` — `Element`, `ModelElement`, frames, prompt lines, TUI/tree parsing (reuse `JsonValue` for JSON).
2. `swift/Sources/SkyfallCore/Actions.swift` — `AppRef`, `KeyCombo`, `Action`, externally tagged JSON action serialization with exact field order.
3. `swift/Sources/SkyfallCore/Keymap.swift` and related key-combo/parsing helpers.
4. Then W2 rules/languages/safety and W3 router/cascade/prompts/planner per `MIGRATION_PLAN.md`.
5. Resolve O-007 (JSON grapheme indexing / canonical-equivalence sort) explicitly when touching W1 contracts.

## Commands to run

From the repository root, Rust commands run in `rust/`:

```sh
cd rust
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release --workspace
```

- The checked-in `rust/testdata/parity/json_swift_expected.json` is sufficient for local `cargo test --workspace`.
- To verify against a freshly generated Swift fixture, set `SKYFALL_SWIFT_JSON_FIXTURES` to the generated JSON path.
- Regenerate the Swift fixture manually (requires a Swift compiler; CI uses preinstalled Swift 6.4.3 on `ubuntu-latest`):

```sh
swiftc -O -o /tmp/json_swift_fixtures \
  swift/Sources/SkyfallCore/JSON.swift \
  swift/Sources/SkyfallCore/Placeholder.swift \
  rust/tools/swift/JsonParityFixtures.swift
/tmp/json_swift_fixtures \
  rust/testdata/parity/json_cases.json \
  /tmp/json_swift_expected.json
```

- Pushing changes to `main` touching `rust/**`, `migration/**`, the referenced Swift JSON files, or `.github/workflows/rust-windows.yml` triggers `.github/workflows/rust-windows.yml` (`swift-json-fixtures` and the `workspace` matrix). Read results with the GitHub checks tool; failed job logs identify the failing step.
- The fixture job commits `rust/testdata/parity/json_swift_expected.json` on `main` when the Swift-generated output changes (push from GitHub Actions token does not re-trigger the workflow; pull/fetch the bot commit before continuing).

## Outstanding issues to carry forward

- **O-007:** JSON parser uses Rust scalar indexing rather than Swift extended grapheme clusters, and sorted-key comparison is UTF-8 scalar order rather than Swift canonical-equivalence order. All fixture cases pass; combining-mark/ZWJ/flag key or offset edge cases are not covered. Decide and either implement with tests or document accepted limit.
- `JsonValue::as_i64` returns `None` for infinite/out-of-range `Number` values where Swift's `Int(Double)` traps. Documented in D-029; keep this total behavior unless strict trap parity is required.
- **O-001:** Windows inference backend remains the primary open gate.
- All other platform/voice/UI workstreams (W4–W12) remain not started; see `MIGRATION_STATUS.md`.
- Legacy Swift `build-test-lint` job on custom `xcode-27` runner may remain queued/failing due runner availability; it is not part of Rust CI.

## If stopping mid-task

1. Stop starting new work.
2. Leave the workspace in a valid, testable state; do not commit half-finished placeholders as complete.
3. Run the available format/check/clippy/test commands (via CI if no local shell).
4. Update `MIGRATION_STATUS.md` with done/not-done and exact evidence.
5. Update this file with exact files changed, branch/commit, failing logs, and the next command.
6. Record any new decisions in `DECISIONS.md`.
