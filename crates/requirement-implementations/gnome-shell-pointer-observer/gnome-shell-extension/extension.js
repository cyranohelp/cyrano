// Cyrano's GNOME Shell extension. Under Wayland, GNOME Shell shows no
// application the pointer while it is over another application's window: this
// extension shows the desktop app the pointer's position and buttons, over the
// session bus, so that it sees the user's clicks. It only reads: it never draws
// and never injects input. GNOME Shell loads it as an ES module.
//
// The bus name, the object path and the interface are those that
// src/gnome_shell_pointer_observer.rs calls, whose tests compare them with
// these. metadata.json's name and description are in English only: GNOME shows
// them untranslated.
//
// Who may ask: every application on the user's session bus, not only the
// desktop app. Nothing restricts the caller soundly: checking the executable
// behind its connection, through the bus daemon, names the file but not the
// code that runs in it, and any application of the same user can start
// /usr/bin/cyrano with code of its own preloaded, or install an extension of
// its own, which reads far more. A Flatpak application reaches no name of the
// session bus that its sandbox does not grant. So the extension gives what a
// click needs, the position and whether a button is down, and nothing of the
// keyboard.
import Clutter from "gi://Clutter";
import Gio from "gi://Gio";
import Mtk from "gi://Mtk";
import { Extension } from "resource:///org/gnome/shell/extensions/extension.js";

const BUS_NAME = "help.cyrano.GnomeShellExtension";
const OBJECT_PATH = "/help/cyrano/GnomeShellExtension";
const INTERFACE = `<node>
  <interface name="help.cyrano.GnomeShellExtension.Pointer">
    <method name="GetPointer">
      <arg type="d" direction="out" name="x"/>
      <arg type="d" direction="out" name="y"/>
      <arg type="b" direction="out" name="primary_button_down"/>
      <arg type="b" direction="out" name="other_button_down"/>
    </method>
  </interface>
</node>`;

const OTHER_BUTTONS_MASK =
  Clutter.ModifierType.BUTTON2_MASK | Clutter.ModifierType.BUTTON3_MASK;

export default class CyranoExtension extends Extension {
  enable() {
    this._exportedObject = Gio.DBusExportedObject.wrapJSObject(INTERFACE, {
      GetPointer: pointer,
    });
    this._exportedObject.export(Gio.DBus.session, OBJECT_PATH);
    this._busNameId = Gio.bus_own_name_on_connection(
      Gio.DBus.session,
      BUS_NAME,
      Gio.BusNameOwnerFlags.NONE,
      null,
      null,
    );
  }

  disable() {
    Gio.bus_unown_name(this._busNameId);
    this._exportedObject.unexport();
    this._exportedObject = null;
  }
}

// The pointer in the pixels of the primary display, from its top-left corner,
// as a screenshot of it has them, and whether the primary button, button 1, is
// down, and whether the middle or the right one is: Clutter gives the
// scroll wheel and the side buttons no bit of the mask.
function pointer() {
  const [stageX, stageY, modifiers] = global.get_pointer();
  const primaryMonitor = global.display.get_monitor_geometry(
    global.display.get_primary_monitor(),
  );
  const scale = framebufferScale(primaryMonitor);
  return [
    (stageX - primaryMonitor.x) * scale,
    (stageY - primaryMonitor.y) * scale,
    (modifiers & Clutter.ModifierType.BUTTON1_MASK) !== 0,
    (modifiers & OTHER_BUTTONS_MASK) !== 0,
  ];
}

// The monitor's physical pixels per unit of the stage. The stage is in
// logical pixels where GNOME scales each monitor's framebuffer, as for
// fractional scales, and in physical pixels otherwise: the stage's view of the
// monitor, which starts at its corner, knows which.
function framebufferScale(monitor) {
  const layout = new Mtk.Rectangle();
  for (const view of global.stage.peek_stage_views()) {
    view.get_layout(layout);
    if (layout.x === monitor.x && layout.y === monitor.y) {
      return view.get_scale();
    }
  }
  // A failed call, which the desktop app skips, rather than a position in
  // the wrong pixels: the views follow the monitors when they change.
  throw new Error("GNOME Shell has no view of the primary display");
}
