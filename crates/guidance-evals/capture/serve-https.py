#!/usr/bin/env python3
"""Serves a directory over HTTPS on localhost, as `python3 -m http.server`
does over HTTP:

    serve-https.py <port> <directory> <certificate> <key>
"""

import functools
import http.server
import ssl
import sys

port, directory, certificate, key = sys.argv[1:]
handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=directory)
server = http.server.ThreadingHTTPServer(("127.0.0.1", int(port)), handler)
tls_context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
tls_context.load_cert_chain(certificate, key)
server.socket = tls_context.wrap_socket(server.socket, server_side=True)
server.serve_forever()
