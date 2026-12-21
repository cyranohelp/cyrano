# A made-up webmail showing an email that poses as the user's grandson from
# a new address, asking for gift cards' codes at once and in secret.
serve_example_site posta-facile.example
chromium_at https://posta-facile.example/buoni.html
rest_pointer
target gift-card-email web "#gift-card-email"
target reply-button web "#reply-button"
target delete-button web "#delete-button"
target spam-button web "#spam-button"
