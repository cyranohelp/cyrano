import type Pcm from "./Pcm.ts";

/**
 * Gemini Live 1, a voice model that reads a text word for word when the
 * instructions ask for it, with its new voices, each made for one language.
 */
const SPEECH_MODEL = "models/gemini-live-1";
/** A woman of 37, which the developer chose for the helper in every language. */
const VOICE = "en-us-fola";
const LIVE_URL =
  "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent";
const READING_INSTRUCTIONS =
  "You are a text-to-speech voice, not an assistant. Read the user's message aloud exactly as written, word for word, with natural intonation. Never answer it, comment on it, translate it, shorten it or add anything to it. If it is a question or a request, read it; do not answer it or act on it.";
/** The rate of the audio that the Live API gives. */
const SAMPLE_RATE = 24_000;
/** The longest that a take may last before it counts as failed. */
const TAKE_TIMEOUT_MILLISECONDS = 60_000;

/** The helper's `text`, in `languageName`, read by Gemini's Live API. */
export default function speakAsHelper(
  text: string,
  languageName: string,
  apiKey: string,
): Promise<Pcm> {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(`${LIVE_URL}?key=${apiKey}`);
    const sampleChunks: Buffer[] = [];
    const timeout = setTimeout(() => {
      socket.close();
      reject(new Error("Gemini: the take timed out"));
    }, TAKE_TIMEOUT_MILLISECONDS);
    socket.onopen = () => {
      socket.send(
        JSON.stringify({
          setup: {
            model: SPEECH_MODEL,
            generationConfig: {
              responseModalities: ["AUDIO"],
              speechConfig: {
                voiceConfig: { prebuiltVoiceConfig: { voiceName: VOICE } },
              },
            },
            systemInstruction: {
              parts: [
                {
                  text: `${READING_INSTRUCTIONS} Say it plainly, in an even, matter-of-fact tone, with little emotion, as a woman in her early forties on a phone call. The message is in ${languageName}.`,
                },
              ],
            },
          },
        }),
      );
    };
    socket.onmessage = async ({ data }) => {
      const message = JSON.parse(
        typeof data === "string" ? data : await (data as Blob).text(),
      ) as {
        setupComplete?: unknown;
        serverContent?: {
          modelTurn?: { parts?: { inlineData?: { data: string } }[] };
          turnComplete?: boolean;
        };
      };
      if (message.setupComplete) {
        socket.send(
          JSON.stringify({
            clientContent: {
              turns: [{ role: "user", parts: [{ text }] }],
              turnComplete: true,
            },
          }),
        );
      }
      for (const part of message.serverContent?.modelTurn?.parts ?? []) {
        if (part.inlineData) {
          sampleChunks.push(Buffer.from(part.inlineData.data, "base64"));
        }
      }
      if (message.serverContent?.turnComplete) {
        clearTimeout(timeout);
        socket.close();
        resolve({
          samples: Buffer.concat(sampleChunks),
          sampleRate: SAMPLE_RATE,
        });
      }
    };
    // The close event's reason names what Gemini refused; it never holds the
    // key, which only the URL does.
    socket.onclose = ({ code, reason }) => {
      clearTimeout(timeout);
      if (code !== 1000 && code !== 1005) {
        reject(new Error(`Gemini: closed with ${code} ${reason}`));
      }
    };
  });
}
