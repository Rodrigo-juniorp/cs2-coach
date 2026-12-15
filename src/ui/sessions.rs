//! Aba Sessões: formulário de registro e histórico.

use chrono::NaiveDate;
use eframe::egui::{self, Ui};

use crate::app::SessionForm;
use crate::metrics;
use crate::model::{Session, SessionKind, Store};
use crate::ui::{self as t, card, chip, section_title, MUTED, RED, GREEN, ACCENT};

/// Filtro do histórico.
#[derive(Debug, Clone)]
pub struct SessionFilter {
    pub kind: Option<SessionKind>,
    pub days: u32,
}

impl Default for SessionFilter {
    fn default() -> Self {
        Self {
            kind: None,
            days: 30,
        }
    }
}

/// Retorna `true` quando algum dado foi alterado (para o app salvar).
pub fn show(
    ui: &mut Ui,
    store: &mut Store,
    form: &mut SessionForm,
    filter: &mut SessionFilter,
    today: NaiveDate,
) -> bool {
    let mut changed = false;

    form_ui(ui, store, form, today, &mut changed);
    ui.add_space(14.0);
    history_ui(ui, store, filter, today, &mut changed);

    changed
}

fn form_ui(ui: &mut Ui, store: &mut Store, form: &mut SessionForm, today: NaiveDate, changed: &mut bool) {
    card(ui, |ui| {
        section_title(
            ui,
            "Registrar sessão",
            "tudo é opcional além de data, tipo e duração — preencha o que você mediu",
        );

        egui::Grid::new("form_base")
            .num_columns(4)
            .spacing([14.0, 8.0])
            .show(ui, |ui| {
                ui.label("Data");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut form.date_text)
                            .hint_text("dd/mm/aaaa")
                            .desired_width(92.0),
                    );
                    if ui.small_button("hoje").clicked() {
                        form.date_text = today.format("%d/%m/%Y").to_string();
                    }
                });

                ui.label("Tipo");
                egui::ComboBox::from_id_salt("session_kind")
                    .width(170.0)
                    .selected_text(form.kind.label())
                    .show_ui(ui, |ui| {
                        for kind in SessionKind::ALL {
                            ui.selectable_value(&mut form.kind, kind, kind.label());
                        }
                    });
                ui.end_row();

                ui.label("Duração (min)");
                ui.add(egui::DragValue::new(&mut form.minutes).speed(5).range(0..=600));
                ui.label("Mapa");
                ui.add(
                    egui::TextEdit::singleline(&mut form.map)
                        .hint_text("Mirage, Inferno, Aim Botz…")
                        .desired_width(170.0),
                );
                ui.end_row();
            });

        ui.add_space(8.0);
        let is_match = form.kind.is_match();
        if is_match {
            ui.label(egui::RichText::new("Estatísticas da partida").size(12.5).strong());
            egui::Grid::new("form_match")
                .num_columns(6)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Rounds");
                    ui.add(egui::DragValue::new(&mut form.stats.rounds).range(0..=90));
                    ui.label("Vencidos");
                    ui.add(egui::DragValue::new(&mut form.stats.won).range(0..=90));
                    ui.label("K / D / A");
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut form.stats.kills).range(0..=200));
                        ui.add(egui::DragValue::new(&mut form.stats.deaths).range(0..=200));
                        ui.add(egui::DragValue::new(&mut form.stats.assists).range(0..=200));
                    });
                    ui.end_row();

                    ui.label("ADR");
                    ui.add(egui::DragValue::new(&mut form.stats.adr).speed(0.5).range(0.0..=300.0));
                    ui.label("HS %");
                    ui.add(egui::DragValue::new(&mut form.stats.hs_pct).speed(0.5).range(0.0..=100.0));
                    ui.label("Dano util.");
                    ui.add(
                        egui::DragValue::new(&mut form.stats.utility_dmg)
                            .speed(0.5)
                            .range(0.0..=200.0),
                    );
                    ui.end_row();
                });
        } else {
            ui.label(egui::RichText::new("Resultado do drill").size(12.5).strong());
            egui::Grid::new("form_drill")
                .num_columns(4)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Score do drill");
                    ui.add(
                        egui::DragValue::new(&mut form.stats.aim_score)
                            .speed(0.5)
                            .range(0.0..=100.0),
                    );
                    ui.label("Precisão %");
                    ui.add(
                        egui::DragValue::new(&mut form.stats.accuracy)
                            .speed(0.5)
                            .range(0.0..=100.0),
                    );
                    ui.end_row();
                });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("Energia");
            ui.add(egui::Slider::new(&mut form.energy, 1..=5));
            ui.add_space(10.0);
            ui.label("Foco");
            ui.add(egui::Slider::new(&mut form.focus, 1..=5));
        });

        ui.add_space(6.0);
        ui.label("Observações");
        ui.add(
            egui::TextEdit::multiline(&mut form.notes)
                .hint_text("O que funcionou, o que errou, o que treinar amanhã…")
                .desired_rows(2)
                .desired_width(f32::INFINITY),
        );

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .add(
                    egui::Button::new(
                        egui::RichText::new("Salvar sessão").strong().color(egui::Color32::BLACK),
                    )
                    .fill(ACCENT),
                )
                .clicked()
            {
                match form.build(today) {
                    Ok(session) => {
                        store.insert_session(session);
                        form.reset(today);
                        form.error = None;
                        *changed = true;
                    }
                    Err(message) => form.error = Some(message),
                }
            }
            if ui.button("Limpar").clicked() {
                form.reset(today);
                form.error = None;
            }
            if let Some(error) = &form.error {
                ui.label(egui::RichText::new(error).color(RED).size(12.0));
            }
        });
    });
}

fn history_ui(
    ui: &mut Ui,
    store: &mut Store,
    filter: &mut SessionFilter,
    today: NaiveDate,
    changed: &mut bool,
) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            section_title(ui, "Histórico", "");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::ComboBox::from_id_salt("filter_days")
                    .width(110.0)
                    .selected_text(match filter.days {
                        7 => "7 dias".to_string(),
                        30 => "30 dias".to_string(),
                        90 => "90 dias".to_string(),
                        _ => "tudo".to_string(),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut filter.days, 7, "7 dias");
                        ui.selectable_value(&mut filter.days, 30, "30 dias");
                        ui.selectable_value(&mut filter.days, 90, "90 dias");
                        ui.selectable_value(&mut filter.days, 0, "tudo");
                    });
                egui::ComboBox::from_id_salt("filter_kind")
                    .width(160.0)
                    .selected_text(match filter.kind {
                        Some(kind) => kind.label(),
                        None => "todos os tipos",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut filter.kind, None, "todos os tipos");
                        for kind in SessionKind::ALL {
                            ui.selectable_value(&mut filter.kind, Some(kind), kind.label());
                        }
                    });
            });
        });
        ui.add_space(4.0);

        let from = if filter.days == 0 {
            NaiveDate::from_ymd_opt(1970, 1, 1).unwrap()
        } else {
            today - chrono::Duration::days(filter.days as i64)
        };

        let mut remove: Option<u64> = None;
        let mut shown = 0usize;
        for session in store.sessions_desc() {
            if session.date < from {
                continue;
            }
            if let Some(kind) = filter.kind {
                if session.kind != kind {
                    continue;
                }
            }
            shown += 1;
            session_row(ui, session, &mut remove);
        }

        if shown == 0 {
            ui.label(
                egui::RichText::new("Nenhuma sessão nesse filtro. Registre a primeira acima.")
                    .size(12.0)
                    .color(MUTED),
            );
        }

        if let Some(id) = remove {
            store.remove_session(id);
            *changed = true;
        }
    });
}

fn session_row(ui: &mut Ui, session: &Session, remove: &mut Option<u64>) {
    egui::Frame::none()
        .fill(t::CARD_HI)
        .stroke(egui::Stroke::new(1.0_f32, t::BORDER))
        .inner_margin(egui::Margin::same(10.0))
        .rounding(egui::Rounding::same(8.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(session.date.format("%d/%m/%Y").to_string())
                        .size(12.5)
                        .strong(),
                );
                chip(ui, session.kind.label(), ACCENT);
                ui.label(
                    egui::RichText::new(format!("{} min", session.minutes))
                        .size(12.0)
                        .color(MUTED),
                );
                if !session.map.trim().is_empty() {
                    ui.label(
                        egui::RichText::new(session.map.trim())
                            .size(12.0)
                            .color(t::BLUE),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(egui::Button::new(egui::RichText::new("remover").size(11.0)).small())
                        .clicked()
                    {
                        *remove = Some(session.id);
                    }
                });
            });

            let stats = &session.stats;
            let mut parts: Vec<String> = Vec::new();
            if let Some(kd) = stats.kd() {
                parts.push(format!("K/D {}", metrics::format_num(kd, 2)));
            }
            if let Some(wr) = stats.winrate() {
                parts.push(format!("{:.0}% rounds", wr));
            }
            if stats.adr > 0.0 {
                parts.push(format!("ADR {}", metrics::format_num(stats.adr, 1)));
            }
            if stats.hs_pct > 0.0 {
                parts.push(format!("HS {}%", metrics::format_num(stats.hs_pct, 1)));
            }
            if stats.accuracy > 0.0 {
                parts.push(format!("precisão {:.0}%", stats.accuracy));
            }
            if stats.aim_score > 0.0 {
                parts.push(format!("score {:.0}", stats.aim_score));
            }
            if stats.utility_dmg > 0.0 {
                parts.push(format!("util {:.0}", stats.utility_dmg));
            }
            if !parts.is_empty() {
                ui.label(
                    egui::RichText::new(parts.join("  ·  "))
                        .size(12.0)
                        .color(if stats.hs_pct >= 45.0 { GREEN } else { t::TEXT }),
                );
            }
            ui.label(
                egui::RichText::new(format!(
                    "foco {}/5 · energia {}/5",
                    session.focus, session.energy
                ))
                .size(11.0)
                .color(MUTED),
            );
            if !session.notes.trim().is_empty() {
                ui.label(
                    egui::RichText::new(session.notes.trim())
                        .size(11.5)
                        .color(MUTED)
                        .italics(),
                );
            }
        });
    ui.add_space(6.0);
}
