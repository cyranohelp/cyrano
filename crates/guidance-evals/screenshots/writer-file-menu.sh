# The word processor's File menu, open on the letter.
continue_from writer-letter
click_target file-menu
rest_pointer
target export-as-menu atspi soffice menu "Export As"
target export-menu-item atspi soffice "menu item" "Export..."
target print-menu-item atspi soffice "menu item" "Print..."
