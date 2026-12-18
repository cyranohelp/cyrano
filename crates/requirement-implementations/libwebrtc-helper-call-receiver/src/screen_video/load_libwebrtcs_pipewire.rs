unsafe extern "C" {
    /// `webrtc::InitializePipeWire()`, which loads libwebrtc's stubs of
    /// PipeWire's functions, once, and says whether they loaded: a C++
    /// function without arguments, which C's calling convention calls alike.
    #[link_name = "_ZN6webrtc18InitializePipeWireEv"]
    fn initialize_pipewire() -> bool;
}

/// Loads PipeWire's functions into libwebrtc's stubs of them. libwebrtc
/// defines PipeWire's functions itself, as stubs that call nothing until it
/// loads the library, for its own capturer under Wayland; the linker binds
/// every call of the process to them, those of the screen cast through the
/// pipewire crate too, which would call a null pointer. Loading again does
/// nothing.
pub(crate) fn load_libwebrtcs_pipewire() {
    // SAFETY: the function takes nothing, and returns a bool.
    if !unsafe { initialize_pipewire() } {
        eprintln!("cyrano: libwebrtc did not load PipeWire");
    }
}
