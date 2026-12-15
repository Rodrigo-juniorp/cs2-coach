//! Aba Perfil: dados do jogador, metas e gerenciamento do save.

use chrono::NaiveDate;
use eframe::egui::{self, Ui};

use crate::metrics;
use crate::model::{Role, Store};
use crate::steam_auth::AuthState;
use crate::storage;
use crate::ui::{card, section_title, ACCENT, GREEN, MUTED, RED};

pub fn show(ui: &mut Ui, store: &mut Store, today: NaiveDate, auth: &AuthState) -> bool {
    let mut changed = false;

    login_card(ui, store, auth);
    ui.add_space(12.0);

    card(ui, |ui| {
        section_title(ui, "Jogador", "esses dados moldam o plano de treino");
        egui::Grid::new("profile_grid")
            .num_columns(2)
            .spacing([16.0, 10.0])
            .show(ui, |ui| {
                ui.label("Nickname");
                if ui
                    .add(egui::TextEdit::singleline(&mut store.profile.nickname).desired_width(220.0))
                    .changed()
                {
                    changed = true;
                }
                ui.end_row();

                ui.label("Função no time");
                egui::ComboBox::from_id_salt("role")
                    .width(220.0)
                    .selected_text(store.profile.role.label())
                    .show_ui(ui, |ui| {
                        for role in Role::ALL {
                            if ui
                                .selectable_value(&mut store.profile.role, role, role.label())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                ui.end_row();

                ui.label("SteamID64");
                let mut sid_text = if store.profile.steam_id == 0 {
                    String::new()
                } else {
                    store.profile.steam_id.to_string()
                };
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut sid_text)
                            .hint_text("7656119… (preenchido pelo login ou pelas demos)")
                            .desired_width(220.0),
                    )
                    .changed()
                {
                    let parsed = sid_text.trim().parse::<u64>().unwrap_or(0);
                    if parsed != store.profile.steam_id {
                        store.profile.steam_id = parsed;
                        changed = true;
                    }
                }
                ui.end_row();

                ui.label("Rating Premier");
                if ui
                    .add(egui::DragValue::new(&mut store.profile.premier_rating).speed(50).range(0..=40000))
                    .changed()
                {
                    changed = true;
                }
                ui.end_row();

                ui.label("Nível Faceit (0 = não joga)");
                if ui
                    .add(egui::DragValue::new(&mut store.profile.faceit_level).range(0..=10))
                    .changed()
                {
                    changed = true;
                }
                ui.end_row();

                ui.label("Meta semanal (minutos)");
                if ui
                    .add(
                        egui::DragValue::new(&mut store.profile.weekly_goal_minutes)
                            .speed(30)
                            .range(60..=3000),
                    )
                    .changed()
                {
                    changed = true;
                }
                ui.end_row();

                ui.label("Objetivo");
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut store.profile.goal)
                            .hint_text("ex.: chegar ao Premier 20k em 3 meses")
                            .desired_width(320.0),
                    )
                    .changed()
                {
                    changed = true;
                }
                ui.end_row();

                ui.label("Início do plano");
                let mut text = store.profile.started_at.format("%d/%m/%Y").to_string();
                if ui
                    .add(egui::TextEdit::singleline(&mut text).desired_width(130.0))
                    .changed()
                {
                    if let Ok(date) = NaiveDate::parse_from_str(text.trim(), "%d/%m/%Y") {
                        store.profile.started_at = date;
                        changed = true;
                    }
                }
                ui.end_row();
            });

        ui.add_space(6.0);
        let week_index = ((today - store.profile.started_at).num_days().max(0) / 7) as usize % 4;
        ui.label(
            egui::RichText::new(format!(
                "Bloco atual: semana {} de 4 · foco: {}",
                week_index + 1,
                crate::training::week_focus(week_index).title
            ))
            .size(12.0)
            .color(GREEN),
        );
    });

    ui.add_space(12.0);

    card(ui, |ui| {
        section_title(ui, "Seus dados", "tudo fica só nesta máquina");
        let path = storage::data_path();
        ui.label(
            egui::RichText::new(format!("Arquivo: {}", path.display()))
                .size(11.5)
                .monospace()
                .color(MUTED),
        );
        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let size_kb = metrics::format_num(size as f32 / 1024.0, 1);
        ui.label(
            egui::RichText::new(format!(
                "Tamanho: {size_kb} KB · {} sessões · formato v{}",
                store.sessions.len(),
                store.schema_version
            ))
            .size(11.5)
            .color(MUTED),
        );

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Salvar agora").clicked() {
                changed = true;
            }
            if ui.button("Salvar cópia de backup").clicked() {
                let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                let target = storage::data_dir().join(format!("backup-{stamp}.json"));
                match std::fs::copy(&path, &target) {
                    Ok(_) => ui.label(
                        egui::RichText::new(format!("cópia em {}", target.display()))
                            .size(11.5)
                            .color(GREEN),
                    ),
                    Err(err) => ui.label(
                        egui::RichText::new(format!("falhou: {err}")).size(11.5).color(RED),
                    ),
                };
            }
            if ui.button("Abrir pasta do save").clicked() {
                let dir = storage::data_dir();
                let _ = std::fs::create_dir_all(&dir);
                #[cfg(target_os = "windows")]
                let _ = std::process::Command::new("explorer").arg(&dir).spawn();
                #[cfg(target_os = "macos")]
                let _ = std::process::Command::new("open").arg(&dir).spawn();
                #[cfg(all(unix, not(target_os = "macos")))]
                let _ = std::process::Command::new("xdg-open").arg(&dir).spawn();
            }
        });

        ui.add_space(10.0);
        ui.label(egui::RichText::new("Zona de risco").size(12.5).strong().color(RED));
        ui.label(
            egui::RichText::new(
                "Apagar o histórico remove todas as sessões e o progresso dos checklists. \
                 O perfil e as metas continuam.",
            )
            .size(11.5)
            .color(MUTED),
        );

        let id = egui::Id::new("confirm_wipe");
        let mut confirm = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
        ui.horizontal(|ui| {
            if !confirm {
                if ui.button("Apagar histórico…").clicked() {
                    confirm = true;
                }
            } else {
                ui.label(egui::RichText::new("tem certeza?").size(12.0).color(RED));
                if ui
                    .add(egui::Button::new(egui::RichText::new("sim, apagar").color(RED)))
                    .clicked()
                {
                    store.sessions.clear();
                    store.checklist.clear();
                    confirm = false;
                    changed = true;
                }
                if ui.button("cancelar").clicked() {
                    confirm = false;
                }
            }
        });
        ui.data_mut(|d| d.insert_temp(id, confirm));
    });

    ui.add_space(12.0);

    card(ui, |ui| {
        section_title(ui, "Sobre", "");
        ui.label(
            egui::RichText::new(format!("CS2 Coach v{}", env!("CARGO_PKG_VERSION")))
                .size(12.0),
        );
        ui.label(
            egui::RichText::new(
                "App local. Lê os arquivos .dem do CS2/GamersClub que você importar e, \
                 se você fizer login com QR code, consulta seu perfil no Game Coordinator \
                 da Steam para mostrar o CS Rating do Premier. Não injeta nada no jogo.",
            )
            .size(11.5)
            .color(MUTED),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Feito em Rust com egui.").size(11.5).color(ACCENT));
            ui.hyperlink_to("repositório", "https://github.com/Rodrigo-juniorp/cs2-coach");
        });
    });

    changed
}

/// Cartão do login Steam: QR code para escanear com o app Steam.
/// Sem senha — o app recebe só o token da sessão aprovada no celular.
fn login_card(ui: &mut Ui, store: &Store, auth: &AuthState) {
    card(ui, |ui| {
        section_title(
            ui,
            "Login Steam",
            "escaneie com o app Steam para puxar SteamID e CS Rating do Premier",
        );

        if auth.running {
            if auth.challenge_url.is_empty() {
                ui.label(
                    egui::RichText::new("Gerando QR code… conectando na Steam.")
                        .size(12.5)
                        .color(MUTED),
                );
            } else if let Some(tex) = qr_texture(ui, &auth.challenge_url) {
                ui.horizontal(|ui| {
                    ui.add(egui::Image::new((tex.id(), egui::vec2(190.0, 190.0))));
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("1. Abra o app Steam no celular")
                                .size(12.5)
                                .strong(),
                        );
                        ui.label(
                            egui::RichText::new("2. Toque na câmera (QR) e escaneie o código")
                                .size(12.5)
                                .strong(),
                        );
                        ui.label(
                            egui::RichText::new("3. Aprove o acesso na tela do celular")
                                .size(12.5)
                                .strong(),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(
                                "Sem senha: quem aprova é o app oficial da Steam.",
                            )
                            .size(11.5)
                            .color(MUTED),
                        );
                    });
                });
            }
            ui.add_space(4.0);
            ui.label(egui::RichText::new(&auth.last_msg).size(11.5).color(MUTED));
        } else if store.profile.steam_id != 0 {
            ui.label(
                egui::RichText::new(format!(
                    "Conta vinculada · SteamID {} · Premier CS Rating {}",
                    store.profile.steam_id, store.profile.premier_rating
                ))
                .size(12.5)
                .color(GREEN),
            );
            ui.label(
                egui::RichText::new(
                    "O app destaca você automaticamente nas partidas importadas.",
                )
                .size(11.5)
                .color(MUTED),
            );
        } else {
            ui.label(egui::RichText::new(&auth.last_msg).size(12.0).color(RED));
            ui.label(
                egui::RichText::new(
                    "Sem login dá para usar tudo: importe as demos e o app descobre \
                     seu SteamID pelo histórico. O login só atualiza o CS Rating.",
                )
                .size(11.5)
                .color(MUTED),
            );
        }
    });
}

/// Gera (e cacheia na memória temporária da UI) a textura do QR code.
fn qr_texture(ui: &Ui, url: &str) -> Option<egui::TextureHandle> {
    let id = egui::Id::new("steam_qr_login");
    if let Some((cached_url, tex)) =
        ui.data(|d| d.get_temp::<(String, egui::TextureHandle)>(id))
    {
        if cached_url == url {
            return Some(tex);
        }
    }

    let code = qrcode::QrCode::new(url.as_bytes()).ok()?;
    let img = code
        .render::<image::Luma<u8>>()
        .dark_color(image::Luma([0u8]))
        .light_color(image::Luma([255u8]))
        .quiet_zone(true)
        .module_dimensions(6, 6)
        .build();
    let rgba = image::DynamicImage::ImageLuma8(img).to_rgba8();
    let (width, height) = (rgba.width() as usize, rgba.height() as usize);
    let color = egui::ColorImage::from_rgba_unmultiplied([width, height], &rgba);
    let tex = ui
        .ctx()
        .load_texture("steam-qr", color, egui::TextureOptions::NEAREST);
    ui.data_mut(|d| d.insert_temp(id, (url.to_string(), tex.clone())));
    Some(tex)
}
