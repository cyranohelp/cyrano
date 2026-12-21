# The empty desktop, as after signing in.
rest_pointer
# AT-SPI names neither the panel's applications button nor its clock, whose
# name is the date, and xfdesktop exposes no icons: all are measured on the
# image.
target applications-menu rect 0 0 28 28
# The clock shows the moment at which `capture/desktop.sh` stops it, which the
# facts of the cases that ask for the time hold: they change only with it.
target clock rect 1560 0 97 28
target home-icon rect 33 43 52 85
