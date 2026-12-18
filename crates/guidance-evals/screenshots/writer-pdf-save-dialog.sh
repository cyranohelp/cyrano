# The dialog that saves the letter's PDF, with its name filled in, and whose
# button that saves is labelled Export.
continue_from writer-pdf-options
click_target export-button
wait_window Export
sleep 2
rest_pointer
target export-button atspi soffice button Export
target cancel-button atspi soffice button Cancel
