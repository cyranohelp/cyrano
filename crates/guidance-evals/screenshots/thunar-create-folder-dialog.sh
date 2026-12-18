# The file manager's dialog for a new folder, with its default name selected.
continue_from thunar-file-menu
click_target create-folder
wait_window "New Folder"
sleep 1
rest_pointer
# AT-SPI finds the location bar's field first: the dialog's is measured on
# the image.
target name-field rect 759 575 246 29
target create-button atspi Thunar button Create
target cancel-button atspi Thunar button Cancel
