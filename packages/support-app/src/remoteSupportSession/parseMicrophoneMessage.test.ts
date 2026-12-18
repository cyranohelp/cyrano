import { expect, it } from "vitest";
import parseMicrophoneMessage from "./parseMicrophoneMessage.ts";

it("parses the user's microphone turned off", () => {
  // Exercise
  const microphoneMessage = parseMicrophoneMessage('{"on":false}');

  // Verify
  expect(microphoneMessage).toEqual({ on: false });
});

it.each([
  { description: "text that is not JSON", data: "off" },
  { description: "a state that is not a boolean", data: '{"on":"false"}' },
  { description: "an object without the state", data: '{"muted":true}' },
  { description: "a state with another field", data: '{"on":true,"x":1}' },
  { description: "an array", data: "[true]" },
  { description: "null", data: "null" },
  { description: "binary data", data: new ArrayBuffer(4) },
])("refuses $description", ({ data }) => {
  // Exercise
  const microphoneMessage = parseMicrophoneMessage(data);

  // Verify
  expect(microphoneMessage).toBeNull();
});
