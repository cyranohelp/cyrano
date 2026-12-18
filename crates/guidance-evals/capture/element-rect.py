#!/usr/bin/env python3
"""Prints, as JSON, the rectangle on the screen of one element:

    element-rect.py web <css selector>
        the first element that matches, in the page that Chromium shows, read
        through its DevTools protocol on port 9222;
    element-rect.py atspi <application> <role> <accessible name>
        the first showing element of that role and name, in the accessibility
        tree of the application whose accessible name is given.

    element-rect.py atspi-tree <application>
        lists the showing elements of the application, with their roles,
        names and rectangles, to write the scripts of new screens.

The rectangle is in the screen's pixels, which are the screenshot's.
"""

import json
import sys
import urllib.request


def web_rect(selector):
    import websocket

    with urllib.request.urlopen("http://127.0.0.1:9222/json") as answer:
        pages = [target for target in json.load(answer) if target["type"] == "page"]
    connection = websocket.create_connection(pages[0]["webSocketDebuggerUrl"], suppress_origin=True)
    # The page's top left corner on the screen: Chromium draws its own
    # title bar, so what the window has above the page is its tab strip and
    # toolbar.
    expression = """(() => {
        const element = document.querySelector(%s);
        if (!element) return null;
        const rect = element.getBoundingClientRect();
        const left = window.screenX + (window.outerWidth - window.innerWidth);
        const top = window.screenY + (window.outerHeight - window.innerHeight);
        return {x: left + rect.left, y: top + rect.top, width: rect.width, height: rect.height};
    })()""" % json.dumps(selector)
    connection.send(json.dumps({
        "id": 1,
        "method": "Runtime.evaluate",
        "params": {"expression": expression, "returnByValue": True},
    }))
    while True:
        message = json.loads(connection.recv())
        if message.get("id") == 1:
            break
    rect = message["result"]["result"].get("value")
    if rect is None:
        sys.exit(f"no element matches {selector}")
    return rect


def atspi_rect(application_name, role_name, accessible_name):
    import pyatspi

    desktop = pyatspi.Registry.getDesktop(0)
    applications = [application for application in desktop if application and application.name == application_name]
    if not applications:
        sys.exit(f"no application {application_name}; there are {[application.name for application in desktop if application]}")

    # GTK's tree views also expose cells of no width, which nothing shows.
    def matches(accessible):
        if not (
            accessible.getRoleName() == role_name
            and accessible.name == accessible_name
            and accessible.getState().contains(pyatspi.STATE_SHOWING)
        ):
            return False
        extents = accessible.queryComponent().getExtents(pyatspi.DESKTOP_COORDS)
        return extents.width > 0 and extents.height > 0

    for application in applications:
        found = pyatspi.findDescendant(application, matches, breadth_first=True)
        if found:
            extents = found.queryComponent().getExtents(pyatspi.DESKTOP_COORDS)
            return {"x": extents.x, "y": extents.y, "width": extents.width, "height": extents.height}
    sys.exit(f"no showing {role_name} named {accessible_name} in {application_name}")


def atspi_tree(application_name):
    import pyatspi

    def walk(accessible, depth):
        if accessible is None or not accessible.getState().contains(pyatspi.STATE_SHOWING):
            return
        extents = accessible.queryComponent().getExtents(pyatspi.DESKTOP_COORDS)
        print(f"{'  ' * depth}{accessible.getRoleName()} {accessible.name!r} "
              f"{extents.x},{extents.y} {extents.width}x{extents.height}")
        for child in accessible:
            walk(child, depth + 1)

    desktop = pyatspi.Registry.getDesktop(0)
    for application in desktop:
        if application and application.name == application_name:
            for window in application:
                walk(window, 0)


if __name__ == "__main__":
    if sys.argv[1] == "atspi-tree":
        atspi_tree(sys.argv[2])
        sys.exit()
    source, *arguments = sys.argv[1:]
    rect = web_rect(*arguments) if source == "web" else atspi_rect(*arguments)
    print(json.dumps({key: round(value) for key, value in rect.items()}))
