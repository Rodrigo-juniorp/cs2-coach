//! Teste de fluxo completo: registrar → calcular → salvar → carregar.
//!
//! Usa o crate como biblioteca (por isso `src/lib.rs` existe), sem abrir janela.

use std::fs;

use chrono::NaiveDate;
use cs2_coach::metrics::{self, Metric};
use cs2_coach::model::{Session, SessionKind, Stats, Store};
use cs2_coach::storage;

fn date(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 3, day).unwrap()
}

fn match_session(day: u32, kills: u32, deaths: u32, adr: f32, hs: f32) -> Session {
    let mut session = Session::new(0, date(day), SessionKind::Match);
    session.minutes = 45;
    session.map = "Mirage".into();
    session.stats = Stats {
        rounds: 22,
        won: 13,
        kills,
        deaths,
        assists: 4,
        adr,
        hs_pct: hs,
        ..Default::default()
    };
    session
}

#[test]
fn fluxo_completo_de_um_jogador() {
    let dir = std::env::temp_dir().join("cs2-coach-flow");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("data.json");

    let mut store = Store::default();
    store.profile.nickname = "juior".into();
    store.profile.weekly_goal_minutes = 300;

    // Semana 1: jogador irregular, HS% abaixo do alvo.
    for day in 1..=5 {
        store.insert_session(match_session(day, 14, 16, 62.0, 33.0));
    }
    // Semana 2: melhora clara.
    for day in 8..=12 {
        store.insert_session(match_session(day, 22, 14, 88.0, 52.0));
    }

    // --- Médias do bloco recente ---
    let recent = metrics::averages(store.last_n(5));
    assert_eq!(recent.match_samples, 5);
    assert!((recent.adr - 88.0).abs() < 0.01);
    assert_eq!(metrics::level_for(Metric::HsPct, recent.hs), metrics::Level::Avancado);
    assert_eq!(metrics::level_for(Metric::Adr, recent.adr), metrics::Level::Avancado);

    // --- Tendência de HS% é positiva ---
    let points: Vec<(NaiveDate, f32)> = store
        .match_sessions()
        .iter()
        .map(|s| (s.date, s.stats.hs_pct))
        .collect();
    let slope = metrics::slope(&points).expect("deveria haver tendência");
    assert!(slope > 0.0, "HS% deveria estar subindo, slope = {slope}");

    // --- Diagnóstico reconhece evolução e volume ---
    let insights = metrics::diagnose(&store, date(12));
    assert!(insights.iter().any(|i| i.title.contains("Headshot")));

    // --- Consistência dentro da faixa ---
    let score = metrics::consistency(&store, date(12));
    assert!((0.0..=100.0).contains(&score));

    // --- Persistência ---
    storage::save_to(&path, &store).unwrap();
    let loaded = storage::load_from(&path);
    assert!(loaded.warning.is_none());
    assert_eq!(loaded.store.sessions.len(), 10);
    assert_eq!(loaded.store.profile.nickname, "juior");
    // A ordem dos ids sobrevive ao roundtrip.
    let ids: Vec<u64> = loaded.store.sessions.iter().map(|s| s.id).collect();
    assert_eq!(ids, (1..=10).collect::<Vec<u64>>());

    // --- Exclusão não reaproveita id ---
    let mut store = loaded.store;
    store.remove_session(3);
    let new_id = store.insert_session(Session::new(0, date(13), SessionKind::Aim));
    assert!(new_id > 10);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn json_sem_campos_novos_continua_carregando() {
    // Simula um save antigo, sem os campos adicionados depois.
    let dir = std::env::temp_dir().join("cs2-coach-legacy");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("data.json");

    let legacy = r#"{
      "schema_version": 1,
      "profile": { "nickname": "velho" },
      "sessions": [
        { "id": 7, "date": "2026-03-01", "kind": "Aim", "minutes": 30, "map": "" }
      ],
      "next_id": 8
    }"#;
    fs::write(&path, legacy).unwrap();

    let loaded = storage::load_from(&path);
    assert!(loaded.warning.is_none(), "save antigo deve continuar válido");
    assert_eq!(loaded.store.sessions.len(), 1);
    assert_eq!(loaded.store.sessions[0].energy, 3);
    assert_eq!(loaded.store.profile.weekly_goal_minutes, 480);

    let _ = fs::remove_dir_all(&dir);
}
