//! Aba Progresso: comparação de blocos, tendência e distribuição de treino.

use chrono::{Datelike, NaiveDate};
use eframe::egui::{self, Ui};

use crate::metrics::{self, Metric};
use crate::model::{SessionKind, Store};
use crate::ui::{self as t, card, chip, line_chart, meter, section_title, ACCENT, BLUE, GREEN, MUTED, RED, YELLOW};

pub fn show(ui: &mut Ui, store: &Store, today: NaiveDate) {
    let matches = store.match_sessions();
    let last10 = metrics::averages(matches.iter().copied().take(10));
    let prev10 = metrics::averages(matches.iter().copied().skip(10).take(10));

    // --- Comparação de blocos --------------------------------------------
    card(ui, |ui| {
        section_title(
            ui,
            "Últimas 10 partidas vs. 10 anteriores",
            "compare blocos, não partida a partida — é o que mostra direção de verdade",
        );
        if last10.match_samples == 0 {
            ui.label(
                egui::RichText::new("Registre partidas para ver a comparação.")
                    .size(12.0)
                    .color(MUTED),
            );
            return;
        }
        ui.columns(4, |cols| {
            delta_card(&mut cols[0], "ADR", last10.adr, prev10.adr, false, 5.0);
            delta_card(&mut cols[1], "HS %", last10.hs, prev10.hs, false, 2.0);
            delta_card(&mut cols[2], "K/D", last10.kd, prev10.kd, false, 0.1);
            delta_card(&mut cols[3], "Aproveitamento %", last10.winrate, prev10.winrate, false, 3.0);
        });
        if prev10.match_samples == 0 {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Ainda não há 10 partidas anteriores para comparar.")
                    .size(11.0)
                    .color(YELLOW),
            );
        }
    });

    ui.add_space(12.0);

    // --- Benchmarks detalhados -------------------------------------------
    card(ui, |ui| {
        section_title(
            ui,
            "Onde você está",
            "faixas de referência próprias do app: iniciante · intermediário · avançado · pro",
        );
        let avg = metrics::averages(matches.iter().copied());
        let week_minutes = metrics::minutes_between(store, metrics::monday_of(today), today) as f32;
        let rows = [
            (Metric::HsPct, avg.hs),
            (Metric::Adr, avg.adr),
            (Metric::Kd, avg.kd),
            (Metric::Winrate, avg.winrate),
            (Metric::WeeklyMinutes, week_minutes),
        ];
        for (metric, value) in rows {
            let level = metrics::level_for(metric, value);
            let target = metric.next_target(value);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(metric.label()).size(13.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    chip(ui, level.label(), t::level_color(level));
                    ui.label(
                        egui::RichText::new(metric.format(value))
                            .size(13.0)
                            .strong(),
                    );
                });
            });
            meter(
                ui,
                metrics::level_progress(metric, value),
                t::level_color(level),
                &format!(
                    "próximo alvo: {} para {}",
                    metric.format(target),
                    metrics::level_for(metric, target).label()
                ),
            );
            ui.add_space(6.0);
        }
    });

    ui.add_space(12.0);

    // --- Tendências -------------------------------------------------------
    ui.columns(3, |cols| {
        trend_card(&mut cols[0], "ADR", store, Metric::Adr, ACCENT, Some(75.0));
        trend_card(&mut cols[1], "Headshot %", store, Metric::HsPct, GREEN, Some(45.0));
        trend_card(&mut cols[2], "K/D", store, Metric::Kd, BLUE, Some(1.1));
    });

    ui.add_space(12.0);

    ui.columns(2, |cols| {
        card(&mut cols[0], |ui| {
            section_title(ui, "Volume por semana", "últimas 12 semanas (minutos)");
            let weeks = metrics::weekly_minutes(store, today, 12);
            let bars: Vec<(String, f32)> = weeks
                .iter()
                .map(|(start, minutes)| (format!("{:02}/{:02}", start.day(), start.month()), *minutes as f32))
                .collect();
            t::bar_chart(
                ui,
                &bars,
                ACCENT,
                Some(store.profile.weekly_goal_minutes as f32),
                140.0,
            );
            let total: u32 = weeks.iter().map(|(_, m)| *m).sum();
            ui.label(
                egui::RichText::new(format!(
                    "{} min em 12 semanas · {} dias com treino",
                    total,
                    metrics::active_days(store.sessions.iter())
                ))
                .size(11.0)
                .color(MUTED),
            );
        });

        card(&mut cols[1], |ui| {
            section_title(ui, "Como o tempo foi distribuído", "minutos por tipo de sessão");
            let mut bars: Vec<(String, f32)> = Vec::new();
            for kind in SessionKind::ALL {
                let minutes: u32 = store
                    .sessions
                    .iter()
                    .filter(|s| s.kind == kind)
                    .map(|s| s.minutes)
                    .sum();
                if minutes > 0 {
                    bars.push((short_kind(kind).to_string(), minutes as f32));
                }
            }
            bars.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            if bars.is_empty() {
                ui.label(egui::RichText::new("Sem sessões registradas ainda.").size(12.0).color(MUTED));
            } else {
                t::bar_chart(ui, &bars, BLUE, None, 140.0);
                let top = &bars[0];
                ui.label(
                    egui::RichText::new(format!(
                        "maior parte do tempo em {} — equilibrar com revisão e mental",
                        top.0
                    ))
                    .size(11.0)
                    .color(MUTED),
                );
            }
        });
    });

    ui.add_space(12.0);

    // --- Melhor dia da semana --------------------------------------------
    card(ui, |ui| {
        section_title(ui, "Melhor dia da semana", "média de HS% e ADR por dia");
        let names = ["seg", "ter", "qua", "qui", "sex", "sáb", "dom"];
        let mut bars: Vec<(String, f32)> = Vec::new();
        let mut best: Option<(usize, f32)> = None;
        for (idx, name) in names.iter().enumerate() {
            let values: Vec<f32> = matches
                .iter()
                .filter(|s| s.date.weekday().num_days_from_monday() as usize == idx && s.stats.adr > 0.0)
                .map(|s| s.stats.adr)
                .collect();
            let mean = if values.is_empty() {
                0.0
            } else {
                values.iter().sum::<f32>() / values.len() as f32
            };
            if mean > 0.0 && best.map(|(_, v)| mean > v).unwrap_or(true) {
                best = Some((idx, mean));
            }
            bars.push(((*name).to_string(), mean));
        }
        t::bar_chart(ui, &bars, t::PURPLE, Some(75.0), 130.0);
        match best {
            Some((idx, value)) => {
                ui.label(
                    egui::RichText::new(format!(
                        "Seu melhor dia é {} (ADR médio {:.0}). Agende os treinos mais duros nele.",
                        names[idx], value
                    ))
                    .size(11.0)
                    .color(GREEN),
                );
            }
            None => {
                ui.label(
                    egui::RichText::new("Ainda sem ADR registrado em partidas.")
                        .size(11.0)
                        .color(MUTED),
                );
            }
        }
    });
}

fn short_kind(kind: SessionKind) -> &'static str {
    match kind {
        SessionKind::Aim => "aim",
        SessionKind::Spray => "spray",
        SessionKind::Prefire => "prefire",
        SessionKind::Utility => "util",
        SessionKind::Movement => "mov",
        SessionKind::Match => "partida",
        SessionKind::Scrim => "scrim",
        SessionKind::Demo => "demo",
        SessionKind::Physical => "físico",
        SessionKind::Mental => "mental",
    }
}

fn delta_card(ui: &mut Ui, label: &str, current: f32, previous: f32, invert: bool, tolerance: f32) {
    let has_both = current > 0.0 && previous > 0.0;
    let delta = current - previous;
    let color = if !has_both {
        MUTED
    } else if delta.abs() < tolerance {
        YELLOW
    } else if (delta > 0.0) != invert {
        GREEN
    } else {
        RED
    };
    card(ui, |ui| {
        ui.label(egui::RichText::new(label).size(10.5).color(MUTED));
        ui.label(
            egui::RichText::new(if current > 0.0 {
                metrics::format_num(current, 2)
            } else {
                "—".into()
            })
            .size(22.0)
            .strong(),
        );
        if has_both {
            let arrow = if delta >= 0.0 { "+" } else { "-" };
            let delta = metrics::format_num(delta.abs(), 2);
            ui.label(
                egui::RichText::new(format!("{arrow}{delta} vs. bloco anterior"))
                    .size(11.0)
                    .color(color),
            );
        } else {
            ui.label(
                egui::RichText::new("sem base de comparação")
                    .size(11.0)
                    .color(MUTED),
            );
        }
    });
}

fn trend_card(ui: &mut Ui, label: &str, store: &Store, metric: Metric, color: egui::Color32, goal: Option<f32>) {
    card(ui, |ui| {
        let points: Vec<(NaiveDate, f32)> = store
            .match_sessions()
            .iter()
            .filter_map(|s| metric_value(metric, &s.stats).map(|v| (s.date, v)))
            .take(20)
            .collect();
        let mut values: Vec<f32> = points.iter().map(|(_, v)| *v).collect();
        values.reverse();

        section_title(ui, label, &format!("últimas {} partidas", values.len()));
        line_chart(ui, &values, color, goal, 110.0);

        let slope = metrics::slope(&points);
        match slope {
            Some(s) if s > 0.02 => {
                let value = metrics::format_num(s, 2);
                ui.label(
                    egui::RichText::new(format!("+{value} por dia — subindo"))
                        .size(11.0)
                        .color(GREEN),
                )
            }
            Some(s) if s < -0.02 => {
                let value = metrics::format_num(s.abs(), 2);
                ui.label(
                    egui::RichText::new(format!("-{value} por dia — caindo"))
                        .size(11.0)
                        .color(RED),
                )
            }
            Some(_) => ui.label(
                egui::RichText::new("estável — sem tendência clara").size(11.0).color(YELLOW),
            ),
            None => ui.label(
                egui::RichText::new("faltam dados para tendência")
                    .size(11.0)
                    .color(MUTED),
            ),
        };
    });
}

fn metric_value(metric: Metric, stats: &crate::model::Stats) -> Option<f32> {
    match metric {
        Metric::Adr => (stats.adr > 0.0).then_some(stats.adr),
        Metric::HsPct => (stats.hs_pct > 0.0).then_some(stats.hs_pct),
        Metric::Kd => stats.kd(),
        Metric::Winrate => stats.winrate(),
        Metric::WeeklyMinutes => None,
    }
}
