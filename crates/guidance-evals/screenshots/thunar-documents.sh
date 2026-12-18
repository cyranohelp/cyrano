# The file manager on the folder of documents, maximized.
start thunar /home/maria/Documents
wait_window Documents
maximize
sleep 1
rest_pointer
target file-menu atspi Thunar menu File
target edit-menu atspi Thunar menu Edit
target pictures-place atspi Thunar "table cell" Pictures
target home-button atspi Thunar button Home
target home-place atspi Thunar "table cell" maria
# Thunar's icon view does not expose its files to AT-SPI: they are measured on
# the image.
target letter-file rect 200 116 82 112
target recipe-file rect 452 116 118 96
