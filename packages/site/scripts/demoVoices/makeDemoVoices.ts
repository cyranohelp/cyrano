// Makes the demos' clips in `public/assets/demo/voices/`: what the user,
// Cyrano and the helper say, in every language, from the text of
// `src/content/home/`. Each take is transcribed, and taken again until it says the text's words: the
// models sometimes add a word, such as "Oh". It needs `ffmpeg`, and the keys
// in OPENAI_API_KEY and GEMINI_API_KEY, which costs money. With `--languages
// it,de` or `--clips guide/request,scam/caution` it makes only those, keeping
// the others' takes.
//
// Run as `pnpm --filter @cyrano/site demo-voices`.
import { mkdir, readFile } from "node:fs/promises";
import { parseArgs } from "node:util";
import { parse } from "smol-toml";
import languages from "../../src/languages/languages.ts";
import runFfmpeg from "../runFfmpeg.ts";
import type DemoLine from "./DemoLine.ts";
import demoLines from "./demoLines.ts";
import type Pcm from "./Pcm.ts";
import sameWords from "./sameWords.ts";
import speakAsCyrano from "./speakAsCyrano.ts";
import speakAsHelper from "./speakAsHelper.ts";
import speakAsUser from "./speakAsUser.ts";
import type SpokenContent from "./SpokenContent.ts";
import transcribe from "./transcribe.ts";

/** How many takes of a line before giving up on one that says its words. */
const MAXIMUM_TAKES = 5;

/** The language's name in English, which the models' instructions give. */
const LANGUAGE_NAMES: Record<(typeof languages)[number], string> = {
  de: "German",
  en: "English",
  es: "Spanish",
  fr: "French",
  it: "Italian",
  lt: "Lithuanian",
  pl: "Polish",
  pt: "European Portuguese",
};

const site = new URL("../../", import.meta.url);

const { values: options } = parseArgs({
  options: { languages: { type: "string" }, clips: { type: "string" } },
});
const chosenLanguages = options.languages?.split(",") ?? [...languages];
const chosenClips = options.clips?.split(",");
const openaiApiKey = requiredEnvironmentVariable("OPENAI_API_KEY");
const geminiApiKey = requiredEnvironmentVariable("GEMINI_API_KEY");

function requiredEnvironmentVariable(name: string): string {
  const value = process.env[name];
  if (!value) {
    throw new Error(`Set ${name}.`);
  }
  return value;
}

/**
 * Encodes the samples as the MP3 file at `mp3Url`, without the silence before
 * and after the speech, at one loudness, so that the user's voice, Cyrano's and
 * the helper's are as loud.
 */
async function encodeSpeech(
  samples: Buffer,
  sampleRate: number,
  mp3Url: URL,
): Promise<void> {
  const trimSilenceAtStart =
    "silenceremove=start_periods=1:start_threshold=-50dB";
  await runFfmpeg(
    [
      ...["-f", "s16le", "-ar", String(sampleRate), "-ac", "1", "-i", "pipe:0"],
      "-af",
      `${trimSilenceAtStart},areverse,${trimSilenceAtStart},areverse,loudnorm=I=-18:TP=-2,aresample=${sampleRate}`,
      ...["-codec:a", "libmp3lame", "-b:a", "48k", mp3Url.pathname],
    ],
    samples,
  );
}

/** One take of the line, in its speaker's voice. */
function speak(demoLine: DemoLine, languageName: string): Promise<Pcm> {
  switch (demoLine.speaker) {
    case "user":
      return speakAsUser(demoLine.text, languageName, geminiApiKey);
    case "cyrano":
      return speakAsCyrano(demoLine.text, languageName, openaiApiKey);
    case "helper":
      return speakAsHelper(demoLine.text, languageName, geminiApiKey);
  }
}

/**
 * Takes the line until a take says its words, and keeps the last take. Its
 * transcript, if no take said them.
 */
async function makeClip(
  demoLine: DemoLine,
  language: (typeof languages)[number],
): Promise<string | undefined> {
  const directoryUrl = new URL(
    `public/assets/demo/voices/${language}/${demoLine.demoName}/`,
    site,
  );
  await mkdir(directoryUrl, { recursive: true });
  const mp3Url = new URL(`${demoLine.clipName}.mp3`, directoryUrl);
  let transcript = "";
  for (let take = 1; take <= MAXIMUM_TAKES; take++) {
    const pcm = await speak(demoLine, LANGUAGE_NAMES[language]);
    await encodeSpeech(pcm.samples, pcm.sampleRate, mp3Url);
    transcript = await transcribe(
      await readFile(mp3Url),
      language,
      openaiApiKey,
    );
    if (sameWords(demoLine.text, transcript)) {
      return undefined;
    }
  }
  return transcript;
}

async function makeClips(
  language: (typeof languages)[number],
): Promise<string[]> {
  const spokenContent = parse(
    await readFile(new URL(`src/content/home/${language}.toml`, site), "utf8"),
  ) as unknown as SpokenContent;
  const mismatches: string[] = [];
  for (const demoLine of demoLines(spokenContent)) {
    const clip = `${demoLine.demoName}/${demoLine.clipName}`;
    if (chosenClips && !chosenClips.includes(clip)) {
      continue;
    }
    const transcript = await makeClip(demoLine, language);
    console.log(`${language} ${clip}: ${transcript ?? "ok"}`);
    if (transcript !== undefined) {
      mismatches.push(
        `${language} ${clip}: says "${transcript}" for "${demoLine.text}"`,
      );
    }
  }
  return mismatches;
}

const mismatches = (
  await Promise.all(
    languages
      .filter((language) => chosenLanguages.includes(language))
      .map((language) => makeClips(language)),
  )
).flat();
if (mismatches.length > 0) {
  console.error(
    `No take said the words of these lines; each keeps its last:\n${mismatches.join("\n")}`,
  );
  process.exitCode = 1;
}
