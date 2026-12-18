# The made-up news site's front page, cluttered with adverts, after the
# cookie banner was refused. Its pharmacies on duty are below the fold.
continue_from news-cookie-banner
click_target reject-all-button
rest_pointer
target christmas-market-article web "#christmas-market-article"
# Chromium's own scroll bar is not in the page: measured on the image.
target page-scroll-bar rect 1713 115 15 1002
