/*
 * The buttons that copy a prompt for the visitor's coding agent: each copies
 * its `data-prompt` and shows, for a while, a check in place of its copy icon,
 * while its hidden label, which assistive technology reads, becomes the one
 * its `data-prompt-copied-label` holds.
 */
(() => {
  for (const copyPromptButton of document.querySelectorAll(
    ".copy-prompt-button",
  )) {
    const buttonLabel = copyPromptButton.querySelector(
      ".copy-prompt-button-label",
    );
    const copyLabel = buttonLabel.textContent;
    let restoreTimeout;
    copyPromptButton.addEventListener("click", async () => {
      await navigator.clipboard.writeText(copyPromptButton.dataset.prompt);
      buttonLabel.textContent = copyPromptButton.dataset.promptCopiedLabel;
      copyPromptButton.classList.add("copy-prompt-button-copied");
      clearTimeout(restoreTimeout);
      restoreTimeout = setTimeout(() => {
        buttonLabel.textContent = copyLabel;
        copyPromptButton.classList.remove("copy-prompt-button-copied");
      }, 2500);
    });
  }
})();
