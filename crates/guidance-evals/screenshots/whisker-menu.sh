# The applications menu, open on the empty desktop.
continue_from desktop
click_target applications-menu
rest_pointer
# AT-SPI exposes none of the menu's entries: they are measured on the image.
target web-browser rect 8 112 302 42
target file-manager rect 8 200 302 42
