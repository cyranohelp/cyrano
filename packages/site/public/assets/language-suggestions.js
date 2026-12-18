// The suggestion of the visitor's language on the English home page. The text
// the visitor sees lives in the page, never here.

const DISMISSED_SUGGESTION_KEY = "cyrano-language-suggestion-dismissed";

function suggestedLanguage(availableLanguages) {
  for (const preferredLanguage of navigator.languages || [navigator.language]) {
    const primaryLanguage = (preferredLanguage || "")
      .toLowerCase()
      .split("-")[0];
    if (primaryLanguage === "en") {
      return null;
    }
    if (availableLanguages.includes(primaryLanguage)) {
      return primaryLanguage;
    }
  }
  return null;
}

function readDismissal() {
  try {
    return localStorage.getItem(DISMISSED_SUGGESTION_KEY) === "true";
  } catch {
    // Storage is blocked, as in some private windows: the suggestion just shows again.
    return false;
  }
}

function storeDismissal() {
  try {
    localStorage.setItem(DISMISSED_SUGGESTION_KEY, "true");
  } catch {
    // Storage is blocked: nothing to remember.
  }
}

function setUpLanguageSuggestions(languageSuggestions) {
  if (readDismissal()) {
    return;
  }
  const availableLanguages = languageSuggestions.map(
    (suggestion) => suggestion.dataset.suggestLanguage,
  );
  const language = suggestedLanguage(availableLanguages);
  const languageSuggestion = languageSuggestions.find(
    (suggestion) => suggestion.dataset.suggestLanguage === language,
  );
  if (!languageSuggestion) {
    return;
  }
  languageSuggestion.hidden = false;
  languageSuggestion.querySelector("button").addEventListener("click", () => {
    languageSuggestion.hidden = true;
    storeDismissal();
  });
}

setUpLanguageSuggestions([
  ...document.querySelectorAll("[data-suggest-language]"),
]);
