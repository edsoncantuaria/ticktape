# Revisão honesta

## Medições reais (ambiente Linux, 2026-12-04, esta rodada)

Executado com limite de memória (um comando por vez):
`systemd-run --user --scope -p MemoryMax=2G -p MemorySwapMax=0 env CARGO_BUILD_JOBS=2 <comando>`

- `cargo fmt --all -- --check`: ok (depois de `cargo fmt --all`).
- `cargo clippy --workspace --all-targets -- -D warnings`: ok.
- `cargo test --workspace`: ok (34 testes, 0 falhas, 0 ignorados).

Contagem por suíte (saída real de `cargo test --workspace`):
- `ticktape` (bin, testes de GUI + tema + geração/validação de screenshots): 9 passed (inclui `demo_tag_colors_are_not_blue_indigo`).
- `ticktape-cli` (integração): 3 passed.
- `ticktape-core` (lib, i18n): 3 passed (paridade/formatos de dia/mês/faixa de semana).
- `ticktape-core` (domain): 19 passed.
- doc-tests: 0.
- Total: 34 passed, 0 failed, 0 ignored.

## O que esta rodada corrigiu

- Semana (gráfico/tabela): removido o canvas de barras vermelion desalinhado e a tabela duplicada; substituído por uma tabela-gráfico alinhada (uma linha por dia: abreviação do dia, data curta localizada, duração mono, barra proporcional ao maior dia). Barra 0 = sem barra (não filete). Cor da barra do dia é neutra/tinta (`text`/`secondary` do tema), com o dia de hoje destacado; vermilion não é usado em barras de gráfico (fica reservado ao STOP/gravando). "Horas por projeto" mostra ponto e barra na cor-tag do projeto, duração e valor faturável quando houver `hourly_rate_cents`; sem valor quando não houver tarifa.
- Localização de datas: novo no core (`i18n`): `weekday_short`, `month_short`, `format_day_month`, `format_weekday_day_month`, `format_week_range` para en/pt-BR/es, com testes de paridade e de formatação. Cabeçalho da semana usa faixa localizada (ex.: `30 nov – 6 dez 2026` em pt-BR; `Nov 30 – Dec 6, 2026` em en). Formato do dia na tabela segue o idioma (en: `Fri, Dec 5`; pt-BR: `sex, 5 dez`; es: `vie, 5 dic`).
- Semana cabe em 460x720: layout compacto (linhas de altura fixa, barra menor, sem canvas extra de 140px). Rolagem permanece via `scrollable` com estilo do tema.
- Capturas regeneradas com fixture sintética fixa (2026-12-04T14:00:00Z, semana 2026-11-30..2026-12-06) e horas distribuídas em dias diferentes (não tudo no mesmo dia), para o gráfico fazer sentido.
- Capturas extras de revisão (460x720, dark EN e pt-BR light): `projects`, `projects-confirm-archive`, `import-export`, `settings`, `about`, `entry-edit`, `entry-confirm-delete` em `docs/screenshots/`.
- Correções de UI nas telas revisadas: cabeçalho da fita do dia localizado (`Start/End/Duration/Project/Task note` via i18n, maiúsculas); placeholders de edição de data neutros; labels `De/Até` (From/To) no export; botão de confirmação mostra `Arquivar/Archive` ou `Apagar/Delete` conforme a ação.
- Teste "sem azul" fortalecido: varre todos os `*-tiny-skia.png` em `docs/screenshots/` (não lista fixa) e falha se houver pixel azul/índigo (hue 200-270, sat>0.35). Também passou nos screenshots novos.
- Teste de matiz para tags de demo: `demo_tag_colors_are_not_blue_indigo` valida que as cores usadas na fixture (#4FB383, #E0961F) não são azul/índigo.

## Limites / não validado

- Não validei visualmente em desktop real com compositor/HiDPI; validação visual feita por inspeção de pixels (PIL/numpy) e pelos testes headless. O modelo usado nesta rodada não consegue abrir imagens PNG; conferi os defeitos descritos no pedido contra o código e confirmei por métricas de pixels (ex.: ausência de pixels azuis nas capturas de semana).
- Ociosidade no Windows: implementação existente, não testada neste ambiente Linux.
- Atalho global: não registrado pelo app; documentado por `ttape serve-shortcut-help`.
- Bandeja do sistema: não implementada (documentada).
- Empacotamento AppImage/.deb/MSI: não construído aqui.
- Não rodei build de release/instaladores nesta rodada.


## Revisão externa (resultado de uma validação independente)
- Rodado por revisor: cargo test --workspace, 34 testes passando (9 GUI headless + 3 CLI + 3 core + 19 domínio).
- Capturas revisadas a olho: Hoje, Semana (tabela-gráfico alinhada, dia/mês localizados), Projetos e a faixa de ociosidade seguem o design (escuro, JetBrains Mono, vermilion só no PUNCH/STOP, âmbar só em ocioso).
- Defeitos que RESTAM em Ajustes: a seleção atual aparece como texto cru entre colchetes ("[pt-BR]", "[light]", "[monday]") em vez de marcar o botão escolhido; "Para cima" quebra em duas linhas; o placeholder do caminho Git está em inglês nos outros idiomas; campos com fonte maior que o resto. Telas Importar/Exportar, Sobre e edição não foram refinadas além do tema.
- Não validado: desktop real e HiDPI, ociosidade no Windows, X11/GNOME sem teste de integração, empacotamento, bandeja, atalho global.
- Nota: 7,8.
