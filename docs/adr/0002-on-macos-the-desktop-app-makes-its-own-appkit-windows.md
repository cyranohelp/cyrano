# 2. On macOS the desktop app makes its own AppKit windows

Decided: 2026-12-03

On macOS the desktop app makes its overlay and panel as its own AppKit windows.
Both are non-activating panels, so a click on them never takes focus from the
application the user works in. A focus change makes that application close open
menus and dropdowns, and makes the user's next click there only activate it.
egui still draws everything.

Rejected: eframe's windows, through winit. Winit cannot make a non-activating
panel, and giving activation back after each click still made the page lose
focus for a moment. Patching winit meant maintaining a fork of a windowing
library.

Revisit if winit gains non-activating panels, or if Linux also needs windows of
its own.

## Details for agents

- No code may activate the desktop app or make its windows key. Both windows are
  `NSPanel`s with the `NonactivatingPanel` style mask, become key only if
  needed, and do not hide when the desktop app is inactive: a plain window would
  activate the desktop app when the overlay takes a click. The panel's view
  accepts the first mouse click and tracks the mouse with an `ActiveAlways`
  tracking area, so that it can be pressed and hovered while the desktop app
  stays inactive.
- The overlay ignores mouse events, except while it catches clicks during a
  look, once its screenshot is taken. Both windows sit just above the pop-up
  menu level, the panel one level above the overlay, so that an open menu, whose
  item a step may point at, never covers them. They are on every Space and
  beside full-screen applications. The desktop app runs with the accessory
  activation policy: no Dock icon.
- `crates/ui/src/appkit/` is the macOS host: the windows, the view that turns
  AppKit's mouse events into egui's, the wgpu surfaces (Metal, post-multiplied
  alpha for transparency), and frame scheduling: a frame of an animation comes
  with a refresh of the display, through a display link, and any other from the
  main dispatch queue. AppKit's own run loop drives it.
- `DesktopAppScene` holds everything the windows paint and every command they
  send, with no windowing code. The hosts of macOS, Linux and Windows are thin
  around it. Put new behaviour in the scene, never in one host.
- On Linux the windows stay eframe's, through XWayland under Wayland too: see
  ADR 5. On Windows they stay eframe's too, which `crates/ui/src/win32_host/`
  adapts through their handles: a window procedure ahead of winit's keeps them
  from taking focus (`WS_EX_NOACTIVATE`, `MA_NOACTIVATE`), without a fork of
  winit.
- Known costs: the host forwards only what the desktop app uses. That is mouse
  movement, clicks of any button and the cursor icon. It does not forward the
  keyboard, scrolling, text input or AccessKit. A control that needs one of
  these must add it to the host.
- Also rejected: rewriting the macOS user interface in Swift, which would give
  two implementations of the panel and the overlay.
