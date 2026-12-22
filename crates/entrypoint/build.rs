//! On Windows, embeds in the desktop app's executable its manifest, its icon
//! and its version information, as resources: the manifest makes the process
//! aware of each display's DPI from its start, which the overlay and the
//! screenshots need to share the display's own pixels, the icon shows in
//! Explorer and the taskbar, and the version information names it Cyrano in
//! the startup apps of Windows's Settings, rather than by its file's name,
//! with Cyrano as its publisher, as the setup program names it. The icon is
//! made from the desktop app's own PNGs at each build.

use std::path::{Path, PathBuf};

/// The icon's images, each a PNG, which Windows reads since Vista: one per
/// size that Explorer and the taskbar show, up to 256 pixels.
const ICON_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn main() {
    let manifest_path = Path::new("../../assets/windows/cyrano.manifest");
    let icons_directory = Path::new("../../assets/icons");
    println!("cargo:rerun-if-changed={}", manifest_path.display());
    for size in ICON_SIZES {
        println!("cargo:rerun-if-changed={}", icon_path(icons_directory, size).display());
    }
    // Built on Windows only, where the resource compiler is.
    #[cfg(windows)]
    embed_windows_resources(manifest_path, icons_directory);
}

fn icon_path(icons_directory: &Path, size: u32) -> PathBuf {
    icons_directory.join(format!("cyrano-icon-{size}.png"))
}

/// Writes the icon and the resource script in `OUT_DIR`, and has the
/// resource compiler of the Windows SDK compile them into the executable,
/// when it is built for Windows.
#[cfg(windows)]
fn embed_windows_resources(manifest_path: &Path, icons_directory: &Path) {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() != "windows" {
        return;
    }
    let out_directory = PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let icon_file = out_directory.join("cyrano.ico");
    std::fs::write(&icon_file, icon(icons_directory)).expect("the icon is written in OUT_DIR");
    let version = std::env::var("CARGO_PKG_VERSION").expect("cargo sets CARGO_PKG_VERSION");
    let manifest_file = std::path::absolute(manifest_path).expect("the manifest's path is made absolute");
    let resource_script_file = out_directory.join("cyrano.rc");
    std::fs::write(&resource_script_file, resource_script(&icon_file, &manifest_file, &version))
        .expect("the resource script is written in OUT_DIR");
    embed_resource::compile(&resource_script_file, embed_resource::NONE)
        .manifest_required()
        .expect("the resource compiler compiles the desktop app's resources");
}

/// An icon file of the PNGs of every size: its header, a directory entry per
/// image, then the images.
#[cfg(windows)]
fn icon(icons_directory: &Path) -> Vec<u8> {
    let images: Vec<Vec<u8>> = ICON_SIZES
        .iter()
        .map(|&size| std::fs::read(icon_path(icons_directory, size)).expect("the icon's PNG of each size exists"))
        .collect();
    let mut icon = Vec::new();
    // Reserved, an icon, how many images.
    for field in [0u16, 1, ICON_SIZES.len() as u16] {
        icon.extend_from_slice(&field.to_le_bytes());
    }
    let mut image_offset = 6 + 16 * images.len();
    for (&size, image) in ICON_SIZES.iter().zip(&images) {
        // A side of 256 pixels is written 0, as one byte cannot hold it.
        let side = u8::try_from(size).unwrap_or(0);
        icon.extend_from_slice(&[side, side, 0, 0]);
        // One plane, 32 bits per pixel.
        icon.extend_from_slice(&1u16.to_le_bytes());
        icon.extend_from_slice(&32u16.to_le_bytes());
        icon.extend_from_slice(&(image.len() as u32).to_le_bytes());
        icon.extend_from_slice(&(image_offset as u32).to_le_bytes());
        image_offset += image.len();
    }
    for image in images {
        icon.extend_from_slice(&image);
    }
    icon
}

/// The resource script: the application's icon, its manifest, which Windows
/// reads as the process starts, and its version information, in US English.
#[cfg(windows)]
fn resource_script(icon_file: &Path, manifest_file: &Path, version: &str) -> String {
    let quoted = |path: &Path| format!("\"{}\"", path.display().to_string().replace('\\', "\\\\"));
    let mut numbers = version.split(['.', '-']).map(|number| number.parse::<u16>().unwrap_or(0));
    let (major, minor, patch) = (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0), numbers.next().unwrap_or(0));
    let version_numbers = format!("{major},{minor},{patch},0");
    let (icon, manifest) = (quoted(icon_file), quoted(manifest_file));
    // 24 is the manifest's resource type, and 1 the process's manifest;
    // 0x40004 is Windows NT's 32-bit API, and 1 an application.
    format!(
        "1 ICON {icon}\n\
         1 24 {manifest}\n\
         1 VERSIONINFO\n\
         FILEVERSION {version_numbers}\n\
         PRODUCTVERSION {version_numbers}\n\
         FILEFLAGSMASK 0x3F\n\
         FILEFLAGS 0\n\
         FILEOS 0x40004\n\
         FILETYPE 1\n\
         FILESUBTYPE 0\n\
         BEGIN\n\
         \x20 BLOCK \"StringFileInfo\"\n\
         \x20 BEGIN\n\
         \x20   BLOCK \"040904B0\"\n\
         \x20   BEGIN\n\
         \x20     VALUE \"CompanyName\", \"Cyrano\"\n\
         \x20     VALUE \"FileDescription\", \"Cyrano\"\n\
         \x20     VALUE \"FileVersion\", \"{version}\"\n\
         \x20     VALUE \"InternalName\", \"cyrano\"\n\
         \x20     VALUE \"OriginalFilename\", \"Cyrano.exe\"\n\
         \x20     VALUE \"ProductName\", \"Cyrano\"\n\
         \x20     VALUE \"ProductVersion\", \"{version}\"\n\
         \x20   END\n\
         \x20 END\n\
         \x20 BLOCK \"VarFileInfo\"\n\
         \x20 BEGIN\n\
         \x20   VALUE \"Translation\", 0x409, 1200\n\
         \x20 END\n\
         END\n"
    )
}
