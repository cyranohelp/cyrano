import { describe, expect, it } from "vitest";
import sameWords from "./sameWords.ts";

describe("sameWords", () => {
  it("accepts a transcript that differs only in punctuation and capitals", () => {
    // Exercise and verify
    expect(
      sameWords(
        "Click Attach. It's the button with the paperclip.",
        "click attach, it's the button with the paperclip",
      ),
    ).toBe(true);
  });

  it("accepts a transcript that writes email with a hyphen", () => {
    // Exercise and verify
    expect(
      sameWords("Elle s’ajoute à l’e-mail.", "Elle s'ajoute à l'email."),
    ).toBe(true);
  });

  it("accepts a homophone one letter and an accent apart", () => {
    // Exercise and verify
    expect(sameWords("La photo de la mer.", "La photo de la mère.")).toBe(true);
  });

  it("rejects a transcript with a word added", () => {
    // Exercise and verify
    expect(
      sameWords(
        "How do I attach a photo to this email?",
        "Oh, how do I attach a photo to this email?",
      ),
    ).toBe(false);
  });

  it("rejects a word two letters apart", () => {
    // Exercise and verify
    expect(
      sameWords("Kaip prisegti nuotrauką?", "Kaip prisiekti nuotrauką?"),
    ).toBe(false);
  });
});
