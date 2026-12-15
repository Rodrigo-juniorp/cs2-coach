//! Núcleo do CS2 Coach.
//!
//! O crate é dividido em camadas independentes para que a lógica de treino
//! (modelo, métricas, catálogo de drills) possa ser testada sem abrir a janela:
//!
//! - [`model`]   — estruturas de dados e regras de domínio
//! - [`storage`] — persistência local em JSON com escrita atômica
//! - [`metrics`] — agregações, tendências, benchmarks e diagnóstico
//! - [`training`] — catálogo de drills, plano semanal e checklists
//! - [`demo`]    — leitura de demos `.dem` do CS2 (mapa, jogadores, rodadas)
//! - [`ui`]      — interface (egui)
//! - [`app`]     — estado da aplicação e orquestração da interface
//! - [`icon`]    — ícone da janela desenhado em código (sem asset binário)

pub mod app;
pub mod demo;
pub mod icon;
pub mod steam_auth;
pub mod metrics;
pub mod model;
pub mod storage;
pub mod training;
pub mod ui;
