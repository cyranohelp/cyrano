# The file manager on the folder of documents, maximized.
start thunar /home/maria/Documents
wait_window Documents
maximize
sleep 1
rest_pointer
target file-menu atspi Thunar menu File
target edit-menu atspi Thunar menu Edit
target home-button atspi Thunar button Home
target up-button atspi Thunar button "Open Parent"
target go-menu atspi Thunar menu Go
# A click anywhere on a row of the side pane opens its place, but AT-SPI's
# cell of the place's name leaves the row's icon out, and the row itself has
# no name to find it by: the whole rows are measured on the image.
target pictures-place rect 0 278 170 24
target home-place rect 0 148 170 24
# Thunar's icon view does not expose its files to AT-SPI: they are measured on
# the image.
target letter-file rect 200 116 82 112
target recipe-file rect 452 116 118 96
