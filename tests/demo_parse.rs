//! Teste de integração do parser de demos contra um `.dem` real do CS2.
//!
//! Roda só quando há demos na pasta padrão do jogo (ou em
//! `CS2_COACH_REPLAYS`); em CI sem demos, é ignorado silenciosamente.

use cs2_coach::demo;

#[test]
fn parseia_demo_real_se_houver() {
    let Some(dir) = demo::steam_replays_dir() else {
        return; // sem CS2 instalado nesta máquina: nada a testar
    };
    let demos = demo::demos_in(&dir);
    let Some(path) = demos.first() else {
        return; // pasta existe mas está vazia
    };

    let record = demo::parse_file(path).expect("a demo real deveria parsear sem erro");

    assert!(
        record.map.starts_with("de_"),
        "mapa deveria vir do cabeçalho da demo, veio {:?}",
        record.map
    );
    assert!(
        !record.players.is_empty(),
        "deveria haver jogadores na partida"
    );
    assert!(
        record.players.iter().any(|p| p.steam_id != 0),
        "jogadores deveriam ter SteamID64"
    );
    assert!(record.rounds > 0, "deveria haver rounds registrados");
    assert!(
        record.score_ct + record.score_t > 0,
        "placar final deveria estar preenchido"
    );
}
