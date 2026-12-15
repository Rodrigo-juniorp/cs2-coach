//! Catálogo de treino: drills, rotina, plano de 4 semanas e checklists.
//!
//! Todo o conteúdo aqui é texto estático e curado. Manter o catálogo separado da
//! interface permite editar o plano sem tocar em código de UI.

use crate::model::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrillCategory {
    Aim,
    Spray,
    Prefire,
    Utility,
    Movement,
    Match,
    Review,
    Mental,
}

impl DrillCategory {
    pub const ALL: [DrillCategory; 8] = [
        DrillCategory::Aim,
        DrillCategory::Spray,
        DrillCategory::Prefire,
        DrillCategory::Utility,
        DrillCategory::Movement,
        DrillCategory::Match,
        DrillCategory::Review,
        DrillCategory::Mental,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DrillCategory::Aim => "Aim",
            DrillCategory::Spray => "Spray",
            DrillCategory::Prefire => "Prefire",
            DrillCategory::Utility => "Utilitário",
            DrillCategory::Movement => "Movimento",
            DrillCategory::Match => "Partida",
            DrillCategory::Review => "Revisão",
            DrillCategory::Mental => "Mental",
        }
    }

    /// Pendência principal que o drill resolve no diagnóstico.
    pub fn fixes(self) -> &'static str {
        match self {
            DrillCategory::Aim => "Mira lenta, HS% baixo, tempo de reação alto",
            DrillCategory::Spray => "Spray descontrolado, tiro longo perdido",
            DrillCategory::Prefire => "Mira no corpo, Ângulo aberto, entrada atrasada",
            DrillCategory::Utility => "Pouco dano de utilitário, execução sem smoke",
            DrillCategory::Movement => "Movimento previsível, morre em rotação",
            DrillCategory::Match => "Decisão em jogo, economia, adaptação",
            DrillCategory::Review => "Erro repetido sem perceber",
            DrillCategory::Mental => "Tilt, energia baixa, foco curto",
        }
    }
}

/// Um drill executável, com alvo mensurável.
#[derive(Debug, Clone, Copy)]
pub struct Drill {
    pub id: &'static str,
    pub name: &'static str,
    pub category: DrillCategory,
    /// Mapa/servidor onde o drill roda.
    pub map: &'static str,
    pub minutes: u32,
    /// Critério objetivo de sucesso.
    pub target: &'static str,
    /// Por que o drill importa.
    pub why: &'static str,
}

pub const DRILLS: &[Drill] = &[
    Drill {
        id: "aimbotz_200",
        name: "Aim Botz — 200 kills",
        category: DrillCategory::Aim,
        map: "Workshop: Aim Botz - Training",
        minutes: 10,
        target: "200 kills em ≤ 6 min, precisão ≥ 85%",
        why: "Base de todo aquecimento. Mede velocidade e estabilidade do primeiro tiro.",
    },
    Drill {
        id: "aimbotz_hs",
        name: "Aim Botz — somente headshot",
        category: DrillCategory::Aim,
        map: "Workshop: Aim Botz - Training",
        minutes: 8,
        target: "100 kills headshot, ≤ 12 tiros perdidos",
        why: "Corrige altura de mira. Se o HS% caiu em partida, é aqui que volta.",
    },
    Drill {
        id: "fast_reflex",
        name: "Fast Aim / Reflex Training",
        category: DrillCategory::Aim,
        map: "Workshop: Fast Aim / Reflex Training",
        minutes: 8,
        target: "Não deixar nenhum bot passar da linha central",
        why: "Treina troca rápida entre alvos — situação de trade e retake.",
    },
    Drill {
        id: "aim_rush",
        name: "Aim Rush — modo rush",
        category: DrillCategory::Aim,
        map: "Workshop: Aim_Rush",
        minutes: 10,
        target: "Score da sessão ≥ score da sessão anterior",
        why: "Pressão de vários alvos ao mesmo tempo; mostra queda de foco no fim.",
    },
    Drill {
        id: "recoil_ak",
        name: "Recoil Master — AK e M4",
        category: DrillCategory::Spray,
        map: "Workshop: Recoil Master",
        minutes: 10,
        target: "Spray completo no círculo 3 vezes seguidas com cada arma",
        why: "Sem spray confiável você perde o duelo de média distância mesmo acertando a mira.",
    },
    Drill {
        id: "spray_transfer",
        name: "Transferência entre dois alvos",
        category: DrillCategory::Spray,
        map: "Workshop: CSGOHUB Skills Training",
        minutes: 10,
        target: "5 transfers limpos sem perder o padrão",
        why: "Treina o segundo duelo — o que realmente ganha round em 5v5.",
    },
    Drill {
        id: "prefire_yprac",
        name: "Prefire — 1 mapa por dia",
        category: DrillCategory::Prefire,
        map: "Workshop: Yprac (mapa do dia)",
        minutes: 12,
        target: "Passar todos os ângulos de entrada sem morrer para o prefire do bot",
        why: "Conhecer ângulo comum é o que separa entrada limpa de entrada às cegas.",
    },
    Drill {
        id: "peek_angles",
        name: "Ângulos de peek (Yprac)",
        category: DrillCategory::Prefire,
        map: "Workshop: Yprac Peek / Angle",
        minutes: 10,
        target: "Definir 1 ângulo seguro de defesa por site",
        why: "Mira no lugar certo antes de aparecer. Reduz morte por pré-mira inimiga.",
    },
    Drill {
        id: "nade_practice",
        name: "Utilitário — 3 nades por dia",
        category: DrillCategory::Utility,
        map: "Workshop: Yprac Nade Practice",
        minutes: 10,
        target: "Repetir 3 lineups até acertar 3 vezes seguidas cada uma",
        why: "Execução sem utilitário atrasa o time. Aprender 3 por dia já muda o mapa em 2 semanas.",
    },
    Drill {
        id: "nade_set",
        name: "Set de execução (smoke + flash + molotov)",
        category: DrillCategory::Utility,
        map: "Servidor offline (sv_cheats 1 + sv_infinite_ammo 2)",
        minutes: 12,
        target: "Executar 1 site inteiro sem errar nenhuma nade",
        why: "Nade isolada não ganha round; o set completo sim.",
    },
    Drill {
        id: "dm_placement",
        name: "Deathmatch — só crosshair placement",
        category: DrillCategory::Movement,
        map: "Deathmatch oficial 20 min",
        minutes: 20,
        target: "Terminar com K/D ≥ 1.0 sem usar spray longo",
        why: "Aprender a andar com a mira na altura da cabeça em vez de girar o mouse.",
    },
    Drill {
        id: "kz_bhop",
        name: "KZ / Bhop — mobilidade",
        category: DrillCategory::Movement,
        map: "Servidor KZ ou mapa de bhop",
        minutes: 10,
        target: "Terminar o percurso 2 vezes sem travar",
        why: "Movimentação fluida evita ficar preso em ângulo e melhora reposicionamento.",
    },
    Drill {
        id: "retake",
        name: "Retake 5v5",
        category: DrillCategory::Match,
        map: "Servidor de retake (comunidade)",
        minutes: 25,
        target: "≥ 50% de rounds retomados com entrada sua",
        why: "Simula situação real de sozinho contra 2 e de trade limpo.",
    },
    Drill {
        id: "pistol_ffa",
        name: "Pistol DM / aim pistol",
        category: DrillCategory::Match,
        map: "Deathmatch de pistola",
        minutes: 15,
        target: "Vencer 10 duelos de pistola em sequência sem morrer",
        why: "Rounds de pistola decidem economia. É a parte mais negligenciada do amador.",
    },
    Drill {
        id: "demo_self",
        name: "Revisão da própria demo",
        category: DrillCategory::Review,
        map: "Demoui no CS2 (Shift+F2)",
        minutes: 20,
        target: "Anotar 3 erros concretos e 1 padrão repetido",
        why: "Erro que você não viu não vai ser corrigido pelo próximo treino de mira.",
    },
    Drill {
        id: "pro_pov",
        name: "POV de pro na sua função",
        category: DrillCategory::Review,
        map: "Demo POV baixada de jogador profissional",
        minutes: 20,
        target: "Copiar 1 posicionamento e 1 utility que você não usava",
        why: "Comparar decisão, não só mira. É o atalho mais rápido para ler o meta.",
    },
    Drill {
        id: "mental_reset",
        name: "Rotina de respiração e foco",
        category: DrillCategory::Mental,
        map: "Fora do jogo, antes de entrar",
        minutes: 5,
        target: "3 minutos de respiração 4-4-4 + escrever o objetivo da sessão",
        why: "Tilt começa antes do primeiro round. Entrar com objetivo definido reduz decisão impulsiva.",
    },
];

/// Passo de rotina.
#[derive(Debug, Clone, Copy)]
pub struct Step {
    pub title: &'static str,
    pub minutes: u32,
    pub detail: &'static str,
}

/// Aquecimento oficial do app (20 minutos, antes de qualquer partida).
pub const WARMUP: &[Step] = &[
    Step {
        title: "Aim Botz — 100 kills",
        minutes: 5,
        detail: "Só acordar a mira. Não tente recorde aqui.",
    },
    Step {
        title: "Reoil Master — 1 arma",
        minutes: 5,
        detail: "AK (ou AWP se for sua função). Spray no círculo 3 vezes limpo.",
    },
    Step {
        title: "Deathmatch — 10 min",
        minutes: 10,
        detail: "Foco em crosshair placement carregado, sem spray longo.",
    },
];

/// Rotina diária completa (60 minutos) para dias sem partida oficial.
pub const DAILY_ROUTINE: &[Step] = &[
    Step {
        title: "Aquecimento",
        minutes: 20,
        detail: "Segue o bloco de aquecimento acima, na ordem.",
    },
    Step {
        title: "Drill do dia",
        minutes: 15,
        detail: "Um drill da categoria indicada pelo diagnóstico da semana.",
    },
    Step {
        title: "Utilitário",
        minutes: 10,
        detail: "3 nades do mapa que você mais joga.",
    },
    Step {
        title: "Revisão",
        minutes: 10,
        detail: "1 demo (sua ou de pro) com 3 anotações.",
    },
    Step {
        title: "Fechamento",
        minutes: 5,
        detail: "Registrar a sessão no app e escrever o objetivo de amanhã.",
    },
];

/// Foco de uma semana do bloco de 4 semanas.
#[derive(Debug, Clone, Copy)]
pub struct WeekFocus {
    pub week: u32,
    pub title: &'static str,
    pub detail: &'static str,
    pub metric: &'static str,
}

pub const BLOCK: [WeekFocus; 4] = [
    WeekFocus {
        week: 1,
        title: "Base: mira e hábito",
        detail: "Todo dia: aquecimento + Aim Botz headshot only. Nenhuma partida sem aquecer.",
        metric: "HS% ≥ 45 e 5 dias treinados",
    },
    WeekFocus {
        week: 2,
        title: "Spray e duelo de média distância",
        detail: "Recoil Master diário + DM com foco em spray curto. Registrar K/D por sessão.",
        metric: "K/D ≥ 1.05 e ADR ≥ 75",
    },
    WeekFocus {
        week: 3,
        title: "Mapa e utilitário",
        detail: "Yprac do mapa principal: prefire + 3 nades por dia. Fechar 1 set de execução.",
        metric: "1 mapa com ângulos e nades memorizados",
    },
    WeekFocus {
        week: 4,
        title: "Competitivo controlado",
        detail: "Partidas com meta de mortes ≤ 4 por jogo e revisão de toda derrota.",
        metric: "Aproveitamento ≥ 52% e ≤ 4 mortes/jogo",
    },
];

pub fn week_focus(week_index: usize) -> &'static WeekFocus {
    &BLOCK[week_index.min(BLOCK.len() - 1)]
}

/// Texto de foco combinando função do jogador e semana do bloco.
pub fn focus_text(role: Role, week_index: usize) -> String {
    let week = week_focus(week_index);
    format!("{} — {}", week.title, role.focus())
}

/// Checklist de revisão de demo. Chaves estáveis: nunca renomeie, senão o
/// progresso salvo do usuário se perde.
pub const VOD_CHECKLIST: &[(&str, &str)] = &[
    ("vod_demo", "Assisti 1 demo minha inteira (não só os melhores rounds)"),
    ("vod_errors", "Anotei 3 erros concretos com round e tempo"),
    ("vod_pattern", "Identifiquei 1 padrão de morte que se repete"),
    ("vod_economy", "Revisei os rounds de eco e force do time"),
    ("vod_utility", "Contei quantas nades usei por round"),
    ("vod_pro", "Assisti 1 POV de pro na minha função"),
    ("vod_goal", "Defini 1 objetivo único para o próximo dia"),
];

/// Regras de descanso e mental.
pub const MENTAL_RULES: &[&str] = &[
    "Dia de descanso é parte do plano: 1 dia por semana, sem culpa e sem \"joguinho rápido\".",
    "Nunca treine mira depois de 2 derrotas seguidas. Troque para revisão de demo.",
    "Meta de mortes, não de kills: ≤ 4 mortes por partida é o hábito do jogador consistente.",
    "Se a energia estiver em 1 ou 2 de 5, a sessão é de aquecimento curto, não de recorde.",
    "Durma antes de treinar. Fadiga fixa erro de decisão e destrói o score de consistência.",
    "Compare blocos de 20 partidas, nunca partida a partida.",
];

/// Totais úteis para a interface.
pub fn drill_minutes(category: DrillCategory) -> u32 {
    DRILLS
        .iter()
        .filter(|d| d.category == category)
        .map(|d| d.minutes)
        .sum()
}

pub fn warmup_minutes() -> u32 {
    WARMUP.iter().map(|s| s.minutes).sum()
}

pub fn routine_minutes() -> u32 {
    DAILY_ROUTINE.iter().map(|s| s.minutes).sum()
}

pub fn drills_in(category: DrillCategory) -> Vec<&'static Drill> {
    DRILLS.iter().filter(|d| d.category == category).collect()
}

/// Categoria que o app recomenda para hoje, alternando por dia da semana para
/// não repetir o mesmo estímulo todos os dias.
pub fn category_for_day(weekday_from_monday: u32) -> DrillCategory {
    match weekday_from_monday % 7 {
        0 => DrillCategory::Aim,
        1 => DrillCategory::Spray,
        2 => DrillCategory::Prefire,
        3 => DrillCategory::Utility,
        4 => DrillCategory::Movement,
        5 => DrillCategory::Match,
        _ => DrillCategory::Review,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn ids_de_drill_sao_unicos() {
        let ids: BTreeSet<&str> = DRILLS.iter().map(|d| d.id).collect();
        assert_eq!(ids.len(), DRILLS.len());
    }

    #[test]
    fn chaves_de_checklist_sao_unicas() {
        let keys: BTreeSet<&str> = VOD_CHECKLIST.iter().map(|(k, _)| *k).collect();
        assert_eq!(keys.len(), VOD_CHECKLIST.len());
    }

    #[test]
    fn toda_categoria_tem_drill() {
        for category in DrillCategory::ALL {
            assert!(
                !drills_in(category).is_empty(),
                "categoria sem drill: {category:?}"
            );
        }
    }

    #[test]
    fn minutos_do_aquecimento_batem() {
        assert_eq!(warmup_minutes(), 20);
    }

    #[test]
    fn rotina_do_dia_tem_cinco_etapas() {
        assert_eq!(DAILY_ROUTINE.len(), 5);
        assert_eq!(routine_minutes(), 60);
    }
}
