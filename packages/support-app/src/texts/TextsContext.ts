import { createContext } from "react";
import englishTexts from "./englishTexts.ts";
import type Texts from "./Texts.ts";

/** The texts in the helper's language, which the app provides. */
export default createContext<Texts>(englishTexts);
