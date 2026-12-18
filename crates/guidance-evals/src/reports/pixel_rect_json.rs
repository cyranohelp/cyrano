use cyrano_ai_support_session::PixelRect;
use serde_json::{Value, json};

/// A rectangle as JSON, in the screenshot's pixels.
pub(crate) fn pixel_rect_json(pixel_rect: PixelRect) -> Value {
    json!({ "x": pixel_rect.x, "y": pixel_rect.y, "width": pixel_rect.width, "height": pixel_rect.height })
}
