import { App } from "aws-cdk-lib";
import { expect, it } from "vitest";
import readWindowsWaitingListRecipientEmail from "./readWindowsWaitingListRecipientEmail.ts";

it("reads the address of the context value", () => {
  // Exercise
  const app = new App({
    context: { windowsWaitingListRecipientEmail: "waiting-list@example.com" },
  });
  const recipientEmail = readWindowsWaitingListRecipientEmail(app);

  // Verify
  expect(recipientEmail).toBe("waiting-list@example.com");
});

it.each([
  [{}, "absent"],
  [{ windowsWaitingListRecipientEmail: "" }, "empty, as an unset secret is"],
])(
  "refuses a context value that is %j, %s",
  (context: Record<string, string>, _description: string) => {
    // Exercise
    const app = new App({ context });
    const readRecipientEmail = () => readWindowsWaitingListRecipientEmail(app);

    // Verify
    expect(readRecipientEmail).toThrow(/windowsWaitingListRecipientEmail/);
  },
);
