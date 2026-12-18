use cyrano_configuration::HelperId;

/// What the user asked of the helpers page in a frame, done once it
/// is drawn.
pub(crate) enum HelpersAction {
    StartAdding,
    StartEditing {
        helper_id: HelperId,
    },
    CancelDraft,
    PickPhoto,
    SaveDraft,
    AddWithPairingCode,
    GeneratePairingCode {
        helper_id: HelperId,
    },
    ClosePairingCode,
    Remove {
        helper_id: HelperId,
    },
    /// Picks the photo of the user's own row.
    PickUserPhoto,
    SaveUserProfile,
}
