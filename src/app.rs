//! Estado da aplicação e navegação entre abas.
//!
//! Toda gravação é adiada em ~700 ms para não escrever no disco a cada tecla.

use std::time::{Duration, Instant};

use chrono::{Local, NaiveDate};
use eframe::egui::{self, Ui};

use crate::model::{Session, SessionKind, Stats, Store};
use crate::storage;
use crate::ui::{self, sessions::SessionFilter, ACCENT, GREEN, MUTED, RED, YELLOW};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Sessions,
    Plan,
    Progress,
    Profile,
}

impl Tab {
    pub const ALL: [Tab; 5] = [Tab::Dashboard, Tab::Sessions, Tab::Plan, Tab::Progress, Tab::Profile];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Dashboard => "Painel",
            Tab::Sessions => "Sessões",
            Tab::Plan => "Treino",
            Tab::Progress => "Progresso",
            Tab::Profile => "Perfil",
        }
    }
}

/// Estado do formulário de nova sessão.
#[derive(Debug, Clone)]
pub struct SessionForm {
    pub date_text: String,
    pub kind: SessionKind,
    pub minutes: u32,
    pub map: String,
    pub stats: Stats,
    pub energy: u8,
    pub focus: u8,
    pub notes: String,
    pub error: Option<String>,
}

impl SessionForm {
    pub fn new(today: NaiveDate) -> Self {
        Self {
            date_text: today.format("%d/%m/%Y").to_string(),
            kind: SessionKind::Match,
            minutes: 45,
            map: String::new(),
            stats: Stats::default(),
            energy: 3,
            focus: 3,
            notes: String::new(),
            error: None,
        }
    }

    pub fn reset(&mut self, today: NaiveDate) {
        let keep_kind = self.kind;
        *self = Self::new(today);
        self.kind = keep_kind;
    }

    /// Valida e monta a sessão. A validação fica aqui (não na UI) para poder
    /// ser testada e para o servidor de dados nunca receber valor impossível.
    pub fn build(&self, today: NaiveDate) -> Result<Session, String> {
        let date = NaiveDate::parse_from_str(self.date_text.trim(), "%d/%m/%Y")
            .map_err(|_| "Data inválida: use dd/mm/aaaa.".to_string())?;
        if date > today {
            return Err("A data está no futuro.".into());
        }
        if self.minutes == 0 {
            return Err("Informe a duração em minutos.".into());
        }
        if self.minutes > 600 {
            return Err("Duração máxima por sessão: 600 minutos.".into());
        }
        if self.stats.won > self.stats.rounds {
            return Err("Rounds vencidos maior que rounds jogados.".into());
        }
        if !(1..=5).contains(&self.energy) || !(1..=5).contains(&self.focus) {
            return Err("Energia e foco vão de 1 a 5.".into());
        }
        if self.stats.hs_pct > 100.0 || self.stats.accuracy > 100.0 {
            return Err("Percentuais não podem passar de 100.".into());
        }

        let mut session = Session::new(0, date, self.kind);
        session.minutes = self.minutes;
        session.map = self.map.trim().to_string();
        session.stats = self.stats.clone();
        session.energy = self.energy;
        session.focus = self.focus;
        session.notes = self.notes.trim().to_string();
        Ok(session)
    }
}

pub struct CoachApp {
    pub store: Store,
    pub tab: Tab,
    pub form: SessionForm,
    pub filter: SessionFilter,
    dirty: bool,
    last_change: Option<Instant>,
    last_save: Option<Instant>,
    save_error: Option<String>,
    warning: Option<String>,
}

impl CoachApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::apply_theme(&cc.egui_ctx);
        let loaded = storage::load();
        let today = Local::now().date_naive();
        Self {
            store: loaded.store,
            tab: Tab::Dashboard,
            form: SessionForm::new(today),
            filter: SessionFilter::default(),
            dirty: false,
            last_change: None,
            last_save: None,
            save_error: None,
            warning: loaded.warning,
        }
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.last_change = Some(Instant::now());
    }

    fn save_if_needed(&mut self) {
        let due = match self.last_change {
            Some(when) => when.elapsed() > Duration::from_millis(700),
            None => false,
        };
        if self.dirty && due {
            match storage::save(&self.store) {
                Ok(()) => {
                    self.dirty = false;
                    self.last_save = Some(Instant::now());
                    self.save_error = None;
                }
                Err(err) => self.save_error = Some(err),
            }
        }
    }

    fn nav(&mut self, ui: &mut Ui) {
        ui.add_space(18.0);
        ui.label(
            egui::RichText::new("CS2")
                .size(11.0)
                .color(MUTED)
                .strong(),
        );
        ui.label(egui::RichText::new("COACH").size(24.0).strong().color(ACCENT));
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new("treino · desempenho · rotina")
                .size(10.5)
                .color(MUTED),
        );
        ui.add_space(18.0);

        for tab in Tab::ALL {
            let selected = self.tab == tab;
            let text = egui::RichText::new(tab.label())
                .size(13.5)
                .color(if selected { egui::Color32::BLACK } else { ui::TEXT });
            let button = egui::Button::new(text)
                .fill(if selected { ACCENT } else { ui::CARD })
                .stroke(egui::Stroke::new(1.0_f32,
                    if selected { ACCENT } else { ui::BORDER },
                ));
            if ui
                .add_sized([ui.available_width(), 34.0], button)
                .clicked()
            {
                self.tab = tab;
            }
            ui.add_space(4.0);
        }

        ui.add_space(14.0);
        ui.separator();
        ui.add_space(8.0);

        let score = crate::metrics::consistency(&self.store, Local::now().date_naive());
        ui.label(egui::RichText::new("consistência").size(10.5).color(MUTED));
        ui.label(
            egui::RichText::new(format!("{score:.0}/100"))
                .size(18.0)
                .strong()
                .color(if score >= 60.0 { GREEN } else if score >= 35.0 { YELLOW } else { RED }),
        );
        ui.add_space(8.0);
        let sessions = self.store.sessions.len();
        ui.label(
            egui::RichText::new(format!("{sessions} sessões registradas"))
                .size(10.5)
                .color(MUTED),
        );

        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .size(10.0)
                    .color(MUTED),
            );
            ui.label(
                egui::RichText::new(if self.dirty { "alterações não salvas" } else { "sincronizado" })
                    .size(10.0)
                    .color(if self.dirty { YELLOW } else { MUTED }),
            );
        });
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(self.tab.label().to_uppercase())
                    .size(11.0)
                    .strong()
                    .color(ACCENT),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(error) = &self.save_error {
                    ui.label(egui::RichText::new(format!("erro ao salvar: {error}")).size(11.5).color(RED));
                } else {
                    let text = match self.last_save {
                        Some(when) => format!("salvo há {}s", when.elapsed().as_secs()),
                        None => "salvamento automático ativo".to_string(),
                    };
                    ui.label(egui::RichText::new(text).size(11.0).color(MUTED));
                }
                if let Some(warning) = &self.warning {
                    ui.label(egui::RichText::new(warning).size(11.0).color(YELLOW));
                    if ui.small_button("ok").clicked() {
                        self.warning = None;
                    }
                }
            });
        });
    }
}

impl eframe::App for CoachApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // O egui reaplica o tema do sistema em alguns eventos (mudança de tema no
        // Windows, troca de monitor). Reaplicamos o tema do app quando ele cai.
        if ctx.style().visuals.panel_fill != ui::BG {
            ui::apply_theme(ctx);
        }

        let today = Local::now().date_naive();

        egui::SidePanel::left("nav")
            .frame(
                egui::Frame::none()
                    .fill(ui::PANEL)
                    .inner_margin(egui::Margin::same(12.0)),
            )
            .exact_width(196.0)
            .resizable(false)
            .show(ctx, |ui| self.nav(ui));

        egui::TopBottomPanel::top("status")
            .frame(
                egui::Frame::none()
                    .fill(ui::PANEL)
                    .inner_margin(egui::Margin::symmetric(16.0, 8.0)),
            )
            .show(ctx, |ui| self.status_bar(ui));

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(ui::BG)
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                // Cada aba tem seu próprio id de scroll: trocar de aba não deve
                // herdar a posição de rolagem da anterior.
                egui::ScrollArea::vertical()
                    .id_salt(self.tab.label())
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let changed = match self.tab {
                            Tab::Dashboard => {
                                ui::dashboard::show(ui, &self.store, today, &mut self.tab);
                                false
                            }
                            Tab::Sessions => ui::sessions::show(
                                ui,
                                &mut self.store,
                                &mut self.form,
                                &mut self.filter,
                                today,
                            ),
                            Tab::Plan => ui::plan::show(ui, &mut self.store, today),
                            Tab::Progress => {
                                ui::progress::show(ui, &self.store, today);
                                false
                            }
                            Tab::Profile => ui::profile::show(ui, &mut self.store, today),
                        };

                        if changed {
                            self.mark_dirty();
                        }
                    });
            });

        self.save_if_needed();

        // Mantém o relógio do status atualizado sem redesenhar a cada frame.
        if self.last_save.is_some() || self.dirty {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }

    /// Última chance de gravar: fechar a janela logo após uma alteração não pode
    /// perder o dado por causa do debounce de 700 ms.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.dirty {
            match storage::save(&self.store) {
                Ok(()) => self.dirty = false,
                Err(err) => eprintln!("falha ao salvar ao sair: {err}"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 3, 10).unwrap()
    }

    #[test]
    fn formulario_valida_data_invalida() {
        let mut form = SessionForm::new(today());
        form.date_text = "31/02/2026".into();
        assert!(form.build(today()).is_err());
    }

    #[test]
    fn formulario_rejeita_data_futura() {
        let mut form = SessionForm::new(today());
        form.date_text = "11/03/2026".into();
        assert!(form.build(today()).is_err());
    }

    #[test]
    fn formulario_rejeita_duracao_zero() {
        let mut form = SessionForm::new(today());
        form.minutes = 0;
        assert!(form.build(today()).is_err());
    }

    #[test]
    fn formulario_monta_sessao_valida() {
        let mut form = SessionForm::new(today());
        form.minutes = 60;
        form.map = "  Mirage ".into();
        form.stats.rounds = 22;
        form.stats.won = 13;
        form.stats.kills = 20;
        form.stats.deaths = 15;
        form.stats.adr = 88.5;
        form.stats.hs_pct = 52.0;

        let session = form.build(today()).unwrap();
        assert_eq!(session.minutes, 60);
        assert_eq!(session.map, "Mirage");
        assert_eq!(session.date, today());
        assert_eq!(session.stats.kd(), Some(20.0 / 15.0));
    }

    #[test]
    fn reset_preserva_o_tipo_escolhido() {
        let mut form = SessionForm::new(today());
        form.kind = SessionKind::Aim;
        form.minutes = 120;
        form.reset(today());
        assert_eq!(form.kind, SessionKind::Aim);
        assert_eq!(form.minutes, 45);
    }
}
