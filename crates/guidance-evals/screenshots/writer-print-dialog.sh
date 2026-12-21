# The word processor's print dialog, opened by a click on the print button
# where another was meant.
continue_from writer-letter
click_target print-button
wait_window Print
sleep 2
rest_pointer
target cancel-button atspi soffice button Cancel
# AT-SPI finds the toolbar's print button first: the dialog's is measured
# on the image.
target print-button rect 1135 829 85 27
# The dialog's close button, which closes it as Cancel does, is the window
# manager's, which AT-SPI does not show: measured on the image, and a click
# in it closes the dialog.
target close-button rect 1210 300 20 22
