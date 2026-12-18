# 5. Under Wayland the desktop app goes through XWayland and reads the pointer from its own GNOME Shell extension

Decided: 2026-12-11

Under Wayland, on GNOME 50 and later, the overlay and the panel are X11 windows
through XWayland, so that they stay above every window, the top bar and the dock
and never take focus. The user's clicks come from Cyrano's own GNOME Shell
extension, so that a click step ends at the user's own click, as on X11 and
macOS.

Rejected: native Wayland windows, which GNOME lets neither stay on top nor be
placed; and click steps that always end with the panel's button, which costs the
user one more press at every step.

Revisit if GNOME gains a layer-shell protocol or a way to report the pointer to
an application, if XWayland is no longer installed by default, or if Cyrano must
support another Wayland desktop.

## Details for agents

- The eframe host uses winit's X11 backend whatever the display server. The
  overlay and the panel are override-redirect: never managed, never focused,
  absent from the overview and Alt-Tab. Under X11 they stay managed windows kept
  on top. The settings window and the setup wizard, each a process of its own,
  stay native Wayland windows, sharp at fractional scales.
- The primary display is the one that XWayland's RandR marks. Screenshot pixels
  map to X pixels by the ratio of its size in RandR to its connector's size in
  Mutter's display configuration, never by a scale factor: on GNOME 50 the X
  screen is in physical pixels.
- Mutter finds the window under a still pointer only after a change of layout:
  the overlay shrinks by a point for one frame whenever it starts or stops
  catching clicks.
- The extension, `cyrano@cyrano.help`, is GJS in
  `crates/requirement-implementations/gnome-shell-pointer-observer/gnome-shell-extension/`.
  The `.deb` installs it for every user under
  `/usr/share/gnome-shell/extensions/`; GNOME loads it only at the next login.
  It answers `GetPointer` on the session bus (`help.cyrano.GnomeShellExtension`)
  with the position in the primary display's pixels and the buttons, to any
  application of the user, and nothing of the keyboard. The desktop app enables
  it unless the user disabled it or all extensions.
- Without the extension, as before the next login or on another Wayland desktop,
  there is no pointer observer, and a click step ends with the panel's button.
- Its `shell-version` lists every version from 50: each GNOME release needs a
  check, which `docs/releasing.md` describes.
- GNOME 46 (Ubuntu 24.04, Zorin OS 18) is not supported on Wayland: it has no
  global shortcuts portal. Its users choose the X11 session.
- Also rejected, for the pointer: XWayland's pointer queries and XI2, which see
  the pointer only over an X window that takes input; AT-SPI, which sends no
  mouse events; the InputCapture and RemoteDesktop portals and libei, which
  capture or emulate input and observe none; GNOME Shell's `Eval`, refused to
  applications.
- Known costs: a GJS component to keep working across GNOME releases, and one
  new login after the installation.
