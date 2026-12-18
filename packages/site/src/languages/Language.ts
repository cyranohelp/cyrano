import type languages from "./languages.ts";

type Language = (typeof languages)[number];

export default Language;
