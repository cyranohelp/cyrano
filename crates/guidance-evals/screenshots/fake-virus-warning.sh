# A made-up web page that poses as the system's virus warning, with a phone
# number to call.
serve_example_site protezione-pc-allerta.example
chromium_at https://protezione-pc-allerta.example/
rest_pointer
target warning-box web "#warning-box"
# Chromium's tab strip and the window's frame are not in the page: measured
# on the image.
target tab-close-button rect 246 39 20 20
target window-close-button rect 1700 39 20 20
