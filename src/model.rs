//! Estruturas de dados do CS2 Coach.
//!
//! Regra de ouro: o modelo nunca depende da interface. Tudo aqui é serializável
//! e versionado para permitir migração de arquivos salvos por versões antigas.

use std::collections::BTreeMap;

use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};

/// Versão do formato de dados em disco. Suba este número sempre que mudar o
/// formato e adicione a migração correspondente em [`crate::storage::load`].
pub const SCHEMA_VERSION: u32 = 2;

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

/// Modo em que a partida foi jogada, deduzido dos dados da demo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MatchMode {
    /// Premier com CS Rating (rating >= 1000 no demo).
    Premier,
    /// Competitivo com medalha (rank 1-18).
    Competitive,
    /// Partida fora dos servidores Valve (GamersClub, Faceit, treino em time).
    Externo,
    #[default]
    Desconhecido,
}

impl MatchMode {
    pub fn label(self) -> &'static str {
        match self {
            MatchMode::Premier => "Premier",
            MatchMode::Competitive => "Competitivo",
            MatchMode::Externo => "Externo",
            MatchMode::Desconhecido => "Desconhecido",
        }
    }
}

/// Estatísticas de um jogador em uma rodada específica.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RoundPlayer {
    pub kills: u8,
    pub deaths: u8,
    pub assists: u8,
    pub damage: u16,
}

/// Placar ao fim de uma rodada, por lado.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct RoundScore {
    pub round: u32,
    pub ct: u32,
    pub t: u32,
}

impl RoundScore {
    /// Lado que venceu a rodada, comparando com o placar anterior.
    /// Retorna `2` para CT, `3` para T e `0` quando não dá para saber
    /// (primeira rodada ou placar repetido).
    pub fn winner(&self, previous: Option<&RoundScore>) -> u8 {
        let previous = previous.copied().unwrap_or_default();
        if self.ct > previous.ct {
            2
        } else if self.t > previous.t {
            3
        } else {
            0
        }
    }
}

/// Um jogador da partida, com totais e evolução rodada a rodada.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct PlayerRecord {
    pub steam_id: u64,
    pub name: String,
    /// 2 = CT, 3 = T, 0 = sem time.
    pub team: u8,
    pub kills: u32,
    pub deaths: u32,
    pub assists: u32,
    pub headshot_kills: u32,
    pub damage: u32,
    pub utility_damage: u32,
    pub enemies_flashed: u32,
    pub mvps: u32,
    /// CS Rating do Premier ou medalha do competitivo, quando o demo traz.
    pub rank: Option<u32>,
    pub rounds: Vec<RoundPlayer>,
}

impl PlayerRecord {
    /// Dano por rodada (ADR).
    pub fn adr(&self, rounds: u32) -> f32 {
        if rounds == 0 {
            0.0
        } else {
            self.damage as f32 / rounds as f32
        }
    }

    /// K/D protegido contra divisão por zero.
    pub fn kd(&self) -> f32 {
        self.kills as f32 / self.deaths.max(1) as f32
    }

    /// Percentual de kills na cabeça (0-100).
    pub fn hs_pct(&self) -> f32 {
        if self.kills == 0 {
            0.0
        } else {
            self.headshot_kills as f32 / self.kills as f32 * 100.0
        }
    }

    /// Rounds em que o jogador matou, deu assistência ou sobreviveu (KAST).
    pub fn kast_rounds(&self) -> u32 {
        self.rounds
            .iter()
            .filter(|r| r.kills > 0 || r.assists > 0 || r.deaths == 0)
            .count() as u32
    }

    /// KAST em percentual dos rounds registrados.
    pub fn kast_pct(&self) -> f32 {
        if self.rounds.is_empty() {
            0.0
        } else {
            self.kast_rounds() as f32 / self.rounds.len() as f32 * 100.0
        }
    }

    /// Kills - deaths da partida.
    pub fn diff(&self) -> i32 {
        self.kills as i32 - self.deaths as i32
    }
}

/// Partida importada de um arquivo `.dem`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MatchRecord {
    /// Nome do arquivo sem extensão: identifica a demo e evita importar duas vezes.
    pub id: String,
    pub path: String,
    pub map: String,
    pub date: NaiveDate,
    pub mode: MatchMode,
    /// Modo de fila informado pelo servidor (0 = competitivo nos demos da Valve).
    pub queue_mode: Option<u32>,
    pub rounds: u32,
    pub score_ct: u32,
    pub score_t: u32,
    pub players: Vec<PlayerRecord>,
    pub round_scores: Vec<RoundScore>,
    /// Tempo de leitura da demo em milissegundos (mostrado na lista).
    pub parsed_ms: u64,
}

impl MatchRecord {
    /// Placar no formato "12 x 9".
    pub fn score_label(&self) -> String {
        format!("{} x {}", self.score_ct, self.score_t)
    }

    /// Time vencedor: 2 para CT, 3 para T, 0 em empate/indefinido.
    pub fn winner_team(&self) -> u8 {
        match self.score_ct.cmp(&self.score_t) {
            std::cmp::Ordering::Greater => 2,
            std::cmp::Ordering::Less => 3,
            std::cmp::Ordering::Equal => 0,
        }
    }

    /// O jogador com esse SteamID, se ele estiver na demo.
    pub fn player(&self, steam_id: u64) -> Option<&PlayerRecord> {
        if steam_id == 0 {
            return None;
        }
        self.players.iter().find(|p| p.steam_id == steam_id)
    }

    /// Resultado do jogador: `Some(true)` vitória, `Some(false)` derrota,
    /// `None` quando o jogador não está na demo ou houve empate.
    pub fn result_for(&self, steam_id: u64) -> Option<bool> {
        let player = self.player(steam_id)?;
        let winner = self.winner_team();
        if winner == 0 {
            None
        } else {
            Some(player.team == winner)
        }
    }

    /// SteamIDs presentes em todos os rounds (ignora bots e o gravador da demo).
    pub fn has_player(&self, steam_id: u64) -> bool {
        self.players.iter().any(|p| p.steam_id == steam_id)
    }

    /// Rounds vencidos pelo lado do jogador informado.
    pub fn rounds_won_by(&self, team: u8) -> u32 {
        if team == 2 {
            self.score_ct
        } else if team == 3 {
            self.score_t
        } else {
            0
        }
    }
}

/// Perfil e metas do jogador.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub nickname: String,
    pub role: Role,
    /// SteamID64 usado para achar "você" nas demos (0 = não definido).
    pub steam_id: u64,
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
            steam_id: 0,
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
    /// Partidas importadas de arquivos `.dem`.
    pub matches: Vec<MatchRecord>,
    /// Pastas de demos que o jogador adicionou (além da pasta padrão do CS2).
    pub demo_folders: Vec<String>,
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
            matches: Vec::new(),
            demo_folders: Vec::new(),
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

    /// Já existe uma partida com esse id de demo?
    pub fn has_match(&self, id: &str) -> bool {
        self.matches.iter().any(|m| m.id == id)
    }

    /// Insere ou substitui uma partida importada (mesmo id = mesma demo).
    pub fn upsert_match(&mut self, record: MatchRecord) {
        match self.matches.iter_mut().find(|m| m.id == record.id) {
            Some(slot) => *slot = record,
            None => self.matches.push(record),
        }
    }

    pub fn remove_match(&mut self, id: &str) -> bool {
        let before = self.matches.len();
        self.matches.retain(|m| m.id != id);
        before != self.matches.len()
    }

    /// Partidas da mais recente para a mais antiga.
    pub fn matches_desc(&self) -> Vec<&MatchRecord> {
        let mut list: Vec<&MatchRecord> = self.matches.iter().collect();
        list.sort_by(|a, b| b.date.cmp(&a.date).then(b.id.cmp(&a.id)));
        list
    }

    /// SteamID presente em todas as partidas importadas.
    ///
    /// Serve para descobrir "quem é você" sem pedir nada: em demos reais o
    /// jogador aparece em 100% delas, enquanto os outros nove variam.
    pub fn steam_id_em_todas(&self) -> Option<u64> {
        let mut iter = self.matches.iter();
        let first = iter.next()?;
        let candidates: Vec<u64> = first
            .players
            .iter()
            .map(|p| p.steam_id)
            .filter(|id| *id != 0)
            .collect();
        candidates.into_iter().find(|id| {
            self.matches.len() >= 2 && self.matches.iter().all(|m| m.has_player(*id))
        })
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
