//! The desktop app's overlay and panel painted offscreen, without a GPU or a
//! display: for the placement gallery, and for the benchmarks' scene images
//! of what each answer shows.

mod render_scene;
mod software_framebuffer;
mod software_textures;

pub(crate) use render_scene::render_scene;
