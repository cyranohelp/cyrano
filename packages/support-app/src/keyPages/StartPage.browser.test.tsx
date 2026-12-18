import "../supportApp.css";
import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import TextsContext from "../texts/TextsContext.ts";
import textsFor from "../texts/textsFor.ts";
import StartPage from "./StartPage.tsx";

it("goes on to the code when the helper chooses that they have one", async () => {
  // Setup SUT
  const onHaveCode = vi.fn();
  await render(
    <StartPage onHaveCode={onHaveCode} onHaveKey={vi.fn()} onBack={null} />,
  );

  // Exercise
  await page.getByRole("button", { name: "I have a code" }).click();

  // Verify
  expect(onHaveCode).toHaveBeenCalledOnce();
});

it.each(["it", "en", "lt"] as const)(
  "keeps the title on one line on a phone 375 pixels wide, in the language %s",
  async (language) => {
    // Setup SUT
    await page.viewport(375, 812);

    // Exercise
    await render(
      <TextsContext value={textsFor(language)}>
        <main className="main">
          <StartPage onHaveCode={vi.fn()} onHaveKey={vi.fn()} onBack={null} />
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
  "gives both choices one height on a phone 375 pixels wide, in the language %s",
  async (language) => {
    // Setup SUT
    await page.viewport(375, 812);

    // Exercise
    await render(
      <TextsContext value={textsFor(language)}>
        <main className="main">
          <StartPage onHaveCode={vi.fn()} onHaveKey={vi.fn()} onBack={null} />
        </main>
      </TextsContext>,
    );
    // The measures hold in the app's own font, not in the fallback that
    // shows until it loads.
    await document.fonts.ready;

    // Verify
    const [haveCodeChoice, haveKeyChoice] =
      document.querySelectorAll(".choice");
    expect(haveCodeChoice!.getBoundingClientRect().height).toBe(
      haveKeyChoice!.getBoundingClientRect().height,
    );
  },
);

it.each(["it", "en", "lt"] as const)(
  "keeps each choice's label on one line on a phone 375 pixels wide, in the language %s",
  async (language) => {
    // Setup SUT
    await page.viewport(375, 812);

    // Exercise
    await render(
      <TextsContext value={textsFor(language)}>
        <main className="main">
          <StartPage onHaveCode={vi.fn()} onHaveKey={vi.fn()} onBack={null} />
        </main>
      </TextsContext>,
    );
    // The measures hold in the app's own font, not in the fallback that
    // shows until it loads.
    await document.fonts.ready;

    // Verify
    const labelHeights = [...document.querySelectorAll(".choice-label")].map(
      (label) => label.getBoundingClientRect().height,
    );
    // One line of 20 pixels, at a line height of 1.35.
    expect(labelHeights).toEqual([27, 27]);
  },
);

it("titles the page for helping someone who uses Cyrano ", async () => {
  // Exercise
  await render(
    <StartPage onHaveCode={vi.fn()} onHaveKey={vi.fn()} onBack={null} />,
  );

  // Verify
  await expect
    .element(page.getByRole("heading"))
    .toHaveTextContent("Help someone who uses Cyrano");
});

it("goes back to the saved names when the helper came to add someone", async () => {
  // Setup SUT
  const onBack = vi.fn();
  await render(
    <StartPage onHaveCode={vi.fn()} onHaveKey={vi.fn()} onBack={onBack} />,
  );

  // Exercise
  await page.getByRole("button", { name: "Back" }).click();

  // Verify
  expect(onBack).toHaveBeenCalledOnce();
});

it("offers no way back on a first visit", async () => {
  // Exercise
  await render(
    <StartPage onHaveCode={vi.fn()} onHaveKey={vi.fn()} onBack={null} />,
  );

  // Verify
  await expect
    .element(page.getByRole("button", { name: "Back" }))
    .not.toBeInTheDocument();
});
