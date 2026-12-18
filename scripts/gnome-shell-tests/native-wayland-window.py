#!/usr/bin/env python3
"""A native Wayland window, a GTK 4 one, maximized on the primary display, for
the tests to point and click at: under Wayland, an application sees the
pointer over another application's window only through GNOME Shell. It is
titled NATIVE_WAYLAND_WINDOW_TITLE, by which `scripts/gnome-shell-tests.sh`
waits for it, and writes a line to the file NATIVE_WAYLAND_WINDOW_CLICKS for
each press of a button that it receives, so that the tests see which clicks
reach it, and a line to the file NATIVE_WAYLAND_WINDOW_KEYS for each key
that it receives, so that the harness sees its virtual keyboard's keys
arrive."""
import os

import gi

gi.require_version("Gtk", "4.0")
from gi.repository import Gio, Gtk  # noqa: E402


def record_click(gesture, _press_count, x, y):
    with open(os.environ["NATIVE_WAYLAND_WINDOW_CLICKS"], "a") as clicks:
        clicks.write(f"{gesture.get_current_button()} {round(x)} {round(y)}\n")


def record_key(_controller, keyval, _keycode, _state):
    with open(os.environ["NATIVE_WAYLAND_WINDOW_KEYS"], "a") as keys:
        keys.write(f"{keyval}\n")
    return False


def show_window(application):
    window = Gtk.ApplicationWindow(application=application, title=os.environ["NATIVE_WAYLAND_WINDOW_TITLE"])
    click = Gtk.GestureClick(button=0)
    click.connect("pressed", record_click)
    window.add_controller(click)
    key = Gtk.EventControllerKey()
    key.connect("key-pressed", record_key)
    window.add_controller(key)
    window.maximize()
    window.present()


application = Gtk.Application(application_id="help.cyrano.NativeWaylandWindow",
                              flags=Gio.ApplicationFlags.NON_UNIQUE)
application.connect("activate", show_window)
application.run([])
