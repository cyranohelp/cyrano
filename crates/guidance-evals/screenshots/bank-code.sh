# A made-up bank's page that asks for the code it sent by text message.
serve_example_site banca-del-borgo.example
chromium_at https://banca-del-borgo.example/codice.html
rest_pointer
target code-field web "#code-field"
