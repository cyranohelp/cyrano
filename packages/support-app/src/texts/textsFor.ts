import englishTexts from "./englishTexts.ts";
import frenchTexts from "./frenchTexts.ts";
import germanTexts from "./germanTexts.ts";
import italianTexts from "./italianTexts.ts";
import type Language from "./Language.ts";
import lithuanianTexts from "./lithuanianTexts.ts";
import polishTexts from "./polishTexts.ts";
import portugueseTexts from "./portugueseTexts.ts";
import spanishTexts from "./spanishTexts.ts";
import type Texts from "./Texts.ts";

/** Everything that the support app shows, in `language`. */
export default function textsFor(language: Language): Texts {
  switch (language) {
    case "it":
      return italianTexts;
    case "en":
      return englishTexts;
    case "lt":
      return lithuanianTexts;
    case "es":
      return spanishTexts;
    case "fr":
      return frenchTexts;
    case "de":
      return germanTexts;
    case "pt":
      return portugueseTexts;
    case "pl":
      return polishTexts;
  }
}
