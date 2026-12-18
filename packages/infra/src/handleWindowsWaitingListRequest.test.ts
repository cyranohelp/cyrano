import { expect, it } from "vitest";
import handleWindowsWaitingListRequest from "../functions/windowsWaitingList/handleWindowsWaitingListRequest.mjs";
import type { WindowsWaitingListSignUp } from "../functions/windowsWaitingList/handleWindowsWaitingListRequest.mjs";

/** A table that keeps what it is given, in place of DynamoDB. */
function createRecordingTable(): {
  signUps: WindowsWaitingListSignUp[];
  saveSignUp: (signUp: WindowsWaitingListSignUp) => Promise<void>;
} {
  const signUps: WindowsWaitingListSignUp[] = [];
  return {
    signUps,
    saveSignUp: (signUp) => {
      signUps.push(signUp);
      return Promise.resolve();
    },
  };
}

it("saves the address and the page's language of a sign-up", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable();

  // Exercise
  const response = await handleWindowsWaitingListRequest(
    {
      requestContext: { http: { method: "POST" } },
      body: "email=anna%40example.org&language=it",
      isBase64Encoded: false,
    },
    recordingTable.saveSignUp,
  );

  // Verify
  expect(response.statusCode).toBe(204);
  expect(recordingTable.signUps).toEqual([
    { email: "anna@example.org", language: "it" },
  ]);
});

it("decodes a body that the function URL encoded in base64", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable();

  // Exercise
  await handleWindowsWaitingListRequest(
    {
      requestContext: { http: { method: "POST" } },
      body: Buffer.from("email=anna%40example.org&language=it").toString(
        "base64",
      ),
      isBase64Encoded: true,
    },
    recordingTable.saveSignUp,
  );

  // Verify
  expect(recordingTable.signUps).toEqual([
    { email: "anna@example.org", language: "it" },
  ]);
});

it("trims the spaces around the address", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable();

  // Exercise
  await handleWindowsWaitingListRequest(
    {
      requestContext: { http: { method: "POST" } },
      body: "email=++anna%40example.org+&language=it",
      isBase64Encoded: false,
    },
    recordingTable.saveSignUp,
  );

  // Verify
  expect(recordingTable.signUps).toEqual([
    { email: "anna@example.org", language: "it" },
  ]);
});

it("saves an unknown language when the language is not a code of the site", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable();

  // Exercise
  await handleWindowsWaitingListRequest(
    {
      requestContext: { http: { method: "POST" } },
      body: "email=anna%40example.org&language=Italiano",
      isBase64Encoded: false,
    },
    recordingTable.saveSignUp,
  );

  // Verify
  expect(recordingTable.signUps).toEqual([
    { email: "anna@example.org", language: "unknown" },
  ]);
});

it.each([
  ["", "no address"],
  ["anna.example.org", "no @"],
  ["anna@example", "no dot in the domain"],
  ["anna smith@example.org", "a space"],
  ["anna@example.org\nBcc: someone", "a line break"],
  [`${"a".repeat(250)}@example.org`, "more than 254 bytes"],
  [
    `${"界".repeat(81)}@example.org`,
    "more than 254 bytes in UTF-8, in fewer characters",
  ],
])("refuses %j, with %s, and saves nothing", async (email) => {
  // Setup mocks
  const recordingTable = createRecordingTable();

  // Exercise
  const response = await handleWindowsWaitingListRequest(
    {
      requestContext: { http: { method: "POST" } },
      body: new URLSearchParams({ email, language: "en" }).toString(),
      isBase64Encoded: false,
    },
    recordingTable.saveSignUp,
  );

  // Verify
  expect(response.statusCode).toBe(400);
  expect(recordingTable.signUps).toEqual([]);
});

it("saves a sign-up whose honeypot is empty, as the form posts it", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable();

  // Exercise
  await handleWindowsWaitingListRequest(
    {
      requestContext: { http: { method: "POST" } },
      body: "email=anna%40example.org&language=it&comment=",
      isBase64Encoded: false,
    },
    recordingTable.saveSignUp,
  );

  // Verify
  expect(recordingTable.signUps).toEqual([
    { email: "anna@example.org", language: "it" },
  ]);
});

it("tells a sign-up that filled the honeypot that it worked, and saves nothing", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable();

  // Exercise
  const response = await handleWindowsWaitingListRequest(
    {
      requestContext: { http: { method: "POST" } },
      body: "email=anna%40example.org&language=it&comment=Great+product",
      isBase64Encoded: false,
    },
    recordingTable.saveSignUp,
  );

  // Verify
  expect(response.statusCode).toBe(204);
  expect(recordingTable.signUps).toEqual([]);
});

it("refuses a request that is not a post, and saves nothing", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable();

  // Exercise
  const response = await handleWindowsWaitingListRequest(
    {
      requestContext: { http: { method: "GET" } },
      isBase64Encoded: false,
    },
    recordingTable.saveSignUp,
  );

  // Verify
  expect(response).toEqual({ statusCode: 405, headers: { allow: "POST" } });
  expect(recordingTable.signUps).toEqual([]);
});
