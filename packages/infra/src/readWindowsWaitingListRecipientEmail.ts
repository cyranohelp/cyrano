import type { App } from "aws-cdk-lib";

/**
 * Reads the address that gets the Windows waiting list's sign-ups. It is not in
 * `cdk.json`, so that it can change without a commit: the deployment passes it
 * as the context value `windowsWaitingListRecipientEmail`, from the repository
 * secret `WINDOWS_WAITING_LIST_RECIPIENT_EMAIL`.
 */
export default function readWindowsWaitingListRecipientEmail(app: App): string {
  const recipientEmail: unknown = app.node.tryGetContext(
    "windowsWaitingListRecipientEmail",
  );
  // An unset repository secret arrives as an empty string: the workflow
  // passes the context value all the same.
  if (typeof recipientEmail !== "string" || recipientEmail === "") {
    throw new Error(
      "Pass the address that gets the Windows waiting list's sign-ups as the context value windowsWaitingListRecipientEmail (`--context windowsWaitingListRecipientEmail=<address>`), as the deployment does from the repository secret WINDOWS_WAITING_LIST_RECIPIENT_EMAIL.",
    );
  }
  return recipientEmail;
}
