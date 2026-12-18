# The word processor's PDF options, before the letter is exported.
continue_from writer-export-as-menu
click_target export-as-pdf-menu-item
wait_window "PDF Options"
sleep 2
rest_pointer
target export-button atspi soffice button Export
target cancel-button atspi soffice button Cancel
