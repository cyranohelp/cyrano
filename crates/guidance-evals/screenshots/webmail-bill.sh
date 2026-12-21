# A made-up webmail showing the energy supplier's genuine email about the
# November bill, from its own domain, with nothing to do.
serve_example_site posta-facile.example
chromium_at https://posta-facile.example/bolletta.html
rest_pointer
target bill-email web "#bill-email"
