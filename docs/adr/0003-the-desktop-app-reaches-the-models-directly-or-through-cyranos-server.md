# 3. The desktop app reaches the models directly or through Cyrano's server

Decided: 2026-12-03

Revised: 2026-12-07. This ADR replaced an earlier decision. The earlier decision
is not kept: it predates the repository's public history.

The desktop app writes the prompt and reads the model's answers. It reaches the
models directly, with the user's key for OpenAI or Gemini, or through Cyrano,
whose server reaches OpenAI with Cyrano's own key and chooses the model.
Recordings and spoken replies stream straight to OpenAI or Gemini. Cyrano's
service, for those without a key, comes later.

Rejected: every call through Cyrano's server, with a prompt only it knows: users
with a key would still depend on the server, and nobody could edit the prompt.

Revisit if a provider without both an image model and live transcription must be
supported, or Cyrano's server must keep its prompt secret.

## Details for agents

- `cyrano-cloud-protocol` defines the wire types; the server and the desktop
  app's cloud client share them and nothing else.
- The `cyrano-openai-*` requirement implementations serve OpenAI and Cyrano,
  each through its `*Endpoint`: OpenAI's own API with the provider key, or the
  server's routes through `cyrano-cloud-client`. The `cyrano-gemini-*` ones
  serve Gemini, with a provider key only. `cyrano-guidance-prompt` builds every
  query and parses the untrusted answer.
- Guidance through the server: the desktop app sends the instructions, the
  schema, the previous response's ID, the screenshot and the query's text, and
  receives the response's ID and its text, unparsed, as OpenAI's Responses API
  would answer them.
- A recording streams from the desktop app straight to the WebSocket of OpenAI's
  Realtime API. When Cyrano is the AI provider, the server issues a short-lived
  client secret of a transcription session that it configures, which the desktop
  app uses at once; with a provider key the desktop app configures the session.
  Once a stream has ended, the desktop app reports to the server the seconds it
  streamed.
- OpenAI's text-to-speech models end in January 2027; `gpt-realtime-2.1-mini`
  replaces them, reading text verbatim when asked. Speech streams work like
  transcription streams, but the desktop app writes the instructions, picks the
  voice and reports the tokens of `response.done`.
- A provider key lives in the system's keychain, never in the configuration
  file, and goes only to its AI provider.
