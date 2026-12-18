use cyrano_support_protocol::Nameplate;

/// A nameplate drawn from the system's random number generator, each as
/// likely: the bias of taking 64 random bits modulo 1000 is below 10⁻¹⁶.
pub(crate) fn random_nameplate() -> Nameplate {
    let mut bytes = [0; 8];
    // The server draws only what clients must not guess, and has nothing
    // better to do without randomness than stop: the system's generator
    // fails only when the platform has none.
    getrandom::fill(&mut bytes).expect("the system's random number generator failed");
    let number = u64::from_le_bytes(bytes) % u64::from(Nameplate::COUNT);
    // Below `Nameplate::COUNT`: both conversions hold.
    Nameplate::new(number as u16).expect("a number below the count of nameplates is a nameplate")
}
