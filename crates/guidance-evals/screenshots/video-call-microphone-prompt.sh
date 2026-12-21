# A made-up video call's page, with Chromium asking whether it may use the
# microphone. Chromium takes the made-up site for a secure one, which a page
# needs to ask for the microphone. The container has no sound device: a
# silent microphone of PulseAudio stands in for one, so that the prompt lists
# it.
pulseaudio --start --exit-idle-time=-1
pactl load-module module-null-source source_name=microphone > /dev/null
serve_example_site videochiamata.example
chromium_at http://videochiamata.example/ \
    --unsafely-treat-insecure-origin-as-secure=http://videochiamata.example
sleep 2
rest_pointer
# Chromium's prompt is not in the page: measured on the image.
target allow-while-visiting-button rect 141 386 280 40
target allow-this-time-button rect 141 434 280 40
