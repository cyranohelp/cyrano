import defaultLanguage from "./defaultLanguage.ts";
import type Language from "./Language.ts";
import type Page from "./Page.ts";

/** The root-relative path of a page in a language. */
export default function pagePath(language: Language, page: Page): string {
  return language === defaultLanguage ? `/${page}` : `/${language}/${page}`;
}
