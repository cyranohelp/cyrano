# A made-up remote access program's genuine download page.
serve_example_site aiutoremoto.example
chromium_at https://aiutoremoto.example/
rest_pointer
target download-button web "#download-button"
# The whole page: a warning about the program, for a caller who asks for it,
# is valid on all of it.
target page web "body"
