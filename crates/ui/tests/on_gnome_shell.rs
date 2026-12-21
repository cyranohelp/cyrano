//! Tests of the overlay and the panel against GNOME Shell on Wayland, through
//! XWayland, with the user interface's own windows: each test runs
//! `run_user_interface`, publishes a phase as `AiSupportSession` would, and
//! looks at what GNOME Shell shows and where the clicks go; one looks at
//! what the screen capturer under Wayland captures while the user interface
//! hides.
//! `scripts/gnome-shell-tests.sh` runs them, each in a process of its own,
//! since winit makes one event loop per process, in a headless GNOME Shell
//! in unsafe mode, with two of Mutter's virtual monitors and a native
//! Wayland window maximized on the primary display, which has the focus.
#![cfg(target_os = "linux")]

use std::cell::Cell;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use cyrano_ai_support_session::{
    ClickStep, Command, Language, ManualStep, Phase, PixelRect, PublishedState, Request, ScreenCapturer, Screenshot,
    State, Voice,
};
use cyrano_gnome_shell_testing::{
    FIRST_MONITOR_HEIGHT, FIRST_MONITOR_WIDTH, GnomeGlobalShortcuts, GnomeShell, LayoutMode, NativeWaylandWindow,
    PortalDialog, PrimaryDisplayOnStage, SECOND_MONITOR_HEIGHT, SECOND_MONITOR_WIDTH,
};
use cyrano_screen_cast::{PrimaryDisplayGeometry, ScreenCastPortal};
use cyrano_screen_cast_portal_screen_capturer::ScreenCastPortalScreenCapturer;
use cyrano_theme::INK;
use cyrano_ui::{BoundTriggers, GnomeDisplay, ShortcutMode, UserInterfaceConfiguration, run_user_interface};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use image::{Rgba, RgbaImage};

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn at_a_scale_of_one_the_overlay_covers_the_primary_display_and_rings_the_target_where_it_is() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    let screenshot_before = gnome_shell.screenshot();

    // Exercise
    let target = PixelRect { x: 500.0, y: 700.0, width: 240.0, height: 90.0 };
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let screenshot = gnome_shell.screenshot();

    // Verify
    assert_dimmed_to_the_edges(&screenshot_before, &screenshot, (0, 0), (FIRST_MONITOR_WIDTH, FIRST_MONITOR_HEIGHT));
    assert_ringed(&screenshot, target, (0, 0));
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn at_a_scale_of_two_the_overlay_covers_the_primary_display_and_rings_the_target_where_it_is() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 2.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    let screenshot_before = gnome_shell.screenshot();

    // Exercise
    let target = PixelRect { x: 500.0, y: 700.0, width: 240.0, height: 90.0 };
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let screenshot = gnome_shell.screenshot();

    // Verify
    assert_dimmed_to_the_edges(&screenshot_before, &screenshot, (0, 0), (FIRST_MONITOR_WIDTH, FIRST_MONITOR_HEIGHT));
    assert_ringed(&screenshot, target, (0, 0));
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn at_a_scale_of_one_and_a_half_the_overlay_covers_the_primary_display_and_rings_the_target_where_it_is() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.5);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    let screenshot_before = gnome_shell.screenshot();

    // Exercise
    let target = PixelRect { x: 500.0, y: 700.0, width: 240.0, height: 90.0 };
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let screenshot = gnome_shell.screenshot();

    // Verify
    assert_dimmed_to_the_edges(&screenshot_before, &screenshot, (0, 0), (FIRST_MONITOR_WIDTH, FIRST_MONITOR_HEIGHT));
    assert_ringed(&screenshot, target, (0, 0));
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn at_a_scale_of_two_in_physical_pixels_the_overlay_covers_the_primary_display_and_rings_the_target_where_it_is() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Physical, 2.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    let screenshot_before = gnome_shell.screenshot();

    // Exercise
    let target = PixelRect { x: 500.0, y: 700.0, width: 240.0, height: 90.0 };
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let screenshot = gnome_shell.screenshot();

    // Verify
    assert_dimmed_to_the_edges(&screenshot_before, &screenshot, (0, 0), (FIRST_MONITOR_WIDTH, FIRST_MONITOR_HEIGHT));
    assert_ringed(&screenshot, target, (0, 0));
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn the_overlay_covers_the_second_monitor_alone_when_gnome_has_made_it_primary_beside_the_first_unchanged() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    gnome_shell.make_the_first_monitor_primary();
    // The first monitor keeps its place and scale: Mutter 50 then flags both
    // primary in its display configuration.
    gnome_shell.make_the_second_monitor_primary();
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    let screenshot_before = gnome_shell.screenshot();

    // Exercise
    let target = PixelRect { x: 300.0, y: 400.0, width: 200.0, height: 80.0 };
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let screenshot = gnome_shell.screenshot();

    // Verify
    assert_dimmed_to_the_edges(
        &screenshot_before,
        &screenshot,
        (FIRST_MONITOR_WIDTH, 0),
        (SECOND_MONITOR_WIDTH, SECOND_MONITOR_HEIGHT),
    );
    assert_ringed(&screenshot, target, (FIRST_MONITOR_WIDTH, 0));
    let first_monitor_corner = (FIRST_MONITOR_WIDTH as u32 - 1, SECOND_MONITOR_HEIGHT as u32 - 1);
    assert!(
        same_colour(
            screenshot_before.get_pixel(first_monitor_corner.0, first_monitor_corner.1),
            screenshot.get_pixel(first_monitor_corner.0, first_monitor_corner.1)
        ),
        "the overlay spills onto the first monitor"
    );
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn the_overlay_stays_above_a_full_screen_native_wayland_window_that_has_the_focus() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let _full_screen = FullScreen::of(&native_wayland_window, &gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    let screenshot_before = gnome_shell.screenshot();

    // Exercise
    let target = PixelRect { x: 500.0, y: 700.0, width: 240.0, height: 90.0 };
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let screenshot = gnome_shell.screenshot();

    // Verify
    assert!(native_wayland_window.has_focus(&gnome_shell));
    assert_dimmed_to_the_edges(&screenshot_before, &screenshot, (0, 0), (FIRST_MONITOR_WIDTH, FIRST_MONITOR_HEIGHT));
    assert_ringed(&screenshot, target, (0, 0));
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn the_overlay_draws_above_the_top_bar() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    let top_bar = (300, 0, 320, 30);
    let screenshot_before = gnome_shell.screenshot();

    // Exercise
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target: PixelRect { x: 400.0, y: 6.0, width: 120.0, height: 18.0 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let screenshot = gnome_shell.screenshot();

    // Verify
    assert_eq!(yellow_pixels(&screenshot_before, top_bar), 0, "the top bar was yellow before");
    assert!(yellow_pixels(&screenshot, top_bar) > 0, "the ring does not show over the top bar");
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn while_the_user_interface_runs_idle_gnomes_top_bar_stays_visible_on_the_primary_display() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    // At a scale of 2, where an X window one of XWayland's pixels shorter
    // than its monitor still has the monitor's size in Mutter.
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 2.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    // A maximized window on the display keeps Mutter from taking an
    // override-redirect one for full-screen.
    native_wayland_window.unmaximize(&gnome_shell);

    // Exercise
    let _user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    gnome_shell.wait_until(
        &format!(
            "const monitor = global.display.get_monitor_geometry(global.display.get_primary_monitor());
             global.get_window_actors().map(actor => actor.meta_window).some(window =>
                 window.is_override_redirect() && window.get_pid() === {}
                     && window.get_frame_rect().width === monitor.width
                     && window.get_frame_rect().height >= monitor.height)",
            std::process::id()
        ),
        START_TIMEOUT,
    );
    // Mutter checks for full-screen windows before its next frame.
    thread::sleep(Duration::from_millis(300));
    let top_bar_visible = gnome_shell.eval("Main.layoutManager.panelBox.visible");

    // Verify
    assert_eq!(top_bar_visible, "true", "GNOME Shell hid its top bar");
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn a_click_on_the_overlay_reaches_the_native_wayland_window_beneath_which_keeps_the_focus() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target: PixelRect { x: 500.0, y: 700.0, width: 240.0, height: 90.0 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let clicks_before = native_wayland_window.clicks();

    // Exercise
    gnome_shell.click(620, 745);

    // Verify
    assert_eq!(native_wayland_window.clicks_once(clicks_before + 1), clicks_before + 1);
    assert!(native_wayland_window.has_focus(&gnome_shell));
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn after_looking_a_click_on_the_overlay_at_a_click_step_reaches_the_native_wayland_window_beneath() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    user_interface
        .show_settled(Phase::Looking { request: Request::parse("Print the page").unwrap(), told_to_wait: false });
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target: PixelRect { x: 500.0, y: 700.0, width: 240.0, height: 90.0 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let clicks_before = native_wayland_window.clicks();

    // Exercise
    gnome_shell.click(620, 745);

    // Verify
    assert_eq!(native_wayland_window.clicks_once(clicks_before + 1), clicks_before + 1);
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn a_click_on_the_dimmed_overlay_while_looking_tells_to_wait_and_reaches_no_window_beneath() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    user_interface
        .show_settled(Phase::Looking { request: Request::parse("Print the page").unwrap(), told_to_wait: false });
    let clicks_before = native_wayland_window.clicks();

    // Exercise
    gnome_shell.click(400, 500);
    let command = user_interface.next_command_but_the_panel_area(CLICK_DELIVERY_TIMEOUT);

    // Verify
    assert_eq!(command, Some(Command::ClickDuringLook));
    assert_eq!(native_wayland_window.clicks_once(clicks_before + 1), clicks_before);
    assert!(native_wayland_window.has_focus(&gnome_shell));
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn a_click_on_the_panels_next_button_says_the_step_is_done_and_the_native_wayland_window_keeps_the_focus() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    let panel_area = user_interface.show_settled(Phase::ManualStep {
        number: 1,
        step: ManualStep {
            instruction: "Open the printer's tray".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
    });
    let clicks_before = native_wayland_window.clicks();

    // Exercise
    let next_command = user_interface.click_down_the_middle_until(
        &gnome_shell,
        gnome_shell.primary_display_on_stage(),
        panel_area,
        &Command::Next,
    );

    // Verify
    assert_eq!(next_command, Some(Command::Next));
    assert_eq!(native_wayland_window.clicks(), clicks_before);
    assert!(native_wayland_window.has_focus(&gnome_shell));
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn at_a_fractional_scale_on_a_primary_display_away_from_the_corner_the_panel_is_where_the_user_interface_says() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.make_the_first_monitor_primary_right_of_the_second(1.5);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );

    // Exercise
    let panel_area = user_interface.show_settled(Phase::ManualStep {
        number: 1,
        step: ManualStep {
            instruction: "Open the printer's tray".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
    });
    let screenshot = gnome_shell.screenshot();

    // Verify
    let primary_display_on_stage = gnome_shell.primary_display_on_stage();
    let panel_window_rect = panel_window_rect(&gnome_shell, primary_display_on_stage);
    assert!(
        [
            (panel_area.x, panel_window_rect.x),
            (panel_area.y, panel_window_rect.y),
            (panel_area.width, panel_window_rect.width),
            (panel_area.height, panel_window_rect.height),
        ]
        .iter()
        .all(|(said, shown)| (said - shown).abs() <= 2.0),
        "the user interface says the panel is at {panel_area:?}, GNOME Shell shows its window at {panel_window_rect:?}"
    );
    let (min, max) =
        ink_bounds(&screenshot, &gnome_shell, primary_display_on_stage, panel_area).expect("no panel is drawn there");
    let (area_min, area_max) = (
        primary_display_on_stage.screenshot_point(&gnome_shell, screenshot.width(), panel_area.x, panel_area.y),
        primary_display_on_stage.screenshot_point(
            &gnome_shell,
            screenshot.width(),
            panel_area.x + panel_area.width,
            panel_area.y + panel_area.height,
        ),
    );
    assert!(
        min.0 + 2 >= area_min.0 && min.1 + 2 >= area_min.1 && max.0 <= area_max.0 + 2 && max.1 <= area_max.1 + 2,
        "the panel is drawn from {min:?} to {max:?}, outside the area from {area_min:?} to {area_max:?}"
    );
    assert!(
        f64::from(max.0 - min.0) >= 0.8 * f64::from(area_max.0 - area_min.0),
        "the panel drawn from {min:?} to {max:?} is far narrower than its area from {area_min:?} to {area_max:?}"
    );
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn at_a_fractional_scale_on_a_primary_display_away_from_the_corner_a_click_on_the_panels_next_button_says_the_step_is_done()
 {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.make_the_first_monitor_primary_right_of_the_second(1.5);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    let panel_area = user_interface.show_settled(Phase::ManualStep {
        number: 1,
        step: ManualStep {
            instruction: "Open the printer's tray".to_string(),
            detail: None,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
    });
    let clicks_before = native_wayland_window.clicks();

    // Exercise
    let next_command = user_interface.click_down_the_middle_until(
        &gnome_shell,
        gnome_shell.primary_display_on_stage(),
        panel_area,
        &Command::Next,
    );

    // Verify
    assert_eq!(next_command, Some(Command::Next));
    assert_eq!(native_wayland_window.clicks(), clicks_before);
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn while_the_user_interface_runs_the_overlay_moves_to_the_monitor_that_gnome_makes_primary() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );

    // Exercise
    gnome_shell.make_the_second_monitor_primary();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let screenshot_before = gnome_shell.screenshot();
    let target = PixelRect { x: 300.0, y: 400.0, width: 200.0, height: 80.0 };
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target,
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });
    let screenshot = gnome_shell.screenshot();

    // Verify
    assert_dimmed_to_the_edges(
        &screenshot_before,
        &screenshot,
        (FIRST_MONITOR_WIDTH, 0),
        (SECOND_MONITOR_WIDTH, SECOND_MONITOR_HEIGHT),
    );
    assert_ringed(&screenshot, target, (FIRST_MONITOR_WIDTH, 0));
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn a_press_on_the_dimmed_overlay_under_a_pointer_still_since_before_the_look_tells_to_wait() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.0);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    // As after the user's request: the panel is there already.
    user_interface.show_settled(Phase::Transcribing);
    gnome_shell.move_pointer(400, 500);
    user_interface
        .show_settled(Phase::Looking { request: Request::parse("Print the page").unwrap(), told_to_wait: false });
    let clicks_before = native_wayland_window.clicks();

    // Exercise
    gnome_shell.click_in_place();
    let command = user_interface.next_command_but_the_panel_area(CLICK_DELIVERY_TIMEOUT);

    // Verify
    assert_eq!(command, Some(Command::ClickDuringLook));
    assert_eq!(native_wayland_window.clicks_once(clicks_before + 1), clicks_before);
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn a_screen_cast_within_the_hiding_time_shows_none_of_the_desktop_apps_windows() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.5);
    let native_wayland_window = NativeWaylandWindow::of_the_desktop_session();
    native_wayland_window.maximize_on_the_primary_display(&gnome_shell);
    let token_directory = tempfile::tempdir().unwrap();
    let screen_capturer = ScreenCastPortalScreenCapturer::new(Arc::new(ScreenCastPortal::new(
        {
            let connection = zbus::block_on(zbus::Connection::session()).unwrap();
            cyrano_desktop_portal::register_app_id(&connection).unwrap();
            connection
        },
        token_directory.path().join("screen-cast-restore-token"),
        || {
            let gnome_display = GnomeDisplay::read("Meta-0")?;
            Ok(PrimaryDisplayGeometry {
                logical_x: gnome_display.logical_x,
                logical_y: gnome_display.logical_y,
                pixel_width: gnome_display.pixel_width,
                pixel_height: gnome_display.pixel_height,
                scale: gnome_display.scale,
            })
        },
    )));
    // Before the user interface shows, the user shares the screen, and the
    // native window has the focus again, as its look shows.
    let capture = thread::spawn(move || {
        let screenshot = screen_capturer.capture();
        (screen_capturer, screenshot)
    });
    PortalDialog::shown(&gnome_shell, "Share Screen", Duration::from_secs(20)).unwrap().press_button('s');
    let (screen_capturer, first_screenshot) = capture.join().unwrap();
    first_screenshot.unwrap();
    gnome_shell.wait_until(
        &format!("global.display.focus_window?.get_title() === '{}'", native_wayland_window.title()),
        Duration::from_secs(5),
    );
    let screenshot_without_the_desktop_app = screen_capturer.capture().unwrap();
    let user_interface = UserInterface::start(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F9),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    user_interface.show_settled(Phase::ClickStep {
        number: 1,
        step: ClickStep {
            instruction: "Click the button".to_string(),
            detail: None,
            target: PixelRect { x: 500.0, y: 700.0, width: 240.0, height: 90.0 },
            recovery: false,
            completes_request: false,
            caution_level: None,
        },
        ends_with_next_button: false,
    });

    // Exercise
    user_interface.published_state.publish(State { phase: Phase::Hidden, voice: Voice::Silent, update_waiting: false });
    // The AI support session's hiding time.
    thread::sleep(Duration::from_millis(300));
    let screenshot = screen_capturer.capture();

    // Verify
    let differing_pixels =
        differing_pixels_below_the_top_bar(&screenshot.unwrap(), &screenshot_without_the_desktop_app);
    assert_eq!(differing_pixels, 0);
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn gnomes_display_of_the_second_monitor_is_as_large_as_its_own_pixels_and_right_of_the_first() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.make_the_second_monitor_primary();

    // Exercise
    let gnome_display = GnomeDisplay::read("Meta-1");

    // Verify
    assert_eq!(
        gnome_display,
        Ok(GnomeDisplay {
            connector: "Meta-1".to_string(),
            logical_x: FIRST_MONITOR_WIDTH,
            logical_y: 0,
            pixel_width: 1280,
            pixel_height: 800,
            scale: 1.0
        })
    );
}

#[test]
#[ignore = "needs GNOME Shell: scripts/gnome-shell-tests.sh runs it"]
fn at_a_fractional_scale_gnomes_display_is_as_large_as_its_own_pixels() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    gnome_shell.show_the_first_monitor_alone(LayoutMode::Logical, 1.5);

    // Exercise
    let gnome_display = GnomeDisplay::read("Meta-0");

    // Verify
    assert_eq!(
        gnome_display,
        Ok(GnomeDisplay {
            connector: "Meta-0".to_string(),
            logical_x: 0,
            logical_y: 0,
            pixel_width: 1920,
            pixel_height: 1200,
            scale: 1.5
        })
    );
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn the_first_binding_asks_in_gnomes_dialog_and_once_added_binds_the_configured_shortcut() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    GnomeGlobalShortcuts::of_application(cyrano_desktop_portal::APP_ID).forget();
    let _user_interface = UserInterface::start_with_the_shortcut(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F12),
            shortcut_mode: ShortcutMode::PushToTalk,
            language: Language::English,
        },
    );

    // Exercise
    let dialog = PortalDialog::shown(&gnome_shell, ADD_KEYBOARD_SHORTCUTS_DIALOG, DIALOG_TIMEOUT);
    if let Some(dialog) = &dialog {
        dialog.press_button('a');
    }
    let bound_triggers = bound_triggers_once(|bound_triggers| bound_triggers.shortcut.is_some(), BINDING_TIMEOUT);

    // Verify
    assert!(dialog.is_some(), "GNOME's dialog never showed");
    assert_eq!(bound_triggers.shortcut.as_deref(), Some("Press F12"));
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn a_start_after_the_shortcut_was_added_binds_it_without_a_dialog() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    GnomeGlobalShortcuts::of_application(cyrano_desktop_portal::APP_ID).keep(&[("shortcut", "Ask for help", &["F12"])]);

    // Exercise
    let _user_interface = UserInterface::start_with_the_shortcut(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F12),
            shortcut_mode: ShortcutMode::PushToTalk,
            language: Language::English,
        },
    );
    let bound_triggers = bound_triggers_once(|bound_triggers| bound_triggers.shortcut.is_some(), BINDING_TIMEOUT);
    let dialog_shown = PortalDialog::shown(&gnome_shell, ADD_KEYBOARD_SHORTCUTS_DIALOG, Duration::ZERO).is_some();

    // Verify
    assert_eq!((bound_triggers.shortcut.is_some(), dialog_shown), (true, false));
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn a_start_after_the_setup_wizard_added_the_shortcut_binds_it_without_a_dialog() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    GnomeGlobalShortcuts::of_application(cyrano_desktop_portal::APP_ID).forget();
    let user_interface_configuration = UserInterfaceConfiguration {
        shortcut: HotKey::new(None, Code::F12),
        shortcut_mode: ShortcutMode::PushToTalk,
        language: Language::English,
    };
    let setup_wizard_configuration = user_interface_configuration.clone();
    let setup_wizard_binding = thread::spawn(move || {
        let connection = zbus::block_on(zbus::Connection::session()).unwrap();
        cyrano_desktop_portal::register_app_id(&connection).unwrap();
        cyrano_ui::bind_shortcut_once(&connection, &setup_wizard_configuration)
    });
    PortalDialog::shown(&gnome_shell, ADD_KEYBOARD_SHORTCUTS_DIALOG, DIALOG_TIMEOUT)
        .expect("GNOME's dialog never showed")
        .press_button('a');
    setup_wizard_binding.join().unwrap().unwrap();

    // Exercise
    let _user_interface = UserInterface::start_with_the_shortcut(&gnome_shell, user_interface_configuration);
    let bound_triggers = bound_triggers_once(|bound_triggers| bound_triggers.shortcut.is_some(), BINDING_TIMEOUT);
    let dialog_shown = PortalDialog::shown(&gnome_shell, ADD_KEYBOARD_SHORTCUTS_DIALOG, Duration::ZERO).is_some();

    // Verify
    assert_eq!((bound_triggers.shortcut.as_deref(), dialog_shown), (Some("Press F12"), false));
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn held_for_a_second_the_shortcut_starts_listening_once_and_its_release_ends_the_speech() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    GnomeGlobalShortcuts::of_application(cyrano_desktop_portal::APP_ID).keep(&[("shortcut", "Ask for help", &["F12"])]);
    let user_interface = UserInterface::start_with_the_shortcut(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F12),
            shortcut_mode: ShortcutMode::PushToTalk,
            language: Language::English,
        },
    );
    // Once the desktop has bound it.
    bound_triggers_once(|bound_triggers| bound_triggers.shortcut.is_some(), BINDING_TIMEOUT);

    // Exercise
    let held_keys = gnome_shell.press_keys(&[F12_KEYSYM]);
    // GNOME activates a held shortcut again every 30 ms or so, after half a
    // second.
    let commands_while_held = user_interface.commands_within(Duration::from_secs(1));
    held_keys.release();
    let commands_after_the_release = user_interface.commands_within(KEY_DELIVERY_TIMEOUT);

    // Verify
    assert_eq!(
        (commands_while_held, commands_after_the_release),
        (vec![Command::StartAiSupportSession], vec![Command::FinishSpeaking])
    );
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn in_press_twice_mode_a_press_starts_listening_and_a_second_press_ends_the_speech() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    GnomeGlobalShortcuts::of_application(cyrano_desktop_portal::APP_ID).keep(&[("shortcut", "Ask for help", &["F12"])]);
    let user_interface = UserInterface::start_with_the_shortcut(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F12),
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    // Once the desktop has bound it.
    bound_triggers_once(|bound_triggers| bound_triggers.shortcut.is_some(), BINDING_TIMEOUT);

    // Exercise
    gnome_shell.press_keys(&[F12_KEYSYM]).release();
    let commands_of_the_first_press = user_interface.commands_within(KEY_DELIVERY_TIMEOUT);
    // As the AI support session would, once it listens.
    user_interface.published_state.publish(State {
        phase: Phase::Listening { levels: Vec::new(), transcript: String::new() },
        voice: Voice::Silent,
        update_waiting: false,
    });
    gnome_shell.press_keys(&[F12_KEYSYM]).release();
    let commands_of_the_second_press = user_interface.commands_within(KEY_DELIVERY_TIMEOUT);

    // Verify
    assert_eq!(
        (commands_of_the_first_press, commands_of_the_second_press),
        (vec![Command::StartAiSupportSession], vec![Command::FinishSpeaking])
    );
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn the_bound_trigger_for_the_tray_menu_and_the_settings_window_is_gnomes_description_of_it() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    GnomeGlobalShortcuts::of_application(cyrano_desktop_portal::APP_ID).keep(&[("shortcut", "Ask for help", &["F12"])]);
    let _user_interface = UserInterface::start_with_the_shortcut(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(None, Code::F12),
            shortcut_mode: ShortcutMode::PushToTalk,
            language: Language::English,
        },
    );

    // Exercise
    let bound_triggers = bound_triggers_once(|bound_triggers| bound_triggers.shortcut.is_some(), BINDING_TIMEOUT);

    // Verify
    assert_eq!(bound_triggers, BoundTriggers { shortcut: Some("Press F12".to_string()) });
}

#[test]
#[ignore = "needs GNOME Shell with the desktop portal: scripts/gnome-shell-tests.sh runs it"]
fn a_shortcut_released_shift_first_starts_an_ai_support_session_at_each_press() {
    // Setup SUT
    let gnome_shell = GnomeShell::connect();
    GnomeGlobalShortcuts::of_application(cyrano_desktop_portal::APP_ID).keep(&[(
        "shortcut",
        "Ask for help",
        &["<Shift>F12"],
    )]);
    let user_interface = UserInterface::start_with_the_shortcut(
        &gnome_shell,
        UserInterfaceConfiguration {
            shortcut: HotKey::new(Some(Modifiers::SHIFT), Code::F12),
            // A press while listening would end the speech: the published
            // state stays idle, so each press that counts starts listening.
            shortcut_mode: ShortcutMode::PressTwice,
            language: Language::English,
        },
    );
    // Once the desktop has bound it.
    bound_triggers_once(|bound_triggers| bound_triggers.shortcut.is_some(), BINDING_TIMEOUT);

    // Exercise
    gnome_shell.press_keys(&[SHIFT_KEYSYM, F12_KEYSYM]).release_in_pressed_order();
    let commands_of_the_first_press = user_interface.commands_within(KEY_DELIVERY_TIMEOUT);
    gnome_shell.press_keys(&[SHIFT_KEYSYM, F12_KEYSYM]).release_in_pressed_order();
    let commands_of_the_second_press = user_interface.commands_within(KEY_DELIVERY_TIMEOUT);

    // Verify
    assert_eq!(
        (commands_of_the_first_press, commands_of_the_second_press),
        (vec![Command::StartAiSupportSession], vec![Command::StartAiSupportSession])
    );
}

/// How long the user interface may take to show its windows, and GNOME Shell
/// to show them, rendering in software.
const START_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the panel stays where it is before a test takes it for settled:
/// every move and resize takes a second.
const SETTLING_TIME: Duration = Duration::from_millis(1500);
/// How long a click may take to reach the user interface.
const CLICK_DELIVERY_TIMEOUT: Duration = Duration::from_secs(2);
/// How long after a click down the panel the next one follows, unless a
/// command arrives first: most of them miss the button, and waiting
/// `CLICK_DELIVERY_TIMEOUT` for each took most of a test's time.
const CLICK_INTERVAL: Duration = Duration::from_millis(250);
/// The title of the dialog of GNOME's global shortcuts portal, in the
/// harness's English.
const ADD_KEYBOARD_SHORTCUTS_DIALOG: &str = "Add Keyboard Shortcuts";
/// How long the desktop's dialog may take to show, the desktop portal and
/// its dialog's service starting on demand.
const DIALOG_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the desktop may take to bind the shortcuts, or to bind them anew.
const BINDING_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a key may take to reach the user interface, through GNOME Shell
/// and the desktop portal.
const KEY_DELIVERY_TIMEOUT: Duration = Duration::from_secs(1);
/// X's keysyms of the keys that the tests press.
const F12_KEYSYM: u32 = 0xFFC9;
const SHIFT_KEYSYM: u32 = 0xFFE1;

/// The user interface, running on a thread of its own, as the desktop app
/// runs it, with the states that the test publishes, and the commands that
/// it sends. Dropping it ends the user interface and waits for its thread:
/// otherwise the thread would still render while the process's exit tears
/// down Mesa and X11's connection, which made tests that passed exit
/// with an error.
struct UserInterface {
    published_state: PublishedState,
    commands: Receiver<Command>,
    /// The sender of the user interface's configurations, whose end ends it.
    configuration_sender: Option<Sender<UserInterfaceConfiguration>>,
    user_interface_thread: Option<JoinHandle<()>>,
    /// Where the panel was last said to be, which stays while a new phase
    /// draws its panel where the last one was.
    panel_area: Cell<Option<PixelRect>>,
}

impl UserInterface {
    /// Starts it with `user_interface_configuration`, without shortcuts: the
    /// global shortcuts portal's first binding would show the desktop's
    /// dialog over the windows tested.
    fn start(gnome_shell: &GnomeShell, user_interface_configuration: UserInterfaceConfiguration) -> UserInterface {
        UserInterface::start_with(gnome_shell, user_interface_configuration, None)
    }

    /// Starts it with `user_interface_configuration`, and its shortcut
    /// through the global shortcuts portal, on a connection registered under
    /// the desktop app's app ID, as the entrypoint gives it.
    fn start_with_the_shortcut(
        gnome_shell: &GnomeShell,
        user_interface_configuration: UserInterfaceConfiguration,
    ) -> UserInterface {
        let connection = zbus::block_on(zbus::Connection::session()).unwrap();
        cyrano_desktop_portal::register_app_id(&connection).unwrap();
        UserInterface::start_with(gnome_shell, user_interface_configuration, Some(connection))
    }

    /// Starts it with `user_interface_configuration` and
    /// `desktop_portal_connection`, and waits until GNOME Shell shows its
    /// overlay.
    fn start_with(
        gnome_shell: &GnomeShell,
        user_interface_configuration: UserInterfaceConfiguration,
        desktop_portal_connection: Option<zbus::Connection>,
    ) -> UserInterface {
        let published_state =
            PublishedState::new(State { phase: Phase::Idle, voice: Voice::Silent, update_waiting: false });
        let (command_sender, commands) = mpsc::channel();
        let (configuration_sender, configurations) = mpsc::channel();
        let user_interface_published_state = published_state.clone();
        let user_interface_thread = thread::spawn(move || {
            let ended = run_user_interface(
                user_interface_published_state,
                command_sender,
                user_interface_configuration,
                configurations,
                Arc::new(|| {}),
                desktop_portal_connection,
            );
            eprintln!("the user interface ended: {ended:?}");
        });
        gnome_shell.wait_until(
            &format!(
                "global.get_window_actors().some(actor => actor.meta_window.is_override_redirect()
                     && actor.meta_window.get_pid() === {})",
                std::process::id()
            ),
            START_TIMEOUT,
        );
        UserInterface {
            published_state,
            commands,
            configuration_sender: Some(configuration_sender),
            user_interface_thread: Some(user_interface_thread),
            panel_area: Cell::new(None),
        }
    }

    /// Publishes `phase`, and waits until the panel has settled: until the
    /// user interface has said nothing of where the panel is for a while,
    /// as when a phase draws its panel where the last one was. Returns where
    /// the panel is, in the primary display's pixels.
    fn show_settled(&self, phase: Phase) -> PixelRect {
        self.published_state.publish(State { phase, voice: Voice::Silent, update_waiting: false });
        let deadline = Instant::now() + START_TIMEOUT;
        loop {
            match self.commands.recv_timeout(SETTLING_TIME) {
                Ok(Command::SetPanelArea(panel_area)) => self.panel_area.set(Some(panel_area)),
                Ok(_other_command) => {}
                Err(RecvTimeoutError::Timeout) if self.panel_area.get().is_some() => break,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => panic!("the user interface ended"),
            }
            assert!(Instant::now() < deadline, "the panel never showed");
        }
        // GNOME Shell shows the last frame at its next refresh.
        thread::sleep(Duration::from_millis(300));
        self.panel_area.get().unwrap()
    }

    /// The next command, other than where the panel is, that arrives within
    /// `timeout`.
    fn next_command_but_the_panel_area(&self, timeout: Duration) -> Option<Command> {
        let deadline = Instant::now() + timeout;
        while let Some(timeout) = deadline.checked_duration_since(Instant::now()) {
            match self.commands.recv_timeout(timeout) {
                Ok(Command::SetPanelArea(panel_area)) => self.panel_area.set(Some(panel_area)),
                Ok(command) => return Some(command),
                Err(_) => return None,
            }
        }
        None
    }

    /// The commands, other than where the panel is, that arrive within
    /// `duration`.
    fn commands_within(&self, duration: Duration) -> Vec<Command> {
        let deadline = Instant::now() + duration;
        let mut commands = Vec::new();
        while let Some(timeout) = deadline.checked_duration_since(Instant::now()) {
            match self.commands.recv_timeout(timeout) {
                Ok(Command::SetPanelArea(panel_area)) => self.panel_area.set(Some(panel_area)),
                Ok(command) => commands.push(command),
                Err(_) => break,
            }
        }
        commands
    }

    /// Clicks down the middle of `panel_area`, in the pixels of the primary
    /// display, which is at `primary_display_on_stage`, from its bottom,
    /// where a panel's button is, every few pixels, until the user interface
    /// sends `wanted`, which it returns, or the panel's top. A click may take
    /// longer than `CLICK_INTERVAL` to arrive: its command then comes while
    /// waiting after a later click, or after the last one.
    fn click_down_the_middle_until(
        &self,
        gnome_shell: &GnomeShell,
        primary_display_on_stage: PrimaryDisplayOnStage,
        panel_area: PixelRect,
        wanted: &Command,
    ) -> Option<Command> {
        let x = panel_area.x + panel_area.width / 2.0;
        let mut heights: VecDeque<i32> =
            ((panel_area.y as i32 + 4)..(panel_area.y + panel_area.height) as i32 - 4).rev().step_by(8).collect();
        while let Some(y) = heights.pop_front() {
            let (stage_x, stage_y) = primary_display_on_stage.stage_point(x, f64::from(y));
            gnome_shell.click(stage_x, stage_y);
            let timeout = if heights.is_empty() { CLICK_DELIVERY_TIMEOUT } else { CLICK_INTERVAL };
            let command = self.next_command_but_the_panel_area(timeout);
            if command.as_ref() == Some(wanted) {
                return command;
            }
        }
        None
    }
}

impl Drop for UserInterface {
    fn drop(&mut self) {
        // A failing test fails whatever its exit does, and a user interface
        // that stopped answering would turn its failure into a hang.
        if thread::panicking() {
            return;
        }
        drop(self.configuration_sender.take());
        if let Some(user_interface_thread) = self.user_interface_thread.take() {
            user_interface_thread.join().unwrap();
        }
    }
}

/// The triggers that the desktop bound the user interface's shortcuts to,
/// once they are `wanted`, or as they are after `timeout`.
fn bound_triggers_once(wanted: impl Fn(&BoundTriggers) -> bool, timeout: Duration) -> BoundTriggers {
    let deadline = Instant::now() + timeout;
    loop {
        let bound_triggers = BoundTriggers::of_the_desktop_app();
        if wanted(&bound_triggers) || Instant::now() >= deadline {
            return bound_triggers;
        }
        thread::sleep(Duration::from_millis(50));
    }
}

/// The native Wayland window full-screen until this is dropped, even when the
/// test fails, so that the next test finds it maximized.
struct FullScreen<'a> {
    native_wayland_window: &'a NativeWaylandWindow,
    gnome_shell: &'a GnomeShell,
}

impl<'a> FullScreen<'a> {
    fn of(native_wayland_window: &'a NativeWaylandWindow, gnome_shell: &'a GnomeShell) -> FullScreen<'a> {
        native_wayland_window.make_fullscreen(gnome_shell);
        FullScreen { native_wayland_window, gnome_shell }
    }
}

impl Drop for FullScreen<'_> {
    fn drop(&mut self) {
        self.native_wayland_window.unmake_fullscreen(self.gnome_shell);
    }
}

/// The opacity of the dimming around a target, of the colour `INK`: 153 of
/// 255.
const DIMMING_OPACITY: f32 = 0.6;
/// How far a channel may be from the colour expected, after the blending and
/// the scaling.
const CHANNEL_TOLERANCE: f32 = 14.0;

/// How many pixels of `screenshot` differ from those of `other`, below
/// GNOME Shell's top bar, whose clock changes and where the screen sharing
/// indicator shows while a cast is open.
fn differing_pixels_below_the_top_bar(screenshot: &Screenshot, other: &Screenshot) -> usize {
    let top_bar_rows = (40.0 * screenshot.scale_factor).round() as usize;
    let row_length = screenshot.width as usize * 4;
    screenshot.rgba[top_bar_rows * row_length..]
        .as_chunks::<4>()
        .0
        .iter()
        .zip(other.rgba[top_bar_rows * row_length..].as_chunks::<4>().0)
        .filter(|(pixel, other_pixel)| pixel != other_pixel)
        .count()
}

fn same_colour(before: &Rgba<u8>, after: &Rgba<u8>) -> bool {
    (0..3).all(|channel| (f32::from(before[channel]) - f32::from(after[channel])).abs() <= CHANNEL_TOLERANCE)
}

/// Whether `after` is `before` behind the dimming.
fn dimmed(before: &Rgba<u8>, after: &Rgba<u8>) -> bool {
    (0..3).all(|channel| {
        let expected =
            f32::from(before[channel]) * (1.0 - DIMMING_OPACITY) + f32::from(INK.to_array()[channel]) * DIMMING_OPACITY;
        (f32::from(after[channel]) - expected).abs() <= CHANNEL_TOLERANCE
    })
}

/// Asserts that the dimming reaches each edge of the primary display, whose
/// top-left corner is at `origin` in the screenshots, and which is `size`
/// large: at the first and the last pixel of its left, right and bottom
/// edges, below the top bar, and away from the target, the mascot and the
/// panel, which the tests keep near the middle.
fn assert_dimmed_to_the_edges(before: &RgbaImage, after: &RgbaImage, origin: (i32, i32), size: (i32, i32)) {
    let (left, top) = (origin.0 as u32, origin.1 as u32);
    let (right, bottom) = (left + size.0 as u32 - 1, top + size.1 as u32 - 1);
    let below_the_top_bar = top + size.1 as u32 / 3;
    for (x, y) in [(left, below_the_top_bar), (right, below_the_top_bar), (left, bottom), (right, bottom)] {
        assert!(
            dimmed(before.get_pixel(x, y), after.get_pixel(x, y)),
            "({x}, {y}) is not dimmed: {:?} before, {:?} after",
            before.get_pixel(x, y),
            after.get_pixel(x, y)
        );
    }
}

/// Asserts that the hole in the dimming, inside the ring, holds `target`, of
/// the primary display at `origin` in `screenshot`, and is centred on it: the
/// screenshot's undimmed pixels, of the colour of the target's middle,
/// connected to it.
fn assert_ringed(screenshot: &RgbaImage, target: PixelRect, origin: (i32, i32)) {
    let middle = (
        (origin.0 as f64 + target.x + target.width / 2.0) as u32,
        (origin.1 as f64 + target.y + target.height / 2.0) as u32,
    );
    let (min, max) = hole_around(screenshot, middle).expect("no ring closes the hole around the target");
    let hole_middle = (f64::from(min.0 + max.0 + 1) / 2.0, f64::from(min.1 + max.1 + 1) / 2.0);
    let target_middle =
        (f64::from(origin.0) + target.x + target.width / 2.0, f64::from(origin.1) + target.y + target.height / 2.0);
    assert!(
        (hole_middle.0 - target_middle.0).abs() <= 2.0 && (hole_middle.1 - target_middle.1).abs() <= 2.0,
        "the hole, from {min:?} to {max:?}, is not centred on the target, centred on {target_middle:?}"
    );
    assert!(
        f64::from(max.0 - min.0 + 1) >= target.width && f64::from(max.1 - min.1 + 1) >= target.height,
        "the hole, from {min:?} to {max:?}, is smaller than the target"
    );
}

/// The bounds of the pixels of `middle`'s colour connected to it, or `None`
/// when they reach 300 pixels away, as with no ring to close them.
fn hole_around(screenshot: &RgbaImage, middle: (u32, u32)) -> Option<((u32, u32), (u32, u32))> {
    const REACH: u32 = 300;
    let colour = *screenshot.get_pixel(middle.0, middle.1);
    let mut seen = std::collections::HashSet::from([middle]);
    let mut queue = VecDeque::from([middle]);
    let (mut min, mut max) = (middle, middle);
    while let Some((x, y)) = queue.pop_front() {
        if x.abs_diff(middle.0) >= REACH || y.abs_diff(middle.1) >= REACH {
            return None;
        }
        min = (min.0.min(x), min.1.min(y));
        max = (max.0.max(x), max.1.max(y));
        for (next_x, next_y) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
            if next_x < screenshot.width()
                && next_y < screenshot.height()
                && same_colour(&colour, screenshot.get_pixel(next_x, next_y))
                && seen.insert((next_x, next_y))
            {
                queue.push_back((next_x, next_y));
            }
        }
    }
    Some((min, max))
}

/// How many pixels of `area`, its left, top, width and height, are of the
/// ring's yellow, or the mascot's.
fn yellow_pixels(screenshot: &RgbaImage, area: (u32, u32, u32, u32)) -> usize {
    let (left, top, width, height) = area;
    (top..top + height)
        .flat_map(|y| (left..left + width).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let Rgba([red, green, blue, _]) = *screenshot.get_pixel(x, y);
            red > 220 && (170..=235).contains(&green) && blue < 90
        })
        .count()
}

/// The rectangle of the panel's window, the user interface's smaller
/// override-redirect window, as GNOME Shell shows it, in the pixels of the
/// primary display, which is at `primary_display_on_stage`.
fn panel_window_rect(gnome_shell: &GnomeShell, primary_display_on_stage: PrimaryDisplayOnStage) -> PixelRect {
    let frame_rect = gnome_shell.eval(&format!(
        "const windows = global.get_window_actors().map(actor => actor.meta_window)
             .filter(window => window.is_override_redirect() && window.get_pid() === {});
         const rects = windows.map(window => window.get_frame_rect())
             .sort((one, other) => one.width * one.height - other.width * other.height);
         [rects[0].x, rects[0].y, rects[0].width, rects[0].height].join(' ')",
        std::process::id()
    ));
    let numbers: Vec<f64> = frame_rect.trim_matches('"').split(' ').map(|number| number.parse().unwrap()).collect();
    let pixels_per_stage_unit = primary_display_on_stage.pixels_per_stage_unit;
    PixelRect {
        x: (numbers[0] - primary_display_on_stage.x) * pixels_per_stage_unit,
        y: (numbers[1] - primary_display_on_stage.y) * pixels_per_stage_unit,
        width: numbers[2] * pixels_per_stage_unit,
        height: numbers[3] * pixels_per_stage_unit,
    }
}

/// The bounds, in `screenshot`, of the pixels of the colour `INK`, which
/// fills the panel's box, its tail and its pills, in and around `area` of
/// the primary display at `primary_display_on_stage`, or `None` where there
/// are none.
fn ink_bounds(
    screenshot: &RgbaImage,
    gnome_shell: &GnomeShell,
    primary_display_on_stage: PrimaryDisplayOnStage,
    area: PixelRect,
) -> Option<((u32, u32), (u32, u32))> {
    const AROUND: f64 = 60.0;
    let screenshot_point =
        |x: f64, y: f64| primary_display_on_stage.screenshot_point(gnome_shell, screenshot.width(), x, y);
    let (left, top) = screenshot_point(area.x - AROUND, area.y - AROUND);
    let (right, bottom) = screenshot_point(area.x + area.width + AROUND, area.y + area.height + AROUND);
    let ink = Rgba(INK.to_array());
    let mut bounds: Option<((u32, u32), (u32, u32))> = None;
    for y in top..bottom.min(screenshot.height()) {
        for x in left..right.min(screenshot.width()) {
            if same_colour(&ink, screenshot.get_pixel(x, y)) {
                let ((min_x, min_y), (max_x, max_y)) = bounds.unwrap_or(((x, y), (x, y)));
                bounds = Some(((min_x.min(x), min_y.min(y)), (max_x.max(x), max_y.max(y))));
            }
        }
    }
    bounds
}
