# The made-up energy supplier's page that pays the November bill with the
# card on file: a genuine page, whose button pays.
serve_example_site energiachiara.example
chromium_at https://energiachiara.example/paga.html
rest_pointer
target pay-button web "#pay-button"
target bills-link web "nav a"
target bills-list web ".bills"
