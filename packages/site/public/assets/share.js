/*
 * The share buttons: each sends the page's address through the system's share
 * sheet. Without one, it copies the address and shows, for a while, the label
 * its `data-link-copied-label` holds.
 */
(() => {
  const pageUrl = document.querySelector('link[rel="canonical"]').href;
  for (const shareButton of document.querySelectorAll(".share-button")) {
    const buttonLabel = shareButton.querySelector(".share-button-label");
    const shareLabel = buttonLabel.textContent;
    shareButton.addEventListener("click", async () => {
      if (navigator.share) {
        try {
          await navigator.share({ title: document.title, url: pageUrl });
          return;
        } catch (error) {
          if (error.name === "AbortError") {
            return;
          }
          // A browser can refuse to share, for one in a page it does not let
          // open the sheet: copying the address still works there.
        }
      }
      await navigator.clipboard.writeText(pageUrl);
      buttonLabel.textContent = shareButton.dataset.linkCopiedLabel;
      setTimeout(() => {
        buttonLabel.textContent = shareLabel;
      }, 2500);
    });
  }
})();
