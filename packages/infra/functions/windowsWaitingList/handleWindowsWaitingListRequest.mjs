// What the Windows waiting list's sign-up function answers, apart from
// DynamoDB, so that the tests give it their own table. The site's form posts
// the visitor's email address and the language of its page, form-encoded:
// with scripts, through `fetch`; without, as the form's own submission, which
// a 204 leaves on the page.

/**
 * The longest address that SMTP delivers: 254 bytes, in UTF-8, which keeps the
 * daily digest within what SNS takes.
 */
const longestEmailLength = 254;

/**
 * An address with something before and after its `@`, and a dot in its domain,
 * without spaces or line breaks, which would let a visitor write lines of their
 * own into the digest that lists it. Whether it receives mail is learnt only by
 * writing to it.
 */
const emailPattern = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

/** A language code of the site, such as `it`. */
const languagePattern = /^[a-z]{2}$/;

/**
 * @typedef {object} FunctionUrlEvent
 * @property {{ http: { method: string } }} requestContext
 * @property {string} [body]
 * @property {boolean} isBase64Encoded
 */

/**
 * @typedef {object} FunctionUrlResponse
 * @property {number} statusCode
 * @property {Record<string, string>} [headers]
 * @property {string} [body]
 */

/**
 * @typedef {object} WindowsWaitingListSignUp
 * @property {string} email
 * @property {string} language The page's language, or `unknown`.
 */

/**
 * Checks a sign-up and saves it until the next digest. It logs nothing: the
 * address is personal data.
 *
 * @param {FunctionUrlEvent} event
 * @param {(signUp: WindowsWaitingListSignUp) => Promise<void>} saveSignUp
 * @returns {Promise<FunctionUrlResponse>}
 */
export default async function handleWindowsWaitingListRequest(
  event,
  saveSignUp,
) {
  if (event.requestContext.http.method !== "POST") {
    return { statusCode: 405, headers: { allow: "POST" } };
  }
  const body =
    event.body === undefined
      ? ""
      : event.isBase64Encoded
        ? Buffer.from(event.body, "base64").toString("utf8")
        : event.body;
  const fields = new URLSearchParams(body);
  // The form's honeypot, a field that people never see or reach, and that
  // browsers do not fill for them: a bot that fills every field fills it too.
  // It is told that it worked, so that it learns nothing, and its sign-up goes
  // nowhere.
  if ((fields.get("comment") ?? "") !== "") {
    return { statusCode: 204 };
  }
  const email = (fields.get("email") ?? "").trim();
  if (
    Buffer.byteLength(email) > longestEmailLength ||
    !emailPattern.test(email)
  ) {
    return {
      statusCode: 400,
      headers: { "content-type": "text/plain; charset=utf-8" },
      body: "Not an email address.",
    };
  }
  const language = fields.get("language") ?? "";
  await saveSignUp({
    email,
    language: languagePattern.test(language) ? language : "unknown",
  });
  return { statusCode: 204 };
}
