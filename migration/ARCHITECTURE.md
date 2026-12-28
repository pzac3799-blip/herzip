# Skyfall Windows Architecture

## Scope

This document defines the target architecture for a native Windows implementation of Skyfall. The existing Swift application under `swift/` is the behavioural reference only. The final Windows application must not compile, link, bundle, invoke, or require Swift, SwiftUI, AppKit, Objective-C, macOS frameworks, Apple runtime dylibs, or macOS-specific model formats that cannot be supported on Windows.

The target is a pure Rust application with narrow, explicit bindings to Windows APIs where the operating system provides required functionality.

## Platform baseline

- Primary target: Windows 11 x64.
- Secondary/future target: Windows 11 ARM64 after x64 parity.
- Windows 10 22H2 is not a release blocker for the first implementation unless a required API is available there without changing behaviour; no Windows 10-specific compatibility claim is made in this plan.
- Application process runs at normal user integrity (`asInvoker`). It does not request elevation.
- Native UI uses Win32 windows and Direct2D/DirectWrite. WebView2, Electron, embedded browsers, and hidden Swift runtimes are out of scope for the application shell.
- The final product has no dependency on Apple hardware, Apple speech assets, Apple Neural Engine, or macOS TCC permissions.

## Architecture overview

```text
┌─────────────────────────────────────────────────────────────────────┐
│                         Skyfall.exe (GUI)                           │
│  Win32 UI thread: tray, overlay bar, answer card, settings,         │
│  onboarding, updater UI, accessible custom controls                 │
└───────────────────────────────┬─────────────────────────────────────┘
                                │ typed events / commands
┌───────────────────────────────▼─────────────────────────────────────┐
│                         skyfall-session                            │
│  Event stream + snapshot, request lifecycle, speculative decisions, │
│  live plan execution, confirmation policy, agent steps, action log  │
└───────┬────────────────┬──────────────────┬─────────────────┬──────┘
        │                │                  │                 │
┌───────▼──────┐ ┌───────▼────────┐ ┌───────▼─────────┐ ┌─────▼──────┐
│ skyfall-core │ │ skyfall-model  │ │ skyfall-voice   │ │ skyfall-   │
│ rules, plans,│ │ prompts, cache,│ │ VAD, ASR, TTS,  │ │ onboarding │
│ safety, i18n │ │ routing, judging│ │ segmentation    │ │ downloads │
└──────────────┘ └───────┬────────┘ └───────┬─────────┘ └─────┬──────┘
                         │                  │                 │
                 ┌───────▼────────┐ ┌───────▼─────────┐ ┌─────▼──────┐
                 │skyfall-inference│ │ Windows audio   │ │ Windows    │
                 │ LiteRT/ONNX/    │ │ WASAPI/SAPI     │ │ storage    │
                 │ DirectML backend│ │                 │ │            │
                 └───────┬─────────┘ └───────┬─────────┘ └─────┬──────┘
                         │                  │                 │
                 ┌───────▼──────────────────▼─────────────────▼──────┐
                 │              skyfall-platform                     │
                 │ UI Automation, Win32 windows, WinEvent hooks,     │
                 │ Windows.Graphics.Capture, Windows.Media.Ocr,     │
                 │ SendInput, low-level hooks, Shell APIs, WIC,      │
                 │ named pipes, Credential Manager, WinVerifyTrust   │
                 └───────────────────────────────────────────────────┘
```

### Design principles

1. **Behavioural reference is the Swift source.** The ported rules, prompts, scoring functions, state transitions, and CLI schemas are derived from the existing Swift code and its tests.
2. **OS dependencies are isolated behind traits.** Decision logic must not call Windows APIs directly. Platform adapters live in `skyfall-platform`; model backends live in `skyfall-inference`; voice transport lives in `skyfall-voice`.
3. **Model-facing contracts are preserved byte-for-byte.** Prompt templates, element ID alphabets, route labels, role names, serialization field order, and error/result shapes remain identical unless a platform-only adaptation is explicitly documented in `DECISIONS.md`.
4. **The original Swift tree remains untouched.** It is a reference and historical implementation. Windows builds ignore `swift/` entirely.
5. **No placeholder completion claims.** A workstream is complete only when its Windows implementation passes its defined tests on Windows or is explicitly recorded as unsupported with a behavioural difference.

## Rust workspace layout

The workspace exists under `rust/`. T0.1 created only the real crate `skyfall-core`; no placeholder crates were added. The other crates shown below are planned for later workstreams.

```text
rust/
  Cargo.toml               # workspace, resolver 2, edition 2021, rust-version 1.85
  Cargo.lock
  rust-toolchain.toml      # pinned Rust 1.85.0, rustfmt + clippy
  rustfmt.toml
  crates/
    skyfall-core/          # implemented (T0.1): error + ordered JSON
      Cargo.toml           # zero dependencies; unsafe_code = "forbid"
      src/lib.rs
      src/error.rs
      src/json.rs
      tests/swift_json_fixtures.rs
    skyfall-model/         # planned: Model trait, prompt/decoder contract, model-facing state
    skyfall-inference/     # planned: concrete Windows-compatible model backends
    skyfall-voice/         # planned: audio DSP, segmentation, ASR/VAD/TTS interfaces and engines
    skyfall-platform/      # planned: Windows OS adapters and FFI boundaries
    skyfall-session/       # planned: event stream, snapshot, request/live loop, agent runtime
    skyfall-onboarding/    # planned: locks, download/install, permissions, update lifecycle
    skyfall-app/           # planned: native Windows tray application and UI
    skyfall-cli/           # planned: CLI and benchmark commands
    skyfall-taskbench/     # planned: simulated applications and whole-task grading
    skyfall-fixture-app/   # planned: real Windows UI fixture for gated live tests
    skyfall-l10n/          # planned: message catalogues and Windows language negotiation
  testdata/
    parity/
      json_cases.json      # shared serialization/parse case manifest
      json_swift_expected.json  # generated from the Swift reference in CI
  tools/
    swift/
      JsonParityFixtures.swift  # compiles with swift/.../JSON.swift to generate fixtures
```

### Implemented `skyfall-core` JSON module (T0.1)

- `JsonValue` mirrors the Swift enum with `String`, `Int(i64)`, `Number(f64)`, `Bool`, `Null`, `Array(Vec<JsonValue>)`, and `Object(Vec<(String, JsonValue)>)`. Objects use ordered member vectors, not hash maps, so insertion order and duplicate keys are preserved. Equality is order-sensitive for objects and distinguishes `Int` from `Number`, matching the Swift `==` implementation.
- Accessors are idiomatic Rust equivalents of the Swift properties: `as_str`, `as_bool`, `as_f64`, `as_i64`, `get` (first matching key), `get_index`, `as_array`, `as_object`.
- `stringify(value, sorted_keys)` and `pretty_string(value, sorted_keys)` write compact or two-space pretty JSON. Sorted output uses a stable sort; string escaping uses short escapes for `\b`, `\f`, `\n`, `\r`, `\t` and uppercase `\u00XX` for remaining controls; non-ASCII is emitted as UTF-8.
- Non-finite doubles serialize as `null`. Finite doubles are formatted with Swift's `Double.description` rules: Rust's shortest round-trip digits followed by Swift's `_Float64ToASCII` layout thresholds (forced exponential outside the integer range, `e+NN` exponent format, `.0` for integral values, `p < -4` exponential cutoff).
- `parse` mirrors the Swift parser's permissive and quirky behavior: Unicode whitespace via `char::is_whitespace`, number scanning via `char::is_numeric` plus `. e E - +`, leading `+`, leading zeros, `1.` and `.5`, Swift-compatible `Int` and `Double` acceptance, `\u` surrogate-pair handling with U+FFFD replacement for lone surrogates, `UInt32(hex, radix: 16)` sign/negative-zero behavior, duplicate keys, and exact error messages including the Swift literal `expected ',' or '}}' at offset N` wording.
- Errors use `SkyfallError`, whose `Display` output is exactly the message, mirroring `Placeholder.swift`.
- Parity verification is driven by `rust/testdata/parity/json_cases.json` and a Swift generator compiled from the unmodified `swift/Sources/SkyfallCore/JSON.swift` in CI. The fixture covers 56 serialization values (compact/pretty, sorted/unsorted, round trips) and 80 parsing/error inputs. `rust/testdata/parity/json_swift_expected.json` is the committed Swift-generated fixture; tests use `SKYFALL_SWIFT_JSON_FIXTURES` when CI supplies a freshly generated file.
- Known edge differences from Swift are limited to multi-scalar grapheme indexing and canonical-equivalence key ordering (see `DECISIONS.md` D-028 to D-032).

### Crate dependency direction

```text
skyfall-core
  ▲      ▲              ▲
  │      │              │
skyfall-model  skyfall-voice  skyfall-platform
  ▲              ▲              ▲
  └──────────────┴──────────────┘
                 │
          skyfall-session
            ▲            ▲
            │            │
     skyfall-app    skyfall-onboarding
            ▲
       skyfall-cli / skyfall-taskbench / skyfall-fixture-app
```

`skyfall-core` defines traits for platform capabilities when needed. Concrete Windows adapters are injected into `skyfall-session` by the application or CLI entry point. No crate under `skyfall-core` may depend on `windows`, `windows-sys`, WinRT, or macOS code.

## Runtime processes and threading model

### GUI process

`Skyfall.exe` is the installed tray application.

- Main thread owns the Win32 message loop, all HWND creation/destruction, tray icon, menu interaction, and Direct2D/DirectWrite rendering.
- UI must never perform blocking UIA, network, inference, or audio operations on the main thread.
- A Tokio runtime runs background work on worker threads.
- COM is initialized explicitly per thread. UIA/Shell calls run on dedicated apartment-aware worker threads, not on the GUI thread. The exact COM apartment choice must be validated in the Windows platform spike.
- Inference runs on a dedicated inference thread that owns all native engine/session handles. This mirrors the Swift `FfiModel` ownership model and avoids sending non-thread-safe native handles between tasks.
- Audio capture and playback use dedicated Windows audio worker threads or WinRT async workers; callbacks do not allocate unbounded queues.
- Cancellation uses explicit cancellation tokens/atomic flags propagated through request, inference, capture, and live-execution operations.

### CLI process

`skyfall-cli.exe` is a console-subsystem executable providing the original command families:

- `doctor`
- `plan`
- `ax-dump` (on Windows: UIA tree dump)
- `act`
- `bench everyday`
- `bench speed`
- `bench tasks`
- `bench second-opinion`

The Windows filesystem is case-insensitive. `Skyfall.exe` and `skyfall.exe` cannot coexist in one directory. The GUI binary therefore remains `Skyfall.exe`; the console binary is named `skyfall-cli.exe`. A packaged `skyfall.cmd` shim can expose the original `skyfall` command name where a shell is used.

`Skyfall.exe --mcp` remains the MCP relay entry point for coding-agent integration. It communicates over standard input/output and connects to the running GUI process over a per-user Windows named pipe.

### Single instance

A per-session named kernel object protects against two active instances. A second GUI launch signals/wakes the existing instance and exits rather than starting a second listener/injector.

## Event and state contract

The Swift application is event-sourced:

- Drivers emit `SessionEvent` values.
- Events fold into an immutable snapshot (`SessionSnapshot`).
- The UI renders only from snapshots/events.
- Active request state, live plans, confirmation state, and agent reply state are separate from the UI.

The Rust session layer preserves this contract:

```text
Input driver (text/voice/agent)
        │
        ▼
SessionEvent stream ──────────────► Snapshot fold ──► Windows UI
        │                              │
        │ session commands             └─ status, steps, confirmation, answer
        ▼
Request pipeline → Decision → Safety/policy → Live executor → Response
```

### Core data contracts

The existing JSON-facing types must keep their field names and field order:

- `Decision`: `task`, `stage`, `element`, `click`, `p`, `needs_confirmation`, `timings`, `vision`, `note`, `actions`, `route`, `continues`
- `Element`: `id`, `role`, `label`, `frame { x, y, w, h }`, `enabled`, optional `on`
- Action variants: externally tagged `type` objects with the same variant names and field order
- `GroundPoint`, `RouteDecision`, `AnswerResult`, `ModelDecision`, benchmark result records
- CLI JSON output and benchmark schemas

Ordered JSON must be implemented to match the Swift `JSONValue` serialization rules (insertion/declaration order when requested, sorted keys for the message/payload shapes that use sorted serialization, `serde_json`-style escaping, non-finite numbers as `null`). Using an unordered `HashMap` for serialized output is forbidden.

## Model-facing compatibility contract

The following are **contractual**, not cosmetic:

1. **Element IDs.** `A`–`Z`, then `a`–`z` excluding lowercase `n`; `none` is the null target. At most 51 prompt candidates.
2. **Role vocabulary.** Existing prompts contain macOS Accessibility role names such as `AXButton`, `AXTextField`, `AXMenuItem`, `AXWebArea`, `AXRow`, `AXSwitch`, etc. Windows UI Automation control types must be mapped to the same canonical role strings so prompts and model expectations do not silently change.
3. **Prompt templates.** Prefix, suffix, router, verification, answer, grounding, planner and judge prompts remain byte-identical unless a later decision explicitly supersedes them.
4. **Scoring and softmax.** Candidate ordering, tie-breaking, candidate omission for shortlist, and softmax implementation follow the Swift reference.
5. **Package layout contract.** `groundMessage` and answer messages retain compact JSON with sorted keys and the same content-part ordering.
6. **Model output parsers.** Ground-point parsing, key-combo parsing, XML/turn-token handling, and streaming text trimming remain equivalent.
7. **Vision grid.** Model coordinates remain a 0–1000 grid, `(y, x)`, mapped onto the captured surface. Windows pixel scale and display origin are adaptation details below that contract.

A new Windows model backend must implement the same `Model` operations:

```rust
trait Model: Send + Sync {
    fn name(&self) -> &str;
    fn ensure_ready(&mut self) -> Result<f64>; // load time in ms
    fn prepare(&mut self, elements: &[ModelElement]) -> Result<f64>;
    fn decide(&mut self, elements: &[ModelElement], task: &str, shortlist: Option<usize>)
        -> Result<ModelDecision>;
    fn decide_shuffled(&mut self, ...) -> Result<ModelDecision>;
    fn decide_shortcuts(&mut self, ...) -> Result<ModelDecision>;
    fn prepare_router(&mut self, app_name: Option<&str>, summary: &str) -> Result<f64>;
    fn route(&mut self, task: &str) -> Result<RouteDecision>;
    fn generate(&mut self, prompt: &str, max_tokens: usize) -> Result<String>;
    fn generate_stream(&mut self, prompt: &str, max_tokens: usize, progress: ReplyProgress)
        -> Result<String>;
    fn answer(&mut self, image: &Path, question: &str) -> Result<AnswerResult>;
    fn answer_stream(&mut self, image: &Path, question: &str, progress: ReplyProgress)
        -> Result<AnswerResult>;
    fn ground(&mut self, image: &Path, target: &str) -> Result<GroundPoint>;
    fn verify(&mut self, label: &str, role: &str, task: &str) -> Result<VerifyResult>;
    fn judge(&mut self, instructions: &str, question: &str, answers: &[String])
        -> Result<Vec<f64>>;
    fn set_speculative_decoding(&mut self, enabled: bool) -> Result<()>;
}
```

The exact Rust method names may change during implementation, but the operations, error distinctions, timing outputs, and ownership model must not be lost.

## Windows subsystem design

### 1. Application and window discovery

**Reference:** `NSWorkspace`, `NSRunningApplication`, `.app` scanning, `Info.plist`, frontmost-window queries.

**Windows implementation:**

- Enumerate top-level windows with `EnumWindows`; read class/title with `GetClassNameW`/`GetWindowTextW`.
- Resolve owning process with `GetWindowThreadProcessId`; resolve image path with `QueryFullProcessImageNameW`; process start time with `GetProcessTimes`.
- Enumerate installed applications from Start Menu `.lnk` files via `IShellLinkW`, registry uninstall/App Paths entries, `shell:AppsFolder`, and running processes.
- Launch classic apps with `ShellExecuteExW`; launch packaged/UWP apps through `IApplicationActivationManager` using an AppUserModelId when available.
- Define an internal `AppRef` with stable fields compatible with serialized output:
  - `bundle_id` is the Windows stable identifier: executable path, AUMID, or `shell:<id>`.
  - `name` is the display name.
  - `url` is the executable path or activation target.
- Call `SetForegroundWindow` only when Windows allows it; otherwise use the documented foreground-lock workaround or report failure. Never silently treat a failed activation as success.

### 2. UI Automation and accessibility-tree walking

**Reference:** `AXUIElement`, `AXObserver`, `AXUIElementCopyMultipleAttributeValues`, `AXVisibleRows`, `AXChildren`, `AXRole`, `AXTitle`, `AXDescription`, `AXValue`, `AXHelp`, `AXEnabled`, switch values, secure fields, menu items and dialogs.

**Windows implementation:**

- Use Windows UI Automation (`IUIAutomation`) through the `windows` crate.
- Walk the foreground window with `ControlViewWalker`; use `RawViewWalker` as a fallback for custom controls omitted from the control view.
- Batch property reads with `IUIAutomationCacheRequest` to reduce cross-process round trips.
- Core properties: `ControlTypePropertyId`, `NamePropertyId`, `AutomationIdPropertyId`, `HelpTextPropertyId`, `IsEnabledPropertyId`, `BoundingRectanglePropertyId`, `IsOffscreenPropertyId`, `IsPasswordPropertyId`, `ValuePattern`, `TogglePattern`, `SelectionItemPattern`, `ExpandCollapsePattern`, `InvokePattern`, `ScrollPattern`, `TextPattern`.
- Set and restore a bounded walk budget. Keep the existing logical limits (`maxDepth=30`, `maxElements=400`, `labelMaxChars=80`, `maxModelIds=51`) and measure Windows time budgets empirically rather than copying macOS millisecond assumptions blindly.
- Deduplicate elements by UIA runtime identity plus geometry/role/label, replacing the Swift `ElementKey`.
- Keep element IDs and canonical role names for prompts. The Windows adapter must expose a mapping table; unknown controls use `AXUnknown` or the closest documented canonical role.

### 3. Accessibility role mapping

Canonical roles are part of the model contract. Proposed UIA mapping:

| UI Automation control type | Canonical Skyfall role |
|---|---|
| `ControlType.Button` | `AXButton` |
| `ControlType.Hyperlink` | `AXLink` |
| `ControlType.Edit` | `AXTextField` or `AXTextArea` depending on multiline/document capability |
| `ControlType.CheckBox` | `AXCheckBox` |
| `ControlType.RadioButton` | `AXRadioButton` |
| `ControlType.ComboBox` | `AXPopUpButton`, `AXComboBox`, or `AXButton` by pattern support |
| `ControlType.Menu` | `AXMenu` |
| `ControlType.MenuItem` | `AXMenuItem` |
| `ControlType.MenuBar` | `AXMenuBar` |
| `ControlType.Tab` / `ControlType.TabItem` | `AXTabGroup` / `AXTab` |
| `ControlType.List` / `ControlType.ListItem` | `AXList` / `AXRow` |
| `ControlType.Table` / `ControlType.DataGrid` | `AXTable` / `AXRow` |
| `ControlType.Tree` / `ControlType.TreeItem` | `AXOutline` / `AXRow` |
| `ControlType.ToolBar` | `AXToolbar` |
| `ControlType.Window` / `ControlType.Pane` | `AXWindow` / `AXGroup` |
| `ControlType.Document` | `AXGroup` or `AXTextArea` depending on patterns |
| `ControlType.Image` | `AXImage` |
| `ControlType.Text` | `AXStaticText` |
| `ControlType.ScrollBar` | `AXScrollBar` |
| `ControlType.Slider` | `AXSlider` |
| `ControlType.Header` / `ControlType.HeaderItem` | `AXStaticText` / `AXRow` |
| `ControlType.Custom` | `AXGroup` unless a specific pattern identifies a button/slider/toggle |

A toggle exposed through `TogglePattern` should be presented as `AXSwitch` or `AXCheckBox` according to the UIA control type, preserving the original boolean `on` field. Password/hidden fields map to `AXSecureTextField` and never expose their value.

### 4. Window, focus and overlay management

**Reference:** AppKit `NSPanel`, non-activating overlay panels, `NSStatusItem`, `NSScreen`, `NSWindow.sharingType = .none`, focus-preserving request field.

**Windows implementation:**

- Tray icon through `Shell_NotifyIconW` with `TrackPopupMenu`; tooltip and menu items mirror the Swift menu bar menu.
- Overlay windows: topmost layered Win32 windows with `WS_EX_NOACTIVATE`, `WS_EX_TOOLWINDOW`, and appropriate `WS_EX_LAYERED`/click-through flags. Use `ShowWindow(SW_SHOWNOACTIVATE)` and `WM_MOUSEACTIVATE` handling so ordinary use does not steal foreground focus.
- Native Windows does not permit a background window to receive arbitrary keyboard focus like a macOS non-activating panel. The typed-request field needs a dedicated Windows spike:
  - attach input threads and focus the edit control without permanently changing foreground ownership, or
  - temporarily bring an owned input window forward and restore the prior foreground HWND through the foreground-lock rules.
  - The chosen implementation must be validated on Windows 11 with a real foreground app and an IME.
- Drag-to-position the bar/card pair: handle `WM_NCHITTEST`/mouse capture on a custom titleless frame; persist offsets in settings.
- Exclude Skyfall windows from screen capture with `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` where supported and also filter own-process windows from capture metadata. Verify capture appearance on Windows 11 builds.
- Screen bounds: `EnumDisplayMonitors`, `GetMonitorInfoW`, `GetDpiForMonitor`, and per-monitor DPI awareness v2. All internal geometry is in physical screen pixels; the UI converts to and from per-monitor logical coordinates at the window boundary.
- App icons: `SHGetFileInfoW`, `ExtractIconExW`, or `IShellItemImageFactory`; no AppKit image objects.

### 5. Safety, confirmations and secure prompts

**Reference:** macOS TCC, `AXIsProcessTrusted`, hardware-only CGEvent confirmation, `IsSecureEventInputEnabled`, `SystemPrompts`, app allow/block lists, destructive action rules.

**Windows implementation:**

- **No TCC Accessibility permission exists.** UIA is available to normal processes, subject to UIPI. The app runs as invoker and must refuse to automate elevated windows rather than silently fail or elevate itself.
- **Microphone permission:** detect denial through WASAPI open failure and Windows privacy settings; guide the user to `ms-settings:privacy-microphone`. Desktop-app permissions differ from packaged-app capabilities.
- **Screen capture:** Windows 11 capture UI may show a border/indicator depending on OS build and policy. `IsBorderRequired` and display-affinity support must be capability-checked. Record the actual Windows behaviour in `DECISIONS.md` after testing.
- **UAC/secure desktop:** if the input desktop is not the process desktop or the foreground process is `consent.exe`/`LogonUI.exe`, refuse automation. Do not call input APIs across a secure desktop.
- **Secure fields:** check `IsPasswordPropertyId`; never read value from password controls, even if a provider exposes one.
- **Hardware confirmation:** install low-level mouse/keyboard hooks on a dedicated message-loop thread and reject events carrying `LLMHF_INJECTED`/`LLKHF_INJECTED`, plus Skyfall's own `dwExtraInfo` tag. This is weaker than macOS's HID source-state + sender-PID proof because remote/virtual drivers can theoretically produce unflagged input. Document this limitation and keep the hardware-confirm UI path separate from UIA invocation, so an automation agent cannot satisfy a confirmation by invoking an accessibility pattern.
- **Dangerous apps:** map the macOS excluded list to Windows equivalents: Windows Terminal, cmd, PowerShell, Windows Settings, Task Manager, Registry Editor, Credential Manager, password managers, and code editors. Keep the original product names where the same application exists on Windows.
- **Dangerous commands:** preserve existing text-command refusal checks and add Windows-specific command families (PowerShell recursive removal, `format`, `diskpart`, `bcdedit`, registry deletion, encoded PowerShell execution flags). Changes are additive and must be tested.
- **Risky dialog/action classification:** language tables stay data-driven; Windows system dialog roles/prose differ, so tests must distinguish rule coverage from OS-specific misses.

### 6. Keyboard and mouse control

**Reference:** `CGEventPost`, `CGEventTap`, `AXPress`, `AXSelectedText`, key-code tables, modifier glyphs, global hotkeys.

**Windows implementation:**

- Input injection uses `SendInput` for keyboard and mouse. Every injected event carries a fixed `dwExtraInfo` tag identifying Skyfall.
- Key dispatch:
  - Canonical key-combo storage keeps the existing `cmd`/`shift`/`opt`/`ctrl` vocabulary for model/JSON compatibility.
  - At execution, `command`/`cmd` maps to Windows Control; `option`/`opt` maps to Alt; `control` maps to Ctrl only if the request explicitly named Ctrl, with documented aliasing.
  - User-facing Windows UI displays `Ctrl`, `Shift`, `Alt`, and Windows key names where relevant; prompt text and serialized action keys remain unchanged.
  - Character keys resolve through keyboard layout APIs (`MapVirtualKeyExW`, `ToUnicodeEx`, foreground thread layout); named keys map to virtual-key codes.
  - Unicode text is sent in valid UTF-16 chunks with `KEYEVENTF_UNICODE`, and no invalid surrogate pairs are emitted.
- Mouse clicks use physical-pixel targets. Move with `SetCursorPos`/absolute mouse input, then issue button down/up; verify target after movement before clicking.
- Scrolling uses wheel input with page-height calibration equivalent to the existing half-window scroll, clamped to a positive minimum. App-specific smoothing may differ.
- Pointer glide/drag: smooth movement is implemented with timed steps on a worker; pause/stop interrupts between steps.
- Accessibility actions are preferred where an app supports them:
  - `AXPress` → `InvokePattern` or `TogglePattern`/`ExpandCollapsePattern` according to control.
  - Text field insertion → `ValuePattern` only under the same safety constraints as the Swift code (secure fields excluded; overwriting an unselected field is not allowed); otherwise focus and send Unicode input.
  - Menu command → UIA `InvokePattern` when available; otherwise open the menu and activate the item. Closed-menu reading may be partial on apps that do not expose menu items until expanded.
- Event monitoring:
  - Low-level hooks observe physical-looking mouse/keyboard input for pause/takeover and confirmation.
  - Registered hotkeys via `RegisterHotKey` cover global request/stop shortcuts where possible.
  - Default Windows shortcuts must avoid OS conflicts: `Ctrl+Shift+Esc` belongs to Task Manager, `Alt+Space` opens the window menu, and `Ctrl+Space` is commonly an IME toggle. Provide configurable defaults and document every changed shortcut.
- Focus activation is subject to Windows foreground-lock rules. A failed `SetForegroundWindow` is reported, not hidden. For user-initiated reveal actions, a brief attach/foreground request is allowed subject to OS policy.

### 7. Screen capture, display geometry and vision

**Reference:** `ScreenCaptureKit`, `CGWindowList`, `CGDisplayBounds`, `CGImageSource`, JPEG capture, `VISION_MAX_WIDTH = 1440`, multi-display selection.

**Windows implementation:**

- Capture through `Windows.Graphics.Capture` and Direct3D11 where available; use GDI `PrintWindow`/desktop capture only as a documented fallback for systems/windows where WGC is unavailable.
- Enumerate active displays with `EnumDisplayMonitors`/`EnumDisplaySettingsW`; resolve the monitor owning the foreground window using `MonitorFromWindow`/`MonitorFromRect`.
- Use physical pixels as canonical geometry. The model still receives a normalized 0–1000 `(y, x)` grid; conversion is:
  - grid → captured-surface physical pixels,
  - captured pixels → display-local physical pixels,
  - display-local pixels → virtual-desktop physical pixels.
- Capture the target display or window at no more than 1440 pixels wide, preserving aspect ratio and JPEG quality 0.9. Do not upscale.
- Exclude or hide Skyfall's own overlay/card windows as above.
- Window screenshots for the `screenshot` agent tool use per-window WGC items; fallback to `PrintWindow(PW_RENDERFULLCONTENT)` where necessary.
- OCR uses `Windows.Media.Ocr` with the user's installed languages where possible, returning text and normalized rectangles in the same `ScreenLine` shape. Windows OCR may normalize text differently from Apple Vision; record differences and make line matching work on both punctuation/case normalization and exact-word rules.
- Visual grounding remains model-driven. If the Windows inference backend cannot process images with the same model, that is a blocker requiring an explicit decision, not a silent switch to a different vision model.

### 8. Audio, voice activity, ASR and TTS

**Reference:** `AVAudioEngine`, `MicSource`, `MicResampler`, Silero VAD, Parakeet TDT, Qwen3-ASR, Apple SpeechAnalyzer, `AVSpeechSynthesizer`, Kokoro TTS.

**Windows implementation:**

- Capture with WASAPI shared-mode event-driven client, mono mixdown, select the active channel, resample to 16 kHz float using a Rust resampler (`rubato` or an equivalent tested implementation).
- Enumerate devices with `IMMDeviceEnumerator`; follow default-device changes with `IMMNotificationClient`; store endpoint IDs rather than transient device IDs.
- VAD: run the same Silero VAD v5 ONNX model through ONNX Runtime (`ort`) or the Windows sherpa-onnx C API. Keep `SpeechSegmenter`’s slicing, lead-in, renewal and reset semantics exactly.
- ASR: support Parakeet TDT and Qwen3-ASR through the Windows sherpa-onnx runtime or direct ONNX Runtime if the C API is unavailable. Model artifacts must be pinned in the Windows model lock with Windows-compatible URLs and SHA-256 hashes.
- Apple SpeechAnalyzer has no Windows equivalent and is not ported. Replace its settings/engine slot with an optional Windows speech-recognition adapter only if it can run on-device with installed language resources and meets the same streaming/VAD/result contract. Otherwise the Windows product offers Parakeet and Qwen3-ASR only and records SpeechAnalyzer as an unsupported macOS-only feature.
- Echo handling:
  - Keep the existing reply-echo logic based on matching playing reply text against recognized text.
  - For “ignore sound from this PC”, evaluate WASAPI loopback capture plus adaptive echo cancellation (AEC3 or an equivalent Rust DSP implementation). This cannot be identical to Apple Voice Processing; document the measured limitation and disable the option when it would produce a false sense of echo removal.
- TTS:
  - System voices through Windows SAPI (`ISpVoice`) with voice enumeration, rate, stop/purge, and optional SSML; or WinRT `SpeechSynthesizer` if SAPI cannot satisfy required controls.
  - Kokoro through ONNX Runtime/sherpa-onnx TTS using the same model assets where Windows-compatible. Keep sentence splitting, lexicon supplementation, speaker IDs, and cancellation semantics.
- Voice benchmarks use a regenerated Windows WAV fixture set (or a checked-in portable fixture set). macOS `say` is not present and benchmark latency numbers must not be compared as if the hosts/voices were identical.

### 9. Model inference and runtime integration

**Reference:** `SkyfallLiteRT` + `SkyfallCore/Model.swift`; LiteRT-LM dylib, Apple Core AI dispatch dylib, Gemma 4 E2B Skyfall `.litertlm`, base-session caching, clone-and-score, route scoring, verification, judge probabilities, streaming conversations, speculative decoding.

**Windows goal:**

Provide the same `Model` operations over a Windows-compatible runtime. The Windows backend is not assumed before a feasibility spike:

1. **Preferred:** official LiteRT-LM Windows build (or source build) supporting the pinned model container, CPU/GPU execution, vision input, text scoring and speculative decoding. Wrap it through the same C-ABI boundary as `SkyfallLiteRT` (dynamic DLL loading + Rust FFI).
2. **Fallback only after validation:** ONNX Runtime / DirectML with a converted model artifact. This is acceptable only if outputs and model contracts are validated against the reference cases; conversion and quantization changes must be documented.
3. **Test backend:** deterministic scripted model used by all unit/parity tests; never reachable in a release build as a fake substitute.

Requirements:

- Dedicated inference thread owns all native handles.
- Session cloning, base-prefix cache, base-key hashing, shortlist scoring, shuffled scoring, shortcut scoring, route scoring, verification, judge, streaming generation, and photo grounding retain the Swift algorithm and timings.
- Device selection is explicit (CPU/GPU/NPU if available). No Apple Neural Engine assumptions.
- Model artifacts and hashes are pinned in a Windows model lock; download code verifies SHA-256 and file size.
- Model load failure, missing runtime DLL, unsupported device, and invalid model are reported with actionable messages.
- Generic prompt/vision chat is supported only through the same contract; no hidden cloud endpoint is ever used. Loopback HTTP is allowed only for benchmark/test helper modes where the original allowed it.

### 10. Session and live execution

**Reference:** `RealSession`, `ActiveRequest`, `SessionSnapshot`, `UnifiedVoiceSession`, live plan execution, `NextStep`, action log, policy, undo, agent task runtime.

**Windows implementation:**

- Preserve the event set and snapshot fields that the existing UI and tests depend on, even if some Windows-specific detail fields are always empty.
- Request pipeline order:
  1. receive typed/voice/agent input and capture target window/app;
  2. obtain UIA tree (cached/fresh policy) and optional screen capture/OCR;
  3. run rule stages before model calls;
  4. run route/model stages with safety checks;
  5. show proposal/preview and confirmation/permission gates;
  6. execute via platform adapter with pre-action screen verification;
  7. settle, record history, optionally plan the next step;
  8. emit terminal response.
- Speculative decisions, early endpointing, fragment joining, continuation requests, pause/resume/stop, and the 20-action limit preserve their semantics.
- Action log: append-only JSONL under `%LOCALAPPDATA%\Skyfall\action-log.jsonl`; password/secret redaction is mandatory.
- Undo offers: typing via Ctrl+Z, closed tab via Ctrl+Shift+T where supported, recycle/delete via Explorer undo or app command; unsupported undo is omitted rather than faked.
- Agent runtime:
  - MCP stdio JSON-RPC relay remains exactly the same protocol.
  - Transport to the app is a per-user named pipe (`\\.\pipe\skyfall-agent-<user SID>`) with ACL restricted to the owning user, remote clients rejected, and `ImpersonateNamedPipeClient`/token SID verification.
  - Protocol envelopes (`AgentCall`, `AgentReply`), tool schemas, response text, limits, second-opinion checks, secret-app exclusions, and per-step confirmations are preserved.
  - No agent call can provide confirmation; only a physical click on the confirmation control or a permitted user response can satisfy a confirmation.

### 11. Onboarding, downloads, updates and persistence

**Windows paths:**

- Settings/config: `%APPDATA%\Skyfall\config\` (JSON, atomic writes).
- Models/cache/logs/action log: `%LOCALAPPDATA%\Skyfall\`.
- Staging: `%LOCALAPPDATA%\Skyfall\staging\`.
- Installed app (per-user): `%LOCALAPPDATA%\Programs\Skyfall\`.
- Logs and crash diagnostics: `%LOCALAPPDATA%\Skyfall\logs\`.
- Secrets: Windows Credential Manager (`CredWriteW`/`CredReadW`), not plaintext files.

**Downloads:**

- HTTP client with TLS (`reqwest` with rustls or Windows TLS backend), redirect handling, Range resume, cancellation, progress throttling.
- `sha2` streaming SHA-256, `bytes` verification, `GetDiskFreeSpaceExW` free-space check.
- `tar` + `bzip2` extraction (or 7-Zip-compatible Rust crates) with path traversal and symlink escape checks; reject absolute paths and `..`.
- Atomic replacement using `ReplaceFileW`/same-volume rename; preserve old model on failure, mirroring `ModelSwitch` trial and recovery.

**Onboarding state:**

- Persist completed steps/status schema version in settings JSON.
- Steps: Welcome, Download, Prepare, Permissions, Try it, Start.
- Replace TCC permission panes with Windows microphone privacy and informational capture notes. There is no Windows equivalent of macOS's “Accessibility permission” grant to show.
- Start at login: per-user `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value or packaged startup task; can be toggled without admin.
- Update feed and model feed: HTTPS JSON, size cap, schema validation, semantic version comparison; model updates trial before replacing current model.
- App updater: custom GitHub Releases client; verify SHA-256 and Authenticode signature with WinVerifyTrust against a pinned publisher; per-user MSI update or staged portable replacement with rollback. No update is installed silently without the user's confirmation.

### 12. Native Windows UI

**Main window surfaces:**

- **Tray application:** tray icon and context menu; no Dock/taskbar icon by default while settings/onboarding are closed.
- **Status bar overlay:** topmost, click-through where idle, custom Direct2D/DirectWrite surface, fold to orb, status/timer, target chip, mic toggle, stop/pause/undo.
- **Answer card:** Direct2D/DirectWrite surface above the bar; quote, progress steps, answer/decline/question body, confirmation/permission controls, footer, animations.
- **Cursor/ripple overlay:** click-through layered window; Tag/Ring/Glow styles; physical-pixel positioning; Direct2D drawing.
- **Settings window:** native Win32 window with sidebar/tabs for General, Actions, Pointing, Cursor, Voice, Agents, Privacy, Models, About; standard Win32 controls where possible, Direct2D custom sections where required.
- **Onboarding window:** native window with Welcome, Download, Prepare, Permissions, Try it, Done.
- **History window:** local action log table, filters, privacy controls.
- **Update dialog:** non-activating informational window where possible.

**UI infrastructure:**

- Win32 controls for editable/accessible widgets; Direct2D/DirectWrite for custom surfaces.
- DPI-aware layout based on `GetDpiForWindow` and system fonts.
- UI Automation providers for custom controls so Narrator and automation clients can inspect the bar/card/settings; standard controls supply their own providers.
- Theme: light/dark from Windows system theme (`AppsUseLightTheme`), semantic colours and accents from system settings. Acrylic/mica-like surfaces may use DWM composition where supported; fallback is a flat translucent/solid surface with the same layout.
- No pixel-identical SwiftUI claim. Functional layout, controls, keyboard navigation, focus, accessibility names, and animations are required; visual differences are documented.

### 13. Localization

- Preserve the UI string set, message keys, formatting placeholders, and supported UI languages (`en`, `pl`, `zh-Hans`) in Rust resource catalogues.
- Language selection follows Windows' user display language unless overridden in Settings → General.
- Rule languages remain English, Korean, Chinese, Spanish, Polish, French as data tables; Windows UI language availability is independent from rule-language coverage.
- MacOS `.lproj`/`.strings` files and `InfoPlist.strings` are not consumed at runtime. Windows manifest metadata and usage text are localized separately.

### 14. CLI, benchmarks and test infrastructure

- `skyfall-cli.exe` preserves command names, flags and exit codes; stdout JSON schemas and field order match Swift.
- `ax-dump` becomes `Skyfall.exe`/`skyfall-cli.exe` UIA tree dump with the same `role|label|x|y|w|h` format; it is documented as a Windows UIA dump, not an AX dump.
- `act`, `bench everyday`, `bench speed`, `bench tasks` and `bench second-opinion` run through the same core/session code. Benchmarks that require a real model or live desktop are opt-in.
- Port deterministic Swift tests first, then add Windows integration tests:
  - pure core tests with fixture trees and scripted models;
  - UIA tree tests against `SkyfallFixtureApp`;
  - synthetic input tests with an injectable input backend;
  - audio tests with WAV fixtures and a fake capture backend;
  - download manager tests against a local loopback HTTP server;
  - packaging/launch smoke tests.
- Windows live input tests are gated behind `SKYFALL_LIVE_TESTS=1` and never run on ordinary CI.

## Swift import and build-dependency inventory

Every imported Apple framework or Swift package in the reference tree maps as follows. This is the dependency audit used to enforce the “no macOS dependency in the final application” rule.

| Reference module | Used for | Windows-native replacement |
|---|---|---|
| `AppKit` | `NSApplication`, `NSWindow`/`NSPanel`, `NSStatusItem`, `NSScreen`, `NSEvent`, `NSWorkspace`, `NSRunningApplication`, `NSImage`, `NSTextField`, alerts | Win32 windows/message loop, `Shell_NotifyIconW`, `EnumDisplayMonitors`, hooks/`SendInput`, Shell/process APIs, WIC/icon APIs, Win32 controls, `TaskDialogIndirect` |
| `SwiftUI` | Bar/card/settings/onboarding/cursor/update views, layout, animations, environment | Win32 + Direct2D/DirectWrite + DirectComposition; standard Win32 controls for inputs; custom UI Automation providers for drawn surfaces |
| `Combine` | Observable state and view updates | Tokio channels/`watch` plus explicit immutable snapshot delivery to the UI thread |
| `ApplicationServices` (Accessibility) | `AXUIElement`, `AXObserver`, tree attributes, `AXPress`, `AXIsProcessTrusted` | UI Automation (`IUIAutomation`), control/raw tree walkers, cache requests, pattern invocation, UIA event handlers; no TCC Accessibility grant |
| `CoreGraphics` | `CGEvent`, `CGDisplayBounds`, `CGWindowList`, geometry, image bitmap contexts | `SendInput`, low-level hooks, Win32 monitor/window APIs, per-monitor DPI v2, Direct2D/WIC |
| `CoreImage` | Window thumbnail conversion from captured surface | Direct2D/WIC image processing or Direct3D11 texture copy |
| `ImageIO` | Image decode/encode, pixel size, thumbnail generation, JPEG destination | Windows Imaging Component (`IWICImagingFactory`) or the Rust `image` crate for encode/decode |
| `UniformTypeIdentifiers` | JPEG/PNG type identifiers | File extension/MIME mapping and WIC codec selection |
| `ScreenCaptureKit` | Display/window capture, frame stream, screenshots | `Windows.Graphics.Capture` + Direct3D11; per-window capture items; GDI/`PrintWindow` fallback where documented |
| `Vision` | `VNRecognizeTextRequest` OCR | `Windows.Media.Ocr` (`OcrEngine`) returning text and bounding rectangles |
| `AVFoundation` | `AVAudioEngine` input tap, `AVAudioConverter`, PCM buffers, `AVCaptureDevice` permission, `AVSpeechSynthesizer`, WAV file I/O | WASAPI capture/render, Rust resampling, Windows microphone privacy checks, SAPI/WinRT TTS, WAV parsing/writing in Rust |
| `CoreAudio` | Device enumeration, default device, device UID, transport/form factor | `IMMDeviceEnumerator`, `IMMNotificationClient`, WASAPI endpoint properties and endpoint IDs |
| `CoreMedia` | `CMTime`/time ranges from speech results | Sample indices and `std::time::Duration` |
| `Speech` | `SpeechAnalyzer`, `DictationTranscriber`, `SpeechDetector`, `AssetInventory` | Not portable; optional Windows local speech adapter only after validation; otherwise removed and documented |
| `NaturalLanguage` | Language identification/name support | `Windows.Globalization` and explicit rule-language tables |
| `ServiceManagement` | Start at login (`SMAppService`) | Per-user `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value or packaged startup task |
| `Carbon.HIToolbox` | Global hotkeys, menu/key event constants, secure input state | `RegisterHotKey`, `SendInput` virtual-key constants, low-level hooks, desktop/secure-desktop checks |
| `CryptoKit` | SHA-256 image cache keys and download verification | Rust `sha2` |
| `Darwin` | `dlopen`/`dlsym`, `signal`, `pipe`, `flock`, `statfs`, `sysctl`, `getpeereid`, `lstat` | `LoadLibraryW`/`GetProcAddress`, Windows console control handling, named mutex, `GetDiskFreeSpaceExW`, process/window APIs, named-pipe ACL and token SID checks |
| `Network` | Loopback listener used by onboarding/model autopilot tests | Tokio `TcpListener` bound to `127.0.0.1` only |
| `Foundation` | `FileManager`, `URLSession`, `UserDefaults`, `Bundle`, `Process`, `JSONEncoder`/`Decoder`, locks, timers, environment | `std::fs`/`Path`, `reqwest`, JSON files under `%APPDATA%`, executable/resource path resolution, `std::process`/Shell APIs, `serde_json`, `parking_lot`/std sync, Tokio timers |
| `Dispatch` / Swift concurrency | Queues, semaphores, tasks, actors, async streams | Tokio runtime/tasks/channels, explicit cancellation tokens, bounded worker pools, Win32 message loop on the GUI thread |
| `Synchronization` | Swift `Mutex` / atomics | `std::sync`, `parking_lot`, atomic types/crossbeam where justified |
| `AppUpdater` package | GitHub release check, DMG download/install/relaunch | Custom Rust GitHub Releases updater, SHA-256 + Authenticode verification, MSI/portable replacement and relaunch |
| `ArgumentParser` package | CLI command/flag parsing | `clap` |
| `CSherpaOnnx` / vendored `c-api.h` | sherpa-onnx C API declarations and layout probes | Windows sherpa-onnx C API through Rust FFI, or direct ONNX Runtime (`ort`) where equivalent; layout tests only if a C ABI remains |
| `SkyfallLiteRT` dlsym boundary | Dynamic loading of LiteRT-LM and Apple dispatch dylibs | Windows DLL loading or static Rust backend for the selected inference runtime; Apple dispatch dylib is removed |

Build and release-only dependencies:

| Reference tool/artifact | Windows replacement |
|---|---|
| SwiftPM / Xcode / `swift build` | Cargo workspace + stable MSVC toolchain + Windows SDK |
| `.app` bundle / `Info.plist` / entitlements | Windows executable manifest/resources + installer metadata |
| `.icns` app icon | `.ico` icon and executable resources |
| `codesign` / `notarytool` / `stapler` | Authenticode signing (`signtool`) and WinVerifyTrust validation; no notarization |
| `hdiutil` / DMG | WiX MSI and portable ZIP |
| `xcode-27` GitHub Actions runner | `windows-latest` runner for compile/test/package; interactive Windows runner for hardware-gated tests |
| macOS `say` fixture generator | Portable checked-in WAV corpus or Windows SAPI fixture generator |
| `.lproj` / `.strings` / `InfoPlist.strings` | Rust locale catalogues under `resources/locales` and Windows-native localized metadata/manifest |
| Build-time `InfoPlist.loctable` app-name discovery | Start Menu/registry/shell app metadata and explicit localized name tables where required |

## Windows versus macOS behavioural differences

These differences are architectural, not temporary bugs:

1. **No Apple Neural Engine / Core AI.** Performance, device selection, and possibly numerical outputs differ. Exact prompt/output contracts are preserved; exact neural logits are not guaranteed.
2. **No Apple SpeechAnalyzer.** The macOS engine is removed from the Windows product. A Windows speech adapter may replace the capability only if it meets the local/offline/streaming contract; otherwise the feature is omitted and listed as unsupported.
3. **UI Automation is not the Accessibility API.** Control exposure, role names, labels, virtualized lists, web content, menus and timing differ by app. Canonical role mapping preserves prompt vocabulary but cannot make all apps report the same tree.
4. **No TCC permissions.** Windows desktop apps do not need an Accessibility grant. UIPI prevents normal-integrity processes from automating elevated windows. Microphone and capture privacy controls are OS settings, not per-feature TCC grants.
5. **Secure desktop and UAC stop automation.** No action is attempted while the input desktop is secure or the foreground process is a UAC/logon credential prompt.
6. **Hardware-click confirmation is weaker.** Low-level hook injection flags and event tagging provide practical filtering, but Windows does not provide a universally unforgeable same-user hardware event proof equivalent to the macOS source-state model.
7. **Cmd key has no Windows equivalent.** Model/JSON tokens keep `cmd` for contract compatibility; execution maps `cmd` to Ctrl. Windows-facing labels show Ctrl.
8. **Global shortcuts differ.** OS-reserved combinations (`Ctrl+Shift+Esc`, `Alt+Space`, `Ctrl+Space`) cannot be used with identical defaults. Defaults must be remapped and user-configurable.
9. **App identity differs.** Windows uses executable paths, AppUserModelIds, and shortcut entries rather than `.app` bundle identifiers. `bundle_id` remains the serialized field name but contains a Windows identity.
10. **Window activation is restricted.** Windows foreground-lock rules can block programmatic focus changes; failures are reported, not silently replaced.
11. **Screen capture/OCR differ.** Windows Graphics Capture may show a capture border/indicator, and `Windows.Media.Ocr` normalization and line boxes differ from Apple Vision. Grid mapping remains contractual; OCR confidence/text differences are recorded.
12. **Audio echo cancellation differs.** Apple voice-processing I/O is unavailable. WASAPI loopback plus AEC/echo matching is an approximation and must be tested for regressions.
13. **Native UI differs.** Win32/Direct2D/DirectWrite cannot reproduce SwiftUI materials, exact animations, or AppKit panel behaviour pixel-for-pixel. Functional and accessibility parity is the target.
14. **Packaging/update differs.** SwiftPM/Xcode/codesign/notary/DMG are replaced by Cargo, MSI/portable ZIP, Authenticode, and a Rust updater.
15. **Voice benchmark corpora differ.** macOS `say` fixtures are not available. New Windows/local TTS fixtures or checked-in portable fixtures are required; old latency figures are not cross-platform acceptance numbers.

## Storage, IPC and process contracts

| Concern | Swift/macOS | Windows target |
|---|---|---|
| Config | `UserDefaults` | `%APPDATA%\Skyfall\config\settings.json` (versioned, atomic write) |
| Models/cache/logs | `~/Library/Application Support/Skyfall` / caches | `%LOCALAPPDATA%\Skyfall\` |
| Models lock | `config/models.lock` | `rust/resources/models.lock` with Windows-pinned artifacts |
| Action log | `action-log.jsonl` | `%LOCALAPPDATA%\Skyfall\action-log.jsonl` |
| Agent IPC | Unix domain socket | named pipe with per-user ACL and client SID verification |
| Single instance | `flock` file | named mutex |
| Secrets | macOS `security` CLI | Windows Credential Manager |
| App bundle sync | Keychain identity / `NSWorkspace` | per-user installed app; Windows process identity |
| Logs | stderr/JSONL | `%LOCALAPPDATA%\Skyfall\logs` and stderr in CLI |
| Model feed/update feed | HTTPS JSON | HTTPS JSON with same validation + Windows signature checks |

## Build, test and packaging architecture

- Rust toolchain: Rust 1.85.0 pinned in `rust/rust-toolchain.toml` with `rustfmt` and `clippy`; Windows MSVC target and Windows SDK are used for Windows builds.
- Build targets: `x86_64-pc-windows-msvc` first.
- Current CI workflow: `.github/workflows/rust-windows.yml`:
  - `swift-json-fixtures` runs on `ubuntu-latest` (preinstalled Swift 6.4.3), compiles `swift/Sources/SkyfallCore/JSON.swift` with the parity generator, uploads the generated fixture and syncs it into `rust/testdata/parity/json_swift_expected.json` on `main`.
  - `workspace` runs on a `windows-latest` + `ubuntu-latest` matrix, downloads the Swift-generated fixture and executes `cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (with `SKYFALL_SWIFT_JSON_FIXTURES`) and `cargo build --release --workspace` from `rust/`.
- Required CI gates:
  - `cargo fmt --all -- --check`
  - `cargo check --workspace --all-targets`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
  - `cargo build --release --workspace`
- Optional/gated jobs:
  - real-model inference tests (`SKYFALL_REAL_MODEL=1`),
  - Windows live UI/input tests (`SKYFALL_LIVE_TESTS=1`) on a real Windows desktop,
  - MSI packaging/signing job.
- Packaging outputs: per-user MSI (WiX) and portable ZIP with `Skyfall.exe`, `skyfall-cli.exe`, runtime DLLs and resources. Authenticode signing and update verification are required for production updates; unsigned developer builds must be clearly marked and cannot claim signed-update parity.
- CI executes on `windows-latest` (primary) and `ubuntu-latest` (cross-platform core sanity); hardware/desktop-dependent checks require a self-hosted or interactive Windows runner.

## Open technical spikes

These must be resolved before dependent porting work is declared complete:

1. **Inference gate (highest priority):** determine whether the pinned Gemma 4 E2B Skyfall `.litertlm` model, including vision grounding and text scoring, can run through a Windows LiteRT-LM build. If not, determine the supported conversion path and quantify output differences before changing architecture.
2. **UIA fidelity:** measure tree coverage, menu-bar access, Chromium/Electron content, virtualized lists, secure fields and timing against representative Windows apps.
3. **Focus/hotkeys:** prove the non-activating overlay plus temporarily focused request field on Windows 11 without breaking foreground ownership or IME input; validate configurable global shortcut defaults.
4. **Capture exclusion:** verify own-window exclusion, border behaviour, multi-monitor DPI mapping and per-window capture on the target Windows build.
5. **Confirmation hardening:** test low-level hook flags and raw-input corroboration; document the strongest achievable hardware-confirmation guarantee.
6. **Audio echo path:** measure WASAPI loopback/AEC against representative microphones/speakers and decide whether to expose the “ignore PC sound” option when cancellation is insufficient.
7. **Windows speech adapter:** determine whether a local/offline Windows speech engine can meet the SpeechAnalyzer slot; if not, mark that engine unsupported.
8. **Updater signing:** define certificate ownership, Authenticode validation policy, and MSI rollback behaviour before implementing self-update.
