//! Tema, widgets e gráficos desenhados à mão (sem dependência extra).
//!
//! Manter o desenho dos gráficos aqui, e não espalhado nas telas, evita que cada
//! aba invente um estilo diferente de barra ou card.

pub mod dashboard;
pub mod matches;
pub mod plan;
pub mod profile;
pub mod progress;
pub mod sessions;

use eframe::egui::{self, Align2, Color32, FontId, Rect, Rounding, Sense, Stroke, Ui, Vec2};

use crate::metrics::{Level, Tone};

// ---------------------------------------------------------------------------
// Paleta
// ---------------------------------------------------------------------------

pub const BG: Color32 = Color32::from_rgb(13, 16, 21);
pub const PANEL: Color32 = Color32::from_rgb(17, 21, 28);
pub const CARD: Color32 = Color32::from_rgb(22, 27, 35);
pub const CARD_HI: Color32 = Color32::from_rgb(29, 35, 45);
pub const BORDER: Color32 = Color32::from_rgb(38, 46, 58);
pub const TEXT: Color32 = Color32::from_rgb(231, 237, 243);
pub const MUTED: Color32 = Color32::from_rgb(139, 152, 168);

pub const ACCENT: Color32 = Color32::from_rgb(236, 166, 62);
pub const BLUE: Color32 = Color32::from_rgb(92, 160, 245);
pub const GREEN: Color32 = Color32::from_rgb(72, 197, 130);
pub const RED: Color32 = Color32::from_rgb(229, 92, 79);
pub const YELLOW: Color32 = Color32::from_rgb(240, 200, 90);
pub const PURPLE: Color32 = Color32::from_rgb(167, 122, 245);

pub fn tone_color(tone: Tone) -> Color32 {
    match tone {
        Tone::Good => GREEN,
        Tone::Warn => RED,
        Tone::Info => BLUE,
    }
}

pub fn level_color(level: Level) -> Color32 {
    match level {
        Level::Iniciante => RED,
        Level::Intermediario => YELLOW,
        Level::Avancado => BLUE,
        Level::Pro => GREEN,
    }
}

/// Aplica o tema escuro do app no contexto do egui.
///
/// O egui 0.30 aplica o tema do sistema por cima do estilo, então forçamos a
/// preferência para escuro antes de montar o `Style`. A chamada é idempotente e
/// barata (usada como garantia em [`crate::app::CoachApp::update`]).
pub fn apply_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Dark);

    let mut style = (*ctx.style()).clone();
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = CARD;
    visuals.extreme_bg_color = Color32::from_rgb(10, 13, 17);
    visuals.faint_bg_color = CARD_HI;
    visuals.override_text_color = Some(TEXT);
    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.inactive.bg_fill = CARD_HI;
    visuals.widgets.inactive.weak_bg_fill = CARD_HI;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(38, 46, 58);
    visuals.widgets.active.bg_fill = ACCENT;
    visuals.selection.bg_fill = Color32::from_rgb(60, 48, 24);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.window_rounding = Rounding::same(12.0);
    style.visuals = visuals;

    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.interact_size.y = 24.0;
    use egui::TextStyle::*;
    style.text_styles.insert(Heading, FontId::proportional(22.0));
    style.text_styles.insert(Body, FontId::proportional(14.0));
    style.text_styles.insert(Button, FontId::proportional(14.0));
    style.text_styles.insert(Small, FontId::proportional(12.0));
    style.text_styles.insert(Monospace, FontId::monospace(13.0));

    ctx.set_style(style);
}

// ---------------------------------------------------------------------------
// Blocos
// ---------------------------------------------------------------------------

/// Card padrão do app (fundo, borda e espaçamento interno consistentes).
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::none()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::same(14.0))
        .rounding(Rounding::same(10.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn section_title(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(egui::RichText::new(title).size(16.0).strong().color(TEXT));
    if !subtitle.is_empty() {
        ui.label(egui::RichText::new(subtitle).size(12.0).color(MUTED));
    }
    ui.add_space(4.0);
}

/// Card de número grande, usado no topo das abas.
pub fn stat_card(ui: &mut Ui, label: &str, value: &str, sub: &str, color: Color32) {
    card(ui, |ui| {
        ui.label(egui::RichText::new(label.to_uppercase()).size(10.5).color(MUTED));
        ui.add_space(3.0);
        ui.label(egui::RichText::new(value).size(24.0).strong().color(color));
        if !sub.is_empty() {
            ui.label(egui::RichText::new(sub).size(11.0).color(MUTED));
        }
    });
}

/// Etiqueta pequena com cor própria.
pub fn chip(ui: &mut Ui, text: &str, color: Color32) {
    egui::Frame::none()
        .fill(Color32::from_rgba_unmultiplied(
            color.r(),
            color.g(),
            color.b(),
            28,
        ))
        .stroke(Stroke::new(1.0_f32, color))
        .inner_margin(egui::Margin::symmetric(7.0, 3.0))
        .rounding(Rounding::same(20.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.0).color(color).strong());
        });
}

/// Barra de progresso desenhada manualmente (controle total da cor).
pub fn meter(ui: &mut Ui, fraction: f32, color: Color32, caption: &str) {
    let fraction = fraction.clamp(0.0, 1.0);
    let height = 8.0;
    let width = ui.available_width();
    let (_, painter) = ui.allocate_painter(Vec2::new(width, height), Sense::hover());
    let rect = painter.clip_rect();
    painter.rect_filled(rect, Rounding::same(4.0), CARD_HI);
    let filled = Rect::from_min_size(
        rect.min,
        Vec2::new((rect.width() * fraction).max(1.0), rect.height()),
    );
    painter.rect_filled(filled, Rounding::same(4.0), color);
    if !caption.is_empty() {
        ui.label(egui::RichText::new(caption).size(11.0).color(MUTED));
    }
}

// ---------------------------------------------------------------------------
// Gráficos
// ---------------------------------------------------------------------------

/// Gráfico de linha simples com linha de meta opcional.
pub fn line_chart(ui: &mut Ui, values: &[f32], color: Color32, goal: Option<f32>, height: f32) {
    let width = ui.available_width();
    let (_, painter) = ui.allocate_painter(Vec2::new(width, height), Sense::hover());
    let rect = painter.clip_rect().shrink2(Vec2::new(2.0, 6.0));
    painter.rect_filled(rect, Rounding::same(6.0), Color32::from_rgb(16, 20, 26));

    // Grade horizontal.
    for i in 1..4 {
        let y = rect.top() + rect.height() * i as f32 / 4.0;
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            Stroke::new(1.0_f32, Color32::from_rgb(28, 34, 43)),
        );
    }

    if values.len() < 2 {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "registre 2+ sessões para ver a curva",
            FontId::proportional(11.0),
            MUTED,
        );
        return;
    }

    let min = values.iter().cloned().fold(f32::INFINITY, f32::min);
    let max = values.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let span = (max - min).max(1.0);
    let pad = span * 0.12;
    let lo = min - pad;
    let hi = max + pad;

    let to_point = |i: usize, v: f32| {
        let x = rect.left() + rect.width() * i as f32 / (values.len() - 1) as f32;
        let y = rect.bottom() - rect.height() * ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
        egui::pos2(x, y)
    };

    if let Some(goal) = goal {
        let gy = rect.bottom() - rect.height() * ((goal - lo) / (hi - lo)).clamp(0.0, 1.0);
        painter.line_segment(
            [egui::pos2(rect.left(), gy), egui::pos2(rect.right(), gy)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 140)),
        );
        painter.text(
            egui::pos2(rect.right() - 4.0, gy - 12.0),
            Align2::RIGHT_CENTER,
            "meta",
            FontId::proportional(10.0),
            ACCENT,
        );
    }

    for i in 1..values.len() {
        painter.line_segment(
            [to_point(i - 1, values[i - 1]), to_point(i, values[i])],
            Stroke::new(2.0_f32, color),
        );
    }
    if let Some(last) = values.last() {
        let p = to_point(values.len() - 1, *last);
        painter.circle_filled(p, 3.5, color);
    }

    // Faixa de valores no canto.
    painter.text(
        egui::pos2(rect.left() + 6.0, rect.top() + 4.0),
        Align2::LEFT_TOP,
        format!(
            "máx {}  mín {}",
            crate::metrics::format_num(max, 1),
            crate::metrics::format_num(min, 1)
        ),
        FontId::proportional(10.0),
        MUTED,
    );
}

/// Gráfico de barras (uma barra por rótulo) com linha de meta opcional.
pub fn bar_chart(ui: &mut Ui, bars: &[(String, f32)], color: Color32, goal: Option<f32>, height: f32) {
    let width = ui.available_width();
    let (_, painter) = ui.allocate_painter(Vec2::new(width, height), Sense::hover());
    let area = painter.clip_rect();
    // Reserva 16 px embaixo para o rótulo do eixo não ser cortado.
    let rect = Rect::from_min_max(
        egui::pos2(area.left() + 2.0, area.top() + 6.0),
        egui::pos2(area.right() - 2.0, area.bottom() - 16.0),
    );
    painter.rect_filled(rect, Rounding::same(6.0), Color32::from_rgb(16, 20, 26));

    if bars.is_empty() {
        return;
    }

    let max = bars
        .iter()
        .map(|(_, v)| *v)
        .fold(0.0f32, f32::max)
        .max(goal.unwrap_or(0.0))
        .max(1.0);
    let slot = rect.width() / bars.len() as f32;

    for (i, (label, value)) in bars.iter().enumerate() {
        let bar_w = (slot * 0.55).max(4.0);
        let x = rect.left() + slot * i as f32 + (slot - bar_w) / 2.0;
        let h = rect.height() * (value / max).clamp(0.0, 1.0);
        let bar = Rect::from_min_size(
            egui::pos2(x, rect.bottom() - h),
            Vec2::new(bar_w, h.max(1.0)),
        );
        painter.rect_filled(bar, Rounding::same(3.0), color);
        painter.text(
            egui::pos2(x + bar_w / 2.0, (rect.bottom() - h - 10.0).max(rect.top() + 7.0)),
            Align2::CENTER_CENTER,
            format!("{value:.0}"),
            FontId::proportional(10.0),
            MUTED,
        );
        if i % 2 == 0 || bars.len() <= 8 {
            painter.text(
                egui::pos2(x + bar_w / 2.0, rect.bottom() + 3.0),
                Align2::CENTER_TOP,
                label,
                FontId::proportional(9.5),
                MUTED,
            );
        }
    }

    if let Some(goal) = goal {
        let gy = rect.bottom() - rect.height() * (goal / max).clamp(0.0, 1.0);
        painter.line_segment(
            [egui::pos2(rect.left(), gy), egui::pos2(rect.right(), gy)],
            Stroke::new(1.0_f32, ACCENT),
        );
    }
}

/// Linha de texto "rótulo ----- valor".
pub fn kv_row(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).size(12.5).color(MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(value).size(12.5).strong().color(color));
        });
    });
}
