import { expect, it } from "vitest";
import sendWindowsWaitingListDigest, {
  mostSignUpsPerDigest,
} from "../functions/windowsWaitingList/sendWindowsWaitingListDigest.mjs";
import type {
  SavedWindowsWaitingListSignUp,
  WindowsWaitingListTable,
  WindowsWaitingListTopic,
} from "../functions/windowsWaitingList/sendWindowsWaitingListDigest.mjs";

/** A table over the given sign-ups, which records what it deletes. */
function createRecordingTable(savedSignUps: SavedWindowsWaitingListSignUp[]): {
  deletedEmails: string[];
  table: WindowsWaitingListTable;
} {
  const deletedEmails: string[] = [];
  return {
    deletedEmails,
    table: {
      listSignUps: (limit) => Promise.resolve(savedSignUps.slice(0, limit)),
      deleteSignUps: (emails) => {
        deletedEmails.push(...emails);
        return Promise.resolve();
      },
    },
  };
}

/** A topic that records what it publishes, its subscription confirmed or not. */
function createRecordingTopic(hasConfirmedRecipient: boolean): {
  digests: { subject: string; message: string }[];
  topic: WindowsWaitingListTopic;
} {
  const digests: { subject: string; message: string }[] = [];
  return {
    digests,
    topic: {
      hasConfirmedRecipient: () => Promise.resolve(hasConfirmedRecipient),
      publishDigest: (subject, message) => {
        digests.push({ subject, message });
        return Promise.resolve();
      },
    },
  };
}

it("emails the sign-ups, oldest first, in one digest", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable([
    {
      email: "bruno@example.org",
      language: "it",
      signedUpAt: "2026-12-12T18:00:00.000Z",
    },
    {
      email: "anna@example.org",
      language: "de",
      signedUpAt: "2026-12-11T09:00:00.000Z",
    },
  ]);
  const recordingTopic = createRecordingTopic(true);

  // Exercise
  await sendWindowsWaitingListDigest(
    recordingTable.table,
    recordingTopic.topic,
  );

  // Verify
  expect(recordingTopic.digests).toEqual([
    {
      subject: "Cyrano: Windows waiting list, 2 new",
      message: [
        "2 new on the Windows waiting list, to be told once when Cyrano runs on Windows:",
        "",
        "anna@example.org (page in de, 2026-12-11)",
        "bruno@example.org (page in it, 2026-12-12)",
        "",
        "That is all of them.",
      ].join("\n"),
    },
  ]);
});

it("deletes the sign-ups that the digest emailed", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable([
    {
      email: "anna@example.org",
      language: "de",
      signedUpAt: "2026-12-11T09:00:00.000Z",
    },
  ]);
  const recordingTopic = createRecordingTopic(true);

  // Exercise
  await sendWindowsWaitingListDigest(
    recordingTable.table,
    recordingTopic.topic,
  );

  // Verify
  expect(recordingTable.deletedEmails).toEqual(["anna@example.org"]);
});

it("emails nothing when there is no sign-up", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable([]);
  const recordingTopic = createRecordingTopic(true);

  // Exercise
  await sendWindowsWaitingListDigest(
    recordingTable.table,
    recordingTopic.topic,
  );

  // Verify
  expect(recordingTopic.digests).toEqual([]);
});

it("fails, keeping the sign-ups and emailing nothing, while nobody has confirmed the subscription", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable([
    {
      email: "anna@example.org",
      language: "de",
      signedUpAt: "2026-12-11T09:00:00.000Z",
    },
  ]);
  const recordingTopic = createRecordingTopic(false);

  // Exercise
  const sending = sendWindowsWaitingListDigest(
    recordingTable.table,
    recordingTopic.topic,
  );

  // Verify
  await expect(sending).rejects.toThrow(/nobody has confirmed/);
  expect(recordingTopic.digests).toEqual([]);
  expect(recordingTable.deletedEmails).toEqual([]);
});

it("leaves the sign-ups past the most one digest lists for the next one", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable(
    Array.from({ length: mostSignUpsPerDigest + 3 }, (_, index) => ({
      email: `person${index}@example.org`,
      language: "en",
      signedUpAt: "2026-12-11T09:00:00.000Z",
    })),
  );
  const recordingTopic = createRecordingTopic(true);

  // Exercise
  await sendWindowsWaitingListDigest(
    recordingTable.table,
    recordingTopic.topic,
  );

  // Verify
  expect(recordingTable.deletedEmails).toHaveLength(mostSignUpsPerDigest);
  expect(recordingTopic.digests[0]?.message).toMatch(
    /There may be more, in tomorrow's digest\.$/,
  );
});

it("keeps the sign-ups when the topic refuses the digest", async () => {
  // Setup mocks
  const recordingTable = createRecordingTable([
    {
      email: "anna@example.org",
      language: "de",
      signedUpAt: "2026-12-11T09:00:00.000Z",
    },
  ]);
  const refusingTopic: WindowsWaitingListTopic = {
    hasConfirmedRecipient: () => Promise.resolve(true),
    publishDigest: () => Promise.reject(new Error("SNS refused the digest.")),
  };

  // Exercise
  const sending = sendWindowsWaitingListDigest(
    recordingTable.table,
    refusingTopic,
  );

  // Verify
  await expect(sending).rejects.toThrow("SNS refused the digest.");
  expect(recordingTable.deletedEmails).toEqual([]);
});
