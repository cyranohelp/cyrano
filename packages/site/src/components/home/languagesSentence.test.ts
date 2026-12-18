import { expect, it } from "vitest";
import languagesSentence from "./languagesSentence.ts";

it("names English, Spanish and French in English, before the number of the others", () => {
  // Exercise
  const sentence = languagesSentence("en", "Available in {languages}.", {
    other: "{count} other languages",
  });

  // Verify
  expect(sentence).toEqual({
    beforeOtherLanguages: "Available in English, Spanish, French ",
    conjunctionBeforeOtherLanguages: "and ",
    otherLanguagesPhrase: "5 other languages",
    afterOtherLanguages: ".",
    otherLanguageList: "German, Italian, Lithuanian, Polish and Portuguese",
  });
});

it("names the page's own language first, then the most spoken others", () => {
  // Exercise
  const sentence = languagesSentence("de", "Verfügbar auf {languages}.", {
    other: "{count} weiteren Sprachen",
  });

  // Verify
  expect(sentence.beforeOtherLanguages).toBe(
    "Verfügbar auf Deutsch, Englisch, Spanisch ",
  );
});

it("takes the plural form that the page's language uses for the number of the others", () => {
  // Exercise
  const sentence = languagesSentence(
    "pl",
    "Dostępny w językach: {languages}.",
    {
      one: "{count} inny",
      few: "{count} inne",
      many: "{count} innych",
      other: "{count} innego",
    },
  );

  // Verify
  expect(sentence.otherLanguagesPhrase).toBe("5 innych");
});
