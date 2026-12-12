# Window Management and UI Automation

**Status: proposed design only; implementation NOT AUTHORIZED.**
**Execution mode: documentation only.** No Rust application source, crate, dependency, or Windows API implementation is introduced by this document.

## Purpose

Design window management and UI Automation for Mitra System on Windows. Cover active window discovery, window switching, window positioning, minimize/maximize, application focus, UI element inspection, accessibility integration, and UI Automation API. Distinguish OS-native APIs from simulated user input. Document risks involving wrong-window interaction, focus changes, elevated applications, secure desktop, password fields, and sensitive dialogs.

Do not claim unrestricted control of all windows.

## Window operations

| Operation | Permission | Approval | Risk |
|-----------|-----------|----------|------|
| Enumerate windows | ui:read | Auto | Low |
| Get foreground window | ui:read | Auto | Low |
| Get window text/title | ui:read | Auto | Low (may expose sensitive titles) |
| Switch window focus | ui:write | Interactive | Medium |
| Move/resize window | ui:write | Interactive | Medium |
| Minimize/maximize | ui:write | Interactive | Low |
| UI element inspection | ui:read | Interactive | Medium |
| Simulate keyboard input | ui:automation | Interactive + confirmation | High |
| Simulate mouse input | ui:automation | Interactive + confirmation | High |

## Active window discovery

1. Query foreground window via GetForegroundWindow (Win32).
2. Map window to owning process via GetWindowThreadProcessId.
3. Return window metadata: handle, title, class, process, position, size, state.
4. Respect UIPI (User Interface Privilege Isolation): cannot inspect windows at higher integrity levels.
5. Secure desktop (UAC prompts, login screen) not accessible; report limitation.

## Window switching

1. Switch focus via AllowSetForegroundWindow or SetForegroundWindow.
2. Requires interactive approval for cross-application focus changes.
3. Cannot switch to elevated applications without user consent.
4. Focus changes published as system events.
5. Wrong-window interaction risk: verify window identity before switching.

## Window positioning

1. Move/resize via MoveWindow or SetWindowPos.
2. Respect multi-monitor configurations; do not position windows off-screen.
3. DPI-aware positioning; account for display scaling.
4. Requires interactive approval; user can reject or modify scope.

## Application focus

1. Focus changes tracked via WinEventHook (EVENT_SYSTEM_FOREGROUND).
2. Focus change events published to System Event Router.
3. No automatic focus stealing; user-initiated only.
4. Elevated applications may block focus changes (by design).

## UI element inspection

1. Use UI Automation API (UIAutomationCore.dll) via COM bindings.
2. Inspect element properties: name, role, state, value, bounding box.
3. Requires interactive approval; element inspection may expose sensitive UI content.
4. Password fields and secure edit controls return limited information.
5. Accessibility integration respects user accessibility settings.

## UI Automation API

1. UI Automation via COM interface (IUIAutomation).
2. Requires COM initialization; `unsafe` contracts documented per RUST_FFI_INTEGRATION.md.
3. Element navigation: children, parents, siblings, ancestors.
4. Pattern invocation: Value, Invoke, Selection, RangeValue patterns.
5. Event subscriptions: focus change, property change, structure change.
6. All UI Automation usage is read-only unless explicitly approved for automation.

## Keyboard and mouse action boundaries

1. Simulated input via SendInput API.
2. Requires explicit interactive approval with confirmation.
3. Cannot simulate input on secure desktop (UAC, login, SAS).
4. Cannot simulate input on password fields.
5. Mouse/keyboard simulation logged with full audit trail.
6. User can cancel simulated input at any time.

## Risks

| Risk | Mitigation |
|------|-----------|
| Wrong-window interaction | Verify window identity before any action |
| Focus changes | User-initiated only; no automatic focus stealing |
| Elevated applications | UIPI blocks; no bypass attempted |
| Secure desktop | Not accessible; limitation reported |
| Password fields | Limited information; no simulation |
| Sensitive dialogs | Read-only inspection; no automation |

## Cross-references

- [WINDOWS_ARCHITECTURE.md](WINDOWS_ARCHITECTURE.md) — unified subsystem.
- [WINDOWS_API_STRATEGY.md](WINDOWS_API_STRATEGY.md) — Windows API evaluation.
- [RUST_FFI_INTEGRATION.md](RUST_FFI_INTEGRATION.md) — FFI and COM boundaries.
- [WINDOWS_PERMISSIONS.md](WINDOWS_PERMISSIONS.md) — Windows permissions.
- [SYSTEM_ACTION_POLICIES.md](SYSTEM_ACTION_POLICIES.md) — action risk levels.
- [PRIVACY_AND_DATA_PROTECTION.md](PRIVACY_AND_DATA_PROTECTION.md) — window metadata privacy.
- [AGENTS.md](../../../../AGENTS.md) — cancellation invariants.

## Documentation-only boundary

No window manager, UI Automation binding, or input simulation exists. All interfaces are illustrative sketches inside Markdown only. All claims UNVERIFIED.