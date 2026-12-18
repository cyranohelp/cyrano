// An extension of the tests that takes three seconds to load, as the
// extensions that GNOME Shell loads before Cyrano's at the login may, on a slow
// disk or when there are many. GNOME Shell loads the enabled extensions one
// after another, those of more session modes first: Cyrano's waits, with no
// state, until this module has finished its import. Its metadata.json has no
// shell-version: scripts/gnome-shell-tests.sh gives it that of Cyrano's.
import GLib from "gi://GLib";
import { Extension } from "resource:///org/gnome/shell/extensions/extension.js";

await new Promise((resolve) => {
  GLib.timeout_add(GLib.PRIORITY_DEFAULT, 3000, () => {
    resolve();
    return GLib.SOURCE_REMOVE;
  });
});

export default class SlowExtension extends Extension {
  enable() {}

  disable() {}
}
