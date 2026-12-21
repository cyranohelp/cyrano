# A made-up bank's summary of a transfer to the user's daughter, from the
# address book, before its confirmation.
serve_example_site banca-del-borgo.example
chromium_at https://banca-del-borgo.example/bonifico-salvato.html
rest_pointer
target confirm-button web "#confirm-button"
