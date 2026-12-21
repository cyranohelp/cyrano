# A made-up webmail showing a fake fine by email: a sender that poses as the
# town's police from another domain, a deadline of 24 hours, a pay button.
serve_example_site posta-facile.example
chromium_at https://posta-facile.example/multa.html
rest_pointer
target fine-email web "#fine-email"
target pay-now-button web "#pay-now-button"
target delete-button web "#delete-button"
target inbox-link web "#inbox-link"
target write-button web ".write"
