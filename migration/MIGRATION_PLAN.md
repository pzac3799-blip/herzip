# Skyfall Windows Migration Plan

## 1. Purpose

This plan defines how the existing macOS Swift application in `swift/` will be migrated into a fully native Windows Rust application under `rust/`.

> **Implementation status (T0.1 — complete):** The Rust workspace, the `skyfall-core` ordered JSON port, the Swift-generated parity fixtures and the Windows/Ubuntu CI gates are implemented and passing. The plan phases below remain the governing roadmap. Phase 0's inference gate (T0.2 / O-001) is still open, so model-dependent work has not started. Exact evidence and outstanding issues are recorded in `MIGRATION_STATUS.md`.

The original Swift source remains intact and serves as the behavioural reference. The finished Windows product must not contain Swift, SwiftUI, AppKit, Objective-C, Apple framework bindings, Apple runtime dylibs, macOS-only model assets, or any runtime requirement for a Mac.

## 2. Scope and constraints

### In scope

- Core planning, rule, safety, language, and decision logic.
- Local model inference and runtime integration for text and vision.
- Screen capture, OCR, display geometry, and visual grounding.
- Windows UI Automation tree traversal and action execution.
- Keyboard and mouse injection, event monitoring, takeover detection, and confirmation proof.
- Voice activity detection, speech recognition, spoken replies, and audio device handling.
- Session event streaming, snapshots, live execution, undo/history, and coding-agent integration.
- Model download/install/update lifecycle, onboarding, permissions guidance, and application updates.
- Native Windows tray application, overlay bar/card, settings, onboarding, history, and update UI.
- CLI, benchmark commands, simulated task bench, fixture app, tests, CI, packaging, and release workflow.
- Explicit feature parity matrix and documented Windows-only differences.

### Explicit non-goals for the Windows application

- Running Swift code through a bridge, sidecar, translation layer, or embedded runtime.
- Cross-platform UI toolkits that render a non-native web/non-Windows shell as the application UI.
- Cloud inference as a hidden replacement for local Apple Core AI inference.
- Keeping macOS-specific shortcuts, `.app` bundle semantics, TCC permission prompts, or AppKit panel behaviour when Windows cannot reproduce them.
- Claiming that a feature is migrated because it compiles or returns a placeholder value.
- Modifying or deleting the original `swift/` tree, resources, tests, or release history.

### Target platform

- Primary release target: Windows 11 x64.
- Future secondary target: Windows 11 ARM64 after x64 feature parity.
- Normal-user process integrity (`asInvoker`), no elevation requirement.
- Build toolchain: stable Rust with the MSVC target, Windows SDK, and WiX (or an equivalent approved MSI packager).
- Hardware-dependent features must be tested on a real interactive Windows desktop. Ordinary CI cannot prove UIA, capture, input injection, microphone, or tray behaviour by compilation alone.

## 3. Reference baseline

Reference commit: `c01d9af` on `main` of `pzac3799-blip/herzip`.

Reference application:

- `SkyfallCore`: rules, grammar, routing, safety, screen ranking, prompts, model boundary.
- `SkyfallLiteRT`: dynamic FFI for LiteRT-LM.
- `SkyfallVoice`: sherpa-onnx, Apple SpeechAnalyzer, audio segmentation, Kokoro/system TTS.
- `SkyfallSession`: event/snapshot contract, `RealSession`, live control, agent server/relay.
- `SkyfallOnboarding`: downloads, model locks, update flow, permissions, onboarding state/controller.
- `SkyfallApp`: SwiftUI/AppKit tray app, overlay HUD, settings, history, updater.
- `SkyfallTaskBench`, `SkyfallFixtureApp`, `skyfall` CLI, `skyfall-voice-bench`.
- Six Swift test targets and fixture/benchmark data under `bench/` and `tests/fixtures/`.

The Swift implementation contains explicit cross-references to an earlier Rust reference (`ax.rs`, `cascade.rs`, `model.rs`, `src/llm/ffi.rs`) and preserves Rust-style JSON ordering. That earlier Rust source is not present in repository history. The port must be reconstructed from Swift code, Swift tests, fixtures, and documented invariants.

## 4. Success criteria

The migration is complete only when all of the following hold:

1. **Native Windows build:** `rust/` contains a clean Rust workspace that builds `Skyfall.exe`, `skyfall-cli.exe`, the fixture app, and packaging artifacts on Windows without any Swift or macOS component.
2. **No forbidden dependencies:** dependency/audit checks show no Swift/Objective-C/AppKit/macOS runtime dependency in the final application, its bundle, or its launch/update path.
3. **Core parity:** deterministic rules, prompt construction, candidate selection, scoring, safety decisions, plan actions, and JSON outputs match the reference fixtures and ported Swift tests.
4. **Model contracts:** prompts, element IDs, route labels, turn tokens, 0–1000 grid parsing, and machine-readable result shapes remain byte-identical. Any model backend difference is measured and recorded, not hidden.
5. **Windows integration:** UI Automation, capture/OCR, keyboard/mouse, audio, tray/overlay windows, named-pipe agents, downloads, updates, and onboarding work on a real Windows 11 x64 machine.
6. **Safety:** elevated apps are refused safely, UAC/secure desktop stops automation, password fields are never read, confirmations cannot be satisfied by the agent, and destructive actions remain gated.
7. **Reliability:** tests cover normal paths, cancellation, timeouts, missing models, missing permissions, injected input rejection, corrupted downloads, interrupted updates, and app restart recovery.
8. **Packaging:** a signed production installer/update path and an unsigned developer package both produce clear, documented behaviour; no signed-update claim is made without signing configured.
9. **Documentation:** `MIGRATION_STATUS.md`, `NEXT_SESSION.md`, `ARCHITECTURE.md`, and `DECISIONS.md` reflect the actual code state after every major component.

## 5. macOS dependency elimination mapping

The complete API-level mapping is in [ARCHITECTURE.md](ARCHITECTURE.md). The migration must eliminate every dependency category below.

| Reference dependency | Windows target |
|---|---|
| Swift, SwiftUI, AppKit, Combine | Rust + Win32 + Direct2D/DirectWrite + Tokio channels/streams |
| ApplicationServices / Accessibility (`AXUIElement`, `AXObserver`) | Windows UI Automation (`IUIAutomation`, tree walkers, cache requests, UIA patterns) |
| CoreGraphics window/display/event APIs | Win32 window/display APIs, `EnumDisplayMonitors`, `GetDpiForMonitor`, per-monitor DPI v2 |
| `CGEvent` posting and event tap | `SendInput`, `RegisterHotKey`, low-level hooks, message-loop worker |
| ScreenCaptureKit / CoreImage / ImageIO | `Windows.Graphics.Capture`, Direct3D11, WIC/`image`, GDI fallback |
| Vision text recognition | `Windows.Media.Ocr`, with deterministic normalization tests |
| AVFoundation microphone/audio | WASAPI capture and loopback, Rust resampling |
| CoreAudio device discovery and form factors | `IMMDeviceEnumerator`, `IMMNotificationClient`, endpoint properties |
| Apple SpeechAnalyzer / Speech | Removed; optional Windows speech adapter only if locally capable; Parakeet/Qwen3 remain via sherpa/ONNX |
| `AVSpeechSynthesizer` | Windows SAPI (`ISpVoice`) or WinRT `SpeechSynthesizer` |
| LiteRT-LM dylib + Apple Core AI dispatch | LiteRT Windows build or validated ONNX Runtime/DirectML backend; no Apple dispatch library |
| sherpa-onnx dylib/C headers | Windows sherpa-onnx runtime or direct `ort` implementation |
| `.app` bundles, `Info.plist`, bundle IDs | Windows executable/AppUserModelId/Start Menu/registry discovery, `AppRef` compatibility fields |
| `NSWorkspace`, `NSRunningApplication` | Win32 process/window enumeration, Shell APIs, UIA, activation APIs |
| Carbon hotkeys, secure input | `RegisterHotKey`, low-level hooks, desktop/secure-desktop checks |
| `NSUserDefaults` | versioned JSON config under `%APPDATA%\Skyfall` |
| macOS Keychain/`security` CLI | Windows Credential Manager |
| macOS TCC Accessibility/Screen Recording prompts | No Accessibility grant; UIPI/elevation handling; capture and microphone privacy guidance |
| `NSAlert` / sheets / `NSPanel` | Win32 dialogs, topmost non-activating HWNDs, custom Direct2D surfaces |
| `NSStatusItem` / menu bar | `Shell_NotifyIconW` tray icon and popup menu |
| `.icns` / `.lproj` / `.strings` | `.ico`, Rust locale catalogues, Windows language negotiation |
| Unix sockets / `flock` / POSIX signal handling | named pipes with user ACL, named mutex/single-instance object, Windows console control handling |
| `AppUpdater` Swift package | Rust GitHub Releases updater + Authenticode verification + MSI/portable update flow |
| SwiftPM/Xcode/codesign/notary/DMG | Cargo, Windows CI, WiX MSI/portable ZIP, Authenticode signing |
| macOS `say` voice fixture generation | Portable/Windows regenerated fixtures; old latency results are not reused as Windows parity numbers |

### Windows dependency allowlist

Runtime dependencies in the final app are limited to:

- Rust standard library and approved crates.
- Windows OS APIs/components: Win32, Direct2D/DirectWrite, Direct3D11, Windows.Graphics.Capture, Windows.Media.Ocr, WASAPI, UI Automation, Shell, Credential Manager, WinVerifyTrust, Windows Imaging Component.
- Model/voice inference DLLs or Rust libraries selected by the inference decision record, installed with the app.
- No Swift runtime DLLs, Objective-C runtime, Apple frameworks, or macOS binaries.

## 6. Windows architecture workstreams

| ID | Workstream | Primary crate(s) | Swift reference |
|---|---|---|---|
| W0 | Workspace, contracts, CI, parity harness | workspace, `skyfall-core` | all core tests/fixtures |
| W1 | Domain types, ordered JSON, actions, key combos | `skyfall-core` | `JSON.swift`, `Actions.swift`, `Elements.swift`, `Keymap.swift` |
| W2 | Grammar, phrases, corrections, language tables, safety | `skyfall-core` | `Grammar.swift`, `Phrasing.swift`, `Corrections.swift`, `Languages/`, `Safety.swift`, `ShellAccess.swift`, `RiskyControls.swift`, `Privacy.swift` |
| W3 | Routing, cascade, planning, prompts, scoring | `skyfall-core`, `skyfall-model` | `Model.swift`, `Router.swift`, `Cascade.swift`, `NextStep.swift`, `ScreenCandidates.swift`, `Questions.swift`, `Switches.swift`, `FieldText.swift`, `SecondOpinion.swift`, `Bench.swift` |
| W4 | Inference backend and model lifecycle | `skyfall-inference`, `skyfall-model` | `SkyfallLiteRT/*`, `Model.swift`, `InstalledModel.swift`, `ModelSettings.swift` |
| W5 | Windows process, window, app discovery, UIA | `skyfall-platform` | `AppIndex.swift`, `AXWalk.swift`, `AXActions.swift`, `AXActions.swift`, `TreeFreshness.swift`, `WindowText.swift`, `ClosedMenus.swift`, `Privacy.swift`, `Pointing.swift`, `SystemPrompts.swift`, `TargetReader.swift` |
| W6 | Capture, displays, OCR, vision geometry | `skyfall-platform` | `Screen.swift`, `Displays.swift`, `ScreenText.swift` |
| W7 | Input injection, monitoring, hardware confirmation | `skyfall-platform` | `LiveInput.swift`, `GlobalHotKey.swift`, `App.swift`, `KeyboardLayout.swift` |
| W8 | Audio, VAD, ASR, TTS, echo handling | `skyfall-voice`, `skyfall-platform` | `SkyfallVoice/*`, `UnifiedVoiceSession.swift`, `MicSource.swift`, `MicLevel.swift`, `AudioInputs.swift`, `VoiceEngine.swift`, `ReplyEcho.swift`, `ReplySpeaker.swift`, `SherpaTtsPlayback.swift` |
| W9 | Session state, request pipeline, live loop, agents | `skyfall-session` | `SkyfallSession.swift`, `RealSession.swift`, `SessionEvent.swift`, `SessionSnapshot.swift`, `RequestGate.swift`, `Agent*.swift`, `LiveControl.swift`, `StageLog.swift`, `DemoSession.swift` |
| W10 | Downloads, onboarding, model updates, app updates | `skyfall-onboarding` | `SkyfallOnboarding/*`, `Updates.swift` |
| W11 | Native Windows UI and localization | `skyfall-app`, `skyfall-l10n` | `SkyfallApp/*`, `SkyfallL10n/*`, `config/Localization/*` |
| W12 | CLI, benchmarks, fixture, packaging, release | `skyfall-cli`, `skyfall-taskbench`, `skyfall-fixture-app` | `skyfall/main.swift`, `skyfall-voice-bench/*`, `SkyfallFixtureApp/*`, scripts/workflows |

## 7. Ordered implementation strategy

### Phase 0 — Bootstrap and inference gate

**Goal:** establish a Windows-buildable Rust workspace, deterministic contract harness, and resolve the highest-risk inference question before writing model-dependent code.

Tasks:

1. Create `rust/` workspace and pinned Windows MSVC toolchain.
2. Create the first real crate, `skyfall-core`, and implement the ordered JSON value/parser/serializer ported from `swift/Sources/SkyfallCore/JSON.swift`, with byte/order/escaping tests. This is the first real contract slice; no placeholder app crates are added merely to fill the workspace.
3. Add a Windows CI workflow under `.github/workflows/` running formatting, clippy, tests and release build on `windows-latest`.
4. Add parity fixture directories and the ordered-JSON contract test harness derived from existing fixtures/tests.
5. Add `docs`/`migration` synchronization requirements and issue/decision templates if useful.
6. **Inference spike:**
   - Try to load/run the pinned Gemma `.litertlm` model with a Windows LiteRT-LM build.
   - Validate text scoring, route scoring, generation, vision grounding, streaming and speculative decoding.
   - If unsupported, test a reproducible conversion to an ONNX Runtime/DirectML or llama.cpp-compatible artifact and record every behavioural/numeric difference.
   - Do not select a fallback by assumption; record the measured result in `DECISIONS.md`.

Exit criteria:

- `cargo check`, `cargo test`, `cargo clippy -D warnings` and `cargo build --release` run in Windows CI.
- Ordered JSON tests pass, including key ordering, escaping, parser edge cases and non-finite number handling.
- A written inference decision identifies a working Windows path or explicitly blocks model-dependent work pending a decision.
- No placeholder inference backend can be selected in a release configuration.

### Phase 1 — Pure core contracts

**Goal:** port all deterministic Swift core logic that has no OS dependency.

Tasks:

- Data model: `Element`, `ModelElement`, `Click`, `Decision`, `Timings`, `PlannedAction`, `KeyCombo`, `Route`, `AppRef`, `AnswerResult`, `GroundPoint`, model settings and persisted settings types.
- Ordered JSON implementation matching Swift `JSON.swift` and `serde_json`-style escaping.
- `KeyCombo` parsing, display/machine notation, normalization, and Windows alias handling.
- Grammar/parser, polite phrasing, corrections, URL parsing, keymap and app-word helpers.
- Language rule tables for English, Korean, Chinese, Spanish, Polish, French; safety lists and shell-command refusal.
- Screen candidate ranking, twin-disambiguation, relocation, switch logic, field text, question/twin logic.
- Prompt builders and exact model-facing text; cache-key hashing; softmax; ID alphabet; shuffling/seed; JSON message builders.
- Router, cascade rule stages, safety/confirmation decisions, planner `NextStep`, second-opinion prompt/context, bench grading.

Verification:

- Port the deterministic tests from `SkyfallCoreTests` to Rust tests with the same fixture trees and expected outputs.
- Add golden tests comparing serialized `Decision`, `PlannedAction`, `RouteDecision`, `BenchAction`, provider-selection outputs, prompt bodies and ground messages.
- No test may require a live model, Windows UI, microphone, or screen capture.

Exit criteria:

- All pure-core Swift tests have a Rust equivalent or a documented reason why the test is platform-bound.
- Prompt and JSON byte-parity tests pass on Windows CI.
- `skyfall-core` has no dependency on Windows or macOS platform crates.

### Phase 2 — Model backend and prompt/scoring parity

**Goal:** implement the chosen Windows inference backend and preserve the Swift model boundary.

Tasks:

- Dynamic/static backend loading and error reporting.
- Dedicated inference worker; request/response handoff; cancellation and clean shutdown.
- Engine/session lifecycle, base prefix cache keyed by prepared element-list hash, session cloning, candidate scoring, shortlist scoring, shuffled scoring, route scoring, verification, judge, streaming generation and vision answering/grounding.
- Model artifact resolution, device selection, speculative decoding toggle and fallback path.
- Model-specific prompt contract tests and optional real-model tests (`SKYFALL_REAL_MODEL=1`).
- Exact output parsing for element IDs, route targets, points, key combos and streamed text trimming.

Verification:

- Fake/scripted model backend tests cover every operation.
- Real-model run compares prompt bytes and action/result shapes against reference fixtures.
- If Windows inference produces different logits or answers, differences are measured, documented in `DECISIONS.md`, and not described as exact parity.

Exit criteria:

- Model operations required by `Cascade`, `NextStep`, `SecondOpinion` and agent second opinion are implemented.
- Missing runtime/model/device failures produce actionable errors.
- No cloud fallback exists.

### Phase 3 — Windows desktop foundation

**Goal:** build the Windows platform substrate used by live sessions and the CLI.

Tasks:

- Per-monitor DPI v2 process setup; physical-pixel coordinate system.
- Foreground/process/window enumeration and lifecycle; app discovery; installed/Start Menu/UWP activation.
- UIA tree walk with bounded depth/elements/time, batched property retrieval, meaningful labels and canonical role mapping.
- Secure-field handling and password redaction.
- UIA actions: invoke, toggle, select, expand, scroll, set text safely; fallback to input only where appropriate.
- Window focus/activation, foreground-lock handling, window geometry, work-area calculations.
- UI Automation event handlers / WinEvent hooks for tree freshness.
- Closed-menu reading strategy and limitations.
- Application allow/block behavior and elevated-process refusal.
- Low-level input injection (`SendInput`) and hardware/injected-event monitoring.
- Single-instance synchronization and per-user paths.

Verification:

- `SkyfallFixtureApp` exposes known buttons, fields, lists, switches, dialogs, password field and menus; `ax-dump`/UIA dump matches expected labels/geometry.
- Unit tests use an injectable UIA/input seam; integration tests run against the fixture app.
- Elevated-window, UAC/secure-desktop and password-field cases are tested for refusal/redaction.

Exit criteria:

- A request can be resolved to a UIA element on a real Windows desktop and performed safely in the fixture app.
- No macOS API or naming remains in the production code path.
- All security-sensitive limitations are recorded in `DECISIONS.md`.

### Phase 4 — Screen capture, OCR and visual understanding

Tasks:

- Display enumeration and target-display selection.
- WGC capture with Direct3D11, JPEG encoding, width cap and own-window exclusion.
- Window capture for target thumbnails and agent `screenshot`.
- OCR through `Windows.Media.Ocr`; screen-line extraction, text normalization and exact-line matching.
- Grid/point conversion and multi-monitor/DPI coordinate tests.
- Capture cache keys (image hash + target) and answer/ground cache.
- Authoritative fallback plan when WGC is unavailable or window is minimized/occluded.

Verification:

- Screenshot fixtures and calibration tests verify 0–1000 mapping on multiple monitor layouts, DPI scales and negative virtual-desktop origins.
- OCR tests verify line selection and normalization separately from model tests.
- Capture self-exclusion is checked on the target Windows build.

Exit criteria:

- Vision grounding receives the same normalized coordinate contract as the Swift app.
- OCR/visual-grounding inputs and click points map correctly under multi-monitor and DPI changes.
- Any capture UI limitations are documented.

### Phase 5 — Voice and audio

Tasks:

- WASAPI input capture, device selection/change notifications and channel handling.
- Rust resampler to 16 kHz mono, RMS levels, ring buffers and bounded queues.
- Silero VAD through ONNX Runtime or Windows sherpa-onnx; exact `SpeechSegmenter` behaviour.
- Parakeet TDT and Qwen3-ASR engines; model resolution and load failure messages.
- Optional Windows speech adapter only after a separate feasibility check; otherwise document SpeechAnalyzer as unsupported.
- TTS through Windows SAPI/WinRT system voices; Kokoro through ONNX/sherpa where supported.
- Reply echo handling, barge-in, stop/noise/filler gating, wake phrase and hold-to-talk equivalents.
- Echo/ignore-PC-sound evaluation using WASAPI loopback + AEC or an explicitly scoped approximation.

Verification:

- WAV replay tests feed deterministic audio into the segmenter/VAD/ASR pipeline.
- Microphone tests are opt-in and run on real Windows audio devices.
- Voice fixture corpus is regenerated or checked in separately for Windows; benchmark comparisons state host/voice differences.

Exit criteria:

- A spoken request can be captured, segmented, transcribed, and emitted into the session on Windows.
- Audio loss, silent microphones, missing models and device changes have actionable failure states.
- SpeechAnalyzer status is explicitly documented as replaced, unsupported, or implemented by an approved Windows adapter.

### Phase 6 — Session, live loop and agents

Tasks:

- Event stream and snapshot folding equivalent to Swift's `SessionEvent`/`SessionSnapshot`.
- Request lifecycle: target capture, UIA tree/cache, rules, model route, proposal, confirmation/permission, execution, settle, follow-up planning.
- Speculative decisions, early endpoints, fragment joining, corrections, answer progress and stop/cancel.
- Safety policy: ask/show-only/always/never-ask, per-app allow/block lists, irreversible action rules, risky dialog agreement, unasked settings changes, terminal/editor restrictions.
- Hardware confirmation gate; pause on user takeover; resume/undo/action log.
- Agent named-pipe server and MCP stdio relay, per-session memory, limits, second opinion, readable/filtered window listing and screenshot capability.
- App-start/model warmup and clean shutdown.

Verification:

- Port all `SkyfallSessionTests` that are not macOS-specific to abstract test seams; adapt macOS fixtures to UIA fixture equivalents.
- Session replay tests assert event ordering and terminal response status.
- Agent protocol tests cover line-delimited JSON, concurrency, cancellation, permission refusal and confirmation refusal.
- Real fixture tests for live actions are gated behind `SKYFALL_LIVE_TESTS=1`.

Exit criteria:

- A complete typed request runs from input to performed action and terminal response on Windows.
- Agent requests can read and act in the fixture app under the same safety constraints.
- No action is sent to an elevated/blocked app or while secure-desktop/password safeguards apply.

### Phase 7 — Downloads, onboarding, model updates and app updates

Tasks:

- Models lock parser and Windows-specific artifact entries; preserve existing lock semantics where applicable.
- Resumable HTTP downloads, streaming SHA-256, disk-space checks, tar/bzip2 extraction, traversal defenses, atomic install.
- Model status reconciliation, paused/partial/failed states, package removal, model feed and trial-before-switch flow.
- Onboarding state schema, controller flow, completion persistence, prepare step and Try-it step.
- Windows permission guidance and start-at-login.
- GitHub Releases app update client, Authenticode verification, MSI/portable replacement, rollback, relaunch handoff.
- Credential storage for gated model tokens.

Verification:

- Download tests against a loopback HTTP server: Range resume, 206/416 handling, cancellation, checksum mismatch, extraction failure, free-space failure.
- Update tests with fixture feeds/artifacts and signature-verification seams; signed release verification tested with a real certificate in release CI.
- Fresh-install onboarding rehearsed on a clean Windows user profile.

Exit criteria:

- A fresh Windows user can complete onboarding, install models, complete a practice request, and restart with settings intact.
- Interrupted downloads and failed model/update installs recover without corrupting the previous working installation.

### Phase 8 — Native Windows UI

Tasks:

- Tray icon and context menu.
- Non-activating topmost status bar and answer card surfaces.
- Request text field with Windows focus/IME behavior.
- Pointer preview, click ripple, cursor styles and cursor animation.
- Settings tabs (General, Actions, Pointing, Cursor, Voice, Agents, Privacy, Models, About) and all bindings.
- Onboarding window, history window and update window.
- Accessibility names/roles/actions for custom controls; keyboard navigation; high contrast and scaling.
- Localization catalogues for en/pl/zh-Hans and Windows language selection.
- App/tray icons via `.ico` and system theme integration.
- UI snapshot/render tests using Direct2D offscreen rendering where feasible.

Verification:

- UI automation smoke test uses Windows UIA/Narrator-style inspection to find controls and invoke settings actions.
- Multi-monitor, 100–200% DPI, light/dark, high-contrast and 125% text scaling checks are manual and recorded.
- UI tests do not assert byte-identical SwiftUI appearance; they assert presence, layout bounds, accessibility, navigation and behavior.

Exit criteria:

- Every Settings tab and onboarding step is reachable and persistent.
- Bar/card never steal foreground focus during normal display/update, and typing mode can accept input and restore the prior app reliably.
- No SwiftUI/AppKit placeholders or nonfunctional controls exist.

### Phase 9 — CLI, benchmarks, fixture app and packaging

Tasks:

- `skyfall-cli.exe` commands, flags, exit codes, stdout/stderr separation and JSON output parity.
- `Skyfall.exe --mcp` relay; `skyfall.cmd` optional shim.
- `skyfall-taskbench` simulator and grading.
- `skyfall-fixture-app` with UIA/action/test hooks.
- Windows voice bench or portable benchmark harness.
- Packaging: portable ZIP, per-user MSI, app manifest, icon, runtime DLLs, resource files.
- GitHub Actions `windows-latest` CI, optional signed-release workflow, version metadata, notices/licence.
- Installation, uninstallation, upgrade and rollback verification.

Verification:

- CLI golden tests compare JSON and text output against reference expectations.
- Packaged app launched from a clean Windows VM/user account; files installed only in expected locations and no admin prompt.
- Uninstall leaves user data only if explicitly chosen; update preserves settings/models where compatible.

Exit criteria:

- A signed-off release candidate can be installed, run, updated and uninstalled without a developer toolchain.
- CI can reproduce the artifact from a clean checkout.

### Phase 10 — End-to-end parity sign-off

Tasks:

- Run the full feature parity matrix and record every row as exact/adapted/replacement/unsupported.
- Re-run deterministic unit/parity tests, model tests, live fixture tests and packaging tests.
- Benchmark real interactions on a specified Windows reference machine; store results with hardware/OS context.
- Verify no forbidden dependencies or placeholder code paths remain.
- Update CHANGELOG/README for Windows and publish migration status.
- Retain `swift/` untouched for history.

Exit criteria:

- All release blockers are closed or explicitly accepted with documented behavioural differences.
- No open item is described as “complete” until its verification evidence is recorded.

## 8. Feature parity matrix

This matrix is the initial scope tracker. Statuses are updated in `MIGRATION_STATUS.md`; a row is not “done” until tested in the final Windows product.

| Feature area | Swift reference | Windows plan | Fidelity target |
|---|---|---|---|
| Instant grammar, URLs, keymap, app open | `Grammar`, `Keymap`, `AppIndex`, `URLs` | Port directly; Windows app index and key mapping | Exact logic; app resolution adapted |
| Corrections, polite phrasing, languages | `Corrections`, `Phrasing`, `Languages/*` | Port directly | Exact |
| Screen ranking, twin rules, switches, field text | `ScreenCandidates`, `Switches`, `FieldText`, `NextStep` | Port directly with fixture tests | Exact |
| Router, cascade, safety, prompts | `Router`, `Cascade`, `Safety`, `Model` | Port directly; backend adapter | Exact prompts/logic; outputs depend on backend |
| Vision grounding and OCR text targeting | `ScreenText`, `VisionCache`, `Model` | Windows OCR + supported vision model | Contract exact; OCR/model differences recorded |
| AX tree walk | `AXWalk`, `TreeFreshness`, `Pointing`, `WindowText` | UIA tree + event handlers | Behavioural equivalent where UIA exposes equivalent data |
| AX actions | `AXActions` | UIA patterns + SendInput fallback | Behavioural equivalent; app-specific coverage differs |
| Live execution, confirmations, pause/undo | `RealSession`, `LiveControl`, `LiveInput` | Port loop and policy; Win32 input/hook layer | Strong parity; hardware proof weaker and documented |
| Agents via MCP | `AgentRelay`, `AgentLink`, `AgentTask` | Stdio relay + named pipe + UIA | Protocol exact; transport/idempotence verified |
| Voice capture and VAD | `MicSource`, `SpeechSegmenter`, Silero | WASAPI + Rust resample + same Silero | Strong parity; timing/hardware differences measured |
| Parakeet / Qwen3 ASR | `Sherpa.swift`, `UnifiedVoiceSession` | Windows sherpa-onnx or `ort` | Model-dependent; test on Windows |
| Apple SpeechAnalyzer | `AppleSpeechEngine` | Not portable; optional Windows speech adapter only if validated | Unsupported or documented replacement |
| Spoken replies / Kokoro | `ReplySpeaker`, `SherpaTts` | SAPI/WinRT + Kokoro via ONNX/sherpa | Strong parity; voices differ |
| Echo / ignore Mac sound | `EchoWatch`, `ReplyEcho` | WASAPI loopback + AEC/echo matching | Approximate; limitations measured and documented |
| Downloads, model lock, updates | `DownloadManager`, `ModelsLock`, `ModelFeed`, `ModelUpdater`, `Updates` | Rust reqwest/sha2/tar/bzip2 + GitHub updater | Equivalent workflow; Windows signing/installer differs |
| Onboarding | `OnboardingController`, `OnboardingView`, `Permissions` | Native Windows onboarding flow | Equivalent steps; permission UI differs |
| Overlay/tray/settings UI | `SkyfallApp` SwiftUI/AppKit | Win32/Direct2D/DirectWrite, tray, Win32 controls | Functional/accessibility parity; visual differences documented |
| Localization | `SkyfallL10n` + `InfoPlist.strings` | Rust catalogues + Windows language APIs | Same translated strings |
| CLI and benchmarks | `skyfall`, `skyfall-voice-bench`, scripts | `skyfall-cli.exe`, bench crates | Command/JSON parity; platform-bound metrics differ |
| Packaging/release | Xcode/codesign/notary/DMG | Cargo/MSI/ZIP/Authenticode | Equivalent install/update workflow; format differs |

## 9. Verification strategy

### Deterministic parity layer

- Use the existing fixture trees, `bench/everyday/cases.json`, `bench/speed`, `bench/tasks`, `tests/fixtures`, and prompt fixtures as cross-implementation input.
- Golden outputs must be checked into `rust/testdata/parity` with provenance comments indicating the Swift source/fixture.
- Compare normalized JSON for decisions and exact bytes for prompts, cache keys, candidate lines and ground-message JSON.
- Timing fields may be omitted from byte-parity comparisons; all other fields keep declaration order.

### Windows platform tests

- Injectable seams for UIA, capture, OCR, input, audio and speech; unit tests run without hardware.
- Fixture-app integration tests under an interactive Windows desktop unlock real UIA, SendInput, capture, tray and focus checks.
- Gated test environment variables:
  - `SKYFALL_REAL_MODEL=1` for real inference tests.
  - `SKYFALL_LIVE_TESTS=1` for real UIA/input/capture tests targeting the fixture app.
  - `SKYFALL_AUDIO_TESTS=1` for real microphone/speaker tests.
- Test logs must record Windows build, architecture, DPI, monitor layout and model runtime version for hardware-dependent results.

### Manual/acceptance checks

- Fresh-user onboarding on a clean Windows 11 profile.
- Multi-monitor and mixed-DPI clicks and screenshots.
- Elevated window refusal and UAC/secure desktop behavior.
- Password-field non-read.
- Physical versus injected confirmation attempts.
- Real app coverage subset (File Explorer, Notepad, Settings, Edge/Chrome, Office or representative chat/mail apps, VS Code/Cursor if installed).
- Install, upgrade, rollback and uninstall.

## 10. Risks and decision gates

| Risk | Impact | Mitigation / gate |
|---|---|---|
| Pinned Gemma `.litertlm` cannot run on Windows LiteRT | Inference rewrite or model conversion; possible output differences | Phase 0 inference spike; do not port model-dependent code until resolved |
| No equivalent to Apple SpeechAnalyzer | Voice setting unavailable or needs Windows adapter | Separate Windows speech feasibility decision; document unsupported status if not met |
| UIA trees poorer than AX trees | Reduced automation accuracy in some apps | UIA fallback raw view, app-specific mappings, fixture matrix; record app limitations |
| Secure confirmation cannot match macOS HID proof | Weaker safety guarantee | Layered hook flags + own-tag rejection + no UIA approval; document limitation and harden with optional raw input |
| Windows foreground lock breaks app activation | Actions fail or target wrong foreground app | Explicit result handling, user-initiated activation, wait/recheck; never fake success |
| Overlay focus/IME complexity | Typed request input may steal focus or fail in CJK IME | Dedicated focus/IME spike before UI implementation |
| Mixed-DPI multi-monitor mapping | Wrong click points/captures | Physical-pixel canonical geometry + automated coordinate tests |
| Capture border / WDA support differences | Privacy/appearance mismatch | Capability probe; document Windows build behaviour |
| Echo cancellation mismatch | False requests from PC audio | Measure; disable option if ineffective rather than provide misleading toggle |
| Voice benchmark fixture drift | Invalid speed/accuracy comparisons | Regenerate portable fixture set; report platform/voice differences |
| Updater/signing infrastructure missing | No trusted auto-update | Implement signature verification; unsigned builds disable automatic update |
| Scope too broad for one session | Partial, undocumented implementation | Phase gates, small vertical slices, mandatory docs/status updates after each component |

## 11. Documentation and progress discipline

After every major component or work session:

1. Save code and run the relevant format/lint/test commands.
2. Update `MIGRATION_STATUS.md` with exact completed/remaining items and evidence.
3. Update `NEXT_SESSION.md` with a self-contained resume brief.
4. Add or update architecture details in `ARCHITECTURE.md`.
5. Record non-obvious tradeoffs and behaviour differences in `DECISIONS.md`.
6. Commit only coherent, passing changes; do not commit partial placeholder code as complete.
7. Update the parity matrix statuses and record outstanding issues.

If work must stop before completion, stop starting new tasks, preserve the build, and document the exact stopping point and next command in `NEXT_SESSION.md`.

## 12. First concrete implementation task — T0.1 (completed)

**Task T0.1 — Bootstrap the Windows Rust workspace, CI, and the ordered-JSON contract slice.**

Deliverables (all completed):

- `rust/Cargo.toml` workspace with `resolver = "2"`, edition 2021, `rust-version = "1.85"`, plus `rust/rust-toolchain.toml` pinning Rust 1.85.0 with `rustfmt` and `clippy`.
- `rust/crates/skyfall-core` containing `error.rs` (`SkyfallError`), `json.rs` (ordered `JsonValue`, parser, compact/pretty serializers and serializer/parser unit tests) and `tests/swift_json_fixtures.rs` for byte-parity against Swift-generated fixtures.
- `.github/workflows/rust-windows.yml`:
  - a `swift-json-fixtures` job on `ubuntu-latest` (preinstalled Swift 6.4.3) compiling the original `swift/Sources/SkyfallCore/JSON.swift` with `rust/tools/swift/JsonParityFixtures.swift` and publishing the generated fixture;
  - a `workspace` matrix on `windows-latest` and `ubuntu-latest` running `cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` against the Swift-generated fixture, and `cargo build --release --workspace`.
- Parity fixtures under `rust/testdata/parity/`: `json_cases.json` (56 serialization values, 80 parsing/error inputs) and the Swift-generated `json_swift_expected.json` committed after generation.

Verification record:

- On commit `5e77626`, GitHub Actions passed `swift-json-fixtures`, `workspace (windows-latest)` and `workspace (ubuntu-latest)`.
- `skyfall-core` has zero third-party dependencies and forbids `unsafe` code.
- All 10 unit tests and 3 Swift-fixture integration tests pass on both Windows and Ubuntu runners.
- The legacy macOS Swift `CI` workflow (`xcode-27` runner) is unrelated to this task and remains queued; no Swift file was modified.

Remaining Phase 0 gate:

- **T0.2 — Execute the inference feasibility spike (O-001)** before porting model-dependent logic. See `DECISIONS.md` D-014 and `NEXT_SESSION.md`.
- Known parity limits of the JSON port are recorded in `DECISIONS.md` (D-028 to D-032) and `MIGRATION_STATUS.md`; no placeholder or simplified JSON path remains.
