# 4. A relationship is a key, and an account only unlocks Cyrano's hosted services

Decided: 2026-12-08

Revised: 2026-12-09. This ADR replaced an earlier decision. The earlier decision
is not kept: it predates the repository's public history.

The user's desktop app makes one random key for each helper it adds, and gives
it to them once, by pairing. Both sides derive from that key where to meet and
how to encrypt. No person has an identity, and nothing needs an account. An
account only unlocks Cyrano's hosted versions of the AI provider and TURN. So
remote support works with people's own provider keys, and survives Cyrano's
servers.

Rejected: an identity key per person, with synced data and an inbox, which
needed hybrid post-quantum cryptography and a mailbox server of our own.

Revisit if remote support sessions must reach a helper who is offline, or a
helper needs one place that lists everyone they help.

## Details for agents

- A support key is 32 random bytes; `docs/support-protocol.md` derives the rest
  from it.
- The desktop app keeps each support key in the system keychain, beside the
  helper's name and photo. The helper keeps it in a password manager, under the
  user's own name, which pairing gives. The support app holds keys in memory
  only.
- The key travels once, by pairing, with a nine-digit pairing code: the relay
  server's meeting point and CPace's password, beside ML-KEM-768. One guess per
  code, for 10 minutes. No QR code holds the key: a photo of the screen would
  keep it.
- The relay server is ours, documented for anyone to host, with no
  authentication. It passes a room's messages, keeps nothing that outlives them,
  and cannot read or forge them.
- Both sides are online. Only the helper calls, and only the user's answer opens
  a remote support session: the user asks for help by phone. The desktop app
  stays in each helper's room while it runs, one relay connection each: a sealed
  helper call rings only while fresh and unseen. Rejected: push notifications,
  which need identities; helper calls that open unanswered; and remote support
  sessions that the user opens, which needed presence, a picker and a shortcut
  of their own.
- Room messages are symmetric and need no post-quantum algorithm. WebRTC uses
  STUN alone; TURN, not implemented yet, comes from Cyrano with a plan, or from
  a TURN server the settings name. DTLS's classical key exchange leaves a
  recorded remote support session open to a quantum computer.
- Removing a helper deletes their key; giving a new one means adding them again.
  A helper's several devices share the key, and the desktop app cannot tell them
  apart.
- A family is only who shares a plan; helpers are not its members.
- Also rejected: Nostr, whose keys are fixed to one curve; iroh, relay-only in
  browsers and without media; a STUN server in the relay, which needs UDP that
  Lambda cannot serve; and a code per remote support session, which adds nothing
  to the key.
- Known costs: Cyrano hosts the relay server, which holds a connection per
  helper of every running desktop app, and can tell when a room is used and when
  the desktop app runs. Anyone who learns a support key can call that user, and
  see their screen if they answer, until it is removed.
