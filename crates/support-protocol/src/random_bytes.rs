/// `N` bytes from the system's random number generator: the operating
/// system's, or `crypto.getRandomValues` in a browser.
pub(crate) fn random_bytes<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    // Without randomness no key, nonce or code is safe to use, and there is
    // nothing better to do than stop; the system's generator fails only when
    // the platform has none at all.
    getrandom::fill(&mut bytes).expect("the system's random number generator failed");
    bytes
}
