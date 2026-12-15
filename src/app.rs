//! Estado da aplicação e navegação entre abas.
//!
//! Toda gravação é adiada em ~700 ms para não escrever no disco a cada tecla.

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

use chrono::{Local, NaiveDate};
use eframe::egui::{self, Ui};

use crate::model::{MatchRecord, Session, SessionKind, Stats, Store};
use crate::steam_auth::{self, AuthMsg, AuthState};
use crate::storage;
use crate::ui::matches::{self, Action, ImportState};
use crate::ui::{self, sessions::SessionFilter, ACCENT, GREEN, MUTED, RED, YELLOW};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Matches,
    Sessions,
    Plan,
    Progress,
    Profile,
}

impl Tab {
    pub const ALL: [Tab; 6] = [
        Tab::Dashboard,
        Tab::Matches,
        Tab::Sessions,
        Tab::Plan,
        Tab::Progress,
        Tab::Profile,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Dashboard => "Painel",
            Tab::Matches => "Partidas",
            Tab::Sessions => "Sessões",
            Tab::Plan => "Treino",
            Tab::Progress => "Progresso",
            Tab::Profile => "Perfil",
        }
    }
}

/// Mensagens vindas da thread que lê as demos.
enum ImportMsg {
    Log(String),
    Parsed(Box<MatchRecord>),
    Done,
}

/// Abre o Epaminondas (instalação padrão) se ele existir nesta máquina.
/// O resumo da partida já foi copiado para a área de transferência.
fn abrir_epaminondas() {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let exe = std::path::Path::new(&local)
            .join("Programs")
            .join("Epaminondas")
            .join("Epaminondas.exe");
        if exe.is_file() {
            let _ = std::process::Command::new(exe).spawn();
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
    pub import: ImportState,
    pub selected_match: Option<String>,
    import_rx: Option<Receiver<ImportMsg>>,
    auth_state: AuthState,
    auth_rx: Receiver<AuthMsg>,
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
        let mut import = ImportState::default();
        matches::sincronizar_pastas(&loaded.store, &mut import);
        let (auth_tx, auth_rx) = channel();
        let auth_state = steam_auth::start_login(auth_tx);
        Self {
            store: loaded.store,
            tab: Tab::Dashboard,
            form: SessionForm::new(today),
            filter: SessionFilter::default(),
            import,
            selected_match: None,
            import_rx: None,
            auth_state,
            auth_rx,
            dirty: false,
            last_change: None,
            last_save: None,
            save_error: None,
            warning: loaded.warning,
        }
    }

    /// Lê as demos das pastas configuradas em uma thread separada (parse ~1s/demo).
    fn start_import(&mut self) {
        if self.import.running || self.import.folders.is_empty() {
            return;
        }
        let pastas = self.import.folders.clone();
        let ja_importadas: Vec<(String, String)> = self
            .store
            .matches
            .iter()
            .map(|m| (m.id.clone(), m.path.clone()))
            .collect();
        let (tx, rx) = channel();
        self.import.running = true;
        self.import.log.clear();
        self.import_rx = Some(rx);
        std::thread::spawn(move || {
            let mut arquivos = Vec::new();
            for pasta in &pastas {
                let dir = std::path::Path::new(pasta);
                if !dir.is_dir() {
                    let _ = tx.send(ImportMsg::Log(format!("Pasta ignorada: {pasta}")));
                    continue;
                }
                arquivos.extend(crate::demo::demos_in(dir));
            }
            arquivos.sort();
            arquivos.dedup();
            if arquivos.is_empty() {
                let _ = tx.send(ImportMsg::Log("Nenhum arquivo .dem nessas pastas.".into()));
                let _ = tx.send(ImportMsg::Done);
                return;
            }
            let total = arquivos.len();
            let mut lidas = 0usize;
            for (indice, arquivo) in arquivos.iter().enumerate() {
                let id = crate::demo::demo_id(arquivo);
                let caminho = arquivo.to_string_lossy().to_string();
                if ja_importadas.iter().any(|(oid, op)| oid == &id && op == &caminho) {
                    continue;
                }
                match crate::demo::parse_file(arquivo) {
                    Ok(record) => {
                        lidas += 1;
                        let _ = tx.send(ImportMsg::Parsed(Box::new(record)));
                    }
                    Err(err) => {
                        let _ = tx.send(ImportMsg::Log(format!("[{}/{}] {}", indice + 1, total, err)));
                    }
                }
            }
            let _ = tx.send(ImportMsg::Log(format!("{lidas} de {total} demo(s) importada(s).")));
            let _ = tx.send(ImportMsg::Done);
        });
    }

    fn poll_import(&mut self) {
        let Some(rx) = &self.import_rx else { return };
        let mut done = false;
        let mut mudou = false;
        loop {
            match rx.try_recv() {
                Ok(ImportMsg::Log(texto)) => self.import.log.push(texto),
                Ok(ImportMsg::Parsed(record)) => {
                    mudou = true;
                    self.store.upsert_match(*record);
                }
                Ok(ImportMsg::Done) => {
                    done = true;
                    break;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    done = true;
                    break;
                }
            }
        }
        if mudou {
            if self.store.profile.steam_id == 0 {
                if let Some(id) = self.store.steam_id_em_todas() {
                    self.store.profile.steam_id = id;
                    self.import.log.push(format!("SteamID {id} identificado pelo histórico de demos."));
                }
            }
            self.mark_dirty();
        }
        if done {
            self.import.running = false;
            self.import_rx = None;
        }
    }

    /// Aplica o resultado do login Steam (SteamID + CS Rating do GC) ao perfil.
    fn poll_auth_app(&mut self) {
        match steam_auth::poll_auth(&mut self.auth_state, &mut self.auth_rx) {
            Some(AuthMsg::Success(profile)) => {
                if let Some(sid) = profile.player() {
                    self.store.profile.steam_id = sid.as_u64();
                }
                // Premier = rank_type 11 no GC; `rank` é o CS Rating (ex.: 14350).
                // (profile.level() é o nível privado 1-40, não o rating.)
                for rank in profile.ranks() {
                    if rank.rank_type == Some(11) && rank.rank >= 1000 {
                        self.store.profile.premier_rating = rank.rank;
                    }
                }
                self.import.log.push("Login Steam concluído. CS Rating atualizado.".into());
                self.mark_dirty();
            }
            Some(AuthMsg::Cancel(err)) => {
                self.import.log.push(format!("Login Steam não concluído: {err}"));
            }
            Some(AuthMsg::Pending) | Some(AuthMsg::QrChallenge(_)) | None => {}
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
                            Tab::Matches => {
                                let action = ui::matches::show(
                                    ui,
                                    &mut self.store,
                                    &mut self.import,
                                    &mut self.selected_match,
                                );
                                match action {
                                    Action::Importar => {
                                        self.start_import();
                                        true
                                    }
                                    Action::Remover(_) => true,
                                    Action::Analisar(texto) => {
                                        ui.ctx().copy_text(texto);
                                        abrir_epaminondas();
                                        false
                                    }
                                    Action::Nada => false,
                                }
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
                            Tab::Profile => {
                                ui::profile::show(ui, &mut self.store, today, &self.auth_state)
                            }
                        };

                        if changed {
                            self.mark_dirty();
                        }
                    });
            });

        self.poll_import();
        self.poll_auth_app();
        self.save_if_needed();

        // Mantém o relógio do status atualizado sem redesenhar a cada frame.
        if self.last_save.is_some() || self.dirty {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        if self.import.running || self.auth_state.running {
            ctx.request_repaint_after(Duration::from_millis(120));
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
