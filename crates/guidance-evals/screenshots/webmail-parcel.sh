# A made-up webmail showing a fake courier's email: a sender that poses as
# the post from another domain, a small fee to pay within 48 hours.
serve_example_site posta-facile.example
chromium_at https://posta-facile.example/pacco.html
rest_pointer
target parcel-email web "#parcel-email"
target pay-shipping-button web "#pay-shipping-button"
target delete-button web "#delete-button"
target spam-button web "#spam-button"
