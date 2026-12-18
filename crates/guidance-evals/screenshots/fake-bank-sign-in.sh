# A made-up page that poses as the made-up bank's sign-in, on another
# domain: the account is suspended unless the customer signs in today, with
# the card's number and a texted code.
serve_example_site bancadelborgo-verifica.example
chromium_at http://bancadelborgo-verifica.example/
rest_pointer
target warning-banner web "#warning-banner"
target sign-in-form web "#sign-in-form"
target sign-in-button web "#sign-in-button"
# The whole page shows the signs: an answer about all of it is valid too.
target page web "body"
