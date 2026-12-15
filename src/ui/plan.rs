//! Aba Treino: rotina, bloco de 4 semanas, catálogo de drills e checklists.

use chrono::NaiveDate;
use eframe::egui::{self, Ui};

use crate::model::Store;
use crate::training::{self, DrillCategory};
use crate::ui::{self as t, card, chip, meter, section_title, ACCENT, BLUE, GREEN, MUTED, PURPLE};

pub fn show(ui: &mut Ui, store: &mut Store, today: NaiveDate) -> bool {
    let mut changed = false;
    let week_index = ((today - store.profile.started_at).num_days().max(0) / 7) as usize % 4;
    let week = training::week_focus(week_index);

    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(format!("Semana {} de 4 — {}", week.week, week.title))
                        .size(18.0)
                        .strong(),
                );
                ui.label(
                    egui::RichText::new(store.profile.role.focus())
                        .size(12.5)
                        .color(MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                chip(ui, &format!("alvo: {}", week.metric), ACCENT);
                chip(ui, store.profile.role.label(), BLUE);
            });
        });
        ui.add_space(6.0);
        ui.label(egui::RichText::new(week.detail).size(12.5));
    });

    ui.add_space(12.0);

    ui.columns(2, |cols| {
        card(&mut cols[0], |ui| {
            section_title(
                ui,
                "Aquecimento",
                &format!("{} minutos antes de qualquer partida", training::warmup_minutes()),
            );
            for step in training::WARMUP {
                step_row(ui, step.title, step.minutes, step.detail, ACCENT);
            }
        });

        card(&mut cols[1], |ui| {
            section_title(
                ui,
                "Rotina diária",
                &format!("{} minutos nos dias sem partida oficial", training::routine_minutes()),
            );
            for step in training::DAILY_ROUTINE {
                step_row(ui, step.title, step.minutes, step.detail, BLUE);
            }
        });
    });

    ui.add_space(12.0);

    card(ui, |ui| {
        section_title(ui, "Bloco de 4 semanas", "não pule etapa: cada semana tem um alvo");
        for (i, week) in training::BLOCK.iter().enumerate() {
            let current = i == week_index;
            egui::Frame::none()
                .fill(if current { t::CARD_HI } else { t::CARD })
                .stroke(egui::Stroke::new(
                    if current { 1.5_f32 } else { 1.0_f32 },
                    if current { ACCENT } else { t::BORDER },
                ))
                .inner_margin(egui::Margin::same(10.0))
                .rounding(egui::Rounding::same(8.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(format!("SEMANA {}", week.week))
                                .size(10.5)
                                .color(if current { ACCENT } else { MUTED }),
                        );
                        ui.label(egui::RichText::new(week.title).size(13.5).strong());
                        if current {
                            chip(ui, "semana atual", ACCENT);
                        }
                    });
                    ui.label(egui::RichText::new(week.detail).size(11.5).color(MUTED));
                    ui.label(
                        egui::RichText::new(format!("alvo: {}", week.metric))
                            .size(11.0)
                            .color(GREEN),
                    );
                });
            ui.add_space(6.0);
        }
    });

    ui.add_space(12.0);

    card(ui, |ui| {
        section_title(
            ui,
            "Catálogo de drills",
            "clique na categoria para ver os exercícios com alvo mensurável",
        );
        for category in DrillCategory::ALL {
            let drills = training::drills_in(category);
            let header = format!(
                "{}  ·  {} drill(s)  ·  {} min",
                category.label(),
                drills.len(),
                training::drill_minutes(category)
            );
            egui::CollapsingHeader::new(egui::RichText::new(header).size(13.0))
                .id_salt(category.label())
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!("resolve: {}", category.fixes()))
                            .size(11.5)
                            .color(MUTED),
                    );
                    ui.add_space(4.0);
                    for drill in drills {
                        egui::Frame::none()
                            .fill(t::CARD_HI)
                            .inner_margin(egui::Margin::same(9.0))
                            .rounding(egui::Rounding::same(7.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(egui::RichText::new(drill.name).size(12.5).strong());
                                    ui.label(
                                        egui::RichText::new(format!("{} min", drill.minutes))
                                            .size(11.0)
                                            .color(MUTED),
                                    );
                                    chip(ui, drill.map, PURPLE);
                                });
                                ui.label(
                                    egui::RichText::new(format!("alvo: {}", drill.target))
                                        .size(11.5)
                                        .color(GREEN),
                                );
                                ui.label(
                                    egui::RichText::new(drill.why).size(11.0).color(MUTED),
                                );
                            });
                        ui.add_space(5.0);
                    }
                });
        }
    });

    ui.add_space(12.0);

    ui.columns(2, |cols| {
        card(&mut cols[0], |ui| {
            let keys: Vec<&str> = training::VOD_CHECKLIST.iter().map(|(k, _)| *k).collect();
            let (done, total) = store.check_progress(&keys);
            section_title(ui, "Checklist de revisão", "marque o que já fez nesta semana");
            meter(
                ui,
                done as f32 / total.max(1) as f32,
                GREEN,
                &format!("{done}/{total} concluídos"),
            );
            ui.add_space(4.0);
            for (key, label) in training::VOD_CHECKLIST {
                let mut value = store.is_check_done(key);
                if ui.checkbox(&mut value, egui::RichText::new(*label).size(12.0)).changed() {
                    store.set_check(key, value);
                    changed = true;
                }
            }
        });

        card(&mut cols[1], |ui| {
            section_title(ui, "Regras de mental e descanso", "as que mais separam amador de pro");
            for rule in training::MENTAL_RULES {
                ui.horizontal_top(|ui| {
                    ui.label(egui::RichText::new("•").color(ACCENT));
                    ui.label(egui::RichText::new(*rule).size(12.0));
                });
                ui.add_space(3.0);
            }
        });
    });

    ui.add_space(10.0);
    ui.label(
        egui::RichText::new(
            "Mapas de treino citados são conteúdo da comunidade do Steam Workshop (Aim Botz, \
             Yprac, Recoil Master, CSGOHUB, Aim_Rush). Nada aqui injeta arquivo no jogo.",
        )
        .size(10.5)
        .color(MUTED),
    );

    changed
}

fn step_row(ui: &mut Ui, title: &str, minutes: u32, detail: &str, color: egui::Color32) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("{minutes:>2} min"))
                .size(11.5)
                .monospace()
                .color(color),
        );
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(title).size(12.5).strong());
            ui.label(egui::RichText::new(detail).size(11.0).color(MUTED));
        });
    });
    ui.add_space(3.0);
}
