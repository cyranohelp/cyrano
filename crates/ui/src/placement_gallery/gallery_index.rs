use crate::placement_gallery::GalleryCase;

/// The gallery's index page: every case's image, numbered, with its
/// description and its screen's size, for the developer to judge each one
/// yes or no. The images are `<name>.png` beside it.
pub(crate) fn gallery_index(gallery_cases: &[GalleryCase]) -> String {
    let figures: String = gallery_cases
        .iter()
        .enumerate()
        .map(|(index, gallery_case)| {
            format!(
                "<figure id=\"{name}\">\n<figcaption><b>{number}. {name}</b>: {description} ({width} × {height} \
                 points)</figcaption>\n<a href=\"{name}.png\"><img src=\"{name}.png\" alt=\"{name}\" \
                 loading=\"lazy\"></a>\n</figure>\n",
                number = index + 1,
                name = gallery_case.name,
                description = escaped(gallery_case.description),
                width = gallery_case.screen_size.x,
                height = gallery_case.screen_size.y,
            )
        })
        .collect();
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>Placement gallery</title>\n\
         <style>\nbody {{ font-family: system-ui, sans-serif; margin: 24px; background: #f4f5f7; }}\n\
         figure {{ margin: 0 0 40px; }}\nfigcaption {{ margin-bottom: 8px; font-size: 16px; }}\n\
         img {{ max-width: 100%; border: 1px solid #c9ced6; }}\n</style>\n</head>\n<body>\n\
         <h1>Placement gallery</h1>\n<p>Each image is the real placement and painting of the overlay and the \
         panel over a made-up screen, whose target is filled in blue. Judge each one yes or no.</p>\n\
         {figures}</body>\n</html>\n"
    )
}

/// `text` with the characters that HTML reads as markup escaped.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
