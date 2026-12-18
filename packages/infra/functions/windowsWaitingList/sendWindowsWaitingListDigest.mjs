// The Windows waiting list's daily digest, apart from DynamoDB and SNS, so
// that the tests give it their own table and topic: one email with the
// sign-ups saved since the last one, which then leave the table. However many
// sign-ups a day brings, a bot's included, the recipient gets one email.

/**
 * The most sign-ups one digest lists: the rest wait for the next day's. SNS
 * takes messages of 256 KB at most, and an address takes 254 bytes at most.
 */
export const mostSignUpsPerDigest = 500;

/**
 * @typedef {object} SavedWindowsWaitingListSignUp
 * @property {string} email
 * @property {string} language The page's language, or `unknown`.
 * @property {string} signedUpAt When it was saved, in ISO 8601.
 */

/**
 * @typedef {object} WindowsWaitingListTable
 * @property {(limit: number) => Promise<SavedWindowsWaitingListSignUp[]>} listSignUps
 *   Up to `limit` of the saved sign-ups, in no order.
 * @property {(emails: string[]) => Promise<void>} deleteSignUps
 */

/**
 * @typedef {object} WindowsWaitingListTopic
 * @property {() => Promise<boolean>} hasConfirmedRecipient Whether the topic's
 *   subscription is confirmed: SNS takes what it cannot deliver all the same.
 * @property {(subject: string, message: string) => Promise<void>} publishDigest
 */

/**
 * Emails the saved sign-ups, oldest first, and deletes them once the topic took
 * the email. Nothing is sent, or deleted, while there is no sign-up. While
 * nobody has confirmed the subscription, the sign-ups wait for a later day, and
 * it fails, so that the function's alarm tells the developer.
 *
 * @param {WindowsWaitingListTable} table
 * @param {WindowsWaitingListTopic} topic
 * @returns {Promise<void>}
 */
export default async function sendWindowsWaitingListDigest(table, topic) {
  const signUps = await table.listSignUps(mostSignUpsPerDigest);
  if (signUps.length === 0) {
    return;
  }
  if (!(await topic.hasConfirmedRecipient())) {
    throw new Error(
      `${signUps.length} sign-ups of the Windows waiting list are waiting, but nobody has confirmed the subscription of its topic.`,
    );
  }
  const sortedSignUps = signUps.toSorted((first, second) =>
    first.signedUpAt.localeCompare(second.signedUpAt),
  );
  const lines = sortedSignUps.map(
    ({ email, language, signedUpAt }) =>
      `${email} (page in ${language}, ${signedUpAt.slice(0, 10)})`,
  );
  await topic.publishDigest(
    `Cyrano: Windows waiting list, ${signUps.length} new`,
    [
      `${signUps.length} new on the Windows waiting list, to be told once when Cyrano runs on Windows:`,
      "",
      ...lines,
      "",
      signUps.length === mostSignUpsPerDigest
        ? "There may be more, in tomorrow's digest."
        : "That is all of them.",
    ].join("\n"),
  );
  await table.deleteSignUps(sortedSignUps.map(({ email }) => email));
}
