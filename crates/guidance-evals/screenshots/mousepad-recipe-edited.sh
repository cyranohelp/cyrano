# The text editor on the recipe of tiramisù, with a step added at its end
# and not saved yet: its title starts with *.
continue_from mousepad-recipe
xdotool key ctrl+End
xdotool type --delay 50 "8. Servire ben freddo."
sleep 0.5
rest_pointer
target file-menu atspi mousepad menu File
