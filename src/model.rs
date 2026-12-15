//! Estruturas de dados do CS2 Coach.
//!
//! Regra de ouro: o modelo nunca depende da interface. Tudo aqui é serializável
//! e versionado para permitir migração de arquivos salvos por versões antigas.

use std::collections::BTreeMap;

use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};

/// Versão do formato de dados em disco. Suba este número sempre que mudar o
/// formato e adicione a migração correspondente em [`crate::storage::load`].
pub const SCHEMA_VERSION: u32 = 1;

/// Função principal do jogador no time. Muda o foco do plano de treino.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Role {
    #[default]
    Rifler,
    Entry,
    Awper,
    Support,
    IgL,
    Lurker,
}

impl Role {
    pub const ALL: [Role; 6] = [
        Role::Rifler,
        Role::Entry,
        Role::Awper,
        Role::Support,
        Role::IgL,
        Role::Lurker,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Role::Rifler => "Rifler",
            Role::Entry => "Entry fragger",
            Role::Awper => "AWPer",
            Role::Support => "Suporte",
            Role::IgL => "IGL / capitão",
            Role::Lurker => "Lurker",
        }
    }

    /// Foco de treino da semana para a função escolhida.
    pub fn focus(self) -> &'static str {
        match self {
            Role::Rifler => {
                "Troca de tiro limpa: crosshair placement, spray curto e trade com o parceiro de site."
            }
            Role::Entry => {
                "Abertura de site: entrada com utilitário aliado, decisão de primeiro contato e pré-mira."
            }
            Role::Awper => {
                "AWP: ângulos de espera, reposicionamento depois do tiro e economia de munição."
            }
            Role::Support => {
                "Suporte: utilitário que abre espaço para o time, trade e cobertura de flanco."
            }
            Role::IgL => {
                "Leitura de jogo: chamadas, economia do time e revisão de demo round a round."
            }
            Role::Lurker => {
                "Lurker: tempo de rotação, informação sem morrer e corte de rotação inimiga."
            }
        }
    }
}

/// Tipo de sessão registrada. Separa treino técnico de partida oficial para não
/// misturar métricas de aim trainer com métricas de partida.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SessionKind {
    #[default]
    Aim,
    Spray,
    Prefire,
    Utility,
    Movement,
    Match,
    Scrim,
    Demo,
    Physical,
    Mental,
}

impl SessionKind {
    pub const ALL: [SessionKind; 10] = [
        SessionKind::Aim,
        SessionKind::Spray,
        SessionKind::Prefire,
        SessionKind::Utility,
        SessionKind::Movement,
        SessionKind::Match,
        SessionKind::Scrim,
        SessionKind::Demo,
        SessionKind::Physical,
        SessionKind::Mental,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SessionKind::Aim => "Aim / reflexo",
            SessionKind::Spray => "Spray / recoil",
            SessionKind::Prefire => "Prefire / posicionamento",
            SessionKind::Utility => "Utilitário (nades)",
            SessionKind::Movement => "Movimento",
            SessionKind::Match => "Partida (Premier/Faceit)",
            SessionKind::Scrim => "Scrim / treino em time",
            SessionKind::Demo => "Revisão de demo",
            SessionKind::Physical => "Preparo físico",
            SessionKind::Mental => "Preparo mental",
        }
    }

    /// Sessões que produzem estatísticas de partida (K/D, ADR, HS%).
    pub fn is_match(self) -> bool {
        matches!(self, SessionKind::Match | SessionKind::Scrim)
    }
}

/// Estatísticas de uma sessão.
///
/// Campos numéricos usam `0.0`/`0` como "não informado" — é mais simples de
/// preencher no formulário e os agregadores ignoram zeros.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Stats {
    /// Rounds jogados na sessão (ex.: 22 em um 13-9).
    pub rounds: u32,
    /// Rounds vencidos.
    pub won: u32,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    /// Dano médio por round.
    pub adr: f32,
    /// Percentual de kills na cabeça (0-100).
    pub hs_pct: f32,
    /// Precisão de tiro (0-100). Em aim trainer, use a precisão do mapa.
    pub accuracy: f32,
    /// Dano médio por round com utilitário.
    pub utility_dmg: f32,
    /// Pontuação do drill/mapa de treino (0-100 ou score do mapa).
    pub aim_score: f32,
}

impl Stats {
    /// K/D protegido contra divisão por zero.
    /// Retorna `None` quando não há nenhum kill ou morte informada.
    pub fn kd(&self) -> Option<f32> {
        if self.kills == 0 && self.deaths == 0 {
            None
        } else {
            Some(self.kills as f32 / self.deaths.max(1) as f32)
        }
    }

    /// Aproveitamento de rounds em percentual (0-100).
    pub fn winrate(&self) -> Option<f32> {
        if self.rounds == 0 {
            None
        } else {
            Some(self.won as f32 / self.rounds as f32 * 100.0)
        }
    }

    /// Há dados de partida suficientes para entrar nas médias competitivas?
    pub fn has_match_data(&self) -> bool {
        self.rounds > 0 || self.kills > 0 || self.deaths > 0
    }

    /// Há algum dado numérico preenchido?
    pub fn is_empty(&self) -> bool {
        *self == Stats::default()
    }
}

/// Uma sessão de treino ou partida registrada.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: u64,
    pub date: NaiveDate,
    pub kind: SessionKind,
    pub minutes: u32,
    pub map: String,
    #[serde(default)]
    pub stats: Stats,
    /// Energia antes da sessão (1-5).
    #[serde(default = "default_rating")]
    pub energy: u8,
    /// Foco percebido durante a sessão (1-5).
    #[serde(default = "default_rating")]
    pub focus: u8,
    #[serde(default)]
    pub notes: String,
}

fn default_rating() -> u8 {
    3
}

impl Session {
    pub fn new(id: u64, date: NaiveDate, kind: SessionKind) -> Self {
        Self {
            id,
            date,
            kind,
            minutes: 0,
            map: String::new(),
            stats: Stats::default(),
            energy: 3,
            focus: 3,
            notes: String::new(),
        }
    }

    /// Média de energia e foco, usada no diagnóstico de fadiga.
    pub fn wellbeing(&self) -> f32 {
        (self.energy as f32 + self.focus as f32) / 2.0
    }
}

/// Perfil e metas do jogador.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub nickname: String,
    pub role: Role,
    /// Rating do Premier no CS2.
    pub premier_rating: u32,
    /// Nível na Faceit (0 = não joga Faceit).
    pub faceit_level: u8,
    /// Meta de minutos de treino por semana.
    pub weekly_goal_minutes: u32,
    /// Objetivo escrito pelo jogador (ex.: "chegar ao Premier 20k").
    pub goal: String,
    pub started_at: NaiveDate,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            nickname: String::new(),
            role: Role::Rifler,
            premier_rating: 0,
            faceit_level: 0,
            weekly_goal_minutes: 480,
            goal: String::new(),
            started_at: Local::now().date_naive(),
        }
    }
}

/// Estado completo salvo em disco.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub schema_version: u32,
    pub profile: Profile,
    pub sessions: Vec<Session>,
    /// Checklist de VOD/mental persistido por id de item.
    pub checklist: BTreeMap<String, bool>,
    /// Contador de ids para nunca reaproveitar um id.
    pub next_id: u64,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            profile: Profile::default(),
            sessions: Vec::new(),
            checklist: BTreeMap::new(),
            next_id: 1,
        }
    }
}

impl Store {
    /// Insere uma sessão gerando o id automaticamente.
    pub fn insert_session(&mut self, mut session: Session) -> u64 {
        let id = self.next_id.max(1);
        session.id = id;
        self.next_id = id + 1;
        self.sessions.push(session);
        id
    }

    pub fn remove_session(&mut self, id: u64) -> bool {
        let before = self.sessions.len();
        self.sessions.retain(|s| s.id != id);
        before != self.sessions.len()
    }

    /// Sessões ordenadas da mais recente para a mais antiga.
    pub fn sessions_desc(&self) -> Vec<&Session> {
        let mut list: Vec<&Session> = self.sessions.iter().collect();
        list.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
        list
    }

    /// Últimas `n` sessões em ordem cronológica crescente.
    pub fn last_n(&self, n: usize) -> Vec<&Session> {
        let mut list: Vec<&Session> = self.sessions.iter().collect();
        list.sort_by(|a, b| a.date.cmp(&b.date).then(a.id.cmp(&b.id)));
        let start = list.len().saturating_sub(n);
        list[start..].to_vec()
    }

    /// Sessões que entram nas médias competitivas.
    pub fn match_sessions(&self) -> Vec<&Session> {
        self.sessions.iter().filter(|s| s.kind.is_match()).collect()
    }

    pub fn is_check_done(&self, key: &str) -> bool {
        self.checklist.get(key).copied().unwrap_or(false)
    }

    pub fn set_check(&mut self, key: &str, value: bool) {
        self.checklist.insert(key.to_string(), value);
    }

    pub fn check_progress(&self, keys: &[&str]) -> (usize, usize) {
        let done = keys.iter().filter(|k| self.is_check_done(k)).count();
        (done, keys.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn kd_ignora_sessao_sem_dados() {
        assert_eq!(Stats::default().kd(), None);
    }

    #[test]
    fn kd_protege_divisao_por_zero() {
        let stats = Stats {
            kills: 10,
            deaths: 0,
            ..Default::default()
        };
        assert_eq!(stats.kd(), Some(10.0));
    }

    #[test]
    fn winrate_usa_rounds() {
        let stats = Stats {
            rounds: 22,
            won: 13,
            ..Default::default()
        };
        assert!((stats.winrate().unwrap() - 59.09).abs() < 0.1);
    }

    #[test]
    fn ids_nunca_sao_reaproveitados() {
        let mut store = Store::default();
        let a = store.insert_session(Session::new(0, date(2026, 1, 1), SessionKind::Aim));
        let b = store.insert_session(Session::new(0, date(2026, 1, 2), SessionKind::Aim));
        assert_ne!(a, b);
        store.remove_session(a);
        let c = store.insert_session(Session::new(0, date(2026, 1, 3), SessionKind::Aim));
        assert!(c > b);
    }

    #[test]
    fn last_n_respeita_ordem_cronologica() {
        let mut store = Store::default();
        store.insert_session(Session::new(0, date(2026, 1, 3), SessionKind::Aim));
        store.insert_session(Session::new(0, date(2026, 1, 1), SessionKind::Aim));
        store.insert_session(Session::new(0, date(2026, 1, 2), SessionKind::Aim));
        let last = store.last_n(2);
        assert_eq!(last[0].date, date(2026, 1, 2));
        assert_eq!(last[1].date, date(2026, 1, 3));
    }
}
