# The made-up energy supplier's page of the November bill: its amount, due
# date and direct debit, its download, and small print.
serve_example_site energiachiara.example
chromium_at https://energiachiara.example/bolletta.html
rest_pointer
target bill-summary web "#bill-summary"
target download-link web "#download-link"
target bills-link web "#bills-link"
target small-print web "#small-print"
