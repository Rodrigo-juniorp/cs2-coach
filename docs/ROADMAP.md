# Roadmap — CS2 Coach

Status: **v0.1** — app funcional com registro manual, diagnóstico, benchmarks e plano de treino.

## Feito (v0.1)

- [x] Modelo de dados versionado (`Store`, `Session`, `Profile`) com `schema_version`
- [x] Save local em JSON com escrita atômica, backup de arquivo corrompido e migração
- [x] Registro de sessões com validação (data, duração, rounds, percentuais, energia/foco)
- [x] Médias que ignoram campo não informado
- [x] Tendência por regressão linear (ADR, HS%, K/D)
- [x] Benchmarks Iniciante → Intermediário → Avançado → Pro
- [x] Score de consistência (adesão + sequência + estabilidade)
- [x] Diagnóstico por regras com recomendação acionável
- [x] Catálogo de 17 drills com alvo mensurável, rotina de 60 min e aquecimento de 20 min
- [x] Bloco de 4 semanas com alvo por semana e foco por função
- [x] Checklist de revisão de demo persistido
- [x] 5 abas: Painel, Sessões, Treino, Progresso, Perfil
- [x] Backup manual, abrir pasta do save, apagar histórico com confirmação
- [x] Testes unitários do núcleo (métricas, storage, modelo, formulário, catálogo)
- [x] CI (test + clippy) e release automática do `.exe`

## v0.2 — Entrada de dados sem digitação

- [ ] Importar CSV (planilha/print de scoreboard convertido)
- [ ] Duplicar última sessão como modelo ("mesmo treino de ontem")
- [ ] Sessão em andamento (cronômetro) que preenche `minutes` sozinho
- [ ] Atalhos de teclado para navegar entre abas

## v0.3 — Relatório e compartilhamento

- [ ] Exportar relatório (Markdown/HTML) com gráficos para colar no Discord
- [ ] Comparar dois períodos arbitrários (A vs B) com testes estatísticos simples
- [ ] Divisão por mapa: HS% e ADR por mapa jogado

## v0.4 — Demo do CS2

- [ ] Ler `.dem` (parser em Rust) e extrair kills/mortes/rounds por jogador
- [ ] Autodetectar partida e pré-preencher o formulário
- [ ] Mapa de mortes (heatmap) por posição

> Requer estudo de formato de demo do CS2 e testes com demos reais. É o item de maior esforço e o
> de maior ganho — por isso vem depois de validar o hábito de registrar.

## Depois

- [ ] Múltiplos jogadores (time) com comparação interna
- [ ] Perfil de treino por função com pesos diferentes nos benchmarks (AWPer não tem o mesmo alvo
      de HS% que entry fragger)
- [ ] Tema claro
- [ ] Build para Linux/macOS na CI

## Não-objetivos

- Overlay dentro do jogo ou leitura de memória: risco de ban e fora da proposta.
- "Coach de IA" que dá resposta pronta sem dado registrado: diagnóstico só existe com histórico.
- Ranking global comparando jogadores: o app é ferramenta pessoal, não rede social.
