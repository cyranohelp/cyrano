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
