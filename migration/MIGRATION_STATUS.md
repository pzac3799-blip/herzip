# Migration Status

## Current snapshot

- **Current phase:** Phase 2 — migration analysis and Windows-native planning.
- **Phase 2 status:** Complete.
- **Implementation phase:** Not started.
- **Reference repository:** `pzac3799-blip/herzip`
- **Reference revision:** `c01d9af` on `main`
- **Reference platform:** macOS 27 / Apple silicon / Swift 6.4
- **Target platform:** Windows 11 x64 / Rust / native Windows APIs
- **Original Swift source:** Preserved unchanged under `swift/`.
- **Rust workspace:** Not created yet. Planned under `rust/`.
- **Build/tests run in this phase:** None. Phase 2 produced documentation only.

## Completed work

### Phase 1 — Repository inspection

- Located and cloned `pzac3799-blip/herzip`.
- Verified repository access: public repository, connected account has `admin` role, default branch `main`.
- Inspected the Swift package manifest and lockfile, targets, source tree, tests, resources, configuration, runtime/model locks, benchmarks, scripts and workflows.
- Identified the application as Skyfall, a local-first macOS computer-use agent.
- Established that the final Windows migration must reuse the Swift implementation as a behavioural reference, not as a runtime dependency.
- Found explicit evidence that the Swift code was itself ported from an earlier Rust reference; that earlier Rust source is not present in this repository.

### Phase 2 — Windows migration analysis

Completed and saved:

- `migration/MIGRATION_PLAN.md` — full scope, macOS dependency elimination strategy, phased implementation plan, parity matrix, verification strategy, risks, and first implementation task.
- `migration/ARCHITECTURE.md` — Windows-native component architecture, Rust workspace/crate design, runtime concurrency model, API mapping, storage/IPC, security/permissions, packaging, and behavioural differences.
- `migration/DECISIONS.md` — accepted architectural decisions and open technical decisions.
- `migration/NEXT_SESSION.md` — self-contained continuation instructions for the next implementation session.
- `migration/MIGRATION_STATUS.md` — this file.

No Rust, Cargo, Windows API, or other implementation source files were created. No Swift files were modified.

## Workstream status

| Workstream | Scope | Status | Evidence / next gate |
|---|---|---|---|
| Phase 0 | Workspace, Windows CI, ordered-JSON contract slice, parity harness, inference feasibility gate | Not started | First implementation task: T0.1 workspace bootstrap + JSON slice |
| W0 | Workspace layout and build/test infrastructure | Not started | Depends on T0.1 |
| W1 | Domain types, ordered JSON, actions, key combos | Not started | After T0.1 |
| W2 | Grammar, corrections, languages, safety, shell refusal | Not started | After W1; deterministic tests |
| W3 | Router, cascade, prompts, planner, candidates, bench scoring | Not started | After W1/W2; exact prompt/JSON parity |
| W4 | Windows inference backend and model lifecycle | Blocked by inference spike (O-001) | Must resolve before model-dependent completion |
| W5 | Process/window discovery, UIA tree and actions, events | Not started | W1 types first; fixture app needed for integration |
| W6 | Capture, displays, OCR, vision geometry | Not started | Windows reference machine required for capture/OCR validation |
| W7 | Input injection, hooks, confirmation, activation | Not started | Security spike O-003 |
| W8 | WASAPI audio, VAD, ASR, TTS, echo handling | Not started | Audio spike; Windows fixture corpus |
| W9 | Session lifecycle, live execution, agent pipe relay | Not started | Depends on W3–W8 interfaces |
| W10 | Downloads, onboarding, model/app updates | Not started | Depends on storage and model lock decisions |
| W11 | Native Win32 UI, tray, settings, onboarding, l10n | Not started | Focus/IME spike before finalizing request-field behavior |
| W12 | CLI, benches, fixture app, packaging, CI | Partially planned | MSI/Authenticode pipeline design exists; implementation not started |

## Feature parity tracking

Status values:

- **Not started:** no Windows implementation exists.
- **In progress:** code exists but does not yet satisfy tests and exit criteria.
- **Adapted:** implemented with a documented behavioural difference.
- **Unsupported:** intentionally not reproducible on Windows, documented in `DECISIONS.md` and user-facing docs.
- **Verified:** implementation passes tests on the required Windows environment.

| Feature | Status | Notes |
|---|---|---|
| Pure rule grammar, phrase normalization, corrections | Not started | Behavioural reference identified |
| Keymap and URL parsing | Not started | `cmd` → Ctrl execution mapping decided; model tokens preserved |
| Language rule tables (en/ko/zh/es/pl/fr) | Not started | Port as data |
| Safety, confirmation rules, shell command refusal | Not started | Windows-specific additions planned |
| Screen candidate ranking, twins, switches, fields | Not started | Deterministic fixture tests planned |
| Cascade and route decisions | Not started | Dependent on Windows inference backend |
| Exact prompt and JSON contracts | Design complete | Contract rules documented; tests not implemented |
| Local Gemma inference | Blocked/Open | O-001 inference spike required |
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
| Windows CI (`cargo check/test/clippy/build`) | Not started | Workflow not created yet |

## Open decisions and risks

Tracked in `DECISIONS.md`:

- **O-001:** Windows inference backend for the pinned Gemma model — highest-risk item.
- **O-002:** Whether a local Windows speech engine can replace the SpeechAnalyzer slot.
- **O-003:** Strength of hardware-confirmation proof on Windows.
- **O-004:** Default global shortcuts on Windows.
- **O-005:** Code-signing certificate and update channel policy.
- **O-006:** Quality/availability of WASAPI loopback/AEC echo handling.

Known differences that must remain visible in all future status updates:

- No Apple Neural Engine / Core AI on Windows.
- No Apple SpeechAnalyzer without a validated Windows replacement.
- UI Automation tree coverage/labels differ from macOS Accessibility.
- No TCC Accessibility permission model; UIPI blocks elevated apps.
- Physical confirmation guarantee is weaker than the macOS HID proof.
- Screen capture border, OCR normalization and multi-monitor/DPI behavior differ.
- Windows shortcut defaults cannot preserve macOS key bindings where OS-reserved.
- UI is native Win32/Direct2D, not SwiftUI pixel parity.
- Installer/updater uses MSI/ZIP/Authenticode rather than DMG/notarization.

## Verification status

| Check | Status | Notes |
|---|---|---|
| Swift source preserved | Verified | No files under `swift/` changed |
| Migration docs complete | Verified | Five required files created under `migration/` |
| Windows Rust toolchain | Not available in this environment | Must run on a Windows machine or Windows CI |
| `cargo check` | Not run | No Rust workspace yet |
| `cargo test` | Not run | No Rust tests yet |
| `cargo clippy` | Not run | No Rust workspace yet |
| Windows UIA/capture/input hardware tests | Not run | Requires interactive Windows 11 user session |
| Model/runtime inference on Windows | Not tested | O-001 |
| Installer/update signing | Not tested | O-005 |

## Immediate next work

1. **T0.1:** Create the `rust/` workspace, toolchain pin, and `skyfall-core` with the ordered-JSON module and parity tests ported from `swift/Sources/SkyfallCore/JSON.swift`.
2. Add `.github/workflows/rust-windows.yml` and confirm Windows CI runs format, clippy, tests and release build.
3. Execute the Phase 0 inference spike (O-001) before committing to a backend or porting model-dependent modules.
4. Continue the deterministic core port after the workspace, contract harness and inference gate have evidence.

See `NEXT_SESSION.md` for exact startup steps and file references.

## Update log

- Phase 1 inspection completed.
- Phase 2 migration plan, Windows architecture, decisions, continuation guide, and status created. Implementation not started.
