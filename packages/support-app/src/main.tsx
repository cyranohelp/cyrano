import "./supportApp.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import SavedNames from "./app/SavedNames.ts";
import initSupportWasm from "./generated/support-wasm/cyrano_support_wasm.js";
import relayUrl from "./relayServer/relayUrl.ts";
import SupportApp from "./SupportApp.tsx";
import chooseLanguage from "./texts/chooseLanguage.ts";
import TextsContext from "./texts/TextsContext.ts";
import textsFor from "./texts/textsFor.ts";

const rootElement = document.getElementById("root");
if (rootElement === null) {
  throw new Error("index.html has no #root.");
}
const texts = textsFor(chooseLanguage(navigator.languages));
document.documentElement.lang = texts.language;

await initSupportWasm();
createRoot(rootElement).render(
  <StrictMode>
    <TextsContext value={texts}>
      <SupportApp savedNames={new SavedNames()} relayUrl={relayUrl} />
    </TextsContext>
  </StrictMode>,
);
