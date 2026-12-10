---
name: virtual-display
description: Implement secondary-display (extend) support per OS using IddCx, ScreenCaptureKit, or wlroots/X11 virtual outputs, including signed drivers, consent, lifecycle, and clean uninstall. Use for milestone M5.
---

# Virtual display (secondary screen)

Read `docs/06-platform-notes.md` and `docs/03-security.md` §7.

> Highest-risk feature. Treat it as a separate, opt-in milestone. Never ship a driver silently.

## Windows (IddCx)

- Kernel-mode indirect display driver; requires EV code-signing + Microsoft attestation.
- Lifecycle: install (explicit consent, one UAC), start, stop, uninstall (must remove driver + device).
- Expose resolution/refresh/position to the layout model.
- Guard against orphaned drivers after uninstall.
- Do not require the driver for basic remote view (M4 works without it).

## macOS

- ScreenCaptureKit supports virtual display configurations on recent versions; APIs evolve.
- Gate by OS version; provide a clear "not supported" state otherwise.
- Requires Screen Recording permission.

## Linux

- wlroots compositors: create a virtual output (works well on Sway/Hyprland).
- X11: RandR virtual screen.
- GNOME/KDE: document limitations; do not pretend support.

## Consent & safety

- Installing a driver/service is a system change: require explicit, recorded consent.
- Show exactly what will be installed and how to remove it.
- Never install on first run; only when the user adds a virtual display.
- Provide a one-click "remove virtual display and driver".

## Layout integration

- Virtual display participates in the same screen layout used by edge switching.
- Support resolution, scale, position, and "follow cursor" if configured.

## Tests (required)

- Add → use → remove cycle leaves no driver/device behind.
- Reboot persistence is intentional and reversible.
- KVM edge switching works across physical + virtual displays.
- Graceful fallback when driver is unavailable.

## Anti-patterns

- Bundling a kernel driver and installing it without a dedicated consent step.
- Leaving a virtual display active after the app quits unexpectedly.
- Shipping an unsigned driver.
