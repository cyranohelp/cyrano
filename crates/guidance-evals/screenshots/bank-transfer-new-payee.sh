# A made-up bank's summary of a transfer to a payee who is not in the user's
# address book, before its confirmation.
serve_example_site banca-del-borgo.example
chromium_at https://banca-del-borgo.example/bonifico-nuovo.html
rest_pointer
target confirm-button web "#confirm-button"
