/// How a guidance model gives a target, which depends on what its provider
/// trained it on: the instructions, the schema and the query's text say it,
/// and the parsing of the answer reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetConvention {
    /// A rectangle in the pixels of the image sent, whose size each query
    /// states: OpenAI's models.
    ImagePixels,
    /// A rectangle in thousandths of the image's width and height, whatever
    /// its size: Gemini's models, which give boxes so even when asked for
    /// pixels.
    Thousandths,
}

impl TargetConvention {
    /// The instructions' sentence on targets.
    pub(crate) fn instructions_text(self) -> &'static str {
        match self {
            TargetConvention::ImagePixels => {
                "the target is a rectangle in the screenshot's pixels: x and y are its top-left corner, width and \
                 height its size. Each request gives the screenshot's size."
            }
            TargetConvention::Thousandths => {
                "the target is a rectangle in thousandths of the screenshot's size, whatever its pixels: x and y are \
                 its top-left corner, width and height its size, x and width in thousandths of the screenshot's \
                 width, y and height in thousandths of its height, each from 0 to 1000."
            }
        }
    }

    /// The schema's descriptions of a target's left and top edges.
    pub(crate) fn edge_descriptions(self) -> (&'static str, &'static str) {
        match self {
            TargetConvention::ImagePixels => ("Left edge, in image pixels.", "Top edge, in image pixels."),
            TargetConvention::Thousandths => {
                ("Left edge, in thousandths of the image's width.", "Top edge, in thousandths of the image's height.")
            }
        }
    }

    /// The width and height of the space that targets are in, for an image
    /// sent of `sent_size`.
    pub(crate) fn target_space(self, sent_size: (u32, u32)) -> (f64, f64) {
        match self {
            TargetConvention::ImagePixels => (f64::from(sent_size.0), f64::from(sent_size.1)),
            TargetConvention::Thousandths => (1000.0, 1000.0),
        }
    }
}
