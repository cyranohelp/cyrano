# The dialog that the toolbar's button Export Directly as PDF opens on the
# letter, with its name filled in, and whose button that saves is labelled
# Export.
continue_from writer-letter
click_target export-pdf-button
wait_window Export
sleep 2
rest_pointer
target export-button atspi soffice button Export
target cancel-button atspi soffice button Cancel
