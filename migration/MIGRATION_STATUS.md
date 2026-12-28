# Migration Status

## Current snapshot

- **Current phase:** Phase 0 — bootstrap and inference gate.
- **Completed implementation milestone:** T0.1 — Rust workspace bootstrap, ordered JSON port, Swift-generated parity fixtures and CI.
- **Next milestone:** T0.2 — Phase 0 inference feasibility gate (O-001).
- **Reference repository:** `pzac3799-blip/herzip`
- **Reference revision:** `c01d9af` on `main`
- **Reference platform:** macOS 27 / Apple silicon / Swift 6.4
- **Target platform:** Windows 11 x64 / Rust / native Windows APIs
- **Original Swift source:** Preserved unchanged under `swift/`.
- **Rust workspace:** Exists under `rust/`; currently contains `skyfall-core` only.
- **Toolchain:** Rust 1.85.0 pinned in `rust/rust-toolchain.toml` (edition 2021, resolver 2).
- **Verified implementation commit:** `5e77626` — Rust CI workflow passed on Windows and Ubuntu.
- **Local shell availability:** None in the FreeMilk environment; verification ran through GitHub Actions on hosted runners.

## Completed work

### Phase 1 — Repository inspection

- Located and inspected `pzac3799-blip/herzip`.
- Confirmed public repository, `admin` role for the connected account, default branch `main`.
- Audited Swift package manifest, targets, sources, tests, resources, runtime/model locks, benchmarks, scripts and workflows.
- Established the app as Skyfall, a local-first computer-use agent, and identified its deterministic core, platform adapters, session layer, voice stack, inference boundary and UI.

### Phase 2 — Windows migration analysis

Saved the complete Windows-native migration plan and architecture under `migration/`:

- `MIGRATION_PLAN.md` — scope, dependency elimination, phased roadmap, parity matrix, verification and risks.
- `ARCHITECTURE.md` — Windows architecture, Swift framework audit and macOS-to-Windows mapping.
- `DECISIONS.md` — accepted decisions and open gates.
- `NEXT_SESSION.md` — continuation instructions.
- `MIGRATION_STATUS.md` — this file.

### T0.1 — Workspace bootstrap and ordered JSON parity (complete)

Implemented:

- `rust/Cargo.toml` workspace (`resolver = "2"`, edition 2021, `rust-version = "1.85"`), `rust/Cargo.lock`, `rust/rust-toolchain.toml` (1.85.0 with `rustfmt`, `clippy`), `rust/rustfmt.toml`.
- `rust/crates/skyfall-core/`:
  - zero third-party dependencies and `unsafe_code = "forbid"`;
  - `src/lib.rs` exposes `SkyfallError` and `json`;
  - `src/error.rs` ports `Placeholder.swift` (`Display` is the exact message);
  - `src/json.rs` ports `swift/Sources/SkyfallCore/JSON.swift`:
    - ordered `JsonValue` enum (`String`, `Int(i64)`, `Number(f64)`, `Bool`, `Null`, `Array`, `Object`) with `Vec<(String, JsonValue)>` objects;
    - accessors `as_str`, `as_bool`, `as_f64`, `as_i64`, `as_array`, `as_object`, `get`, `get_index`;
    - compact `stringify` and two-space `pretty_string` with explicit `sorted_keys` parameter and stable sorting;
    - exact Swift escaping, non-finite `null` output and Swift `Double.description` formatting rules;
    - parser mirroring Swift's grammar and error messages, including Unicode whitespace, signs/leading zeros, `1.`/`.5`, numeric overflow/underflow, surrogate-pair decoding with U+FFFD replacement, Swift `UInt32(hex, radix: 16)` sign semantics and duplicate-key preservation;
    - 10 unit tests.
- `rust/crates/skyfall-core/tests/swift_json_fixtures.rs`: 3 integration tests comparing exact serialization, sorted/pretty round trips and parse results/errors against Swift-generated expectations.
- `rust/testdata/parity/json_cases.json`: shared manifest with 56 serialization values and 80 parsing/error inputs.
- `rust/tools/swift/JsonParityFixtures.swift`: generator compiled in CI with the unmodified `swift/Sources/SkyfallCore/JSON.swift` and `Placeholder.swift` (Swift 6.4.3 on `ubuntu-latest`).
- `rust/testdata/parity/json_swift_expected.json`: authoritative fixture generated from Swift by CI and checked in.
- `.github/workflows/rust-windows.yml`:
  - `swift-json-fixtures` — compiles the reference Swift JSON implementation + generator, uploads the fixture artifact and syncs it into the repository on `main`;
  - `workspace` matrix on `windows-latest` and `ubuntu-latest` — downloads the Swift-generated fixture and runs formatting, check, clippy, tests and release build.

No Swift source or resource under `swift/` was modified.

## Workstream status

| Workstream | Scope | Status | Evidence / next gate |
|---|---|---|---|
| Phase 0 | Workspace, Windows CI, ordered-JSON contract slice, parity harness, inference feasibility gate | In progress | T0.1 complete and verified; T0.2 inference gate (O-001) not started |
| W0 | Workspace layout and build/test infrastructure | In progress | Workspace, pinned toolchain, parity fixture pipeline and Windows/Ubuntu CI passing. Future crates/package workflows remain |
| W1 | Domain types, ordered JSON, actions, key combos | In progress | Ordered JSON implemented and parity-verified; `Elements.swift`, `Actions.swift`, `Keymap.swift` not started |
| W2 | Grammar, corrections, languages, safety, shell refusal | Not started | After W1; deterministic tests |
| W3 | Router, cascade, prompts, planner, candidates, bench scoring | Not started | After W1/W2; exact prompt/JSON parity |
| W4 | Windows inference backend and model lifecycle | Blocked by inference gate (O-001) | T0.2 must resolve before model-dependent completion |
| W5 | Process/window discovery, UIA tree and actions, events | Not started | W1 types first; fixture app needed for integration |
| W6 | Capture, displays, OCR, vision geometry | Not started | Windows reference machine required for capture/OCR validation |
| W7 | Input injection, hooks, confirmation, activation | Not started | Security spike O-003 |
| W8 | WASAPI audio, VAD, ASR, TTS, echo handling | Not started | Audio spike; Windows fixture corpus |
| W9 | Session lifecycle, live execution, agent pipe relay | Not started | Depends on W3–W8 interfaces |
| W10 | Downloads, onboarding, model/app updates | Not started | Depends on storage and model lock decisions |
| W11 | Native Win32 UI, tray, settings, onboarding, l10n | Not started | Focus/IME spike before finalizing request-field behavior |
| W12 | CLI, benches, fixture app, packaging, CI | Partially planned | Rust workspace CI exists; CLI/bench/packaging crates not started |

## Feature parity tracking

Status values: **Not started**, **In progress**, **Adapted**, **Unsupported**, **Verified**.

| Feature | Status | Notes |
|---|---|---|
| Ordered JSON value/parser/serializer and accessors | **Verified** | Exact behavior and messages verified against Swift-generated fixtures on Windows and Ubuntu; documented Unicode edge limits O-007 and `as_i64` total adaptation |
| Pure rule grammar, phrase normalization, corrections | Not started | Behavioural reference identified |
| Keymap and URL parsing | Not started | `cmd` → Ctrl execution mapping decided; model tokens preserved |
| Language rule tables (en/ko/zh/es/pl/fr) | Not started | Port as data |
| Safety, confirmation rules, shell command refusal | Not started | Windows-specific additions planned |
| Screen candidate ranking, twins, switches, fields | Not started | Deterministic fixture tests planned |
| Cascade and route decisions | Not started | Dependent on Windows inference backend |
| Exact prompt and JSON contracts | In progress | JSON contract implemented and verified; prompt builders not ported |
| Local Gemma inference | Blocked/Open | O-001 inference spike required (T0.2) |
| Vision grounding and image answering | Blocked/Open | Depends on inference backend supporting vision |
| Screen capture and multi-monitor geometry | Not started | WGC/DPI plan documented |
| OCR text targeting | Not started | Windows.Media.Ocr adapter planned |
| UIA tree walk and canonical role mapping | Not started | Primary Windows automation API selected |
| UIA action execution | Not started | Patterns + SendInput fallback planned |
| Keyboard/mouse injection and event monitoring | Not started | Low-level hook confirmation plan exists |
| Live request loop, pause/resume/stop/undo | Not started | Depends on W5/W7/W9 |
| Coding-agent MCP relay and named-pipe server | Not started | Protocol schema preserved; transport redesigned |
| Parakeet / Qwen3 ASR and Silero VAD | Not started | Windows runtime/model compatibility to validate |
| Apple SpeechAnalyzer | Unsupported on Windows | No Swift bridge; optional Windows adapter only if validated |
| Kokoro/system spoken replies | Not started | SAPI/WinRT + Kokoro via ONNX/sherpa planned |
| Echo and ignore-PC-sound handling | Not started | Approximate WASAPI/loopback approach; O-006 |
| Model downloads, lockfile, resume, updates | Not started | Download/update architecture documented |
| Native Windows tray/bar/card/settings/onboarding UI | Not started | Win32/Direct2D architecture documented |
| Localization en/pl/zh-Hans | Not started | Preserve catalogues and keys |
| CLI and benchmark commands | Not started | `skyfall-cli.exe` plan documented |
| Windows fixture app and live tests | Not started | Must be built before UIA/input sign-off |
| MSI/portable packaging, Authenticode, auto-update | Not started | Requires certificate policy O-005 |
| Windows Rust CI (`fmt`, `check`, `clippy`, `test`, release build) | **Verified** | Passed on `windows-latest` and `ubuntu-latest` for commit `5e77626` |

## Verification results

Verified in GitHub Actions run for commit `5e77626`:

| Check | Windows (`windows-latest`) | Ubuntu (`ubuntu-latest`) | Notes |
|---|---|---|---|
| Swift reference fixture generation | — | **Passed** (`swift-json-fixtures`, Swift 6.4.3) | Compiles unmodified Swift `JSON.swift` + generator |
| `cargo fmt --all -- --check` | **Passed** | **Passed** | Rust 1.85.0 via `rust-toolchain.toml` / CI action |
| `cargo check --workspace --all-targets` | **Passed** | **Passed** | Compiles library, unit tests and integration tests |
| `cargo clippy --workspace --all-targets -- -D warnings` | **Passed** | **Passed** | Denied all warnings |
| `cargo test --workspace` | **Passed** | **Passed** | 10 unit tests + 3 Swift-fixture parity integration tests, using the freshly generated Swift artifact |
| `cargo build --release --workspace` | **Passed** | **Passed** | Release profile |
| Swift legacy CI (`build-test-lint`, `xcode-27`) | Queued/not part of T0.1 | — | Existing Swift workflow; custom runner unavailable during this session |

Verified locally by source inspection only (no local shell): repository structure, manifest content, exact fixture agreement in committed `json_swift_expected.json` (e.g. double-brace error string, `\u+041`, `\u-000`, Unicode numeric rejection, 2^53/2^54 formatting). Runtime verification was performed by the Windows and Ubuntu CI jobs listed above.

## Implemented components

| Component | Files | State |
|---|---|---|
| Workspace/toolchain | `rust/Cargo.toml`, `rust/Cargo.lock`, `rust/rust-toolchain.toml`, `rust/rustfmt.toml` | Implemented, verified |
| Core error type | `rust/crates/skyfall-core/src/error.rs`, `src/lib.rs` | Implemented, verified |
| Ordered JSON value/parser/serializer | `rust/crates/skyfall-core/src/json.rs` | Implemented, verified against Swift fixtures |
| JSON unit tests | `rust/crates/skyfall-core/src/json.rs` (`mod tests`) | 10 tests passing |
| Swift parity fixture harness | `rust/crates/skyfall-core/tests/swift_json_fixtures.rs`, `rust/testdata/parity/json_cases.json`, `rust/testdata/parity/json_swift_expected.json` | 3 integration tests passing; 56 serialize + 80 parse cases |
| Swift fixture generator | `rust/tools/swift/JsonParityFixtures.swift` | Verified in CI with Swift 6.4.3 |
| CI workflow | `.github/workflows/rust-windows.yml` | Passing on Windows and Ubuntu |

## Remaining compatibility issues

- **O-007 — Unicode grapheme/canonical-equivalence edges:** Rust operates on Unicode scalar values. Swift's parser indexes extended grapheme clusters (offsets and whitespace/number classification differ for combining-mark/ZWJ/flag sequences), and Swift's sorted-key comparator is canonical-equivalence-aware while Rust orders by UTF-8 scalar values. All ASCII and the tested non-canonically-equivalent Unicode keys match; combining-equivalent key order and multi-scalar grapheme error offsets are not yet reproduced. Decide whether the application's JSON contracts require them before adding any Unicode crate.
- **`as_i64` conversion totalization:** Swift's `JSONValue.intValue` traps when converting infinite or out-of-i64-range integral `Number` values to `Int`; Rust returns `None` for those cases. Finite integral in-range values, `-0.0` and NaN behavior match.
- No other mismatches exist in the Swift-generated manifest (56 serialization values × compact/pretty × sorted/unsorted and round trips, plus 80 parse/error inputs).

## Outstanding work

1. **T0.2 — Phase 0 inference feasibility gate (O-001):** determine a Windows-runnable backend for the pinned Gemma 4 E2B Skyfall `.litertlm` model (LiteRT-LM Windows build or validated alternative), covering load, text scoring, route scoring, generation, streaming, vision/image input, speculative decoding, memory/performance; record measured decision in `DECISIONS.md` before model-dependent ports.
2. Complete W1 deterministic core port: `Elements.swift`, `Actions.swift`, `Keymap.swift` and related tests, using the verified `skyfall_core::json` module for serialization.
3. Then W2/W3 deterministic rule, prompt and planning ports with Swift fixture parity.
4. Continue platform workstreams (W4–W12) per `MIGRATION_PLAN.md`.
5. Resolve O-007 (JSON Unicode edge behavior) explicitly in W1.

## Immediate next work

**T0.2 — Execute the Phase 0 inference feasibility spike (O-001).**

- Read `swift/Sources/SkyfallLiteRT/*`, `swift/Sources/SkyfallCore/Model.swift`, `config/runtime.lock`, `config/models.lock` and the download/fetch scripts.
- Determine whether the pinned model and a Windows LiteRT-LM build can be obtained and exercised on `windows-latest` or a Windows 11 machine; if not, test a reproducible conversion to ONNX Runtime/DirectML and measure prompt/output differences.
- Record the measured result in `migration/DECISIONS.md` (D-014/O-001) and update `MIGRATION_STATUS.md` / `NEXT_SESSION.md`.
- Do not select a fallback backend by assumption and do not begin model-dependent ports until this gate has evidence.

See `NEXT_SESSION.md` for exact commands and continuation steps.

## Update log

- Phase 1 inspection completed.
- Phase 2 migration plan, Windows architecture, decisions, continuation guide and status created.
- T0.1 implemented: Rust workspace, `skyfall-core` error + ordered JSON port, unit tests, Swift parity fixture generator, Swift-generated fixture, Windows/Ubuntu CI workflow.
- T0.1 verified: Rust CI passed on commit `5e77626` (`swift-json-fixtures`, `workspace (windows-latest)`, `workspace (ubuntu-latest)`); all 10 unit tests and 3 parity integration tests passed on both platforms.
