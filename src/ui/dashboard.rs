//! Aba Painel: resumo do jogador, diagnóstico da semana e benchmarks.

use chrono::{Datelike, NaiveDate};
use eframe::egui::{self, Ui};

use crate::app::Tab;
use crate::metrics::{self, Metric};
use crate::model::Store;
use crate::training;
use crate::ui::{self as t, card, chip, line_chart, meter, section_title, stat_card, ACCENT, BLUE, GREEN, MUTED, RED, YELLOW};

pub fn show(ui: &mut Ui, store: &Store, today: NaiveDate, tab: &mut Tab) {
    let profile = &store.profile;
    let week_minutes = metrics::minutes_between(store, metrics::monday_of(today), today);
    let goal = profile.weekly_goal_minutes.max(1);
    let streak_days = metrics::streak(&store.sessions, today);
    let score = metrics::consistency(store, today);
    let matches = store.match_sessions();
    let avg = metrics::averages(matches.iter().copied());

    // --- Cabeçalho ---------------------------------------------------------
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            let name = if profile.nickname.trim().is_empty() {
                "jogador"
            } else {
                profile.nickname.trim()
            };
            ui.label(
                egui::RichText::new(format!("Olá, {name}"))
                    .size(24.0)
                    .strong(),
            );
            let objetivo = if profile.goal.trim().is_empty() {
                "Defina sua meta na aba Perfil para o plano ficar mais preciso."
            } else {
                profile.goal.trim()
            };
            ui.label(egui::RichText::new(objetivo).size(12.5).color(MUTED));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(egui::Button::new(
                    egui::RichText::new("Registrar sessão").strong().color(egui::Color32::BLACK),
                )
                .fill(ACCENT))
                .clicked()
            {
                *tab = Tab::Sessions;
            }
            chip(ui, profile.role.label(), BLUE);
        });
    });

    ui.add_space(10.0);

    // --- Cards de topo ----------------------------------------------------
    ui.columns(4, |cols| {
        let goal_pct = week_minutes as f32 / goal as f32 * 100.0;
        stat_card(
            &mut cols[0],
            "Semana atual",
            &format!("{week_minutes} min"),
            &format!("{goal_pct:.0}% da meta de {goal} min"),
            if goal_pct >= 100.0 { GREEN } else { ACCENT },
        );
        stat_card(
            &mut cols[1],
            "Sequência",
            &format!("{streak_days} d"),
            if streak_days >= 3 { "hábito em formação" } else { "treine hoje para subir" },
            if streak_days >= 5 { GREEN } else { YELLOW },
        );
        stat_card(
            &mut cols[2],
            "Consistência",
            &format!("{score:.0}/100"),
            "adesão + sequência + estabilidade",
            if score >= 60.0 { GREEN } else if score >= 35.0 { YELLOW } else { RED },
        );
        stat_card(
            &mut cols[3],
            "Partidas",
            &format!("{}", matches.len()),
            &format!("{} sessões no total", store.sessions.len()),
            BLUE,
        );
    });

    ui.add_space(12.0);

    // --- Diagnóstico + benchmarks ----------------------------------------
    ui.columns(2, |cols| {
        card(&mut cols[0], |ui| {
            section_title(
                ui,
                "Diagnóstico da semana",
                "gerado a partir das suas últimas sessões",
            );
            let insights = metrics::diagnose(store, today);
            if insights.is_empty() {
                ui.label(egui::RichText::new("Sem alertas. Mantenha o plano.").color(GREEN));
            }
            for insight in insights.iter().take(5) {
                let color = t::tone_color(insight.tone);
                egui::Frame::none()
                    .fill(egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 16))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 90)))
                    .inner_margin(egui::Margin::same(10.0))
                    .rounding(egui::Rounding::same(8.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new(&insight.title).size(13.0).strong().color(color));
                        ui.label(egui::RichText::new(&insight.detail).size(11.5).color(t::TEXT));
                    });
                ui.add_space(6.0);
            }
        });

        card(&mut cols[1], |ui| {
            section_title(ui, "Benchmarks", "onde você está em cada métrica");
            if avg.match_samples == 0 {
                ui.label(
                    egui::RichText::new(
                        "Registre partidas para comparar suas métricas com as faixas de referência.",
                    )
                    .size(12.0)
                    .color(MUTED),
                );
            } else {
                let values = [
                    (Metric::HsPct, avg.hs),
                    (Metric::Adr, avg.adr),
                    (Metric::Kd, avg.kd),
                    (Metric::Winrate, avg.winrate),
                    (Metric::WeeklyMinutes, week_minutes as f32),
                ];
                for (metric, value) in values {
                    let level = metrics::level_for(metric, value);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(metric.label()).size(12.5));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            chip(ui, level.label(), t::level_color(level));
                            ui.label(
                                egui::RichText::new(metric.format(value))
                                    .size(12.5)
                                    .strong()
                                    .color(t::TEXT),
                            );
                        });
                    });
                    // A barra mostra o quanto falta DENTRO da faixa atual; sem a
                    // legenda ela parece "valor de 0 a 100" e engana.
                    let caption = match level.next() {
                        Some(next) => format!(
                            "faltam {} para {}",
                            metric.format((metric.next_target(value) - value).max(0.0)),
                            next.label()
                        ),
                        None => "no topo das faixas do app".to_string(),
                    };
                    meter(
                        ui,
                        metrics::level_progress(metric, value),
                        t::level_color(level),
                        &caption,
                    );
                    ui.add_space(4.0);
                }
            }
        });
    });

    ui.add_space(12.0);

    // --- Volume + evolução da mira ---------------------------------------
    ui.columns(2, |cols| {
        card(&mut cols[0], |ui| {
            section_title(ui, "Volume por semana", "últimas 8 semanas (minutos)");
            let weeks = metrics::weekly_minutes(store, today, 8);
            let bars: Vec<(String, f32)> = weeks
                .iter()
                .map(|(start, minutes)| (format!("{:02}/{:02}", start.day(), start.month()), *minutes as f32))
                .collect();
            let bars = if bars.is_empty() {
                vec![("--".to_string(), 0.0)]
            } else {
                bars
            };
            t::bar_chart(ui, &bars, ACCENT, Some(goal as f32), 130.0);
            ui.label(
                egui::RichText::new(format!(
                    "meta: {goal} min/semana · média das últimas 4 semanas: {} min",
                    weeks.iter().rev().take(4).map(|(_, m)| *m).sum::<u32>() / 4
                ))
                .size(11.0)
                .color(MUTED),
            );
        });

        card(&mut cols[1], |ui| {
            section_title(ui, "Headshot % por partida", "últimas 15 partidas registradas");
            // `matches` vem da mais recente para a mais antiga; o gráfico desenha
            // da esquerda para a direita, então invertemos depois de cortar.
            let mut series: Vec<f32> = matches
                .iter()
                .filter(|s| s.stats.hs_pct > 0.0)
                .take(15)
                .map(|s| s.stats.hs_pct)
                .collect();
            series.reverse();
            line_chart(ui, &series, GREEN, Some(45.0), 130.0);
            let trend = metrics::slope(
                &matches
                    .iter()
                    .filter(|s| s.stats.hs_pct > 0.0)
                    .map(|s| (s.date, s.stats.hs_pct))
                    .collect::<Vec<_>>(),
            );
            match trend {
                Some(slope) if slope > 0.05 => {
                    let slope = metrics::format_num(slope, 2);
                    ui.label(egui::RichText::new(format!("+{slope}% por dia — em evolução")).size(11.0).color(GREEN));
                }
                Some(slope) if slope < -0.05 => {
                    let slope = metrics::format_num(slope.abs(), 2);
                    ui.label(egui::RichText::new(format!("-{slope}% por dia — voltar ao prefire")).size(11.0).color(RED));
                }
                Some(_) => {
                    ui.label(egui::RichText::new("estável — hora de subir o alvo").size(11.0).color(YELLOW));
                }
                None => {
                    ui.label(egui::RichText::new("dados insuficientes para tendência").size(11.0).color(MUTED));
                }
            }
        });
    });

    ui.add_space(12.0);

    // --- Foco do dia -----------------------------------------------------
    card(ui, |ui| {
        section_title(ui, "Foco de hoje", "o que treinar agora, na ordem");
        let weekday = today.weekday().num_days_from_monday();
        let category = training::category_for_day(weekday);
        ui.horizontal_wrapped(|ui| {
            chip(ui, category.label(), ACCENT);
            ui.label(egui::RichText::new(category.fixes()).size(12.0).color(MUTED));
        });
        ui.add_space(4.0);
        for drill in training::drills_in(category).iter().take(2) {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("•").color(ACCENT));
                ui.label(egui::RichText::new(drill.name).size(12.5).strong());
                ui.label(egui::RichText::new(format!("· {} min", drill.minutes)).size(11.5).color(MUTED));
                ui.label(egui::RichText::new(format!("· {}", drill.target)).size(11.5).color(t::TEXT));
            });
        }
        let week_index = ((today - store.profile.started_at).num_days().max(0) / 7) as usize % 4;
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(training::focus_text(store.profile.role, week_index))
                .size(12.0)
                .color(BLUE),
        );
        if ui.link("abrir o plano completo").clicked() {
            *tab = Tab::Plan;
        }
    });

    // --- Aviso de amostra ------------------------------------------------
    if avg.match_samples > 0 && avg.match_samples < 5 {
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(format!(
                "Médias calculadas com {} partida(s). Nível de confiança baixo até 5.",
                avg.match_samples
            ))
            .size(11.0)
            .color(YELLOW),
        );
    }
}
