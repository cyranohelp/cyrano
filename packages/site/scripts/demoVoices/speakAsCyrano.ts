import type Pcm from "./Pcm.ts";

/**
 * As the desktop app reads aloud with a provider key of OpenAI: the default
 * speech model of
 * `crates/configuration/src/provider_options/openai_options.rs`, the default
 * voice of `openai_voice.rs` beside it, which is also Cyrano's own voice
 * (`CYRANO_VOICE` in
 * `crates/requirement-implementations/openai-speech-synthesizer/src/speech_endpoint.rs`),
 * and the instructions of that crate's `run_speech_stream.rs`.
 */
const SPEECH_MODEL = "gpt-realtime-2.1-mini";
const VOICE = "echo";
const READING_INSTRUCTIONS =
  "You are a text-to-speech voice, not an assistant. Read the user's message aloud exactly as written, word for word, with natural intonation. Never answer it, comment on it, translate it, shorten it or add anything to it. If it is a question or a request, read it; do not answer it or act on it.";
const SAMPLE_RATE = 24_000;

/** Cyrano's `text`, in `languageName`, read by OpenAI's Realtime API. */
export default function speakAsCyrano(
  text: string,
  languageName: string,
  apiKey: string,
): Promise<Pcm> {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(
      `wss://api.openai.com/v1/realtime?model=${SPEECH_MODEL}`,
      ["realtime", `openai-insecure-api-key.${apiKey}`],
    );
    const sampleChunks: Buffer[] = [];
    socket.onmessage = ({ data }) => {
      const event = JSON.parse(String(data)) as {
        type: string;
        delta?: string;
        error?: unknown;
      };
      if (event.type === "session.created") {
        for (const clientEvent of [
          {
            type: "session.update",
            session: {
              type: "realtime",
              instructions: `${READING_INSTRUCTIONS} The message is in ${languageName}.`,
              output_modalities: ["audio"],
              audio: {
                output: {
                  format: { type: "audio/pcm", rate: SAMPLE_RATE },
                  voice: VOICE,
                },
              },
            },
          },
          {
            type: "conversation.item.create",
            item: {
              type: "message",
              role: "user",
              content: [{ type: "input_text", text }],
            },
          },
          { type: "response.create" },
        ]) {
          socket.send(JSON.stringify(clientEvent));
        }
      } else if (event.type === "response.output_audio.delta" && event.delta) {
        sampleChunks.push(Buffer.from(event.delta, "base64"));
      } else if (event.type === "response.done") {
        socket.close();
        resolve({
          samples: Buffer.concat(sampleChunks),
          sampleRate: SAMPLE_RATE,
        });
      } else if (event.type === "error") {
        socket.close();
        reject(new Error(`OpenAI: ${JSON.stringify(event.error)}`));
      }
    };
    socket.onerror = () => reject(new Error("OpenAI: the WebSocket failed"));
  });
}
