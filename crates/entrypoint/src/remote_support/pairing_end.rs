use cyrano_support_protocol::SupportKey;

/// How a pairing ended.
pub(crate) enum PairingEnd {
    /// The support app received `support_key`.
    KeyReceived { support_key: SupportKey },
    /// The support app closed the nameplate before receiving the key: the
    /// support key's box did not open for it, as with a wrong pairing code,
    /// or it left. The nameplate closes alike for both, so the desktop app
    /// cannot tell them apart.
    WrongPairingCode,
    /// The pairing code's 10 minutes ran out.
    Expired,
    /// The caller cancelled the pairing.
    Cancelled,
}
