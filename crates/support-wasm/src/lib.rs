//! The support app's bindings of `cyrano-support-protocol`, built by
//! `scripts/build-support-wasm.sh <output directory>` into an ES module for
//! `wasm-bindgen --target web`: call its default export, `init()`, once
//! before anything else.
//!
//! Byte strings, such as join tokens and room messages, are strings in
//! base64url, as they travel in the relay server's messages. Contents, the
//! room messages' contents of `docs/support-protocol.md`, are JSON strings:
//! the bindings validate those they take and write those they give.
//!
//! The desktop app's side of pairing and the desktop app's role of room messages are
//! bound too, for the support app's tests, which play the desktop app.
//!
//! A binding that fails throws an `Error` whose message starts with a code,
//! then `: ` and a description, such as `wrongPairingCode: the pairing code
//! is wrong`.
//!
//! ```ts
//! class SupportKey {
//!   static generate(): SupportKey;
//!   static fromText(text: string): SupportKey; // invalidSupportKeyText
//!   toText(): string;
//!   free(): void;
//! }
//! type Role = "desktopApp" | "supportApp";
//! class RoomKeys {
//!   constructor(supportKey: SupportKey);
//!   joinToken(): string;
//!   seal(senderRole: Role, content: string): string; // invalidRole, invalidContent
//!   open(recipientRole: Role, message: string): string; // invalidRole, cannotDecrypt, invalidContent
//!   free(): void;
//! }
//! class SupportAppPairing {
//!   constructor(pairingCode: string); // invalidPairingCode
//!   nameplate(): string;
//!   receive(payload: string): SupportAppPairingStep; // wrongPairingCode, unexpectedStep, invalidPayload
//!   free(): void;
//! }
//! class SupportAppPairingStep {
//!   readonly kind: SupportAppPairingStepKind;
//!   readonly payload: string;
//!   readonly supportKeyText: string | undefined;
//!   readonly userName: string | undefined;
//!   readonly userPhoto: string | undefined;
//!   free(): void;
//! }
//! type SupportAppPairingStepKind = "send" | "keyReceived";
//! class DesktopAppPairing {
//!   constructor(nameplate: string, supportKey: SupportKey, userName: string, userPhoto?: string); // invalidNameplate, invalidUserName, invalidUserPhoto
//!   pairingCode(): string;
//!   startPayload(): string;
//!   receive(payload: string): DesktopAppPairingStep; // wrongPairingCode, unexpectedStep, invalidPayload
//!   free(): void;
//! }
//! class DesktopAppPairingStep {
//!   readonly kind: DesktopAppPairingStepKind;
//!   readonly payload: string | undefined;
//!   free(): void;
//! }
//! type DesktopAppPairingStepKind = "send" | "keyReceived";
//! function newHelperCallId(): string;
//! ```

mod desktop_app_pairing;
mod desktop_app_pairing_step;
mod desktop_app_pairing_step_kind;
mod js_error;
mod new_helper_call_id;
mod pairing_js_error;
mod role;
mod room_keys;
mod support_app_pairing;
mod support_app_pairing_step;
mod support_app_pairing_step_kind;
mod support_key;

pub use desktop_app_pairing::DesktopAppPairing;
pub use desktop_app_pairing_step::DesktopAppPairingStep;
pub use desktop_app_pairing_step_kind::DesktopAppPairingStepKind;
pub use new_helper_call_id::new_helper_call_id;
pub use role::Role;
pub use room_keys::RoomKeys;
pub use support_app_pairing::SupportAppPairing;
pub use support_app_pairing_step::SupportAppPairingStep;
pub use support_app_pairing_step_kind::SupportAppPairingStepKind;
pub use support_key::SupportKey;
