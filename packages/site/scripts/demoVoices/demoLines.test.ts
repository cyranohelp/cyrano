import { describe, expect, it } from "vitest";
import demoLines from "./demoLines.ts";

describe("demoLines", () => {
  it("says a request broken into lines as one line", () => {
    // Exercise
    const lines = demoLines({
      request: "How do I attach a\nphoto to this email?",
      guideDemo: {
        desktopApp: {
          firstStep: { title: "Click Attach", text: "It's the paperclip." },
          secondStep: {
            title: "Double-click the photo",
            text: "That adds it.",
          },
          done: "Done!",
          doneDetail: "The photo is attached.",
        },
      },
      scamDemo: {
        request: "Do I really have\nto pay this fine?",
        desktopApp: { title: "Don't pay or reply", text: "It's a scam." },
      },
      errorDemo: {
        request: "What does this\nmessage mean?",
        desktopApp: {
          title: "Your printer isn't connected",
          text: "Check it.",
        },
      },
      remoteSupportDemo: {
        request: "Laura, the writing is tiny.\nHow do I make it bigger?",
        reply: "Sure, Dad, click here.",
      },
    });

    // Verify
    expect(
      lines.find(
        (line) => line.demoName === "guide" && line.clipName === "request",
      )?.text,
    ).toBe("How do I attach a photo to this email?");
  });

  it("says a step's title as a sentence, then its text", () => {
    // Exercise
    const lines = demoLines({
      request: "How do I attach a\nphoto to this email?",
      guideDemo: {
        desktopApp: {
          firstStep: {
            title: "Click Attach",
            text: "It's the button with the paperclip.",
          },
          secondStep: {
            title: "Double-click the photo",
            text: "That adds it.",
          },
          done: "Done!",
          doneDetail: "The photo is attached.",
        },
      },
      scamDemo: {
        request: "Do I really have\nto pay this fine?",
        desktopApp: { title: "Don't pay or reply", text: "It's a scam." },
      },
      errorDemo: {
        request: "What does this\nmessage mean?",
        desktopApp: {
          title: "Your printer isn't connected",
          text: "Check it.",
        },
      },
      remoteSupportDemo: {
        request: "Laura, the writing is tiny.\nHow do I make it bigger?",
        reply: "Sure, Dad, click here.",
      },
    });

    // Verify
    expect(
      lines.find(
        (line) => line.demoName === "guide" && line.clipName === "first-step",
      )?.text,
    ).toBe("Click Attach. It's the button with the paperclip.");
  });

  it("keeps the punctuation that ends an indication's title", () => {
    // Exercise
    const lines = demoLines({
      request: "How do I attach a\nphoto to this email?",
      guideDemo: {
        desktopApp: {
          firstStep: { title: "Click Attach", text: "It's the paperclip." },
          secondStep: {
            title: "Double-click the photo",
            text: "That adds it.",
          },
          done: "Done!",
          doneDetail: "The photo is attached.",
        },
      },
      scamDemo: {
        request: "Do I really have\nto pay this fine?",
        desktopApp: { title: "Pay this fine?", text: "No, it's a scam." },
      },
      errorDemo: {
        request: "What does this\nmessage mean?",
        desktopApp: {
          title: "Your printer isn't connected",
          text: "Check it.",
        },
      },
      remoteSupportDemo: {
        request: "Laura, the writing is tiny.\nHow do I make it bigger?",
        reply: "Sure, Dad, click here.",
      },
    });

    // Verify
    expect(
      lines.find(
        (line) => line.demoName === "scam" && line.clipName === "caution",
      )?.text,
    ).toBe("Pay this fine? No, it's a scam.");
  });
});
