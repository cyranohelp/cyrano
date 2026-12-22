use std::sync::mpsc::Sender;
use std::time::Duration;

use cyrano_ai_support_session::{Command, Phase, PixelRect, PublishedState, Voice};
use eframe::egui::{Context, Id, Ui, vec2};

use crate::overlay::{Backdrop, MascotExpression, MascotImages, OverlayEffects, paint_mascot, paint_overlay};
use crate::overlay_geometry::OverlayGeometry;
use crate::panel::{
    IndicationPaging, PanelGeometry, Pill, known_panel_height, paint_panel, panel_animates, panel_width,
    pills_for_phase, shortest_paged_box_height,
};
use crate::placement::{PanelPlacement, Staging, StagingAnimation, StagingSearch};
use crate::text::UserInterfaceText;
use crate::theme::LISTENING_PANEL_HEIGHT;

const ANIMATION_FRAME: Duration = Duration::from_millis(33);
/// How long the panel and the mascot take to fade in and out, in seconds.
/// Where screenshots show the desktop app, this is less than the AI support session's hiding
/// time, so that a screenshot misses them.
const PRESENCE_FADE: f32 = 0.2;

/// What the overlay and the panel show, whatever windows show them: the
/// AI support session's state, the mascot's flight and the panel's content. The windows'
/// host paints the overlay first, then the panel, in each frame.
pub(crate) struct DesktopAppScene {
    published_state: PublishedState,
    commands: Sender<Command>,
    mascot_images: MascotImages,
    backdrop: Backdrop,
    /// The last phase of the AI support session, which stays shown while the panel and
    /// the mascot fade out.
    shown_phase: Phase,
    /// The height the panel's content needed when it was last painted, or
    /// that a new phase's panel is known to need before it is.
    panel_height: f32,
    staging_search: StagingSearch,
    /// `None` when no AI support session is shown.
    staging_animation: Option<StagingAnimation>,
    sent_panel_area: Option<PixelRect>,
    /// The page that an indication's panel shows, from its first.
    indication_paging: IndicationPaging,
    user_interface_text: &'static UserInterfaceText,
}

/// What the host does with its windows after the overlay's frame.
pub(crate) struct OverlayFrame {
    /// While the desktop app looks at the screen, the overlay takes clicks.
    pub(crate) catches_clicks: bool,
    /// `None` when the panel's window is not to be shown.
    pub(crate) panel_showing: Option<PanelShowing>,
}

/// The panel in this frame: where its window is, and how it shows.
pub(crate) struct PanelShowing {
    pub(crate) staging: Staging,
    /// How tall the panel's box may grow.
    tallest_box_height: f32,
    voice: Voice,
    presence: f32,
    /// False while the panel fades out after its phase ended.
    shown: bool,
    time: f64,
}

impl DesktopAppScene {
    /// `overlay_context` is the context the overlay is painted with, which
    /// holds the mascot's images.
    pub(crate) fn new(
        overlay_context: &Context,
        published_state: PublishedState,
        commands: Sender<Command>,
        user_interface_text: &'static UserInterfaceText,
    ) -> Self {
        DesktopAppScene {
            published_state,
            commands,
            mascot_images: MascotImages::load(overlay_context),
            backdrop: Backdrop::new(),
            shown_phase: Phase::Idle,
            panel_height: LISTENING_PANEL_HEIGHT,
            staging_search: StagingSearch::new(),
            staging_animation: None,
            sent_panel_area: None,
            indication_paging: IndicationPaging::default(),
            user_interface_text,
        }
    }

    /// Writes the panel in the language of `user_interface_text` from now on.
    pub(crate) fn change_text(&mut self, user_interface_text: &'static UserInterfaceText) {
        self.user_interface_text = user_interface_text;
    }

    /// Whether the overlay or the panel shows anything: not while idle.
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub(crate) fn shows_anything(&self) -> bool {
        self.published_state.current().phase != Phase::Idle
    }

    pub(crate) fn send(&self, command: Command) {
        // The AI support session ends only when the program ends, after the windows.
        let _ = self.commands.send(command);
    }

    /// Paints the overlay, and decides where the panel goes.
    pub(crate) fn paint_overlay_frame(&mut self, ui: &mut Ui, overlay_geometry: &OverlayGeometry) -> OverlayFrame {
        let context = ui.ctx().clone();
        let state = self.published_state.current();
        let time = context.input(|input| input.time);
        let shown = !matches!(state.phase, Phase::Idle | Phase::Hidden);
        if shown && state.phase != self.shown_phase {
            if let Some(panel_height) = known_panel_height(&state.phase, ui.painter(), self.user_interface_text) {
                self.panel_height = panel_height;
            }
            self.indication_paging = IndicationPaging::default();
            self.shown_phase = state.phase.clone();
        }
        let presence = context.animate_bool_with_time(Id::unique("ai_support_session_presence"), shown, PRESENCE_FADE);
        let overlay_effects = OverlayEffects::fading_towards(&context, &state.phase);
        paint_overlay(
            ui.painter(),
            overlay_geometry.screen,
            &state.phase,
            &overlay_geometry.screen_mapping,
            &overlay_effects,
        );
        let catches_clicks = self.catch_clicks_while_looking(ui, &state.phase);
        let mut staging_moves = false;
        let panel_showing = if presence > 0.0 {
            let pills = pills_for_phase(&self.shown_phase, state.voice);
            let panel_width = panel_width(&self.shown_phase);
            let pill_rows = Pill::row_count(ui.painter(), &pills, panel_width, self.user_interface_text);
            let aimed_staging = self.staging_search.for_phase(
                &self.shown_phase,
                vec2(panel_width, self.panel_height),
                pill_rows,
                overlay_geometry.screen,
                &overlay_geometry.screen_mapping,
                &PanelPlacement::CANVAS,
            );
            let tallest_box_height = self.staging_search.tallest_box_height(
                &self.shown_phase,
                vec2(panel_width, shortest_paged_box_height(ui.painter(), &self.shown_phase, panel_width)),
                pill_rows,
                overlay_geometry.screen,
                &overlay_geometry.screen_mapping,
                &PanelPlacement::CANVAS,
            );
            let staging_animation = self.staging_animation.get_or_insert_with(|| StagingAnimation::at(aimed_staging));
            staging_animation.aim(aimed_staging, time);
            let staging = staging_animation.current(time);
            staging_moves = staging_animation.moving(time);
            let pill_rects = staging.pills_band().map_or_else(Vec::new, |pills_band| {
                Pill::row_rects(ui.painter(), &pills, pills_band, self.user_interface_text)
            });
            self.backdrop.paint(ui.painter(), &staging, pill_rects, overlay_effects.backdrop * presence);
            self.mascot_images.show_expression(MascotExpression::for_phase(&self.shown_phase), time);
            paint_mascot(
                ui.painter(),
                &self.mascot_images,
                overlay_geometry.screen,
                &staging,
                presence,
                overlay_effects.glow,
                time,
            );
            Some(PanelShowing { staging, tallest_box_height, voice: state.voice, presence, shown, time })
        } else {
            // The next AI support session starts at rest. An AI support session that only hides, while
            // the desktop app checks the screen, comes back as it was.
            if state.phase == Phase::Idle {
                self.staging_animation = None;
                self.panel_height = LISTENING_PANEL_HEIGHT;
                self.shown_phase = Phase::Idle;
                self.mascot_images.reset_expression();
            }
            None
        };
        let fading = presence > 0.0 && presence < 1.0;
        if staging_moves || fading || self.mascot_images.changing_expression(time) {
            context.request_repaint();
        } else if panel_animates(&self.shown_phase, state.voice) || overlay_effects.glow > 0.0 {
            context.request_repaint_after(ANIMATION_FRAME);
        }
        OverlayFrame { catches_clicks, panel_showing }
    }

    /// Paints the panel in its window, whose top-left corner is at the
    /// panel's window rectangle, and tells `AiSupportSession` where the panel is.
    pub(crate) fn paint_panel_frame(
        &mut self,
        ui: &mut Ui,
        panel_showing: &PanelShowing,
        overlay_geometry: &OverlayGeometry,
    ) {
        let staging = &panel_showing.staging;
        let to_window = -staging.window_rect().min.to_vec2();
        let panel_geometry = PanelGeometry {
            panel_box: staging.panel_box.translate(to_window),
            tail_rect: staging.tail_rect().translate(to_window),
            tail_side: staging.tail.side,
            pills_band: staging.pills_band().map(|pills_band| pills_band.translate(to_window)),
            tallest_box_height: panel_showing.tallest_box_height,
        };
        ui.multiply_opacity(panel_showing.presence);
        let panel_output = paint_panel(
            ui,
            panel_geometry,
            &self.shown_phase,
            panel_showing.voice,
            panel_showing.time,
            self.user_interface_text,
            &mut self.indication_paging,
        );
        if let Some(panel_output) = panel_output {
            if panel_output.height != self.panel_height {
                self.panel_height = panel_output.height;
                ui.ctx().request_repaint();
            }
            // A fading panel shows a phase that ended, and its buttons do
            // nothing.
            if let Some(command) = panel_output.command.filter(|_| panel_showing.shown) {
                if matches!(command, Command::ShowIndicationPage { .. }) {
                    self.indication_paging.told_page_command = Some(command.clone());
                }
                self.send(command);
            }
        }
        // Clicks in the panel's window are not the user's answer to a step.
        let window_rect = staging.window_rect().translate(overlay_geometry.origin.to_vec2());
        let panel_area = overlay_geometry.screen_mapping.pixel_rect_of_global(window_rect);
        if self.sent_panel_area != Some(panel_area) {
            self.sent_panel_area = Some(panel_area);
            self.send(Command::SetPanelArea(panel_area));
        }
    }

    /// While the desktop app awaits the answer about a look's screenshot, the
    /// overlay takes clicks and the wheel outside the panel, which would change
    /// the screen that the answer is about, and tells the user to wait. Not
    /// before: a system dialog may ask for the screen, or a click double.
    fn catch_clicks_while_looking(&self, ui: &Ui, phase: &Phase) -> bool {
        let catches_clicks = matches!(phase, Phase::Looking { .. } | Phase::Checking { screenshot_taken: true, .. });
        if catches_clicks && ui.input(|input| input.pointer.any_click()) {
            self.send(Command::ClickDuringLook);
        }
        catches_clicks
    }
}
