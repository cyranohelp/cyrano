import type Pcm from "./Pcm.ts";

const SPEECH_MODEL = "gemini-3.8-flash-tts";
/** An older man's voice, which the developer chose for the user. */
const VOICE = "Algenib";

/**
 * The user's `text`, said in `languageName` by Gemini's text-to-speech. A tag
 * before the text sets the style: written out as a sentence, the model reads it
 * aloud.
 */
export default async function speakAsUser(
  text: string,
  languageName: string,
  apiKey: string,
): Promise<Pcm> {
  const style = `Voice of a man in his mid-seventies, speaking ${languageName}: plain and even, matter-of-fact, with little emotion and no drama, at a brisk, natural conversational pace, not slow`;
  const response = await fetch(
    `https://generativelanguage.googleapis.com/v1beta/models/${SPEECH_MODEL}:generateContent`,
    {
      method: "POST",
      headers: { "x-goog-api-key": apiKey, "Content-Type": "application/json" },
      body: JSON.stringify({
        contents: [{ parts: [{ text: `[${style}] ${text}` }] }],
        generationConfig: {
          responseModalities: ["AUDIO"],
          speechConfig: {
            voiceConfig: { prebuiltVoiceConfig: { voiceName: VOICE } },
          },
        },
      }),
    },
  );
  if (!response.ok) {
    throw new Error(`Gemini: ${response.status} ${await response.text()}`);
  }
  const answer = (await response.json()) as {
    candidates: { content: { parts: { inlineData?: { data: string } }[] } }[];
  };
  const wavFile = Buffer.concat(
    (answer.candidates[0]?.content.parts ?? []).flatMap((part) =>
      part.inlineData ? [Buffer.from(part.inlineData.data, "base64")] : [],
    ),
  );
  return soundOfWavFile(wavFile);
}

/**
 * The sound of the WAV file that the model answers: its `data` chunk alone.
 * After it comes a `C2PA` chunk, signed content credentials, which are no
 * sound.
 */
function soundOfWavFile(wavFile: Buffer): Pcm {
  // The model answered raw samples before; read as a WAV file, they would
  // make noise.
  if (wavFile.toString("ascii", 0, 4) !== "RIFF") {
    throw new Error("Gemini's audio is not a WAV file");
  }
  let sampleRate: number | undefined;
  let samples: Buffer | undefined;
  for (let position = 12; position + 8 <= wavFile.length;) {
    const chunkId = wavFile.toString("ascii", position, position + 4);
    const chunkSize = wavFile.readUInt32LE(position + 4);
    if (chunkId === "fmt ") {
      sampleRate = wavFile.readUInt32LE(position + 12);
    } else if (chunkId === "data") {
      samples = wavFile.subarray(position + 8, position + 8 + chunkSize);
    }
    position += 8 + chunkSize + (chunkSize % 2);
  }
  if (sampleRate === undefined || samples === undefined) {
    throw new Error("Gemini's WAV file has no sound");
  }
  return { samples, sampleRate };
}
