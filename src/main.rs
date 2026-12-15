//! Ponto de entrada do CS2 Coach (aplicativo desktop).

// Evita abrir um console junto da janela no Windows (MSVC e GNU).
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use cs2_coach::app::CoachApp;
use cs2_coach::icon;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1320.0, 860.0])
            .with_min_inner_size([1040.0, 660.0])
            .with_title("CS2 Coach — treino e desempenho")
            // Ícone pintado em código: barra de tarefas e Alt+Tab deixam de
            // mostrar o ícone genérico de executável.
            .with_icon(icon::icon_data(256)),
        ..Default::default()
    };

    eframe::run_native(
        "CS2 Coach",
        options,
        Box::new(|cc| Ok(Box::new(CoachApp::new(cc)))),
    )
}
