use crate::PairingProgress;

/// One pairing, as [`crate::HelperList::pair`]
/// started it. Dropping it cancels the pairing, which closes its nameplate:
/// nothing is saved then.
pub trait Pairing: Send {
    /// Where the pairing has got to. It never blocks: the window asks on
    /// every frame while the page shows it.
    fn progress(&self) -> PairingProgress;
}
