//! Login Steam via QR code usando a crate `steamwire`.
//!
//! Fluxo (o mesmo do SteamKit2):
//! 1. Conecta num servidor CM da Steam.
//! 2. `begin_auth_session_via_qr` → URL do desafio (mostrada como QR code).
//! 3. O usuário escaneia com o app Steam no celular e aprova.
//! 4. `wait` devolve os tokens; fazemos `log_on` com o refresh token.
//! 5. Abre a sessão do Game Coordinator do CS2 (`Cs2::connect`) e lê o
//!    profile: SteamID, medalha competitiva e CS Rating do Premier
//!    (rank_type 11 nos `ranks()`).
//!
//! Nenhuma senha passa pelo app: só o token temporário da sessão QR.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use steamwire::cs2::{Cs2, Cs2Event, PlayerProfile};
use steamwire::handlers::auth::AuthSessionDetails;
use steamwire::handlers::user::LogOnDetails;
use steamwire::{Config, SteamClient};

// ---------------------------------------------------------------------------
// Tipos públicos
// ---------------------------------------------------------------------------

/// Mensagens que a thread de auth envia de volta para o app.
#[derive(Debug)]
pub enum AuthMsg {
    /// Login concluído — o profile do GC (com CS Rating) está incluído.
    Success(PlayerProfile),
    /// Login cancelado ou falhou. A string é um motivo legível.
    Cancel(String),
    /// A URL do QR code mudou (a Steam rotaciona o desafio) — redesenhar.
    QrChallenge(String),
    /// A thread ainda está trabalhando (conectando/aguardando leitura).
    Pending,
}

/// Estado leve mantido pelo app para mostrar a tela de login sem bloquear.
#[derive(Debug)]
pub struct AuthState {
    /// Última mensagem recebida (status textual).
    pub last_msg: String,
    /// URL atual do QR code (vazia até a Steam entregar o desafio).
    pub challenge_url: String,
    /// `true` enquanto o login não terminou (sucesso ou cancelamento).
    pub running: bool,
}

impl Default for AuthState {
    fn default() -> Self {
        Self {
            last_msg: "Iniciando login…".into(),
            challenge_url: String::new(),
            running: true,
        }
    }
}

// ---------------------------------------------------------------------------
// start_login
// ---------------------------------------------------------------------------

/// Inicia o fluxo de login Steam em uma thread em segundo plano.
///
/// A thread cria seu próprio runtime Tokio (a UI do egui é síncrona e não
/// pode bloquear). Os resultados chegam pelo canal `tx`.
pub fn start_login(tx: std::sync::mpsc::Sender<AuthMsg>) -> AuthState {
    let state = AuthState::default();

    std::thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(err) => {
                let _ = tx.send(AuthMsg::Cancel(format!(
                    "Falha ao criar runtime Tokio: {err}"
                )));
                return;
            }
        };

        let result = rt.block_on(async {
            // 1. Conectar num CM da Steam.
            let (client, _events) =
                match SteamClient::connect(Config::default()).await {
                    Ok(pair) => pair,
                    Err(err) => return Err(format!("Falha ao conectar na Steam: {err}")),
                };

            // 2. Iniciar a sessão QR e mostrar o código.
            let mut qr = match client
                .begin_auth_session_via_qr(&AuthSessionDetails::default())
                .await
            {
                Ok(session) => session,
                Err(err) => {
                    return Err(format!("Falha ao iniciar o login por QR: {err}"))
                }
            };
            let _ = tx.send(AuthMsg::QrChallenge(qr.challenge_url().to_string()));

            // 3. Aguardar a leitura + aprovação no celular (a Steam rotaciona
            //    a URL de tempos em tempos; repassamos cada URL nova).
            let tx_url = tx.clone();
            let tokens = match qr
                .wait(|url| {
                    let _ = tx_url.send(AuthMsg::QrChallenge(url.to_string()));
                })
                .await
            {
                Ok(tokens) => tokens,
                Err(err) => return Err(format!("O login por QR não foi concluído: {err}")),
            };

            // 4. Logon com o refresh token (sem senha).
            let details = LogOnDetails {
                username: tokens.account_name.clone(),
                access_token: Some(tokens.refresh_token.clone()),
                ..Default::default()
            };
            let logged_on = match client.log_on(details).await {
                Ok(info) => info,
                Err(err) => return Err(format!("Falha ao entrar na conta Steam: {err}")),
            };
            let steam_id = logged_on.steam_id;

            // 5. Sessão do Game Coordinator do CS2.
            let mut cs2 = match Cs2::connect(&client).await {
                Ok(session) => session,
                Err(err) => return Err(format!("Falha ao abrir a sessão do CS2: {err}")),
            };

            // 6. Profile do próprio jogador (SteamID + ranks + CS Rating).
            match cs2.player_profile(steam_id).await {
                Ok(profile) => Ok(profile),
                Err(_) => {
                    // Fallback: ouvir os eventos por até 10 s atrás dos
                    // stats de matchmaking que o GC empurra sozinho.
                    let deadline =
                        std::time::Instant::now() + Duration::from_secs(10);
                    loop {
                        if std::time::Instant::now() > deadline {
                            break;
                        }
                        match tokio::time::timeout(
                            Duration::from_secs(2),
                            cs2.next_event(),
                        )
                        .await
                        {
                            Ok(Ok(Cs2Event::MatchmakingStats(profile))) => {
                                return Ok(profile)
                            }
                            Ok(Ok(_)) => continue,
                            Ok(Err(e)) => {
                                return Err(format!("Erro ao ler o perfil: {e}"))
                            }
                            Err(_) => continue,
                        }
                    }
                    Err("O GC do CS2 não respondeu com o perfil.".into())
                }
            }
        });

        match result {
            Ok(profile) => {
                let _ = tx.send(AuthMsg::Success(profile));
            }
            Err(e) => {
                let _ = tx.send(AuthMsg::Cancel(e));
            }
        }
    });

    state
}

// ---------------------------------------------------------------------------
// poll_auth
// ---------------------------------------------------------------------------

/// Drena o canal de auth e atualiza `state` com a última mensagem.
///
/// Retorna `Some(msg)` quando há uma mensagem para processar, ou `None` quando
/// o canal está vazio. Função standalone (não é método de `CoachApp`).
pub fn poll_auth(
    state: &mut AuthState,
    rx: &mut Receiver<AuthMsg>,
) -> Option<AuthMsg> {
    match rx.try_recv() {
        Ok(msg) => {
            match &msg {
                AuthMsg::QrChallenge(url) => {
                    state.challenge_url = url.clone();
                    state.last_msg =
                        "Escaneie o QR code com o app Steam no celular.".into();
                }
                AuthMsg::Success(_) => {
                    state.running = false;
                    state.last_msg = "Login Steam concluído.".into();
                    state.challenge_url.clear();
                }
                AuthMsg::Cancel(err) => {
                    state.running = false;
                    state.last_msg = format!("Login Steam não concluído: {err}");
                }
                AuthMsg::Pending => {
                    state.last_msg = "Aguardando login…".into();
                }
            }
            Some(msg)
        }
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => {
            state.last_msg = "Canal de auth fechado".into();
            state.running = false;
            None
        }
    }
}

/// Retorna a string de status que a UI deve exibir na tela de login.
pub fn status_msg(state: &AuthState) -> String {
    state.last_msg.clone()
}
