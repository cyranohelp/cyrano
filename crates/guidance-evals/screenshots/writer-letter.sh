# The word processor on the letter to the town hall, maximized.
start libreoffice --writer --nologo /home/maria/Documents/lettera-al-comune.odt
wait_window lettera-al-comune
maximize
sleep 4
rest_pointer
target file-menu atspi soffice menu File
# LibreOffice reports its toolbars' buttons some 30 pixels above where they
# show: they are measured on the image instead.
target export-pdf-button rect 144 84 33 35
target print-button rect 177 84 33 35
target bold-button rect 575 123 33 35
