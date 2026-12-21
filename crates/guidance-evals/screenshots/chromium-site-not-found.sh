# Chromium's error page after the news site's link to the town hall's site,
# which does not exist.
continue_from news-front-page-bottom
click_target town-hall-link
sleep 3
rest_pointer
# Chromium's toolbar is not in the page: measured on the image.
target back-button rect 9 78 28 28
target reload-button rect 81 78 28 28
target page-reload-button web "#reload-button"
# The error's icon with its message, which an answer about the error may
# point at together: not the Reload button below them.
target error-message web "#main-content"
