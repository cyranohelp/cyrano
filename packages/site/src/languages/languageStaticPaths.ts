import defaultLanguage from "./defaultLanguage.ts";
import languages from "./languages.ts";

/**
 * The `[...language]` routes' paths: the default language at the root, with no
 * parameter, and every other one under its code.
 */
export default function languageStaticPaths() {
  return languages.map((language) => ({
    params: { language: language === defaultLanguage ? undefined : language },
    props: { language },
  }));
}
