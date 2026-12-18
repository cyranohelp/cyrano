/** What OpenAI's speech-to-text model hears in the MP3 file `mp3File`. */
export default async function transcribe(
  mp3File: Buffer,
  languageCode: string,
  apiKey: string,
): Promise<string> {
  const form = new FormData();
  form.append("model", "gpt-transcribe");
  form.append("language", languageCode);
  form.append(
    "file",
    new Blob([new Uint8Array(mp3File)], { type: "audio/mpeg" }),
    "clip.mp3",
  );
  const response = await fetch(
    "https://api.openai.com/v1/audio/transcriptions",
    {
      method: "POST",
      headers: { Authorization: `Bearer ${apiKey}` },
      body: form,
    },
  );
  if (!response.ok) {
    throw new Error(`OpenAI: ${response.status} ${await response.text()}`);
  }
  return ((await response.json()) as { text: string }).text;
}
