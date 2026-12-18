//! Remote support on the user's side: pairing with the helpers in the
//! settings window, and the paired helpers with whom
//! `cyrano-libwebrtc-helper-call-receiver` opens remote support
//! sessions.

pub(crate) mod configured_helper_list;
pub(crate) mod configured_paired_helpers;
pub(crate) mod configured_user_profile;
pub(crate) mod pair_support_key;
pub(crate) mod pairing_end;
pub(crate) mod relay_pairing;
pub(crate) mod relay_url;
