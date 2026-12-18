import type Language from "./Language.ts";

/** The language at the root of the site; the others live under `/<language>/`. */
const defaultLanguage: Language = "en";

export default defaultLanguage;
