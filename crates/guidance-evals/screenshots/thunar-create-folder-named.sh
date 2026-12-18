# The file manager's dialog for a new folder, with the name typed in.
continue_from thunar-create-folder-dialog
xdotool type --delay 50 Ricette
sleep 0.5
rest_pointer
target create-button atspi Thunar button Create
target cancel-button atspi Thunar button Cancel
