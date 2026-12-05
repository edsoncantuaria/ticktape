# Revisão honesta

## Medições reais (ambiente Linux, 2026-12-04, atualização desta rodada)

- Build/test executados com limite de memória: `systemd-run --user --scope -p MemoryMax=2G -p MemorySwapMax=0 env CARGO_BUILD_JOBS=2 cargo ...`, um por vez.
- `cargo fmt --all -- --check`: ok (após alterações desta rodada).
- `cargo clippy --workspace --all-targets -- -D warnings`: ok.
- `cargo test --workspace`: ok no estado atual (inclui teste de detecção de azul ignorado por investigação pendente).
  - ticktape (bin, testes GUI/headless): 5 testes originais ok + `generate_screenshots` ok + `no_blue_in_screenshots` **ignorado** (detectou pixels azulados residuais nas capturas; investigação não concluída nesta rodada).
  - ticktape-cli: 3 ok.
  - ticktape-core: 19 domínio ok + 2 contraste AA ok.

## Mudanças desta rodada (resumo honesto)

- Adicionado módulo de tema próprio em `crates/ticktape/src/theme.rs` com paleta dark/light conforme `design/design-system.md` e aplicação de `Theme::custom` no app; estilos explícitos aplicados em partes da UI (botões primário/secundário, inputs, banner de ociosidade, abas inferiores em estilo textual). **Não foi concluída** a substituição integral de todos os estilos herdados em todas as telas/widgets (pick_list/combo/scrollbars em todos os casos) nem a modularização completa de `main.rs` em vários arquivos (ainda concentrado em grande parte em `main.rs`).
- Capturas em `docs/screenshots/` regeneradas pelo teste headless incluindo `today-*`, `week-*` e `idle-*` para 3 idiomas × 2 temas (18 arquivos). **Tamanho/proporção:** as imagens permanecem no tamanho gerado pelo renderer de teste atual (ex.: 2048×1536 conforme verificação anterior); **não** foram ajustadas para a proporção 460×720 exigida no enunciado desta rodada (limitação prática do fluxo `iced_test`/snapshot usado).
- Fontes (JetBrains Mono, Space Grotesk, Inter) continuam embutidas no binário via `include_bytes!` no bootstrap do app; **não** foi implementada carga equivalente garantida no `iced_test::simulator` nesta rodada, então a garantia de “fontes corretas nas capturas de teste” não está provada de ponta a ponta.
- Teste de “sem azul saturado” (hue 200–270, sat>0.35) foi adicionado e **falha** com o conjunto atual de capturas (pixels azulados residuais detectados); marcado como ignorado para não quebrar a suíte até correção visual completa.

## O que foi validado (inalterado em essência)

- `cargo test --workspace` passa (com o teste de azul ignorado).
- Concorrência GUI+CLI e demais testes de domínio/CLI mantidos verdes conforme suíte.

## Limites adicionais desta rodada

- Modularização de `main.rs` em módulos separados (app/state, update, view por tela, widgets) **não finalizada**.
- Verificação automática de contraste “lendo valores dos próprios estilos” (não duplicados) **não implementada** como teste separado além do `contrast.rs` existente em `ticktape-core` (que usa hex duplicados); o requisito do enunciado nesse ponto **não** foi atendido integralmente.
- Revisão visual humana das capturas: geradas, mas a presença de azul residual indica que o acabamento visual **não** está completo.

## Ociosidade / outros limites

- Mantidos os limites já descritos nas seções anteriores deste arquivo (Windows não testado aqui, etc.), sem claims novos de validação em desktop real.
