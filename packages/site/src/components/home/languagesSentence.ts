import type Language from "../../languages/Language.ts";
import languages from "../../languages/languages.ts";
import translations from "../../translations.ts";

/**
 * The languages named after the page's own, the most spoken of the site's, in
 * this order, so that a visitor reading another language still finds the best
 * known ones named.
 */
const MOST_SPOKEN_LANGUAGES: Language[] = ["en", "es", "fr"];
/** The page's own language and two more. */
const NAMED_LANGUAGE_COUNT = 3;

interface LanguagesSentence {
  /** The sentence up to the others, with the named languages. */
  beforeOtherLanguages: string;
  /**
   * What joins the others to the named languages, such as "and ", which the
   * page keeps on one line with them.
   */
  conjunctionBeforeOtherLanguages: string;
  /** How many other languages there are, in words, which the tooltip explains. */
  otherLanguagesPhrase: string;
  /** The sentence after the others. */
  afterOtherLanguages: string;
  /** The other languages, by name, in alphabetical order, as one list. */
  otherLanguageList: string;
}

/**
 * The sentence that says which languages Cyrano speaks, in the page's language:
 * three of the site's languages by name, the page's own first, and how many
 * others, with the names of the others apart, for a tooltip. The names and the
 * lists are the page's language's own, from `Intl`, in the locale its Open
 * Graph locale names, so that they follow its regional spelling.
 */
export default function languagesSentence(
  language: Language,
  text: string,
  otherLanguagesForms: Partial<Record<Intl.LDMLPluralRule, string>> & {
    other: string;
  },
): LanguagesSentence {
  const locale = translations[language].openGraphLocale.replace("_", "-");
  const languageNames = new Intl.DisplayNames(locale, { type: "language" });
  const listFormat = new Intl.ListFormat(locale, { type: "conjunction" });

  const namedLanguages = [
    language,
    ...MOST_SPOKEN_LANGUAGES.filter(
      (mostSpokenLanguage) => mostSpokenLanguage !== language,
    ),
  ].slice(0, NAMED_LANGUAGE_COUNT);
  const otherLanguageNames = languages
    .filter((siteLanguage) => !namedLanguages.includes(siteLanguage))
    .map((otherLanguage) => languageNames.of(otherLanguage) ?? otherLanguage)
    .sort(new Intl.Collator(locale).compare);
  const otherLanguagesForm =
    otherLanguagesForms[
      new Intl.PluralRules(locale).select(otherLanguageNames.length)
    ] ?? otherLanguagesForms.other;
  const otherLanguagesPhrase = otherLanguagesForm.replace(
    "{count}",
    String(otherLanguageNames.length),
  );

  // The list of the named languages and the phrase for the others, as the
  // language lists things, split before the phrase, its last element, and
  // before the conjunction that joins it, the literal before it, past that
  // literal's leading space.
  const listParts = listFormat.formatToParts([
    ...namedLanguages.map(
      (namedLanguage) => languageNames.of(namedLanguage) ?? namedLanguage,
    ),
    otherLanguagesPhrase,
  ]);
  const listBeforeConjunction = listParts
    .slice(0, -2)
    .map((listPart) => listPart.value)
    .join("");
  const literalBeforeOtherLanguages = listParts.at(-2)?.value ?? "";
  const conjunctionBeforeOtherLanguages =
    literalBeforeOtherLanguages.trimStart();
  const spaceBeforeConjunction = literalBeforeOtherLanguages.slice(
    0,
    literalBeforeOtherLanguages.length - conjunctionBeforeOtherLanguages.length,
  );
  const [textBeforeList = "", textAfterList = ""] = text.split("{languages}");

  return {
    beforeOtherLanguages:
      textBeforeList + listBeforeConjunction + spaceBeforeConjunction,
    conjunctionBeforeOtherLanguages,
    otherLanguagesPhrase,
    afterOtherLanguages: textAfterList,
    otherLanguageList: listFormat.format(otherLanguageNames),
  };
}
