// The Credential Management API's password credential, which only Chromium
// implements and TypeScript's DOM types therefore omit.

interface PasswordCredentialData {
  id: string;
  password: string;
  name?: string;
}

declare class PasswordCredential extends Credential {
  constructor(data: PasswordCredentialData);
}
