import "../supportApp.css";
import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import TextsContext from "../texts/TextsContext.ts";
import textsFor from "../texts/textsFor.ts";
import SavedNamesPage from "./SavedNamesPage.tsx";

it("lists the saved names, then adding someone new", async () => {
  // Exercise
  await render(
    <SavedNamesPage
      savedNames={[
        { name: "Rosa", userPhoto: null },
        { name: "Marco", userPhoto: null },
      ]}
      onChoose={vi.fn()}
      onAdd={vi.fn()}
    />,
  );

  // Verify
  const choiceLabels = [...document.querySelectorAll(".choice-label")].map(
    (choiceLabel) => choiceLabel.textContent,
  );
  expect(choiceLabels).toEqual(["Rosa", "Marco", "Add someone new"]);
});

it("asks whom the helper wants to help", async () => {
  // Exercise
  await render(
    <SavedNamesPage
      savedNames={[{ name: "Rosa", userPhoto: null }]}
      onChoose={vi.fn()}
      onAdd={vi.fn()}
    />,
  );

  // Verify
  await expect
    .element(page.getByRole("heading"))
    .toHaveTextContent("Who do you want to help?");
});

it("goes on to unlock under the saved name that the helper chooses", async () => {
  // Setup SUT
  const onChoose = vi.fn();
  await render(
    <SavedNamesPage
      savedNames={[
        { name: "Rosa", userPhoto: null },
        { name: "Marco", userPhoto: null },
      ]}
      onChoose={onChoose}
      onAdd={vi.fn()}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Marco" }).click();

  // Verify
  expect(onChoose).toHaveBeenCalledWith("Marco");
});

it("goes on to the two ways in when the helper adds someone new", async () => {
  // Setup SUT
  const onAdd = vi.fn();
  await render(
    <SavedNamesPage
      savedNames={[{ name: "Rosa", userPhoto: null }]}
      onChoose={vi.fn()}
      onAdd={onAdd}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Add someone new" }).click();

  // Verify
  expect(onAdd).toHaveBeenCalledOnce();
});

it.each([
  ["it", 375, 812],
  ["en", 375, 812],
  ["lt", 375, 812],
  ["it", 1280, 800],
  ["en", 1280, 800],
  ["lt", 1280, 800],
] as const)(
  "gives the saved names and adding someone one height, in the language %s, %i pixels wide",
  async (language, viewportWidth, viewportHeight) => {
    // Setup SUT
    await page.viewport(viewportWidth, viewportHeight);

    // Exercise
    await render(
      <TextsContext value={textsFor(language)}>
        <main className="main">
          <SavedNamesPage
            savedNames={[
              { name: "Rosa", userPhoto: null },
              { name: "Marco", userPhoto: null },
              { name: "Zia Rita", userPhoto: null },
            ]}
            onChoose={vi.fn()}
            onAdd={vi.fn()}
          />
        </main>
      </TextsContext>,
    );
    // The measures hold in the app's own font, not in the fallback that
    // shows until it loads.
    await document.fonts.ready;

    // Verify
    const choiceHeights = [...document.querySelectorAll(".choice")].map(
      (choice) => choice.getBoundingClientRect().height,
    );
    expect(choiceHeights).toHaveLength(4);
    expect(new Set(choiceHeights).size).toBe(1);
  },
);

it.each(["it", "en", "lt"] as const)(
  "keeps the title on one line on a phone 375 pixels wide, in the language %s",
  async (language) => {
    // Setup SUT
    await page.viewport(375, 812);

    // Exercise
    await render(
      <TextsContext value={textsFor(language)}>
        <main className="main">
          <SavedNamesPage
            savedNames={[{ name: "Rosa", userPhoto: null }]}
            onChoose={vi.fn()}
            onAdd={vi.fn()}
          />
        </main>
      </TextsContext>,
    );
    // The measures hold in the app's own font, not in the fallback that
    // shows until it loads.
    await document.fonts.ready;

    // Verify
    const title = document.querySelector(".title")!;
    expect(title.scrollWidth).toBeLessThanOrEqual(title.clientWidth);
  },
);

it.each(["it", "en", "lt"] as const)(
  "keeps adding someone on one line on a phone 375 pixels wide, in the language %s",
  async (language) => {
    // Setup SUT
    await page.viewport(375, 812);

    // Exercise
    await render(
      <TextsContext value={textsFor(language)}>
        <main className="main">
          <SavedNamesPage
            savedNames={[{ name: "Rosa", userPhoto: null }]}
            onChoose={vi.fn()}
            onAdd={vi.fn()}
          />
        </main>
      </TextsContext>,
    );
    // The measures hold in the app's own font, not in the fallback that
    // shows until it loads.
    await document.fonts.ready;

    // Verify
    const addSomeoneLabel = [...document.querySelectorAll(".choice-label")].at(
      -1,
    )!;
    // One line of 20 pixels, at a line height of 1.35.
    expect(addSomeoneLabel.getBoundingClientRect().height).toBe(27);
  },
);
