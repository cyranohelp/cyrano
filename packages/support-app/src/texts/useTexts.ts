import { useContext } from "react";
import type Texts from "./Texts.ts";
import TextsContext from "./TextsContext.ts";

/** The texts in the helper's language. */
export default function useTexts(): Texts {
  return useContext(TextsContext);
}
