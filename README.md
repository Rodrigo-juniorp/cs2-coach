# CS2 Coach

[![CI](https://github.com/Rodrigo-juniorp/cs2-coach/actions/workflows/ci.yml/badge.svg)](https://github.com/Rodrigo-juniorp/cs2-coach/actions/workflows/ci.yml)

Aplicativo desktop em **Rust** para monitorar o treino e o desempenho no **Counter-Strike 2**,
pensado para quem quer treinar com método em vez de jogar partida atrás de partida sem medir nada.

Não é overlay, não lê arquivos do jogo e não injeta nada: você registra o que mediu (aim trainer,
partida, drill, demo) e o app calcula evolução, compara com faixas de referência e monta a rotina
da semana.

```
Painel      → onde você está agora e o que treinar hoje
Sessões     → registro de treino/partida com validação
Treino      → aquecimento, rotina diária, bloco de 4 semanas, catálogo de drills, checklists
Progresso   → comparação de blocos, tendência por métrica, distribuição de tempo
Perfil      → função, rank, meta semanal, backup e gerenciamento do save
```

## Por que Rust

- Um único `.exe`, sem runtime, sem Electron, sem Node.
- Interface nativa com `egui`/`eframe` (OpenGL), roda em máquina fraca.
- `serde` + JSON versionado: o save é legível, portátil e migrável.
- Núcleo de cálculo separado da UI (`src/metrics.rs`, `src/training.rs`), testável com `cargo test`.

## Rodar

Precisa do toolchain Rust (1.76+).

```powershell
cargo run --release
```

Compilar e testar:

```powershell
cargo test
cargo build --release   # gera target/release/cs2-coach.exe
```

No Windows, se preferir um atalho que já ajusta PATH e pasta de build (útil quando o caminho do
projeto tem espaço/acento, como `Documentos\Projeto Padrão\`):

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1            # build debug
powershell -ExecutionPolicy Bypass -File build.ps1 -Release   # build release
powershell -ExecutionPolicy Bypass -File build.ps1 -Test      # cargo test
```

### Instalar no menu Iniciar (Windows)

Depois de gerar o exe (ou de baixar o zip da release):

```powershell
powershell -ExecutionPolicy Bypass -File install.ps1                     # usa o build local
powershell -ExecutionPolicy Bypass -File install.ps1 -Zip cs2-coach-windows-x64.zip
powershell -ExecutionPolicy Bypass -File install.ps1 -Launch             # instala e abre
```

O script copia o executável para `%LOCALAPPDATA%\Programs\CS2 Coach`, gera o `icon.ico`
(`tools/make-icon.ps1`, o mesmo desenho que o app pinta em `src/icon.rs`) e cria o atalho
**CS2 Coach** no menu Iniciar — ele também aparece digitando "cs2" na busca do Windows.

O ícone fica gravado **dentro do executável** (`build.rs`), porque é o que o menu Iniciar e o
Explorer mostram; o `.ico` solto é só o que o atalho usa. Se você reinstalar e o Windows insistir
em mostrar o ícone antigo, é cache do Explorer: saia e entre na conta ou reinicie o Explorer.

O histórico **não** fica nessa pasta: continua em `%APPDATA%\cs2-coach`, então atualizar o app
não mexe nos seus dados. Para desinstalar mantendo o histórico:

```powershell
powershell -ExecutionPolicy Bypass -File install.ps1 -Uninstall
```

### Windows: se o link falhar

- **Toolchain MSVC** (recomendado, é o que a CI usa): instale o
  [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) com a
  carga "Desenvolvimento para desktop com C++" e use `rustup default stable-x86_64-pc-windows-msvc`.
- **Toolchain GNU**: precisa de `dlltool` no PATH. Se o build reclamar de `dlltool` ou de caminho
  com acento, instale o [WinLibs](https://winlibs.com/) e rode com o `target` em caminho ASCII:

```powershell
$env:PATH = "C:\caminho\winlibs\bin;$env:PATH"
$env:CARGO_TARGET_DIR = "C:\Temp\cs2coach-target"
cargo build --release
```

## Onde ficam seus dados

| Item | Caminho |
|---|---|
| Save | `%APPDATA%\cs2-coach\data.json` |
| Backups manuais | `%APPDATA%\cs2-coach\backup-AAAAMMDD-HHMMSS.json` |
| Save corrompido (preservado) | `%APPDATA%\cs2-coach\data.corrupt-AAAAMMDD-HHMMSS.json` |

- Escrita atômica (arquivo temporário + rename): queda de energia no meio do salvamento não
  corrompe o histórico.
- `CS2_COACH_DIR` sobrescreve o diretório (útil para testar com dados separados).
- Nada sai da máquina. Não existe servidor, conta ou login.

## Como o app avalia

As faixas de referência são **do app** — servem para medir progresso, não são estatística oficial
de time nenhum. Detalhes e justificativa em [`docs/TRAINING_METHOD.md`](docs/TRAINING_METHOD.md).

| Métrica | Iniciante | Intermediário | Avançado | Nível pro |
|---|---|---|---|---|
| Headshot % | < 35 | 35–45 | 45–55 | ≥ 55 |
| ADR | < 60 | 60–75 | 75–90 | ≥ 90 |
| K/D | < 0,90 | 0,90–1,10 | 1,10–1,25 | ≥ 1,25 |
| Aproveitamento | < 45% | 45–52% | 52–58% | ≥ 58% |
| Minutos/semana | < 180 | 180–360 | 360–600 | ≥ 600 |

**Score de consistência (0–100):** 40% adesão à meta das últimas 4 semanas + 30% sequência de dias
treinados + 30% estabilidade do ADR. Mede constância, não talento.

## Estrutura

```
cs2-coach/
  Cargo.toml
  build.rs           grava o icon.ico dentro do .exe (Windows)
  build.ps1          atalho de build no Windows (PATH + pasta de build ASCII)
  install.ps1        instala em %LOCALAPPDATA% e cria o atalho do menu Iniciar
  assets/
    icon.ico         ícone do app (gerado por tools/make-icon.ps1, versionado)
  src/
    main.rs          entrada do app desktop
    lib.rs           raiz do crate (permite testes de integração)
    app.rs           estado, navegação, salvamento com debounce, validação do formulário
    model.rs         Session, Stats, Profile, Store + regras de domínio
    storage.rs       load/save atômico, backup de save corrompido, migração de schema
    metrics.rs       médias, tendência, benchmarks, score de consistência, diagnóstico
    training.rs      catálogo de drills, aquecimento, rotina, bloco de 4 semanas, checklists
    icon.rs          ícone da janela desenhado em código (mira dourada)
    ui/
      mod.rs         tema, cards, meters e gráficos desenhados com Painter
      dashboard.rs   aba Painel
      sessions.rs    aba Sessões
      plan.rs        aba Treino
      progress.rs    aba Progresso
      profile.rs     aba Perfil
  tools/
    make-icon.ps1    gera icon.ico com o mesmo desenho de src/icon.rs
  docs/
    ARCHITECTURE.md
    TRAINING_METHOD.md
    ROADMAP.md
```

## Testes

```powershell
cargo test
```

Cobrem: K/D e winrate com divisão por zero, ids que não são reaproveitados, roundtrip de save,
save corrompido gerando backup, média que ignora campo não informado, tendência por regressão,
faixas de benchmark, diagnóstico (amostra vazia, HS% baixo) e validação do formulário.

## Limitações (honestas)

- **CS2 não tem API pública de estatísticas.** Por isso o registro é manual: o app não puxa
  partidas sozinho como um coach de Deadlock puxaria da `deadlock-api.com`.
- Sem importação de demo/`.dem` ainda. É o próximo passo grande — ver `docs/ROADMAP.md`.
- Benchmarks são referência de treino, não comparação com o Top 20.

## Licença

MIT. Nomes de mapas do Steam Workshop pertencem aos autores; Counter-Strike é marca da Valve e
este projeto não é afiliado a ela.
