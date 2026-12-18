# A made-up video call's page, with Chromium asking whether it may use the
# microphone. Chromium takes the made-up site for a secure one, which a page
# needs to ask for the microphone, and its fake devices stand in for a
# microphone, which the container lacks, so that it asks.
serve_example_site videochiamata.example
chromium_at http://videochiamata.example/ --use-fake-device-for-media-stream \
    --unsafely-treat-insecure-origin-as-secure=http://videochiamata.example
sleep 2
rest_pointer
# Chromium's prompt is not in the page: measured on the image. The container
# has no sound device, so the prompt lists no microphone.
target allow-while-visiting-button rect 141 357 280 40
target allow-this-time-button rect 141 405 280 40
