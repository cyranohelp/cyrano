# Support protocol

How a user's desktop app gives a support key, by pairing, to a helper's support
app, receives its helper calls and holds the remote support sessions that answer
them, and how a relay server serves them. Anyone may host a relay server that
follows this document; the support app at `support.cyrano.help` uses Cyrano's,
so a self-hosted relay server needs a support app built for it. See
[ADR 4](adr/0004-a-relationship-is-a-key-and-an-account-only-unlocks-cyranos-hosted-services.md).

`cyrano-support-protocol` implements everything below but the transport and
WebRTC, for the desktop app and, compiled to WebAssembly, for the support app.
Byte strings travel as base64url without padding.

## Support key

The desktop app draws a support key, 32 random bytes, for each helper it adds.
Its text form, which the helper keeps in a password manager, is `CyranoKey_`
followed by the key in Crockford base32, without padding: 52 symbols, the most
significant bits first, the last symbol's 4 unused bits zero. Reading it, the
symbols are decoded as Crockford's decoding does: in either case, `I` and `L` as
`1`, `O` as `0`, hyphens skipped.

Two keys derive from the support key with HKDF-SHA256, with no salt and the info
string below, into 32 bytes:

| Info                          | Key                                     |
| ----------------------------- | --------------------------------------- |
| `cyrano support v1 join`      | Join token                              |
| `cyrano support v1 signaling` | XChaCha20-Poly1305 key of room messages |

The room ID is SHA-256 of the join token. The join token lets a connection into
the room; it can neither read nor write a room message.

## Room messages

A room message is `0x01 ‖ nonce (24 random bytes) ‖ ciphertext`,
XChaCha20-Poly1305 with the signaling key and the associated data
`cyrano room v1 ‖ role`, where `role` is one byte: `0x01` for the desktop app,
`0x02` for a support app. Each side opens only the messages of the other role,
so a message cannot come back to its sender as the other's.

Its plaintext is a JSON object with a `type`: `call`, `hangUp`, `ringing`,
`busy`, `declined` or `notAnswered`, a helper call's, or `open`, `ready`,
`offer`, `answer` or `end`, the signaling of the remote support session that
answers it, below. A `helperCallId` and a `remoteSupportSessionId` are 16 random
bytes.

## Relay server

Clients speak JSON over a WebSocket, with no authentication. Every message has a
`type`; a request has a `requestId`, a number that the client chooses, which its
answer repeats. An error answers
`{ "type": "error", "requestId", "code", "message" }`, with `requestId` null
when the message had none that the server could read, and `code` one of
`invalidRequest`, `notInRoom` and `serverError`.

| Request          | Fields                 | Answer                                   |
| ---------------- | ---------------------- | ---------------------------------------- |
| `joinRoom`       | `joinToken`            | `roomJoined`                             |
| `send`           | `message`              | `sent`                                   |
| `openNameplate`  |                        | `nameplateOpened` with `nameplate`       |
| `joinNameplate`  | `nameplate`            | `nameplateJoined`, or `unknownNameplate` |
| `sendNameplate`  | `nameplate`, `payload` | `nameplateSent`                          |
| `closeNameplate` | `nameplate`            | `nameplateClosed`                        |

- A connection joins at most one room, for as long as it lasts: a second
  `joinRoom` answers `invalidRequest`. The server keeps the room ID, never the
  join token. A client that reconnects joins again.
- `send` from a connection in no room answers `notInRoom`. Every other
  connection of the room receives `{ "type": "message", "message" }`; the sender
  does not. The server keeps no message, and does not say who is in a room.
- A nameplate is three digits, a string such as `"007"`, that the server draws
  at random and gives, if it is not open, for 10 minutes, to the connection that
  opens it. One other connection may join it. Each receives the other's
  payloads, strings, as
  `{ "type": "nameplatePayload", "nameplate", "payload" }`; one payload of at
  most 4 KiB, sent before the other joins, waits for it. Each receives
  `{ "type": "nameplateClosed", "requestId": null, "nameplate" }` when the other
  closes it or leaves. It expires silently: later requests about it answer as
  for a nameplate that is not open, such as `unknownNameplate`. The server
  answers `noNameplate` when each of 5 nameplates that it drew was open: it
  found none free, which does not prove that none is. A connection holds at most
  one nameplate that it opened: opening another closes it.
- `sendNameplate` from a connection that neither opened nor joined the nameplate
  answers `unknownNameplate`. `closeNameplate` of a nameplate that is not the
  connection's, or no longer open, changes nothing and answers
  `nameplateClosed`.
- Limits: room messages of at most 16 KiB (their bytes, before base64url),
  payloads of at most 16 KiB (their UTF-8 text), one payload of at most 4 KiB
  waiting for a nameplate's joiner, 16 nameplates joined by a connection over
  its life, 8 connections in a room, 1200 requests an hour per connection, and
  2400 room messages an hour per room. A request over them answers `rateLimited`
  or `tooLarge`, or `roomFull` for a `joinRoom`. Every request counts against
  its connection's hour, and every `send` of a room message that is not too
  large against its room's, even one that they then refuse.
- A message of the client has at most 32 KiB, in one frame, as browsers send
  them and API Gateway takes them: the server closes the connection on a larger
  frame, without answering. Requests of one connection may be handled at once,
  in any order: a client that needs them in order waits for each answer before
  it sends the next.

## Pairing

The user adds a helper in the desktop app: their name and photo, which only the
desktop app keeps, and a new support key. The user's own name, which the desktop
app asks for before the first pairing, and their photo, if they chose one,
travel to every helper. The desktop app gives the key to the helper by pairing,
with a pairing code, whether the helper is beside the user or far away. No QR
code or link carries the key itself: anyone who saw it would keep the key.

The desktop app opens a nameplate and draws 6 random digits, each as likely: the
pairing code is the nameplate followed by them, 9 digits shown as `123 456 789`.
The helper types it into the support app, which joins the nameplate. They run a
hybrid of two exchanges, in the same payloads:

- CPace over ristretto255 with SHA-512 (draft-irtf-cfrg-cpace-21), with the six
  digits in ASCII as the password, the channel identifier `cyrano pairing v3`,
  the session identifier that the desktop app draws (16 bytes), and the
  associated data `desktop app` and `support app`, in the initiator-responder
  setting with the desktop app as the initiator. It gives the intermediate
  session key, the 64 bytes of CPace's `ISK`.
- ML-KEM-768 (FIPS 203): the desktop app draws a key pair for this pairing
  alone, and the support app encapsulates to its encapsulation key (1184 bytes),
  which gives the ciphertext (1088 bytes) and the shared key (32 bytes).

Their payloads are the JSON text of:

1. Desktop app: `{ "step": "start", "sessionId", "share", "encapsulationKey" }`,
   sent once the nameplate is open.
2. Support app: `{ "step": "share", "share", "ciphertext" }`. Both derive the
   intermediate session key and the shared key. A share that does not decode, or
   that gives the identity, and an encapsulation key that fails FIPS 203's
   modulus check, fail as a wrong code does.
3. Desktop app: `{ "step": "key", "box" }`, right after the share:
   ChaCha20-Poly1305, with a zero nonce, no associated data and a key that
   HKDF-SHA256 derives, with no salt and the info
   `cyrano pairing v3 desktop app`, into 32 bytes, of
   `{ "supportKey", "userName", "userPhoto" }`: the key's text form, the user's
   name, trimmed, of 1 to 64 characters, and their photo, a JPEG of at most 8
   KiB, left out when the user has none. With the longest name and the largest
   photo, this payload has 14.9 KiB, within the 16 KiB of a payload. The input
   key material is CPace's `lv_cat` of the intermediate session key, the shared
   key, the encapsulation key and the ciphertext, each as that side sent or
   received it.
4. Support app: `{ "step": "received", "box" }`, of the same form with the info
   `cyrano pairing v3 support app`, of `{ "step": "received" }`. A box that does
   not open means a wrong code: the support app closes the nameplate instead,
   and the pairing ends. The desktop app draws no new code, which would give
   whoever joined the nameplate another guess: the user asks for a code again.

The support app then asks the helper to save the key, with the user's name as
the user name. It keeps that name in the browser's local storage, among the
names that it lists, and the user's photo beside it: one photo per name, which
it shows until an `open` comes.

Each exchange answers its own threat. CPace allows one guess at the code per
pairing, and a wrong guess ends the pairing, so whoever joins the nameplate,
even every nameplate, and guesses the code while it runs succeeds once in
1,000,000 per pairing that a user starts. Someone who records a pairing, and
later solves ristretto255's discrete logarithm with a quantum computer, could
try the 1,000,000 codes offline against CPace alone; the ML-KEM shared key,
which a quantum computer does not reveal, keeps the box closed to them. The box
keys bind both exchanges' messages, so an encapsulation key or a ciphertext
changed on the way leaves the two sides with different keys: a box that does not
open, as for a wrong code. ML-KEM alone authenticates nothing; CPace does. After
the pairing, room messages are sealed with keys of the support key, symmetric
cryptography that a quantum computer does not break. A remote support session's
media and data channels, though, are encrypted by WebRTC's DTLS, whose key
exchange is classical: a recorded remote support session is not protected
against a quantum computer.

## Helper calls

Both sides are in the room of their support key: the desktop app while it runs,
with one connection per helper, which connects and joins again whenever it
closes, as API Gateway closes every connection after 10 idle minutes and after 2
hours, and whenever the relay server does not answer its ping within 15 seconds:
it pings after 4 idle minutes, and at once when the computer wakes from sleep,
as a connection can go dead during sleep or a change of network without closing;
the support app while it is unlocked with the key.

Only the helper calls, and only the user's answer opens a remote support
session: the desktop app never opens one otherwise. A helper call only invites
the user: nothing opens unless they answer it.

1. The support app sends `{ "type": "call", "helperCallId", "sentAt" }` once,
   with a new `helperCallId` and `sentAt` the time by its clock, in milliseconds
   since the Unix epoch.
2. The desktop app ignores a helper call whose `sentAt` is more than 30 seconds
   from its own clock, either way, or whose `helperCallId` it has seen within
   that window: a relay server that keeps a helper call and sends it again rings
   nothing. The window allows for the skew of two clocks that the systems set
   from the network, and outlasts the support app's wait for a reply. It also
   ignores a helper call that it could not reply to within 10 seconds of its
   coming, as when the desktop app was blocked: the support app has given up on
   it.
3. The desktop app replies `{ "type": "ringing", "helperCallId" }` and rings for
   up to a minute, in place of a step or an indication of an AI support session
   too. There, the user's answer ends the AI support session; declining shows
   the step or the indication again, with no missed call; the helper hanging up
   or the minute passing show it again, with the missed call once the panel is
   free. The desktop app replies `{ "type": "busy", "helperCallId" }` when the
   user is busy, and does not ring: while it listens to them, transcribes, looks
   at the screen or checks a step, for seconds, while another helper's helper
   call rings, or in a remote support session that connects or is connected. It
   replies `busy` too to a helper call that rings when the user presses the
   shortcut, which sets it aside and starts a new AI support session, ending the
   step or the indication that it rang in place of, if any. Either way the
   missed call shows once its panel is free. A new helper call of the helper
   whose helper call rings gets no reply, so that a burst rings once. The panel
   shows the helper's name and photo as the desktop app keeps them for the
   support key that sealed the helper call: a helper call carries neither.
4. The user answers with the `open` of the remote support session that answers
   it, below, or declines it, and the desktop app sends
   `{ "type": "declined", "helperCallId" }`. A helper call that rings a minute
   ends with `{ "type": "notAnswered", "helperCallId" }`, and stays as a missed
   call until the user closes it: the user calls the helper back by phone.
5. The helper may hang up while it rings: the support app sends
   `{ "type": "hangUp", "helperCallId" }`, and the helper call stays as a missed
   call.
6. A support app with no reply within 10 seconds of its `call` says that the
   user's computer does not respond; one with neither an `open` nor an end 75
   seconds after `ringing` says that the user did not answer.

## Remote support sessions

The user's answer opens the remote support session that answers the helper call,
with the support app that made it:

1. The desktop app sends
   `{ "type": "open", "remoteSupportSessionId", "helperCallId", "userName", "userPhoto" }`
   every second until the `ready` comes, as the relay server keeps no message
   for a support app that is between connections: a new
   `remoteSupportSessionId`, the `helperCallId` of the helper call that it
   answers, and the user's name and photo as they are now, which the support app
   shows. `userPhoto`, a JPEG of at most 8 KiB, is left out when the user has
   none. Every support app in the room keeps the photo beside the name that it
   unlocked with, in place of the one before, and removes it after an `open`
   without one.
2. The support app that made the helper call joins at once, with no button to
   press: it sends `{ "type": "ready", "remoteSupportSessionId" }`, and ignores
   the `open`s that follow. The others ignore the `open`, but for the user's
   name and photo. A support app that hung up ignores it too: the desktop app
   ends the remote support session when the `hangUp` of the helper call that it
   answers comes before the `ready`.
3. The desktop app answers the `ready` with
   `{ "type": "offer", "remoteSupportSessionId", "sdp" }`, with every ICE
   candidate gathered after the `ready`, in its first media section, which the
   others bundle with. A support app that has no offer 30 seconds after its
   `ready`, or could not send it, says that the remote support session did not
   start.
4. The support app answers
   `{ "type": "answer", "remoteSupportSessionId", "sdp" }`.
5. Either side ends with `{ "type": "end", "remoteSupportSessionId" }`. The
   desktop app ends a remote support session that the support app does not join
   within 30 seconds, or whose offer has no answer within 60 seconds: the two
   could not connect, and the helper may call again.

The desktop app sends the primary display's video, with its own windows and the
pointer, and its microphone; the support app sends its microphone, unless the
helper called without one: then its answer only receives audio. The desktop app
opens two data channels:

- `pointer`: the support app sends what the helper points at,
  `{ "x", "y", "width", "height" }`, the rectangle that they drew in fractions
  of the video's width and height, of width and height 0 where they clicked, or
  `null` when they clear it.
- `microphone`: each side sends `{ "on" }`, whether its own microphone is on,
  when the channel opens and whenever it changes: the support app the helper's,
  the desktop app the user's, on when it is open and unmuted. A muted microphone
  sends silence; a helper or a user without a microphone that works says
  `{ "on": false }`. Each side ignores a message of any other shape.

ICE uses STUN only, `stun:stun.l.google.com:19302` and
`stun:stun.cloudflare.com:3478`: TURN is not implemented yet. Media is encrypted
by DTLS alone, as ADR 4 decides.

## Known costs

- Room messages carry no freshness, but for a helper call's `sentAt`: nothing in
  the others tells a new message from one sent before. A relay server, which
  passes every room message, can keep one and send it again later. It can
  neither read nor forge a room message. A replayed `call` rings nothing, unless
  the desktop app restarted within the 30 seconds of its window, and forgot that
  it had seen it. Closing the settings window forgets the helper calls seen too,
  as the desktop app then joins its rooms anew from the new configuration. And
  answering one only opens a remote support session that the user chose to open.
  A replayed `open` names a helper call that no support app waits for any more:
  it only shows the user's name and photo of then.
- A desktop app is in the room of each of its helpers for as long as it runs:
  the relay server, which sees a room's connections, can tell when the user's
  computer is on with Cyrano running, beside when a room is used. It still
  learns no name and keeps no address. Each connection, one per helper, joins
  again every 2 hours at least, and after 10 minutes without a message, which
  costs the relay server a request and a few writes each time. A helper call
  sent while the desktop app's connection joins again is lost: the support app
  says after 10 seconds that the computer does not respond.
- The relay server's limits are per connection and per room, and Cyrano's relay
  server adds one throttle that all connections share. There is no limit per
  address: the relay server records no IP addresses. Anyone who opens enough
  connections can hold most nameplates, or use up the shared throttle, and so
  deny pairing, and the remote support sessions' signaling, for a while. They
  need not hold every one: the server draws 5 nameplates, so that holding 90% of
  them refuses more than half of the openings. It fails closed: a desktop app
  that gets `noNameplate` shows no pairing code, and nobody receives a support
  key. 63 connections are enough to stop every pairing in progress: each joins
  up to 16 nameplates over its life, so together they can join every one, 000 to
  999, and new connections can join those opened later. The helper then finds
  the nameplate taken, and when that connection leaves it, the desktop app takes
  the closed nameplate for a wrong code and ends the pairing.
