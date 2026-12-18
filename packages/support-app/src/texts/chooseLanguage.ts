import type Language from "./Language.ts";

const LANGUAGES: Language[] = ["it", "en", "lt", "es", "fr", "de", "pt", "pl"];

/**
 * The first of the browser's languages that the support app speaks, or English,
 * which more of the others read than any other of its languages.
 */
export default function chooseLanguage(
  // `navigator.languages` is read-only.
  browserLanguages: readonly string[],
): Language {
  for (const browserLanguage of browserLanguages) {
    const primaryLanguage = browserLanguage.toLowerCase().split("-")[0];
    const language = LANGUAGES.find((spoken) => spoken === primaryLanguage);
    if (language !== undefined) {
      return language;
    }
  }
  return "en";
}
