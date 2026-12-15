//! Métricas de desempenho: agregações, tendência, benchmarks e diagnóstico.
//!
//! Nenhuma função aqui tem efeito colateral — tudo é cálculo puro sobre
//! [`crate::model::Store`], o que permite testar sem abrir a janela.

use std::collections::BTreeSet;

use chrono::{Datelike, Duration, NaiveDate};

use crate::model::{Session, Store};

// ---------------------------------------------------------------------------
// Datas
// ---------------------------------------------------------------------------

/// Segunda-feira da semana da data informada.
pub fn monday_of(date: NaiveDate) -> NaiveDate {
    date - Duration::days(date.weekday().num_days_from_monday() as i64)
}

/// Soma de minutos de qualquer coleção de sessões.
pub fn minutes_total<'a>(sessions: impl IntoIterator<Item = &'a Session>) -> u32 {
    sessions.into_iter().map(|s| s.minutes).sum()
}

/// Minutos treinados dentro de um intervalo fechado.
pub fn minutes_between(store: &Store, from: NaiveDate, to: NaiveDate) -> u32 {
    minutes_total(store.sessions.iter().filter(|s| s.date >= from && s.date <= to))
}

/// Dias distintos com pelo menos uma sessão.
pub fn active_days<'a>(sessions: impl IntoIterator<Item = &'a Session>) -> usize {
    let days: BTreeSet<NaiveDate> = sessions.into_iter().map(|s| s.date).collect();
    days.len()
}

/// Sequência de dias consecutivos treinados até hoje (o dia de hoje só conta se
/// já tiver sessão; caso contrário a sequência é contada a partir de ontem).
pub fn streak(sessions: &[Session], today: NaiveDate) -> u32 {
    let days: BTreeSet<NaiveDate> = sessions.iter().map(|s| s.date).collect();
    let mut cursor = if days.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    let mut count = 0;
    while days.contains(&cursor) {
        count += 1;
        cursor -= Duration::days(1);
    }
    count
}

/// Minutos por semana (segunda a domingo) das últimas `weeks` semanas,
/// em ordem cronológica crescente.
pub fn weekly_minutes(store: &Store, today: NaiveDate, weeks: usize) -> Vec<(NaiveDate, u32)> {
    let current = monday_of(today);
    let mut out = Vec::with_capacity(weeks);
    for i in (0..weeks).rev() {
        let start = current - Duration::weeks(i as i64);
        let end = start + Duration::days(6);
        out.push((start, minutes_between(store, start, end)));
    }
    out
}

// ---------------------------------------------------------------------------
// Médias
// ---------------------------------------------------------------------------

/// Médias de desempenho. Campos sem amostra ficam em `0.0`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Averages {
    pub adr: f32,
    pub hs: f32,
    pub kd: f32,
    pub winrate: f32,
    pub accuracy: f32,
    pub utility: f32,
    pub aim_score: f32,
    /// Quantidade de sessões analisadas.
    pub sessions: usize,
    /// Quantidade de sessões com dados de partida (K/D, ADR, HS%).
    pub match_samples: usize,
}

fn mean(sum: f32, n: usize) -> f32 {
    if n == 0 {
        0.0
    } else {
        sum / n as f32
    }
}

/// Calcula médias de um conjunto de sessões. Zeros são tratados como "não
/// informado" e não puxam a média para baixo.
pub fn averages<'a>(sessions: impl IntoIterator<Item = &'a Session>) -> Averages {
    let list: Vec<&Session> = sessions.into_iter().collect();
    let mut out = Averages {
        sessions: list.len(),
        ..Default::default()
    };

    let mut adr = (0.0, 0usize);
    let mut hs = (0.0, 0usize);
    let mut kd = (0.0, 0usize);
    let mut wr = (0.0, 0usize);
    let mut acc = (0.0, 0usize);
    let mut util = (0.0, 0usize);
    let mut aim = (0.0, 0usize);

    for session in &list {
        let stats = &session.stats;
        if stats.adr > 0.0 {
            adr.0 += stats.adr;
            adr.1 += 1;
        }
        if stats.hs_pct > 0.0 {
            hs.0 += stats.hs_pct;
            hs.1 += 1;
        }
        if let Some(value) = stats.kd() {
            kd.0 += value;
            kd.1 += 1;
        }
        if let Some(value) = stats.winrate() {
            wr.0 += value;
            wr.1 += 1;
        }
        if stats.accuracy > 0.0 {
            acc.0 += stats.accuracy;
            acc.1 += 1;
        }
        if stats.utility_dmg > 0.0 {
            util.0 += stats.utility_dmg;
            util.1 += 1;
        }
        if stats.aim_score > 0.0 {
            aim.0 += stats.aim_score;
            aim.1 += 1;
        }
    }

    out.adr = mean(adr.0, adr.1);
    out.hs = mean(hs.0, hs.1);
    out.kd = mean(kd.0, kd.1);
    out.winrate = mean(wr.0, wr.1);
    out.accuracy = mean(acc.0, acc.1);
    out.utility = mean(util.0, util.1);
    out.aim_score = mean(aim.0, aim.1);
    out.match_samples = list.iter().filter(|s| s.stats.has_match_data()).count();
    out
}

// ---------------------------------------------------------------------------
// Tendência
// ---------------------------------------------------------------------------

/// Inclinação (unidades por dia) por mínimos quadrados simples.
/// `None` quando há menos de dois pontos ou todos caem no mesmo dia.
pub fn slope(points: &[(NaiveDate, f32)]) -> Option<f32> {
    if points.len() < 2 {
        return None;
    }
    let base = points.iter().map(|(d, _)| *d).min()?;
    let xs: Vec<f32> = points
        .iter()
        .map(|(d, _)| (*d - base).num_days() as f32)
        .collect();
    let ys: Vec<f32> = points.iter().map(|(_, v)| *v).collect();
    let n = xs.len() as f32;
    let mx = xs.iter().sum::<f32>() / n;
    let my = ys.iter().sum::<f32>() / n;
    let mut num = 0.0;
    let mut den = 0.0;
    for (x, y) in xs.iter().zip(ys.iter()) {
        num += (x - mx) * (y - my);
        den += (x - mx) * (x - mx);
    }
    if den.abs() < f32::EPSILON {
        return None;
    }
    Some(num / den)
}

// ---------------------------------------------------------------------------
// Benchmarks
// ---------------------------------------------------------------------------

/// Métricas comparáveis com faixas de referência.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    Adr,
    HsPct,
    Kd,
    Winrate,
    WeeklyMinutes,
}

impl Metric {
    pub const ALL: [Metric; 5] = [
        Metric::HsPct,
        Metric::Adr,
        Metric::Kd,
        Metric::Winrate,
        Metric::WeeklyMinutes,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Metric::Adr => "ADR",
            Metric::HsPct => "Headshot %",
            Metric::Kd => "K/D",
            Metric::Winrate => "Aproveitamento",
            Metric::WeeklyMinutes => "Minutos/semana",
        }
    }

    /// Unidade usada na exibição.
    pub fn unit(self) -> &'static str {
        match self {
            Metric::Winrate => "%",
            Metric::WeeklyMinutes => " min",
            _ => "",
        }
    }

    /// Cortes de referência: [iniciante→intermediário, intermediário→avançado,
    /// avançado→pro]. Valores de referência próprios, pensados para acompanhar
    /// progresso — não são estatísticas oficiais de nenhum time.
    pub fn thresholds(self) -> [f32; 3] {
        match self {
            Metric::Adr => [60.0, 75.0, 90.0],
            Metric::HsPct => [35.0, 45.0, 55.0],
            Metric::Kd => [0.9, 1.1, 1.25],
            Metric::Winrate => [45.0, 52.0, 58.0],
            Metric::WeeklyMinutes => [180.0, 360.0, 600.0],
        }
    }

    /// Formata o valor para exibição, com vírgula decimal (padrão brasileiro).
    pub fn format(self, value: f32) -> String {
        let decimals = match self {
            Metric::Kd => 2,
            Metric::WeeklyMinutes => 0,
            _ => 1,
        };
        format!("{}{}", format_num(value, decimals), self.unit())
    }

    /// Meta seguinte acima do valor atual (para transformar diagnóstico em ação).
    pub fn next_target(self, value: f32) -> f32 {
        self.thresholds()
            .iter()
            .copied()
            .find(|t| value < *t)
            .unwrap_or(self.thresholds()[2])
    }
}

/// Formata um número no padrão brasileiro: vírgula como separador decimal.
pub fn format_num(value: f32, decimals: usize) -> String {
    format!("{value:.decimals$}").replace('.', ",")
}

/// Faixa de desempenho.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Iniciante,
    Intermediario,
    Avancado,
    Pro,
}

impl Level {
    pub fn index(self) -> usize {
        match self {
            Level::Iniciante => 0,
            Level::Intermediario => 1,
            Level::Avancado => 2,
            Level::Pro => 3,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Level::Iniciante => "Iniciante",
            Level::Intermediario => "Intermediário",
            Level::Avancado => "Avançado",
            Level::Pro => "Nível pro",
        }
    }

    /// Faixa seguinte. `None` quando já está no topo.
    pub fn next(self) -> Option<Level> {
        match self {
            Level::Iniciante => Some(Level::Intermediario),
            Level::Intermediario => Some(Level::Avancado),
            Level::Avancado => Some(Level::Pro),
            Level::Pro => None,
        }
    }
}

pub fn level_for(metric: Metric, value: f32) -> Level {
    let [t1, t2, t3] = metric.thresholds();
    if value >= t3 {
        Level::Pro
    } else if value >= t2 {
        Level::Avancado
    } else if value >= t1 {
        Level::Intermediario
    } else {
        Level::Iniciante
    }
}

/// Progresso dentro da faixa atual (0.0 a 1.0), para desenhar barra de nível.
pub fn level_progress(metric: Metric, value: f32) -> f32 {
    let [t1, t2, t3] = metric.thresholds();
    let (floor, ceiling) = match level_for(metric, value) {
        Level::Iniciante => (0.0, t1),
        Level::Intermediario => (t1, t2),
        Level::Avancado => (t2, t3),
        Level::Pro => return 1.0,
    };
    if (ceiling - floor).abs() < f32::EPSILON {
        return 1.0;
    }
    ((value - floor) / (ceiling - floor)).clamp(0.0, 1.0)
}

// ---------------------------------------------------------------------------
// Score de consistência
// ---------------------------------------------------------------------------

/// Score de 0 a 100 que mede constância, não talento.
///
/// Fórmula (documentada porque aparece na interface):
/// - 40% adesão à meta dos últimos 28 dias;
/// - 30% sequência de dias treinados (14 dias = nota cheia);
/// - 30% estabilidade do ADR (menor variação = mais consistente).
pub fn consistency(store: &Store, today: NaiveDate) -> f32 {
    let from = monday_of(today) - Duration::weeks(3);
    let minutes = minutes_between(store, from, today) as f32;
    let goal = (store.profile.weekly_goal_minutes as f32 * 4.0).max(1.0);
    let adherence = (minutes / goal).clamp(0.0, 1.0);

    let streak_days = streak(&store.sessions, today) as f32;
    let streak_score = (streak_days / 14.0).clamp(0.0, 1.0);

    let adr_values: Vec<f32> = store
        .sessions
        .iter()
        .filter(|s| s.stats.adr > 0.0)
        .map(|s| s.stats.adr)
        .collect();
    let stability = if adr_values.len() < 3 {
        0.4
    } else {
        let n = adr_values.len() as f32;
        let m = adr_values.iter().sum::<f32>() / n;
        let var = adr_values
            .iter()
            .map(|v| (v - m) * (v - m))
            .sum::<f32>()
            / n;
        let cv = var.sqrt() / m.max(1.0);
        (1.0 - cv / 0.5).clamp(0.0, 1.0)
    };

    (adherence * 40.0 + streak_score * 30.0 + stability * 30.0).clamp(0.0, 100.0)
}

// ---------------------------------------------------------------------------
// Diagnóstico
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Good,
    Warn,
    Info,
}

#[derive(Debug, Clone)]
pub struct Insight {
    pub tone: Tone,
    pub title: String,
    pub detail: String,
}

/// Gera o diagnóstico da semana a partir dos dados reais.
///
/// As regras são intencionalmente simples e explicáveis: cada alerta aponta uma
/// ação concreta de treino, nunca um número solto.
pub fn diagnose(store: &Store, today: NaiveDate) -> Vec<Insight> {
    let mut out = Vec::new();
    let last30 = store
        .sessions
        .iter()
        .filter(|s| s.date >= today - Duration::days(30) && s.date <= today);
    let recent = averages(last30);
    let matches = store.match_sessions();

    if store.sessions.is_empty() {
        out.push(Insight {
            tone: Tone::Info,
            title: "Comece registrando uma sessão".into(),
            detail: "Sem dados não existe diagnóstico. Registre a primeira sessão de treino \
                     (mesmo 20 minutos de Aim Botz) para o app começar a medir evolução."
                .into(),
        });
        return out;
    }

    if recent.sessions == 0 {
        out.push(Insight {
            tone: Tone::Warn,
            title: "30 dias sem registrar nada".into(),
            detail: "A consistência é o fator que mais separa amador de profissional. \
                     Volte com sessões curtas: 30 minutos por dia já reiniciam a sequência."
                .into(),
        });
        return out;
    }

    let last_date = store.sessions.iter().map(|s| s.date).max();
    if let Some(last) = last_date {
        let gap = (today - last).num_days();
        if gap >= 4 {
            out.push(Insight {
                tone: Tone::Warn,
                title: format!("{gap} dias de pausa"),
                detail: "Pausa longa derruba sensibilidade de mira e leitura. Primeira sessão \
                         depois de uma pausa deve ser só aquecimento, sem cobrar resultado."
                    .into(),
            });
        }
    }

    let weekly = minutes_between(store, monday_of(today), today);
    let goal = store.profile.weekly_goal_minutes;
    if goal > 0 {
        let ratio = weekly as f32 / goal as f32;
        if ratio < 0.5 {
            out.push(Insight {
                tone: Tone::Warn,
                title: format!("Volume baixo: {weekly}/{goal} min na semana"),
                detail: "Menos da metade da meta. Volume é a base de qualquer plano: se a \
                         semana está apertada, quebre em blocos de 30 minutos em vez de \
                         cancelar o dia."
                    .into(),
            });
        } else if ratio >= 1.0 {
            out.push(Insight {
                tone: Tone::Good,
                title: format!("Meta semanal batida: {weekly} min"),
                detail: "Volume em dia. O próximo ganho vem de qualidade: escolha um drill \
                         por dia com alvo numérico e registre o score."
                    .into(),
            });
        }
    }

    if matches.len() >= 3 && recent.match_samples >= 3 {
        if recent.hs > 0.0 && recent.hs < 45.0 {
            out.push(Insight {
                tone: Tone::Warn,
                title: format!("Headshot em {}%", format_num(recent.hs, 1)),
                detail: "Abaixo de 45% indica mira em massa do corpo. Trabalhe altura de mira \
                         em mapa de prefire (Yprac) por 10 minutos antes de jogar partida."
                    .into(),
            });
        } else if recent.hs >= 55.0 {
            out.push(Insight {
                tone: Tone::Good,
                title: format!("Headshot em {}%", format_num(recent.hs, 1)),
                detail: "Precisão de cabeça em faixa alta. Cuide para não perder consistência \
                         em tiroteio longo: treine spray curto e transferência entre alvos."
                    .into(),
            });
        }

        if recent.adr > 0.0 && recent.adr < 70.0 {
            out.push(Insight {
                tone: Tone::Warn,
                title: format!("ADR em {}", format_num(recent.adr, 1)),
                detail: "Impacto baixo por round. Costuma vir de posicionamento passivo: revise \
                         demos e conte quantos rounds você terminou sem dar dano."
                    .into(),
            });
        } else if recent.adr >= 90.0 {
            out.push(Insight {
                tone: Tone::Good,
                title: format!("ADR em {}", format_num(recent.adr, 1)),
                detail: "Impacto alto. Mantenha o padrão sem inflar o risco: nem toda abertura \
                         precisa ser sua."
                    .into(),
            });
        }

        if recent.kd > 0.0 && recent.kd < 1.0 {
            out.push(Insight {
                tone: Tone::Warn,
                title: format!("K/D em {}", format_num(recent.kd, 2)),
                detail: "Você está morrendo mais do que matando. Antes de treinar mira, revise \
                         a última demo e anote os três padrões de morte que se repetem."
                    .into(),
            });
        }

        if recent.winrate > 0.0 && recent.winrate < 45.0 {
            out.push(Insight {
                tone: Tone::Warn,
                title: format!("Aproveitamento em {}%", format_num(recent.winrate, 1)),
                detail: "Ganhar pouco com números individuais ok costuma ser problema de \
                         economia e chamada. Assista rounds de eco e force do seu time."
                    .into(),
            });
        }
    }

    if matches.len() < 3 {
        out.push(Insight {
            tone: Tone::Info,
            title: "Amostra pequena de partidas".into(),
            detail: format!(
                "{} partida(s) registrada(s). A partir de 5 o diagnóstico competitivo fica \
                 confiável — até lá, foque em registrar tudo.",
                matches.len()
            ),
        });
    }

    let wellbeing = averages(store.last_n(7));
    let fatigue: f32 = store
        .last_n(7)
        .iter()
        .map(|s| s.wellbeing())
        .sum::<f32>()
        / wellbeing.sessions.max(1) as f32;
    if wellbeing.sessions >= 3 && fatigue < 2.8 {
        out.push(Insight {
            tone: Tone::Warn,
            title: "Energia e foco em queda".into(),
            detail: "Suas últimas sessões estão com energia/foco baixos. Treinar cansado fixa \
                     hábito ruim: programe um dia de descanso e durma antes de treinar."
                .into(),
        });
    }

    let streak_days = streak(&store.sessions, today);
    if streak_days >= 5 {
        out.push(Insight {
            tone: Tone::Good,
            title: format!("{streak_days} dias seguidos"),
            detail: "Sequência sólida. Não aumente o volume de uma vez: suba no máximo 20% por \
                     semana para o corpo e a cabeça acompanharem."
                .into(),
        });
    }

    let score = consistency(store, today);
    if score < 40.0 && recent.sessions >= 3 {
        out.push(Insight {
            tone: Tone::Info,
            title: format!("Consistência em {score:.0}/100"),
            detail: "A oscilação de resultado está alta. Fixe horário de treino e os mesmos \
                     drills por duas semanas antes de mudar o plano."
                .into(),
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Session, SessionKind};
    use chrono::NaiveDate;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn session(store: &mut Store, date: NaiveDate, minutes: u32, adr: f32, hs: f32) {
        let mut s = Session::new(0, date, SessionKind::Match);
        s.minutes = minutes;
        s.stats = crate::model::Stats {
            rounds: 20,
            won: 12,
            kills: 20,
            deaths: 15,
            adr,
            hs_pct: hs,
            ..Default::default()
        };
        store.insert_session(s);
    }

    #[test]
    fn segunda_feira_da_semana() {
        // 2026-03-04 é uma quarta-feira.
        assert_eq!(monday_of(d(2026, 3, 4)), d(2026, 3, 2));
        assert_eq!(monday_of(d(2026, 3, 2)), d(2026, 3, 2));
        assert_eq!(monday_of(d(2026, 3, 8)), d(2026, 3, 2));
    }

    #[test]
    fn streak_conta_dias_seguidos() {
        let mut store = Store::default();
        session(&mut store, d(2026, 3, 1), 30, 70.0, 40.0);
        session(&mut store, d(2026, 3, 2), 30, 70.0, 40.0);
        session(&mut store, d(2026, 3, 3), 30, 70.0, 40.0);
        assert_eq!(streak(&store.sessions, d(2026, 3, 3)), 3);
        // Um dia sem treinar encerra a sequência.
        assert_eq!(streak(&store.sessions, d(2026, 3, 5)), 0);
    }

    #[test]
    fn medias_ignoram_campos_nao_informados() {
        let mut store = Store::default();
        session(&mut store, d(2026, 3, 1), 30, 80.0, 50.0);
        let mut plus = Session::new(0, d(2026, 3, 2), SessionKind::Aim);
        plus.minutes = 20; // sem ADR informado
        store.insert_session(plus);

        let avg = averages(store.sessions.iter());
        assert_eq!(avg.sessions, 2);
        assert_eq!(avg.adr, 80.0);
        assert_eq!(avg.match_samples, 1);
    }

    #[test]
    fn slope_detecta_melhora() {
        let points = vec![(d(2026, 3, 1), 60.0), (d(2026, 3, 3), 70.0), (d(2026, 3, 5), 80.0)];
        let s = slope(&points).unwrap();
        assert!((s - 5.0).abs() < 0.001);
        assert_eq!(slope(&points[..1]), None);
    }

    #[test]
    fn benchmark_respeita_faixas() {
        assert_eq!(level_for(Metric::HsPct, 20.0), Level::Iniciante);
        assert_eq!(level_for(Metric::HsPct, 40.0), Level::Intermediario);
        assert_eq!(level_for(Metric::HsPct, 50.0), Level::Avancado);
        assert_eq!(level_for(Metric::HsPct, 60.0), Level::Pro);
        assert!((level_progress(Metric::HsPct, 40.0) - 0.5).abs() < 0.01);
        assert_eq!(level_progress(Metric::HsPct, 60.0), 1.0);
    }

    #[test]
    fn numeros_usam_virgula_decimal() {
        assert_eq!(format_num(1.644, 2), "1,64");
        assert_eq!(format_num(43.0, 1), "43,0");
        assert_eq!(format_num(480.0, 0), "480");
        assert_eq!(Metric::Kd.format(1.2), "1,20");
        assert_eq!(Metric::HsPct.format(43.44), "43,4");
        assert_eq!(Metric::WeeklyMinutes.format(480.0), "480 min");
    }

    #[test]
    fn faixa_seguinte_termina_no_topo() {
        assert_eq!(Level::Iniciante.next(), Some(Level::Intermediario));
        assert_eq!(Level::Intermediario.next(), Some(Level::Avancado));
        assert_eq!(Level::Avancado.next(), Some(Level::Pro));
        assert_eq!(Level::Pro.next(), None);
        // A legenda do painel usa next_target; no nível pro não deve sobrar alvo.
        assert_eq!(Metric::HsPct.next_target(60.0), 55.0);
        assert_eq!(Metric::HsPct.next_target(40.0), 45.0);
    }

    #[test]
    fn diagnostico_pede_dados_quando_nao_ha_sessoes() {
        let store = Store::default();
        let insights = diagnose(&store, d(2026, 3, 4));
        assert_eq!(insights.len(), 1);
        assert_eq!(insights[0].tone, Tone::Info);
    }

    #[test]
    fn diagnostico_aponta_headshot_baixo() {
        let mut store = Store::default();
        for i in 1..=5 {
            session(&mut store, d(2026, 3, i), 45, 85.0, 32.0);
        }
        let insights = diagnose(&store, d(2026, 3, 5));
        assert!(insights
            .iter()
            .any(|i| i.title.contains("Headshot") && i.tone == Tone::Warn));
    }

    #[test]
    fn consistencia_fica_entre_0_e_100() {
        let mut store = Store::default();
        store.profile.weekly_goal_minutes = 300;
        for i in 1..=10 {
            session(&mut store, d(2026, 3, i), 60, 80.0, 50.0);
        }
        let score = consistency(&store, d(2026, 3, 10));
        assert!((0.0..=100.0).contains(&score));
        assert!(score > 50.0, "score deveria ser alto com rotina em dia: {score}");
    }
}
