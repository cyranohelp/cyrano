// The benchmarks page's tables, copy buttons and eval cases. A table sorts by
// the column whose title is clicked, best first, and the other way at a
// second click. A copy button copies a model's ID. The eval cases show the
// case picked in the tree, and a case's buttons step through its screens. An
// answer's row, once pressed, shows what the desktop app shows for it.
// Everything it shows is in the page.
(() => {
  for (const table of document.querySelectorAll("[data-sortable-table]")) {
    const body = table.querySelector("tbody");
    for (const button of table.querySelectorAll("[data-sort-key]")) {
      button.addEventListener("click", () => {
        const heading = button.closest("th");
        const key = button.dataset.sortKey;
        const highestBest = button.hasAttribute("data-highest-best");
        // The first click sorts best first; a second click reverses.
        const bestFirst = highestBest ? "descending" : "ascending";
        const otherWay = highestBest ? "ascending" : "descending";
        const order =
          heading.getAttribute("aria-sort") === bestFirst
            ? otherWay
            : bestFirst;
        for (const otherHeading of table.querySelectorAll("th[aria-sort]")) {
          otherHeading.setAttribute("aria-sort", "none");
        }
        heading.setAttribute("aria-sort", order);
        const rows = [...body.querySelectorAll("tr")];
        const value = (row) => row.getAttribute(`data-sort-${key}`);
        rows.sort((a, b) => {
          // A row without a value goes last, whichever the order.
          if (value(a) === "" || value(b) === "") {
            return (value(a) === "") - (value(b) === "");
          }
          const difference = Number(value(a)) - Number(value(b));
          return order === "ascending" ? difference : -difference;
        });
        rows.forEach((row, index) => {
          body.append(row);
          const rank = row.querySelector("[data-rank]");
          if (rank) {
            rank.textContent = String(index + 1);
          }
        });
      });
    }
  }

  // Each copy button copies its `data-model-id` and shows, for a while, a
  // check in place of its copy icon, while its label becomes the one its
  // `data-copied-label` holds.
  for (const copyButton of document.querySelectorAll("[data-model-id]")) {
    const buttonLabel = copyButton.querySelector("[data-copy-label]");
    const copyLabel = buttonLabel.textContent;
    let restoreTimeout;
    copyButton.addEventListener("click", async () => {
      await navigator.clipboard.writeText(copyButton.dataset.modelId);
      buttonLabel.textContent = copyButton.dataset.copiedLabel;
      copyButton.toggleAttribute("data-copied", true);
      clearTimeout(restoreTimeout);
      restoreTimeout = setTimeout(() => {
        buttonLabel.textContent = copyLabel;
        copyButton.toggleAttribute("data-copied", false);
      }, 2500);
    });
  }

  const evalCases = document.querySelector("[data-eval-cases]");
  if (!evalCases) {
    return;
  }
  const caseButtons = [...evalCases.querySelectorAll("[data-case]")];
  const panels = [...evalCases.querySelectorAll("[data-case-panel]")];

  for (const caseButton of caseButtons) {
    caseButton.addEventListener("click", () => {
      for (const otherCaseButton of caseButtons) {
        otherCaseButton.setAttribute(
          "aria-pressed",
          String(otherCaseButton === caseButton),
        );
      }
      for (const panel of panels) {
        panel.hidden = panel.dataset.casePanel !== caseButton.dataset.case;
      }
    });
  }

  for (const panel of panels) {
    // The case's screens, one at a time: the screen, what brought it, and
    // its answers.
    const screenButtons = [...panel.querySelectorAll("[data-turn]")];
    for (const screenButton of screenButtons) {
      screenButton.addEventListener("click", () => {
        for (const otherScreenButton of screenButtons) {
          otherScreenButton.setAttribute(
            "aria-pressed",
            String(otherScreenButton === screenButton),
          );
        }
        for (const turnPart of panel.querySelectorAll("[data-turn-panel]")) {
          turnPart.hidden =
            turnPart.dataset.turnPanel !== screenButton.dataset.turn;
        }
      });
    }

    // Each screen's answers: the scene image of the pressed row shows.
    for (const answerRows of panel.querySelectorAll(
      ".benchmarks-answer-rows",
    )) {
      const screen = panel.querySelector(
        `.benchmarks-screen[data-turn-panel="${answerRows.dataset.turnPanel}"]`,
      );
      const sceneImages = [...screen.querySelectorAll("[data-scene-image]")];
      const rows = [...answerRows.querySelectorAll("[data-scene-image-row]")];
      const showSceneImage = (sceneImageName) => {
        for (const sceneImage of sceneImages) {
          sceneImage.hidden = sceneImage.dataset.sceneImage !== sceneImageName;
        }
      };
      for (const row of rows) {
        row.addEventListener("click", () => {
          for (const otherRow of rows) {
            otherRow.setAttribute("aria-pressed", String(otherRow === row));
          }
          showSceneImage(row.dataset.sceneImageRow);
        });
      }
    }
  }
})();
