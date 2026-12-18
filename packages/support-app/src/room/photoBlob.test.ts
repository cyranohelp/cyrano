import { expect, it } from "vitest";
import photoBlob from "./photoBlob.ts";

it("decodes a photo's base64url text into its bytes", async () => {
  // Exercise
  const blob = photoBlob("_9j_4A");

  // Verify
  expect([...new Uint8Array(await blob.arrayBuffer())]).toEqual([
    0xff, 0xd8, 0xff, 0xe0,
  ]);
});
