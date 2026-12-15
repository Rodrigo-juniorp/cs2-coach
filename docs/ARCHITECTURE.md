# Arquitetura — CS2 Coach

## Visão em uma frase

Aplicativo desktop Rust com núcleo de cálculo puro e uma camada de interface `egui` que só desenha
estado — toda regra de negócio vive fora da UI e é testada com `cargo test`.

## Camadas

```
main.rs ──────────────► app.rs (estado + navegação)
                           │
                           ├──► ui/*.rs      (desenho, entrada do usuário)
                           │
                           ├──► storage.rs   (JSON atômico, backup, migração)
                           │
                           ├──► model.rs     (Session, Stats, Profile, Store)
                           │
                           ├──► metrics.rs   (médias, tendência, benchmarks, diagnóstico)
                           │
                           ├──► training.rs  (drills, rotina, bloco, checklists)
                           │
                           └──► icon.rs      (ícone da janela, desenhado em código)
```

Dependências apontam só para baixo. `metrics` e `training` não conhecem `ui`; `model` não conhece
nada além de `chrono` e `serde`.

### Por que `lib.rs` + `main.rs`

O crate expõe a biblioteca (`cs2_coach`) além do binário. Isso permite testes de integração e um
futuro segundo front-end (CLI, WASM, mobile) reaproveitando o mesmo núcleo.

### Ícone e recursos do Windows

O ícone existe em dois lugares pelo mesmo motivo: o Windows mostra o ícone **embutido no `.exe`**
(menu Iniciar, Explorer, fixar na barra), mas extrai o ícone do atalho para a pasta onde ele está.
`src/icon.rs` pinta a arte em memória para a janela (barra de tarefas e Alt+Tab) sem arquivo
binário; `assets/icon.ico` é a mesma arte em disco, gravada no executável por `build.rs` e usada
pelo atalho do menu Iniciar (`install.ps1`).

## Fluxo de dados

1. `storage::load()` lê `data.json`. Arquivo inexistente → `Store::default()`. Arquivo inválido →
   copia para `data.corrupt-*.json` e devolve um aviso mostrado na barra de status.
2. `CoachApp::update()` (chamado pelo `eframe` a cada frame) desenha a aba atual.
3. Abas que alteram dados retornam `bool`. Se `true`, `CoachApp` marca `dirty` e agenda o save.
4. `save_if_needed()` grava quando passaram 700 ms da última mudança — digitar rápido não gera uma
   escrita por tecla.
5. `storage::save()` escreve `data.json.tmp`, faz `sync_all` e renomeia sobre o original (atômico).

### Por que debounce e não "salvar no botão"

A maior causa de perda de dados em app de diário é fechar a janela sem salvar. O usuário não deve
precisar pensar em salvamento; o botão "Salvar agora" existe só como garantia manual.

## Modelo de dados

```rust
Store {
  schema_version: u32,
  profile: Profile { nickname, role, premier_rating, faceit_level,
                     weekly_goal_minutes, goal, started_at },
  sessions: Vec<Session>,
  checklist: BTreeMap<String, bool>,
  next_id: u64,
}

Session {
  id, date, kind: SessionKind, minutes, map,
  stats: Stats { rounds, won, kills, deaths, assists,
                 adr, hs_pct, accuracy, utility_dmg, aim_score },
  energy, focus, notes
}
```

Decisões relevantes:

- **Zeros significam "não informado"** nos campos de `Stats`. Não existe `Option` em cada métrica
  porque o formulário fica impraticável; os agregadores simplesmente ignoram zeros.
- **`next_id` nunca volta atrás**, mesmo após excluir sessão: id reaproveitado quebraria referências
  futuras (notas, importações).
- **`checklist` usa chaves de texto estáveis** (`vod_demo`, `vod_errors`, …) em vez de índice:
  reordenar a lista no código não apaga o progresso do usuário.
- **`schema_version` + `migrate()`**: o formato pode evoluir sem perder histórico.

## Regras de métrica

Todas em `metrics.rs`, todas testadas:

| Função | Regra |
|---|---|
| `kd()` | `kills / max(deaths, 1)`; `None` se não há kill nem morte |
| `winrate()` | `won / rounds * 100`; `None` se `rounds == 0` |
| `averages()` | média só sobre sessões que informaram o campo |
| `slope()` | mínimos quadrados com x em dias |
| `weekly_minutes()` | semanas de segunda a domingo |
| `streak()` | dias consecutivos; hoje sem sessão conta a partir de ontem |
| `consistency()` | 40% adesão + 30% sequência + 30% estabilidade do ADR |
| `level_for()` | compara com os cortes de `Metric::thresholds()` |

## Diagnóstico

`diagnose()` transforma números em ação. Cada regra devolve `Insight { tone, title, detail }` com
uma recomendação concreta — nunca um alerta vazio. Regras atuais: volume semanal, dias de pausa,
HS%, ADR, K/D, aproveitamento, tamanho da amostra, energia/foco, sequência e consistência.

Adicionar uma regra = adicionar um `if` com `Insight`. Não há dependência de UI, então a mesma
lógica serve para notificação, CLI ou relatório exportado.

## Interface

- Tema escuro definido em `ui::apply_theme` (paleta única, sem cor solta nas telas).
- Gráficos desenhados com `Painter` (`line_chart`, `bar_chart`, `meter`): zero dependência extra e
  controle total de eixo, meta e rótulo.
- `card()` padroniza fundo, borda, margem e largura — nenhuma aba monta seu próprio frame.
- Layout com `ui.columns` e `with_layout(right_to_left)` para alinhar valor à direita sem cálculo
  manual de largura.

## Persistência e segurança dos dados

- Não há rede. Nenhuma requisição, nenhum telemetria.
- Não há login. O arquivo é do usuário.
- O save corrompido nunca é sobrescrito silenciosamente: vira backup datado.
- `CS2_COACH_DIR` permite isolar dados (usado nos testes).

## Limites conhecidos

- Registro manual: CS2 não expõe API pública de partidas.
- Sem importação de demo (`.dem`) nem de CSV ainda.
- Sem i18n: textos em português embutidos no código.
