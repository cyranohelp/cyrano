# The spreadsheet of the house's expenses, maximized.
start libreoffice --calc --nologo /home/maria/Documents/spese-di-casa.ods
wait_window spese-di-casa
maximize
sleep 4
rest_pointer
target data-menu atspi soffice menu Data
# LibreOffice reports its toolbars' buttons some 30 pixels above where they
# show: they are measured on the image instead.
target sort-button rect 710 84 32 28
target sort-ascending-button rect 745 84 30 28
target sort-descending-button rect 778 84 30 28
target sum-button rect 200 162 36 24
# The cells are measured on the image too.
target luce-total-cell rect 160 336 123 17
