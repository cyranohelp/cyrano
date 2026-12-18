import { expect, it } from "vitest";
import chooseLanguage from "./chooseLanguage.ts";

it.each([
  { browserLanguages: ["it-IT", "en-US"], language: "it" },
  { browserLanguages: ["nl-NL", "lt"], language: "lt" },
  { browserLanguages: ["EN-gb"], language: "en" },
])(
  "speaks the first of the browser's languages it knows, of $browserLanguages",
  ({ browserLanguages, language }) => {
    // Exercise and verify
    expect(chooseLanguage(browserLanguages)).toBe(language);
  },
);

it("speaks English when it knows none of the browser's languages", () => {
  // Exercise and verify
  expect(chooseLanguage(["nl-NL", "sv"])).toBe("en");
});
