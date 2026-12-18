use eframe::egui::{Align, Layout, Ui};

/// Between the contents' parts.
const GAP: f32 = 16.0;

/// Draws `add_contents` in the middle of the space left, as the setup
/// wizard's pages with a picture do. The contents are as tall as they were
/// drawn the frame before: a frame that finds them changed is drawn again.
pub(crate) fn centred_contents(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    let id = ui.scope_id().with("centred_contents");
    let available_height = ui.available_height();
    let last_height = ui.data(|data| data.get_temp::<f32>(id));
    ui.add_space(((available_height - last_height.unwrap_or(available_height)) / 2.0).max(0.0));
    let height = ui
        .with_layout(Layout::top_down(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.y = GAP;
            add_contents(ui);
        })
        .response
        .rect
        .height();
    if last_height.is_none_or(|last_height| (last_height - height).abs() > 0.5) {
        ui.data_mut(|data| data.insert_temp(id, height));
        ui.ctx().request_discard("the centred contents changed height");
    }
}
