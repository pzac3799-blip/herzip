# Migration Decisions

This file records architectural and behavioural decisions for the Windows Rust migration. Decisions marked **Open** are not implementation blockers outside their affected workstream; work must not claim completion for dependent features until they are resolved.

## D-001 — Target platform is Windows 11 x64

**Status:** Accepted

Skyfall will ship first as a native Windows 11 x64 application. Windows 11 ARM64 is a later target after x64 parity. Windows 10 compatibility is not assumed unless a required API works without changing behaviour.

**Consequence:** Windows API availability is validated against Windows 11. Packaging, CI and hardware tests target Windows 11 x64.

## D-002 — Final application is pure Rust with Windows APIs only

**Status:** Accepted

The finished product must not contain Swift, SwiftUI, AppKit, Objective-C, Apple frameworks, Apple runtime dylibs, or a Swift bridge. Windows functionality is accessed through Rust FFI to documented Windows APIs, using the `windows` crate or equivalent maintained Rust bindings where possible.

**Consequence:** macOS components are rebuilt behind platform traits. The original `swift/` tree is retained only as a reference and is never part of the Windows build or installer.

## D-003 — Swift source remains the behavioural reference

**Status:** Accepted

The Swift implementation, tests, fixtures and prompts remain authoritative for porting decisions unless a Windows platform limitation is explicitly documented.

**Consequence:** Do not refactor or delete `swift/` during the migration. Rust tests should be derived from existing Swift test cases and benchmark fixtures wherever possible.

## D-004 — No global “rewrite from scratch” of behavioural rules

**Status:** Accepted

Deterministic logic will be ported from the Swift implementation rather than redesigned from the README. This includes rule ordering, matching edge cases, confidence thresholds, fallback chains, safety exceptions, prompt text and `NextStep` planning rules.

**Consequence:** New abstractions must not change decisions silently. Any intentional improvement is a separate, documented decision after parity is established.

## D-005 — Model-facing contracts are byte-preserved

**Status:** Accepted

Prompts, turn markers, element ID alphabet, role names, route targets, prompt ordering, cache-key inputs, ground-message JSON shape and serialized decision/action schemas are preserved byte-for-byte.

**Consequence:** Windows platforms may not leak native API names into model prompts. UIA control types are mapped to the existing canonical `AX*` role vocabulary. A contract test suite asserts exact prompt bytes and JSON field order.

## D-006 — Ordered JSON is hand-controlled, not HashMap-driven

**Status:** Accepted

Serialized outputs must retain the ordered behavior of Swift `JSONValue` / Rust reference structs. Ordered maps or explicit serializers are required. `HashMap`/`HashSet` iteration must never determine output order.

**Consequence:** `serde` derives alone are insufficient where field order or sorted-key behavior matters. The core crate owns a JSON writer/value module with golden tests.

## D-007 — Windows UI uses Win32, Direct2D and DirectWrite

**Status:** Accepted

The app shell, tray icon, overlay bar/card, cursor overlay and custom surfaces use Win32 windowing, Direct2D/DirectWrite and standard Windows controls where accessible controls are needed. WebView2/Electron/embedded browser shells are not used. WinUI 3 is not a required runtime dependency for the first release.

**Consequence:** The UI is rebuilt rather than bridged. Native Windows controls provide baseline UI Automation and Narrator support; custom controls must expose UI Automation providers. Visual parity is functional and stylistic, not pixel-identical SwiftUI parity.

## D-008 — UI Automation is the primary accessibility and action API

**Status:** Accepted

Windows UI Automation (`IUIAutomation`) is the primary tree reader and action mechanism. Raw/injected mouse and keyboard events are the fallback when an app does not expose an applicable pattern or when the action requires real input.

**Consequence:** The canonical `Element` model is populated from UIA properties and control patterns. Canonical role mapping, secure-field handling, bounded walks and UIA event handlers are mandatory platform components.

## D-009 — Preserve canonical `AX*` role names internally

**Status:** Accepted

The Windows adapter maps UIA control types and patterns to the existing canonical role strings (`AXButton`, `AXTextField`, `AXLink`, etc.). New canonical roles are added only when a UIA control cannot be represented without losing safety or functionality, and such additions are documented in `ARCHITECTURE.md`.

**Consequence:** Prompts and model training expectations remain stable across platforms. UI-facing labels remain Windows-native; model-facing labels do not expose proprietary Windows type names.

## D-010 — Physical screen pixels are the canonical geometry unit

**Status:** Accepted

All internal screen geometry, UIA rectangles, capture surfaces and click targets use a consistent physical-pixel coordinate system. The process enables per-monitor DPI awareness v2 before creating windows or querying screen geometry.

**Consequence:** The 0–1000 model grid maps to captured physical pixels and then to physical-screen click positions. UI rendering converts to/from Windows logical coordinates only at the presentation boundary. Multi-monitor tests include negative origins and mixed DPI scales.

## D-011 — `cmd` remains a model-contract token and maps to Windows Ctrl at execution

**Status:** Accepted

The serialized/model key vocabulary retains `command`/`cmd` because prompts and expected action outputs use it. At the Windows input boundary, `command` maps to Ctrl; `option` maps to Alt; `control` maps to Ctrl. The parser accepts Windows-native `ctrl` input as an alias where it does not create ambiguity. Windows UI displays `Ctrl` to the user.

**Consequence:** Prompt text and JSON field formats are unchanged. Users can speak/type common Windows combinations (`ctrl+c`) while legacy prompt forms (`cmd+c`) still execute correctly on Windows.

## D-012 — Windows shortcut defaults may differ where OS-owned

**Status:** Accepted

Shortcuts reserved by Windows or common input methods cannot be used as identical defaults. `Ctrl+Shift+Esc`, `Alt+Space`, and `Ctrl+Space` are not safe defaults. The default request-field shortcut and global stop shortcut will be Windows-specific, user-configurable, and documented in the UI.

**Consequence:** This is an intentional behavioural difference. The shortcut setup must test registration failure and let the user choose another combination.

## D-013 — Keyboard/mouse confirmation uses layered Windows evidence

**Status:** Accepted

Confirmation requires a physical-looking click/key event observed by low-level hooks, rejects `LLMHF_INJECTED`/`LLKHF_INJECTED`, and rejects events tagged by Skyfall. Confirmation controls are not actionable through UI Automation patterns to satisfy the gate. Voice “yes” remains limited to reversible actions and never confirms an agent step.

**Consequence:** Windows cannot guarantee the same hardware provenance as macOS’s HID source-state check. This limitation is documented in `ARCHITECTURE.md`. Implementation may add raw-input corroboration if tests show it improves assurance.

## D-014 — Inference backend selection is gated by a Windows spike

**Status:** Open

The highest-risk unknown is whether the pinned Gemma 4 E2B Skyfall `.litertlm` model, including vision grounding and text scoring, can run through a Windows LiteRT-LM build. If not, an ONNX Runtime/DirectML or other converted-model backend needs evaluation. No fallback is assumed.

**Required evidence before dependent completion:**

- Model loads and completes text scoring, generation, routing, verification, judge and vision operations.
- Prompt/output contract tests pass.
- Output differences, if any, are measured and accepted for each affected feature.
- Performance and memory are acceptable on the reference Windows machine.

**Consequence:** Phase 0 must resolve this gate before Phase 2 model work is declared complete.

## D-015 — No cloud inference fallback

**Status:** Accepted

The Windows app does not call a hosted model API or silently substitute a cloud service if local inference fails. Local loopback HTTP remains permitted only for explicitly scoped local/test helper modes analogous to the Swift app.

**Consequence:** Model/runtime failure surfaces as an error with installation/device guidance. Privacy guarantees remain local-first.

## D-016 — Reuse sherpa-onnx/ONNX voice models where Windows-compatible

**Status:** Accepted

Silero VAD, Parakeet TDT and Qwen3-ASR model assets are reused where their ONNX/model formats are supported on Windows through sherpa-onnx or ONNX Runtime. The same model filenames, hashes and audio preprocessing rules are preferred.

**Consequence:** Windows model-package URLs and hashes are pinned and verified. Model loading failure does not silently switch to another engine without user-visible settings consequences.

## D-017 — Apple SpeechAnalyzer is not ported

**Status:** Accepted

Apple SpeechAnalyzer is a macOS-only speech framework and cannot be part of the Windows product. The Windows application may offer an optional Windows speech-recognition adapter only if it can operate locally/offline and satisfy the streaming, VAD and result contracts.

**Consequence:** If no acceptable Windows adapter is validated, the macOS SpeechAnalyzer setting is absent and the Windows voice settings offer Parakeet and Qwen3-ASR (plus any validated adapter). This difference is listed in the user-facing feature matrix.

## D-018 — TTS uses Windows SAPI or WinRT speech, plus Kokoro where supported

**Status:** Accepted

System spoken replies use Windows SAPI (`ISpVoice`) or WinRT `SpeechSynthesizer`, selected after validating voice enumeration, rate, cancellation and output routing. Kokoro remains available through ONNX Runtime/sherpa-onnx TTS when the model and runtime work on Windows.

**Consequence:** Apple system voice names do not exist on Windows. Voice selection UI lists Windows voices plus Kokoro speakers; reply sample playback and echo timing are tested.

## D-019 — Audio capture uses WASAPI; echo handling is approximate and measured

**Status:** Accepted

Microphone capture uses WASAPI shared mode with event-driven buffering and Rust resampling to 16 kHz mono. Device selection tracks endpoint IDs and default-device changes. “Ignore sound from this PC” and own-reply echo handling use reply-text matching plus WASAPI loopback/AEC where feasible.

**Consequence:** Echo cancellation cannot be claimed identical to macOS voice-processing I/O. If echo performance is inadequate, the option is disabled or explicitly labelled as a limitation rather than left as a misleading toggle.

## D-020 — Named pipes replace Unix sockets for agent IPC

**Status:** Accepted

The MCP relay remains a stdio line-delimited JSON-RPC process (`Skyfall.exe --mcp`). Its transport to the GUI process is a per-user Windows named pipe with a restrictive ACL, remote-client rejection, and client-token SID verification.

**Consequence:** `AgentCall`/`AgentReply` and MCP tool schemas stay compatible. The Unix socket path and `getpeereid` logic are replaced; the relay cannot approve anything.

## D-021 — One binary per Windows subsystem

**Status:** Accepted

The Windows filesystem is case-insensitive, so `Skyfall.exe` and `skyfall.exe` cannot coexist. The GUI binary is `Skyfall.exe`; the console CLI is `skyfall-cli.exe`; a `skyfall.cmd` shim may expose the `skyfall` command in shells. `Skyfall.exe --mcp` remains the coding-agent relay path.

**Consequence:** CLI subcommands, flags, stdout/stderr separation and JSON schemas are preserved under `skyfall-cli.exe`. Build scripts and documentation use Windows names.

## D-022 — Configuration is JSON under `%APPDATA%`; models/data under `%LOCALAPPDATA%`

**Status:** Accepted

App preferences use versioned atomic JSON files under `%APPDATA%\Skyfall\config\`. Models, staging, logs, caches and action history use `%LOCALAPPDATA%\Skyfall\`. Secrets use Windows Credential Manager.

**Consequence:** No Windows Registry dependency is required for core settings beyond startup registration and OS shell integration. Settings survive upgrades and can be inspected/tested deterministically.

## D-023 — App updates use GitHub Releases plus Authenticode verification

**Status:** Accepted

The Windows updater replaces the `AppUpdater` Swift package. It queries GitHub Releases, downloads the Windows installer package, verifies SHA-256 and Authenticode signature/publisher on signed releases, and requires user confirmation before replacing/relaunching.

**Consequence:** Production automatic updates require a signing certificate and a pinned update policy. Unsigned developer builds must disable or clearly mark self-update; they must never install an unverified release.

## D-024 — Packaging uses Cargo plus WiX MSI/portable ZIP

**Status:** Accepted

Release builds are produced on Windows with Cargo and packaged as a per-user MSI (WiX) and portable ZIP. Application metadata and icons use Windows-native formats (`.ico`, executable resources/manifest).

**Consequence:** SwiftPM/Xcode/codesign/notary/DMG scripts are not part of Windows packaging. Credentialed signing runs only in a protected release job.

## D-025 — Localization preserves existing UI languages; Windows-native negotiation is added

**Status:** Accepted

The existing `en`, `pl`, and `zh-Hans` UI strings and formatting placeholders are carried into Rust locale catalogues. Windows display-language selection and the existing in-app language preference are supported. Rule-language tables preserve their existing language coverage.

**Consequence:** `.lproj` and `.strings` files are reference inputs only. A key-parity test checks catalogues for missing/extra keys and format placeholders.

## D-026 — Guarded `unsafe` allowed only at FFI boundaries

**Status:** Accepted

The codebase uses safe Rust by default. `unsafe` is permitted at documented Win32/COM/WinRT/FFI boundaries, with small wrappers that uphold lifetime/threading invariants. Third-party crates should be minimal, audited where practical, and justified in `Cargo.toml` comments or a decision record.

**Consequence:** No unnecessary dependencies or global abstractions for single-use tasks. Windows-specific wrappers stay in `skyfall-platform` or `skyfall-inference`.

## D-027 — No simplified behaviour disguised as parity

**Status:** Accepted

If a Windows capability cannot be reproduced (for example, macOS SpeechAnalyzer, exact hardware confirmation proof, or Apple Vision OCR output), the gap is recorded as **Adapted**, **Replacement**, or **Unsupported** in the parity matrix. The UI must not offer a control that claims unsupported behaviour.

**Consequence:** This protects the user from assuming parity that was not verified.

## D-028 — Ordered JSON is a dedicated `JsonValue` with vector-backed objects

**Status:** Accepted (implemented in T0.1)

`skyfall-core::json` ports `swift/Sources/SkyfallCore/JSON.swift` as a dependency-free `JsonValue` enum (`String`, `Int(i64)`, `Number(f64)`, `Bool`, `Null`, `Array`, `Object`). Object members are `Vec<(String, JsonValue)>`; no `HashMap`, `BTreeMap` or map-like crate decides output order. Duplicate keys and insertion order are preserved; sorted-key serialization uses a stable sort.

`JsonValue` equality is derived: objects compare in order, `Int(1)` differs from `Number(1.0)`, arrays compare in order and `NaN != NaN`, matching Swift's custom `Equatable` implementation.

**Consequence:** Callers must not assume unordered map semantics for objects. Future core modules serialize through explicit ordered construction, and sorted JSON shapes (such as `groundMessage`) call `sorted_keys: true`.

## D-029 — JSON parser/serializer reproduces Swift quirks and messages exactly

**Status:** Accepted (implemented in T0.1)

The Rust parser and serializer deliberately mirror the Swift implementation rather than standard RFC 8259 defaults:

- Output: compact and two-space pretty forms; stable sorting only when requested; `serde_json`-style escapes (`\"`, `\\`, `\b`, `\f`, `\n`, `\r`, `\t`, uppercase `\u00XX` for other controls < 0x20); raw non-ASCII UTF-8; non-finite doubles as `null`.
- Parsing: accepts Unicode whitespace through `char::is_whitespace`, leading `+`, leading zeros, `1.`, `.5`, `1e999` (infinity, serialized as `null`), over-Int integers falling back to `Number`, Unicode numeric characters in number scanning, unescaped control characters in strings, duplicate object keys, and Swift's lone-surrogate replacement (U+FFFD).
- `\uXXXX` uses Swift's `UInt32(String, radix: 16)` semantics, including accepted leading `+` and negative zero (`\u-000` => U+0000).
- Error strings match Swift byte-for-byte, including the Swift literal `expected ',' or '}}' at offset N` (two closing braces) and Character-indexed offsets for the tested ASCII/Unicode cases.
- Known documented differences: Rust indexes Unicode scalar values rather than Swift extended grapheme clusters (affects offsets and whitespace/number classification for combining-mark/ZWJ/flag sequences only); sorted key order is Rust UTF-8 scalar order, which matches Swift for ASCII and non-canonically-equivalent precomposed keys but not canonical-equivalence ties such as `é` vs `e\u{301}`; `JsonValue::as_i64` returns `None` for infinite or out-of-range `Number` values where Swift's trapping `Int(Double)` would crash. Finite integral in-range values, `-0.0` and NaN behavior match.

**Consequence:** The 56 serialization and 80 parsing/error fixtures generated by the Swift reference are the acceptance record for this behavior. Adding grapheme-segmentation or canonical-equivalence normalization is tracked as O-007 rather than assumed.

## D-030 — Swift `Double.description` formatting without new dependencies

**Status:** Accepted (implemented in T0.1)

Finite `Number` serialization uses Rust's shortest round-trip digits (`LowerExp`) and applies Swift's `_Float64ToASCII` / `_finishFormatting` layout rules: `.0` for integral values, exponent form forced for non-boundary values at/above the 2^53 boundary (matching Swift's `forceExponential` calculation), decimal form down to `10^-4`, `e+NN`/`e-NN` with at least two exponent digits, and no decimal point for single-digit exponential mantissas.

**Consequence:** No `ryu`, `serde_json` or formatting crate was needed. Swift-generated fixtures cover powers-of-two boundaries, subnormals, min/max finite values, negative zero, infinity and NaN; any future digit mismatch must be added to the shared manifest and fixed explicitly rather than hidden.

## D-031 — Rust workspace baseline and dependency policy

**Status:** Accepted (implemented in T0.1)

- Workspace: `rust/Cargo.toml`, `resolver = "2"`, edition 2021, `rust-version = "1.85"`, pinned toolchain `1.85.0` with `rustfmt` and `clippy` in `rust/rust-toolchain.toml`.
- Only the real crate `skyfall-core` exists in the workspace; no placeholder crates were created for later workstreams.
- `skyfall-core` has zero third-party dependencies and `[lints.rust] unsafe_code = "forbid"`.
- `SkyfallError` mirrors `Placeholder.swift` with `Display` equal to the exact message.

**Consequence:** Future crates are added only when their first implementation slice starts. Any crate added must be justified in a decision record; platform code stays out of `skyfall-core`.

## D-032 — Swift-generated JSON parity fixtures are verified in CI

**Status:** Accepted (implemented in T0.1)

`rust/tools/swift/JsonParityFixtures.swift` compiles with the unmodified `swift/Sources/SkyfallCore/JSON.swift` and `Placeholder.swift` using Swift 6.4.3 on `ubuntu-latest`. It reads `rust/testdata/parity/json_cases.json` and writes the authoritative expected outputs. The fixture is uploaded as an artifact for the `windows-latest` and `ubuntu-latest` Rust workspace matrix; a successful `main` push also syncs `rust/testdata/parity/json_swift_expected.json` into the repository when it changes.

`cargo test --workspace` runs 10 unit tests plus 3 integration tests that compare Rust serialization, round trips and parse results/errors against `SKYFALL_SWIFT_JSON_FIXTURES` when set, or the checked-in Swift-generated fixture locally.

**Consequence:** Expected values are never hand-authored when Swift can produce them. CI requires both the fixture generator job and the workspace checks on Windows; the legacy Swift `CI` workflow on `xcode-27` is separate and does not gate T0.1.

## D-033 — Idiomatic Rust JSON API preserves the Swift data contract

**Status:** Accepted (implemented in T0.1)

The Swift names map to `skyfall_core::json::{JsonValue, parse, parse_optional, stringify, pretty_string}`. `sorted_keys` is an explicit `bool` argument (Rust has no default arguments). Swift properties map to `as_str`, `as_bool`, `as_f64` (`doubleValue`), `as_i64` (`intValue`), `as_array`, `as_object`, `get` and `get_index`. The serialized JSON shapes, field order and error strings remain the contract; source-level Swift method names are not.

**Consequence:** Future ports should call these methods directly rather than reintroducing `serde` maps. Serialization call sites must pass `true` only where Swift passed `sortedKeys: true`.

## Open items

| ID | Question | Owner workstream | Exit condition |
|---|---|---|---|
| O-001 | Which Windows inference backend runs the model with acceptable output and performance? | W4 / Phase 0 | Measured decision recorded in this file |
| O-002 | Is there a local Windows speech engine that satisfies the SpeechAnalyzer slot? | W8 / Phase 5 | Adapter prototype + local/offline validation or documented omission |
| O-003 | Are low-level hook flags plus raw input enough for confirmation, or is a stronger physical-input mechanism needed? | W7 / Phase 3 | Threat-model test results |
| O-004 | Which exact Windows defaults should replace macOS global shortcuts? | W7 / W11 | Usability test and registration-conflict test |
| O-005 | Which signing certificate and release channel policy will production updates use? | W10 / Phase 7 | Signing/update dry run with real certificate |
| O-006 | Can WASAPI loopback + AEC meet the “ignore sound from this PC” quality bar? | W8 / Phase 5 | Measurement matrix and enable/disable decision |
| O-007 | Are Swift extended-grapheme indexing and canonical-equivalence sorted-key ordering required for JSON parity? | W1 | Either implement and fixture-test them or accept the documented scalar-order limitation |
