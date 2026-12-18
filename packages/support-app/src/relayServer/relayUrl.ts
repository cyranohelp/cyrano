/**
 * The relay server's WebSocket URL: Cyrano's, unless the build sets
 * `VITE_RELAY_URL`, as local development does for a local server.
 */
const relayUrl: string =
  import.meta.env.VITE_RELAY_URL ?? "wss://relay.cyrano.help";

export default relayUrl;
