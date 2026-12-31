//! Orchestration eframe : conserve l'ordre original des traitements et panneaux.
//! Les sections sont implémentées dans les sous-modules par responsabilité.

mod capture;
mod panels;
mod input;
mod dialogs;
mod print;
mod demo;

use eframe::egui;
use super::application::TuxloopApp;

impl eframe::App for TuxloopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.capture_schedule(ctx);
        self.apply_theme(ctx);
        self.handle_input(ctx);
        self.draw_ribbon(ctx);
        self.draw_status_bar(ctx);
        self.draw_panes(ctx);
        self.draw_center(ctx);
        self.auto_preview(ctx);
        self.image_file_dialog();
        self.startup_fit();
        self.quit_dialog(ctx);
        self.about_dialog(ctx);
        self.grid_dialog(ctx);
        self.open_error_dialog(ctx);
        self.print_preview_dialog(ctx);
        self.print_config_dialog(ctx);
        self.retro_dialog(ctx);
        self.close_document_dialog(ctx);
        self.capture_events(ctx);
        self.history_barrier();
        self.demo();
        self.debug_shot(ctx);
    }
}
