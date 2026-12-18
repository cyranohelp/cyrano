// On Linux, libwebrtc's screen capture through the desktop portal calls GIO,
// GObject and GLib, which webrtc-sys compiles against but leaves every binary
// to link: the desktop app has them through GTK, but this crate's tests and
// example would not.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return;
    }
    for library_name in ["gio-2.0", "gobject-2.0", "glib-2.0"] {
        if let Err(error) = pkg_config::probe_library(library_name) {
            panic!("libwebrtc needs {library_name}, which pkg-config does not find: {error}");
        }
    }
}
