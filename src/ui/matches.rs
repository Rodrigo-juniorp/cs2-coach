//! Aba de partidas: importação de demos e leitura da partida selecionada.
//!
//! A aba não conhece o parser: recebe o estado de importação já pronto do
//! [`crate::app::CoachApp`] e só desenha.

use eframe::egui::{self, Align, Color32, Layout, RichText, Rounding, Sense, Ui, Vec2};

use crate::demo;
use crate::model::{MatchMode, MatchRecord, PlayerRecord, Store};
use crate::ui::{self, ACCENT, BLUE, BORDER, CARD, CARD_HI, GREEN, MUTED, RED, TEXT, YELLOW};

/// Estado da importação em andamento (compartilhado com a thread de leitura).
#[derive(Debug, Clone, Default)]
pub struct ImportState {
    /// Pastas de onde os demos serão lidos.
    pub folders: Vec<String>,
    /// Texto do campo para adicionar uma pasta nova.
    pub new_folder: String,
    /// Mensagens de progresso/erro para mostrar na tela.
    pub log: Vec<String>,
    /// Importação em andamento.
    pub running: bool,
}

/// O que fazer quando o jogador clica em importar.
pub enum Action {
    Nada,
    Importar,
    Remover(String),
    /// Copiar o resumo da partida (para colar no Epaminondas) e abrir o app.
    Analisar(String),
}

pub fn show(
    ui: &mut Ui,
    store: &mut Store,
    state: &mut ImportState,
    selected: &mut Option<String>,
) -> Action {
    let mut action = Action::Nada;

    header(ui, store, state, &mut action);
    ui.add_space(6.0);

    if store.matches.is_empty() {
        empty_state(ui);
        return action;
    }

    ui.horizontal_top(|ui| {
        let list_width = 380.0_f32.min(ui.available_width() * 0.45);
        ui.allocate_ui_with_layout(
            Vec2::new(list_width, ui.available_height()),
            Layout::top_down(Align::Min),
            |ui| match_list(ui, store, selected),
        );
        ui.add_space(4.0);
        ui.vertical(|ui| {
            match selected.as_deref().and_then(|id| store.matches.iter().find(|m| m.id == id)) {
                Some(record) => {
                    let record = record.clone();
                    detail(ui, &record, store.profile.steam_id, &mut action);
                }
                None => {
                    ui::card(ui, |ui| {
                        ui.label(
                            egui::RichText::new("Escolha uma partida na lista para ver os detalhes.")
                                .size(13.0)
                                .color(MUTED),
                        );
                    });
                }
            }
        });
    });

    action
}

fn header(ui: &mut Ui, store: &mut Store, state: &mut ImportState, action: &mut Action) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new("Partidas do CS2").size(22.0).strong().color(TEXT));
            ui.label(
                RichText::new(
                    "Leitura local dos arquivos .dem: funciona para Premier, competitivo e demos da GamersClub.",
                )
                .size(12.0)
                .color(MUTED),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let pode = !state.folders.is_empty() && !state.running;
            let botao = ui.add_enabled(
                pode,
                egui::Button::new(RichText::new(if state.running {
                    "lendo demos…"
                } else {
                    "Importar demos"
                }))
                .fill(if pode { ACCENT } else { CARD_HI }),
            );
            if botao.clicked() {
                *action = Action::Importar;
            }
            if ui.button("usar pasta do CS2").clicked() {
                if let Some(dir) = demo::steam_replays_dir() {
                    let path = dir.to_string_lossy().to_string();
                    if !store.demo_folders.contains(&path) {
                        store.demo_folders.push(path);
                    }
                    sincronizar_pastas(store, state);
                    state.log.push("Pasta do CS2 adicionada.".into());
                } else {
                    state
                        .log
                        .push("Não achei a pasta do CS2. Adicione o caminho à mão.".into());
                }
            }
        });
    });

    ui.add_space(8.0);

    ui::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Pastas").size(12.0).color(MUTED));
            ui.add(
                egui::TextEdit::singleline(&mut state.new_folder)
                    .hint_text("C:\\caminho\\para\\as\\demos")
                    .desired_width(ui.available_width() - 90.0),
            );
            if ui.button("adicionar").clicked() {
                let caminho = state.new_folder.trim().to_string();
                if !caminho.is_empty() && !store.demo_folders.contains(&caminho) {
                    store.demo_folders.push(caminho);
                    state.new_folder.clear();
                    sincronizar_pastas(store, state);
                }
            }
        });

        if store.demo_folders.is_empty() {
            ui.label(
                RichText::new("Nenhuma pasta configurada. Clique em \"usar pasta do CS2\".")
                    .size(11.5)
                    .color(YELLOW),
            );
        } else {
            for pasta in store.demo_folders.clone() {
                ui.horizontal(|ui| {
                    let existe = std::path::Path::new(&pasta).is_dir();
                    ui.label(
                        RichText::new(if existe { "•" } else { "×" })
                            .size(12.0)
                            .color(if existe { GREEN } else { RED }),
                    );
                    ui.label(RichText::new(&pasta).size(11.5).color(if existe { MUTED } else { RED }));
                    if ui.small_button("remover").clicked() {
                        store.demo_folders.retain(|p| p != &pasta);
                        sincronizar_pastas(store, state);
                    }
                });
            }
        }

        if !state.log.is_empty() {
            ui.add_space(4.0);
            for line in state.log.iter().rev().take(4) {
                ui.label(RichText::new(line).size(11.5).color(MUTED));
            }
        }
    });
}

fn empty_state(ui: &mut Ui) {
    ui.add_space(20.0);
    ui::card(ui, |ui| {
        ui.label(RichText::new("Nenhuma partida importada").size(16.0).strong().color(TEXT));
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "O CS2 guarda as demos em game\\csgo\\replays dentro da pasta do jogo. \
                 Baixe as partidas pelo jogo (ou pela GamersClub), aponte a pasta aqui e \
                 o app lê mapa, placar, jogadores e estatísticas rodada a rodada.",
            )
            .size(12.5)
            .color(MUTED),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Nada é enviado para a internet: a leitura acontece no seu computador.",
            )
            .size(12.0)
            .color(BLUE),
        );
    });
}

fn match_list(ui: &mut Ui, store: &mut Store, selected: &mut Option<String>) {
    let steam_id = store.profile.steam_id;
    let mut remover = None;
    for record in store.matches_desc() {
        let id = record.id.clone();
        let selecionada = selected.as_deref() == Some(id.as_str());
        let resposta = egui::Frame::none()
            .fill(if selecionada { CARD_HI } else { CARD })
            .stroke(egui::Stroke::new(1.0_f32, if selecionada { ACCENT } else { BORDER }))
            .rounding(Rounding::same(10.0))
            .inner_margin(egui::Margin::same(10.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                linha_da_lista(ui, record, steam_id, &id, &mut remover)
            })
            .response;

        if resposta.interact(Sense::click()).clicked() {
            *selected = Some(id.clone());
        }
        ui.add_space(6.0);
    }
    if let Some(id) = remover {
        store.remove_match(&id);
        if selected.as_deref() == Some(id.as_str()) {
            *selected = None;
        }
    }
}

fn linha_da_lista(
    ui: &mut Ui,
    record: &MatchRecord,
    steam_id: u64,
    id: &str,
    remover: &mut Option<String>,
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if record.map.is_empty() { "mapa desconhecido" } else { &record.map })
                        .size(13.5)
                        .strong()
                        .color(TEXT),
                );
                let cor_modo = match record.mode {
                    MatchMode::Premier => YELLOW,
                    MatchMode::Competitive => BLUE,
                    MatchMode::Externo => ACCENT,
                    MatchMode::Desconhecido => MUTED,
                };
                ui::chip(ui, record.mode.label(), cor_modo);
            });
            ui.label(
                RichText::new(format!(
                    "{}  ·  {} rounds",
                    record.date.format("%d/%m/%Y"),
                    record.rounds
                ))
                .size(11.0)
                .color(MUTED),
            );
        });

        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            if ui.small_button("×").on_hover_text("remover partida").clicked() {
                *remover = Some(id.to_string());
            }
            ui.vertical(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.label(RichText::new(record.score_label()).size(16.0).strong().color(TEXT));
                });
                let texto = match record.result_for(steam_id) {
                    Some(true) => ("vitória", GREEN),
                    Some(false) => ("derrota", RED),
                    None => ("—", MUTED),
                };
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.label(RichText::new(texto.0).size(11.0).color(texto.1));
                });
            });
        });
    });
}

fn detail(ui: &mut Ui, record: &MatchRecord, steam_id: u64, action: &mut Action) {

    ui::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(if record.map.is_empty() { "mapa desconhecido" } else { &record.map })
                        .size(20.0)
                        .strong()
                        .color(TEXT),
                );
                ui.label(
                    RichText::new(format!(
                        "{}  ·  {} rounds  ·  {}  ·  lido em {} ms",
                        record.date.format("%d/%m/%Y"),
                        record.rounds,
                        record.mode.label(),
                        record.parsed_ms
                    ))
                    .size(11.5)
                    .color(MUTED),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (cor, texto) = match record.result_for(steam_id) {
                    Some(true) => (GREEN, "vitória"),
                    Some(false) => (RED, "derrota"),
                    None => (MUTED, "sem seu SteamID no perfil"),
                };
                ui.label(RichText::new(texto).size(12.0).color(cor));
                ui.label(RichText::new(record.score_label()).size(26.0).strong().color(TEXT));
            });
        });
    });

    ui.add_space(8.0);
    if let Some(me) = record.player(steam_id) {
        minha_partida(ui, record, me);
        ui.add_space(8.0);
    }
    placar_por_rodada(ui, record);
    ui.add_space(8.0);
    tabela_de_jogadores(ui, record, steam_id);

    if let Some(me) = record.player(steam_id) {
        ui.add_space(8.0);
        ui::card(ui, |ui| {
            ui.label(
                RichText::new("Análise com IA (Epaminondas)")
                    .size(13.0)
                    .strong()
                    .color(TEXT),
            );
            ui.label(
                RichText::new(
                    "Copia um resumo completo desta partida para a área de transferência \
                     e abre o Epaminondas — cole lá (Ctrl+V) para receber a análise.",
                )
                .size(11.5)
                .color(MUTED),
            );
            ui.add_space(4.0);
            let botao = egui::Button::new(
                RichText::new("Analisar no Epaminondas")
                    .size(12.5)
                    .strong()
                    .color(egui::Color32::BLACK),
            )
            .fill(ACCENT);
            if ui.add(botao).clicked() {
                *action = Action::Analisar(prompt_epaminondas(record, me));
            }
        });
    }
}

/// Monta o texto de análise da partida para colar no Epaminondas.
fn prompt_epaminondas(record: &MatchRecord, me: &PlayerRecord) -> String {
    let resultado = match record.result_for(me.steam_id) {
        Some(true) => "vitória",
        Some(false) => "derrota",
        None => "empate/indefinido",
    };
    let mut texto = format!(
        "Analise minha partida de CS2 ({}) e me diga, em português:\n\
         1. Quais foram meus maiores erros (considere ADR, KAST e HS abaixo)?\n\
         2. Em quais rounds eu decidi a partida (positiva ou negativamente)?\n\
         3. Qual é o foco de treino mais importante para esta semana?\n\n\
         Partida: {} · {} · placar {} ({})\n\
         Minhas estatísticas: K/D/A {}/{}/{} · ADR {:.0} · HS {:.0}% · KAST {:.0}% · dano de utilitária {} · inimigos cegados {}\n\n\
         Estatísticas por round (K/D/A e dano):\n",
        record.mode.label(),
        record.date.format("%d/%m/%Y"),
        record.map,
        record.score_label(),
        resultado,
        me.kills,
        me.deaths,
        me.assists,
        me.adr(record.rounds),
        me.hs_pct(),
        me.kast_pct(),
        me.utility_damage,
        me.enemies_flashed,
    );
    for (i, round) in record.round_scores.iter().enumerate() {
        let anterior = if i == 0 { None } else { record.round_scores.get(i - 1) };
        let r = me.rounds.get(i);
        texto.push_str(&format!(
            "Round {}: {}x{} ({}) — eu: K{} D{} A{} dmg{}\n",
            i + 1,
            round.ct,
            round.t,
            match round.winner(anterior) {
                2 => "CT",
                3 => "T",
                _ => "?",
            },
            r.map_or(0, |r| r.kills),
            r.map_or(0, |r| r.deaths),
            r.map_or(0, |r| r.assists),
            r.map_or(0, |r| r.damage),
        ));
    }
    texto
}

fn minha_partida(ui: &mut Ui, record: &MatchRecord, me: &PlayerRecord) {
    ui.horizontal(|ui| {
        let largura = (ui.available_width() - 30.0) / 4.0;
        for (label, valor, cor) in [
            ("K / D / A", format!("{} / {} / {}", me.kills, me.deaths, me.assists), TEXT),
            ("ADR", format!("{:.0}", me.adr(record.rounds)), BLUE),
            ("KAST", format!("{:.0}%", me.kast_pct()), GREEN),
            ("HS", format!("{:.0}%", me.hs_pct()), YELLOW),
        ] {
            ui.allocate_ui(Vec2::new(largura, 62.0), |ui| {
                ui::stat_card(ui, label, &valor, "", cor);
            });
        }
    });
}

fn placar_por_rodada(ui: &mut Ui, record: &MatchRecord) {
    ui::card(ui, |ui| {
        ui.label(RichText::new("Rodada a rodada").size(13.0).strong().color(TEXT));
        ui.label(
            RichText::new("verde = round vencido pelo seu lado, vermelho = perdido")
                .size(10.5)
                .color(MUTED),
        );
        ui.add_space(6.0);

        if record.round_scores.is_empty() {
            ui.label(RichText::new("Sem dados de rodada nesta demo.").size(12.0).color(MUTED));
            return;
        }

        let meu_team = record.player(0).map(|_| 0).unwrap_or(0);
        let _ = meu_team;

        let largura = ui.available_width();
        let altura = 46.0;
        let (_, painter) = ui.allocate_painter(Vec2::new(largura, altura), Sense::hover());
        let area = painter.clip_rect();
        let total = record.round_scores.len().max(1);
        let slot = area.width() / total as f32;
        let lado_meu = record
            .winner_team();

        for (i, round) in record.round_scores.iter().enumerate() {
            let anterior = if i == 0 {
                None
            } else {
                record.round_scores.get(i - 1)
            };
            let vencedor = round.winner(anterior);
            let cor = match vencedor {
                2 => egui::Color32::from_rgb(76, 148, 240),
                3 => egui::Color32::from_rgb(226, 154, 66),
                _ => CARD_HI,
            };
            let x = area.left() + slot * i as f32;
            let barra = egui::Rect::from_min_size(
                egui::pos2(x + 1.0, area.top() + 12.0),
                Vec2::new((slot - 2.0).max(2.0), 20.0),
            );
            painter.rect_filled(barra, Rounding::same(3.0), cor);
            if slot >= 18.0 {
                painter.text(
                    egui::pos2(barra.center().x, area.bottom() - 6.0),
                    egui::Align2::CENTER_CENTER,
                    format!("{}", i + 1),
                    egui::FontId::proportional(9.0),
                    MUTED,
                );
            }
        }

        let _ = lado_meu;
        ui.label(
            RichText::new(format!(
                "azul = CT   laranja = T   ·   final {} x {}",
                record.score_ct, record.score_t
            ))
            .size(10.5)
            .color(MUTED),
        );
    });
}

fn tabela_de_jogadores(ui: &mut Ui, record: &MatchRecord, steam_id: u64) {
    ui::card(ui, |ui| {
        ui.label(RichText::new("Jogadores").size(13.0).strong().color(TEXT));
        ui.add_space(6.0);

        egui::Grid::new("tabela_jogadores")
            .num_columns(8)
            .spacing([14.0, 6.0])
            .striped(false)
            .show(ui, |ui| {
                for titulo in ["jogador", "lado", "K", "D", "A", "ADR", "KAST", "HS%"] {
                    ui.label(RichText::new(titulo.to_uppercase()).size(10.0).color(MUTED));
                }
                ui.end_row();

                for player in ordered_players(record) {
                    let eu = player.steam_id == steam_id && steam_id != 0;
                    let cor_nome = if eu { ACCENT } else { TEXT };
                    let nome = if eu {
                        format!("{} (você)", player.name)
                    } else {
                        player.name.clone()
                    };
                    ui.label(RichText::new(nome).size(12.5).strong().color(cor_nome));
                    ui.label(
                        RichText::new(match player.team {
                            2 => "CT",
                            3 => "T",
                            _ => "—",
                        })
                        .size(12.0)
                        .color(if player.team == 2 { BLUE } else { ACCENT }),
                    );
                    ui.label(RichText::new(player.kills.to_string()).size(12.5).color(TEXT));
                    ui.label(RichText::new(player.deaths.to_string()).size(12.5).color(TEXT));
                    ui.label(RichText::new(player.assists.to_string()).size(12.5).color(TEXT));
                    ui.label(
                        RichText::new(format!("{:.0}", player.adr(record.rounds)))
                            .size(12.5)
                            .color(TEXT),
                    );
                    ui.label(
                        RichText::new(format!("{:.0}%", player.kast_pct()))
                            .size(12.5)
                            .color(TEXT),
                    );
                    ui.label(
                        RichText::new(format!("{:.0}%", player.hs_pct()))
                            .size(12.5)
                            .color(TEXT),
                    );
                    ui.end_row();
                }
            });

        if steam_id == 0 {
            ui.add_space(4.0);
            ui.label(
                RichText::new("Defina seu SteamID no Perfil para o app destacar você.")
                    .size(11.0)
                    .color(YELLOW),
            );
        }
    });
}

fn ordered_players(record: &MatchRecord) -> Vec<&PlayerRecord> {
    let mut list: Vec<&PlayerRecord> = record.players.iter().collect();
    list.sort_by(|a, b| {
        b.kills
            .cmp(&a.kills)
            .then(a.deaths.cmp(&b.deaths))
            .then(b.assists.cmp(&a.assists))
    });
    list
}

/// Mantém `state.folders` igual às pastas do perfil, sem duplicar.
pub fn sincronizar_pastas(store: &Store, state: &mut ImportState) {
    state.folders = store.demo_folders.clone();
}

#[allow(dead_code)]
fn cor_do_time(team: u8) -> Color32 {
    match team {
        2 => BLUE,
        3 => ACCENT,
        _ => MUTED,
    }
}
