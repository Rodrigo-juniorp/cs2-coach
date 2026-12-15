# Método de treino — CS2 Coach

Este documento explica **de onde vêm os números** do app, para você confiar (ou discordar) do
diagnóstico com base em critério, não em caixa-preta.

## Princípio

Treino de FPS competitivo tem três alavancas, nesta ordem de impacto para quem está longe do topo:

1. **Volume consistente** — quem treina 45 min todo dia evolui mais que quem faz 5 horas no domingo.
2. **Qualidade do estímulo** — drill com alvo numérico, não "jogar um pouco".
3. **Revisão** — o erro que você não viu volta no próximo jogo.

O app mede as três: minutos/semana e sequência (1), score de drill e HS%/ADR (2), checklist de demo
e notas (3).

## Faixas de referência

| Métrica | Iniciante | Intermediário | Avançado | Pro |
|---|---|---|---|---|
| Headshot % | < 35 | 35–45 | 45–55 | ≥ 55 |
| ADR | < 60 | 60–75 | 75–90 | ≥ 90 |
| K/D | < 0,90 | 0,90–1,10 | 1,10–1,25 | ≥ 1,25 |
| Aproveitamento de rounds | < 45% | 45–52% | 52–58% | ≥ 58% |
| Minutos/semana | < 180 | 180–360 | 360–600 | ≥ 600 |

Como ler:

- **HS% abaixo de 45** costuma ser altura de mira, não "falta de reflexo". O primeiro drill a atacar
  é prefire em mapa conhecido, não aim trainer genérico.
- **ADR abaixo de 70** quase sempre é posicionamento passivo (fica vivo, mas sem impacto). Revisar
  demo importa mais que treinar mira.
- **K/D abaixo de 1,0** com ADR ok indica morte desnecessária em troca de dano — padrão de entrada
  sem utilitário.
- **Aproveitamento baixo com números individuais bons** aponta para economia e chamada do time.
- **Minutos/semana** é faixa de rotina sustentável, não de sprint: acima de 600 só se sustenta com
  descanso programado.

Os cortes são conservadores de propósito. Servem para dar direção e evitar a armadilha de achar que
"1.2 de K/D em pub" é nível pro.

## Score de consistência

```
score = 40 · adesão + 30 · sequência + 30 · estabilidade

adesão     = min(1, minutos nas últimas 4 semanas / (meta semanal × 4))
sequência  = min(1, dias seguidos treinados / 14)
estabilidade = clamp(1 − (desvio-padrão do ADR / média do ADR) / 0,5, 0, 1)
```

Com menos de 3 partidas com ADR, a estabilidade usa 0,4 (neutro) — não punir quem começou agora.

O que o score **não** é: nota de habilidade. Um jogador mediano com rotina perfeita tira 90; um
talentoso irregular tira 40. É exatamente o ponto.

## Rotina padrão

**Aquecimento (20 min, obrigatório antes de partida)**

| Tempo | Passo | Objetivo |
|---|---|---|
| 5 min | Aim Botz, 100 kills | acordar a mira, sem recorde |
| 5 min | Recoil Master, 1 arma | spray limpo no círculo |
| 10 min | Deathmatch | crosshair placement carregado |

**Dia sem partida (60 min)**

20 aquecimento · 15 drill do dia · 10 utilitário · 10 revisão · 5 registro.

**Bloco de 4 semanas**

| Semana | Foco | Alvo |
|---|---|---|
| 1 | Base: mira e hábito | HS% ≥ 45, 5 dias treinados |
| 2 | Spray e duelo médio | K/D ≥ 1,05, ADR ≥ 75 |
| 3 | Mapa e utilitário | 1 mapa com ângulos e nades |
| 4 | Competitivo controlado | ≥ 52% e ≤ 4 mortes/jogo |

Não pule a semana 1. Sem hábito, os drills das semanas seguintes viram ruído.

## Regras de mental e descanso

- Um dia de descanso por semana, sem culpa.
- Depois de duas derrotas seguidas, troque mira por revisão de demo.
- Meta de mortes, não de kills: ≤ 4 mortes por partida é o hábito do consistente.
- Energia 1–2 de 5 → sessão curta de aquecimento, sem cobrar resultado.
- Compare blocos de 20 partidas, nunca partida a partida.

## Drills e mapas citados

Todos do Steam Workshop / servidores da comunidade, sem modificação de arquivos do jogo: Aim Botz,
Fast Aim/Reflex, Aim_Rush, Recoil Master, CSGOHUB Skills Training, Yprac (Prefire/Peek/Nade),
servidores de KZ/Bhop e de retake. O app só descreve o exercício e o alvo — a execução é dentro do
CS2, por sua conta.

## O que validar com dados reais

O método foi montado com base em prática comum de treino de FPS. Depois de 20–30 sessões
registradas, vale revisar:

- o corte de HS% ≥ 55 está realista para o seu nível?
- 480 min/semana é sustentável na sua rotina?
- o score de consistência está correlacionando com a sua sensação de evolução?

Ajuste os cortes em `src/metrics.rs` (`Metric::thresholds`) se a realidade do seu ambiente for
diferente — o app foi feito para ser calibrado, não para ser obedecido.
