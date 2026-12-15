//! Leitura de demos `.dem` do CS2.
//!
//! Uma demo de CS2 é o mesmo arquivo que o jogo grava e que a GamersClub
//! distribui, então o mesmo leitor serve para os dois casos. Tudo que o app
//! mostra de uma partida sai daqui, sem rede e sem depender de API de terceiro:
//!
//! - o **cabeçalho** protobuf (`CDemoFileHeader`) informa o mapa;
//! - os **eventos de jogo** dão o placar ao fim de cada rodada;
//! - as entidades **`CCSPlayerController`** dão nome, SteamID64 e as
//!   estatísticas de cada jogador, inclusive rodada por rodada.
//!
//! O parse é sequencial e leva cerca de 1 a 2 segundos por demo em release,
//! por isso a interface sempre chama isto fora da thread da janela.

use std::path::{Path, PathBuf};
use std::time::Instant;

use chrono::{Local, NaiveDate};
use source2_demo::prelude::*;

use crate::model::{MatchMode, MatchRecord, PlayerRecord, RoundPlayer, RoundScore};

/// Teto de rodadas lidas por jogador. Um 12x12 com prorrogação chega a ~40.
const MAX_RODADAS: usize = 40;

/// Teto de índices de entidade varridos ao fim da demo (o jogo usa 0..8192).
const MAX_ENTIDADES: usize = 4096;

// ---------------------------------------------------------------------------
// Descoberta de arquivos
// ---------------------------------------------------------------------------

/// Pasta padrão onde o CS2 grava as demos baixadas.
///
/// `CS2_COACH_REPLAYS` sobrepõe o caminho (usado em testes e em instalação fora
/// do padrão). Retorna `None` quando a pasta não existe.
pub fn steam_replays_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("CS2_COACH_REPLAYS") {
        let path = PathBuf::from(dir);
        if path.is_dir() {
            return Some(path);
        }
    }

    let mut candidatos: Vec<PathBuf> = Vec::new();
    for base in [
        "C:/Program Files (x86)/Steam",
        "C:/Program Files/Steam",
        "D:/Steam",
        "E:/Steam",
        "D:/SteamLibrary",
        "E:/SteamLibrary",
    ] {
        candidatos.push(PathBuf::from(base));
    }

    for base in candidatos {
        let replays = base
            .join("steamapps")
            .join("common")
            .join("Counter-Strike Global Offensive")
            .join("game")
            .join("csgo")
            .join("replays");
        if replays.is_dir() {
            return Some(replays);
        }
    }
    None
}

/// Arquivos `.dem` de uma pasta (e subpastas), em ordem alfabética.
pub fn demos_in(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    coletar(dir, 0, &mut found);
    found.sort();
    found
}

fn coletar(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    // Evita varrer uma árvore gigante se o jogador apontar para a raiz do disco.
    if depth > 3 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            coletar(&path, depth + 1, out);
        } else if is_demo(&path) {
            out.push(path);
        }
    }
}

/// Extensão `.dem`, ignorando maiúsculas.
pub fn is_demo(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("dem"))
        .unwrap_or(false)
}

/// Identificador da demo: nome do arquivo sem extensão.
pub fn demo_id(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string())
}

// ---------------------------------------------------------------------------
// Protobuf mínimo (só o que o cabeçalho precisa)
// ---------------------------------------------------------------------------

fn read_varint(bytes: &[u8]) -> Option<(u64, usize)> {
    let mut value = 0u64;
    let mut shift = 0u32;
    for (index, byte) in bytes.iter().enumerate() {
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some((value, index + 1));
        }
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
    None
}

/// Extrai um campo `string` de uma mensagem protobuf sem gerar código.
///
/// Só lida com o que o cabeçalho da demo usa: campos de tamanho variável,
/// varints e os tipos fixos, que são pulados com o tamanho correto.
pub fn proto_string(bytes: &[u8], wanted_field: u32) -> Option<String> {
    let mut i = 0usize;
    while i < bytes.len() {
        let (key, used) = read_varint(&bytes[i..])?;
        i += used;
        let field = (key >> 3) as u32;
        let wire = key & 0b111;
        match wire {
            0 => {
                let (_v, used) = read_varint(&bytes[i..])?;
                i += used;
            }
            1 => i += 8,
            2 => {
                let (len, used) = read_varint(&bytes[i..])?;
                i += used;
                let len = len as usize;
                if i + len > bytes.len() {
                    return None;
                }
                if field == wanted_field {
                    return Some(String::from_utf8_lossy(&bytes[i..i + len]).to_string());
                }
                i += len;
            }
            5 => i += 4,
            _ => return None,
        }
    }
    None
}

/// Mapa declarado no cabeçalho da demo (`de_dust2`, `de_mirage`...).
pub fn map_name_from_header(header_payload: &[u8]) -> Option<String> {
    proto_string(header_payload, 5).filter(|map| !map.trim().is_empty())
}

/// Lê o mapa direto do arquivo, sem parsear a demo inteira.
pub fn quick_map_name(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let comandos = source2_demo::reader::commands(&bytes).ok()?;
    let header = comandos.iter().find(|c| c.id == 1)?;
    let payload = header.payload(&bytes).ok()?;
    map_name_from_header(&payload)
}

// ---------------------------------------------------------------------------
// Leitura da demo
// ---------------------------------------------------------------------------

/// Coleta o placar por lado ao fim de cada rodada.
#[derive(Default)]
struct Placar {
    rodadas: Vec<RoundScore>,
}

impl Placar {
    fn ler(ctx: &Context) -> Option<(u32, u32)> {
        let mut ct = None;
        let mut t = None;
        for indice in 0..MAX_ENTIDADES {
            let Ok(entity) = ctx.entities().get_by_index(indice) else {
                continue;
            };
            if entity.class().name() != "CCSTeam" {
                continue;
            }
            let nome = match entity.get_property("m_szTeamname") {
                Ok(FieldValue::String(nome)) => nome.clone(),
                _ => continue,
            };
            let placar = inteiro(entity, "m_iScore").unwrap_or(0) as u32;
            match nome.as_str() {
                "CT" => ct = Some(placar),
                "TERRORIST" => t = Some(placar),
                _ => {}
            }
        }
        Some((ct?, t?))
    }
}

#[observer]
#[uses_entities]
#[uses_game_events]
impl Placar {
    #[on_tick_start]
    fn tick(&mut self, _ctx: &Context) -> ObserverResult {
        Ok(())
    }

    #[on_game_event("round_officially_ended")]
    fn fim_de_rodada(&mut self, ctx: &Context, _ge: &GameEvent) -> ObserverResult {
        if let Some((ct, t)) = Self::ler(ctx) {
            let round = self.rodadas.len() as u32 + 1;
            if self.rodadas.len() < MAX_RODADAS {
                self.rodadas.push(RoundScore { round, ct, t });
            }
        }
        Ok(())
    }
}

/// Converte propriedade de entidade em inteiro, quando o tipo permite.
fn inteiro(entity: &Entity, nome: &str) -> Option<i64> {
    match entity.get_property(nome).ok()? {
        FieldValue::Signed8(v) => Some(i64::from(*v)),
        FieldValue::Signed16(v) => Some(i64::from(*v)),
        FieldValue::Signed32(v) => Some(i64::from(*v)),
        FieldValue::Signed64(v) => Some(*v),
        FieldValue::Unsigned8(v) => Some(i64::from(*v)),
        FieldValue::Unsigned16(v) => Some(i64::from(*v)),
        FieldValue::Unsigned32(v) => Some(i64::from(*v)),
        FieldValue::Unsigned64(v) => Some(*v as i64),
        _ => None,
    }
}

fn texto(entity: &Entity, nome: &str) -> Option<String> {
    match entity.get_property(nome).ok()? {
        FieldValue::String(v) => Some(v.clone()),
        _ => None,
    }
}

fn u32_de(entity: &Entity, nome: &str) -> u32 {
    inteiro(entity, nome).unwrap_or(0).max(0) as u32
}

/// Estatísticas por rodada de um jogador.
fn rodadas_do_jogador(entity: &Entity) -> Vec<RoundPlayer> {
    let mut out = Vec::new();
    for indice in 0..MAX_RODADAS {
        let base = format!("m_pActionTrackingServices.m_perRoundStats.{indice:04}");
        let kills = entity.get_property(&format!("{base}.m_iKills"));
        if kills.is_err() {
            break;
        }
        out.push(RoundPlayer {
            kills: u32_de(entity, &format!("{base}.m_iKills")).min(255) as u8,
            deaths: u32_de(entity, &format!("{base}.m_iDeaths")).min(255) as u8,
            assists: u32_de(entity, &format!("{base}.m_iAssists")).min(255) as u8,
            damage: u32_de(entity, &format!("{base}.m_iDamage")).min(u32::from(u16::MAX)) as u16,
        });
    }
    out
}

/// Lê todos os jogadores da demo já encerrada.
fn jogadores(ctx: &Context) -> Vec<PlayerRecord> {
    let mut out = Vec::new();
    for indice in 0..MAX_ENTIDADES {
        let Ok(entity) = ctx.entities().get_by_index(indice) else {
            continue;
        };
        if entity.class().name() != "CCSPlayerController" {
            continue;
        }

        let steam_id = match entity.get_property("m_steamID") {
            Ok(FieldValue::Unsigned64(id)) => *id,
            _ => 0,
        };
        let name = texto(entity, "m_iszPlayerName").unwrap_or_default();
        // SteamID 0 é o gravador da demo (GOTV/DemoRecorder), não um jogador.
        if steam_id == 0 || name.trim().is_empty() {
            continue;
        }

        let rounds = rodadas_do_jogador(entity);
        let damage_das_rodadas: u32 = rounds.iter().map(|r| u32::from(r.damage)).sum();
        let damage = match u32_de(entity, "m_pActionTrackingServices.m_matchStats.m_iDamage") {
            0 => damage_das_rodadas,
            valor => valor,
        };

        let rank = inteiro(entity, "m_iCompetitiveRanking")
            .filter(|r| *r > 0)
            .map(|r| r as u32);

        out.push(PlayerRecord {
            steam_id,
            name,
            team: inteiro(entity, "m_iTeamNum").unwrap_or(0).clamp(0, 3) as u8,
            kills: u32_de(entity, "m_pActionTrackingServices.m_matchStats.m_iKills"),
            deaths: u32_de(entity, "m_pActionTrackingServices.m_matchStats.m_iDeaths"),
            assists: u32_de(entity, "m_pActionTrackingServices.m_matchStats.m_iAssists"),
            headshot_kills: u32_de(
                entity,
                "m_pActionTrackingServices.m_matchStats.m_iHeadShotKills",
            ),
            damage,
            utility_damage: u32_de(
                entity,
                "m_pActionTrackingServices.m_matchStats.m_iUtilityDamage",
            ),
            enemies_flashed: u32_de(
                entity,
                "m_pActionTrackingServices.m_matchStats.m_iEnemiesFlashed",
            ),
            mvps: u32_de(entity, "m_iMVPs"),
            rank,
            rounds,
        });
    }
    out
}

/// Regras do servidor: modo de fila, total de rounds e se é servidor Valve.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Regras {
    pub(crate) queue_mode: Option<u32>,
    pub(crate) total_rounds: Option<u32>,
    pub(crate) valve_ds: Option<bool>,
}

fn regras(ctx: &Context) -> Regras {
    for indice in 0..MAX_ENTIDADES {
        let Ok(entity) = ctx.entities().get_by_index(indice) else {
            continue;
        };
        if entity.class().name() != "CCSGameRulesProxy" {
            continue;
        }
        let valve = entity
            .get_property("m_pGameRules.m_bIsValveDS")
            .ok()
            .and_then(|v| match v {
                FieldValue::Boolean(b) => Some(*b),
                _ => None,
            });
        return Regras {
            queue_mode: inteiro(entity, "m_pGameRules.m_nQueuedMatchmakingMode")
                .map(|v| v.max(0) as u32),
            total_rounds: inteiro(entity, "m_pGameRules.m_totalRoundsPlayed")
                .map(|v| v.max(0) as u32),
            valve_ds: valve,
        };
    }
    Regras::default()
}

/// Deduz o modo da partida a partir do que o servidor informou.
///
/// Nos demos analisados, partida competitiva da Valve chega com
/// `queue_mode = 0` e medalha de rank (1-18). Quando o rank vem na casa dos
/// milhares, é CS Rating do Premier. Servidor que não é da Valve (GamersClub,
/// Faceit, treino) é tratado como externo.
pub(crate) fn modo_da_partida(regras: Regras, maior_rank: Option<u32>) -> MatchMode {
    if maior_rank.unwrap_or(0) >= 1000 {
        return MatchMode::Premier;
    }
    if regras.valve_ds == Some(false) {
        return MatchMode::Externo;
    }
    match regras.queue_mode {
        Some(0) => MatchMode::Competitive,
        Some(_) if regras.valve_ds == Some(true) => MatchMode::Premier,
        _ => MatchMode::Desconhecido,
    }
}

/// Data da demo: usa a data do arquivo (quando o CS2 baixa, é o dia da partida).
fn data_do_arquivo(path: &Path) -> NaiveDate {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .map(|time| {
            let datetime: chrono::DateTime<Local> = time.into();
            datetime.date_naive()
        })
        .unwrap_or_else(|| Local::now().date_naive())
}

/// Lê uma demo inteira e devolve a partida pronta para guardar.
pub fn parse_file(path: &Path) -> Result<MatchRecord, String> {
    let inicio = Instant::now();

    let bytes = std::fs::read(path)
        .map_err(|err| format!("Não consegui abrir {}: {err}", path.display()))?;

    let mapa = source2_demo::reader::commands(&bytes)
        .ok()
        .and_then(|comandos| {
            let header = comandos.iter().find(|c| c.id == 1)?;
            let payload = header.payload(&bytes).ok()?;
            map_name_from_header(&payload)
        })
        .unwrap_or_default();

    let arquivo = std::fs::File::open(path)
        .map_err(|err| format!("Não consegui abrir {}: {err}", path.display()))?;
    let mut parser = Parser::from_reader(arquivo)
        .map_err(|err| format!("Demo inválida ({}): {err:?}", path.display()))?;
    let placar = parser.register_observer::<Placar>();
    parser
        .run_to_end()
        .map_err(|err| format!("Falha ao ler a demo {}: {err:?}", path.display()))?;

    let ctx = parser.context();
    let regras = regras(ctx);
    let mut players = jogadores(ctx);
    players.sort_by(|a, b| b.kills.cmp(&a.kills).then(a.deaths.cmp(&b.deaths)));

    let round_scores = placar.borrow().rodadas.clone();
    let ultimo = round_scores.last().copied().unwrap_or_default();

    let rounds = if !round_scores.is_empty() {
        round_scores.len() as u32
    } else {
        regras
            .total_rounds
            .unwrap_or(ultimo.ct + ultimo.t)
    };

    let maior_rank = players.iter().filter_map(|p| p.rank).max();

    Ok(MatchRecord {
        id: demo_id(path),
        path: path.to_string_lossy().to_string(),
        map: mapa,
        date: data_do_arquivo(path),
        mode: modo_da_partida(regras, maior_rank),
        queue_mode: regras.queue_mode,
        rounds,
        score_ct: ultimo.ct,
        score_t: ultimo.t,
        players,
        round_scores,
        parsed_ms: inicio.elapsed().as_millis() as u64,
    })
}

// ---------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Cabeçalho real de uma demo de Dust2, recortado do jogo:
    /// campo 1 = "PBDEMS2\0", campo 5 = "de_dust2".
    fn cabecalho_dust2() -> Vec<u8> {
        let mut bytes = Vec::new();
        // campo 1 (string)
        bytes.push(0x0A);
        bytes.push(8);
        bytes.extend_from_slice(b"PBDEMS2\0");
        // campo 2 (varint) = 14000
        bytes.push(0x10);
        bytes.push(0xB0);
        bytes.push(0x6D);
        // campo 5 (string) = "de_dust2"
        bytes.push(0x2A);
        bytes.push(8);
        bytes.extend_from_slice(b"de_dust2");
        bytes
    }

    #[test]
    fn le_mapa_do_cabecalho() {
        assert_eq!(map_name_from_header(&cabecalho_dust2()).as_deref(), Some("de_dust2"));
    }

    #[test]
    fn cabecalho_sem_mapa_nao_quebra() {
        let bytes = vec![0x0A, 0x03, b'a', b'b', b'c'];
        assert_eq!(map_name_from_header(&bytes), None);
    }

    #[test]
    fn varint_longo() {
        // 300 = 0xAC 0x02
        assert_eq!(read_varint(&[0xAC, 0x02]), Some((300, 2)));
        assert_eq!(read_varint(&[0x80]), None);
    }

    #[test]
    fn identifica_extensao_demo() {
        assert!(is_demo(Path::new("match730_1.dem")));
        assert!(is_demo(Path::new("DEMO.DEM")));
        assert!(!is_demo(Path::new("demo.dem.info")));
    }

    #[test]
    fn modo_premier_pelo_rating() {
        let regras = Regras {
            queue_mode: Some(0),
            total_rounds: Some(20),
            valve_ds: Some(true),
        };
        assert_eq!(modo_da_partida(regras, Some(14200)), MatchMode::Premier);
    }

    #[test]
    fn modo_competitivo_pela_medalha() {
        let regras = Regras {
            queue_mode: Some(0),
            total_rounds: Some(20),
            valve_ds: Some(true),
        };
        assert_eq!(modo_da_partida(regras, Some(5)), MatchMode::Competitive);
    }

    #[test]
    fn servidor_fora_da_valve_e_externo() {
        let regras = Regras {
            queue_mode: Some(0),
            total_rounds: Some(20),
            valve_ds: Some(false),
        };
        assert_eq!(modo_da_partida(regras, Some(3)), MatchMode::Externo);
    }

    #[test]
    fn lista_demos_da_pasta() {
        let dir = std::env::temp_dir().join("cs2-coach-demo-scan");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("a.dem"), b"x").unwrap();
        std::fs::write(dir.join("sub").join("b.dem"), b"x").unwrap();
        std::fs::write(dir.join("c.txt"), b"x").unwrap();

        let achados = demos_in(&dir);
        assert_eq!(achados.len(), 2, "deveria achar só os .dem, inclusive em subpasta");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
