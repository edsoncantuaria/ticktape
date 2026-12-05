# Revisão honesta

## Medições reais (ambiente Linux, 2026-12-04, esta rodada)

Executado com limite de memória (um comando por vez):
`systemd-run --user --scope -p MemoryMax=2G -p MemorySwapMax=0 env CARGO_BUILD_JOBS=2 <comando>`

- `cargo fmt --all -- --check`: ok.
- `cargo clippy --workspace --all-targets -- -D warnings`: ok.
- `cargo test --workspace`: ok (30 testes, 0 falhas, 0 ignorados).

Contagem por suíte (saída real de `cargo test --workspace`):
- `ticktape` (bin, testes de GUI + tema + geração/validação de screenshots): 8 passed.
- `ticktape-cli` (integração): 3 passed.
- `ticktape-core` (domínio): 19 passed.
- doc-tests: 0.
- Total: 30 passed, 0 failed, 0 ignored.

## O que esta rodada corrigiu

- Capturas fiéis ao tema/fontes: o teste de screenshots usa `iced_test::Simulator::with_size` com as mesmas fontes embutidas (`config::embedded_fonts()`), `default_font` Inter e tamanho lógico 460x720. As fontes/tamanhos ficam centralizados em `crates/ticktape/src/config.rs` e compartilhados pelo app (`main.rs`) e pelos testes. Capturas regeneradas em `docs/screenshots/` (today/week/idle, 3 idiomas x 2 temas = 18) em 920x1440 px (460x720 lógico, escala 2x do renderer). Capturas mínimas 380x560 lógico (760x1120 px) geradas para today em 3 idiomas x 2 temas (6 arquivos). Inspeção por pixels (PIL/numpy) na captura `today-en-dark`: pixels claros presentes na área do relógio, pixels vermilion presentes (botão), fundo escuro dominante; sem pixels com azul dominante simples (b>r+40,b>g+40,b>100 = 0).
- Vermilion restrito: botão PUNCH IN/STOP usa estilo primário vermilion; botões Edit/Editar/Editar, salvar/cancelar/ações secundárias, abas e demais controles usam estilos secundários/hairline ou tab do `theme.rs`. Inputs usam `text_input_style` (foco com borda do texto, seleção vermilion). Scrollables usam `scrollable_style` (trilho/painel do tema). Rules usam `rule_style`. Container raiz usa fundo do tema.
- Fita do dia: linhas em colunas alinhadas (ponto de estado 8px vermilion=rodando, âmbar=ocioso, secundário=fechado; início/fim/duração/projeto em maiúsculas mono/nota/ação editar discreta), cabeçalho mono, linhas com hairline, estado vazio com painel e texto secundário.
- Teste "sem azul" reativado: `no_blue_in_screenshots` roda sem `#[ignore]` e passou sobre as 18 capturas today/week/idle (hue 200-270, sat>0.35, contagem 0). Causa provável dos azuis anteriores: tema/estilos padrão do iced e render sem as fontes/tema aplicados no simulador; corrigido pelo tema custom aplicado no root/controles e pelo simulador com settings do app.
- Teste de contraste trocado: `crates/ticktape/src/theme.rs` contém testes que leem os pares da `palette()` real (sem hex duplicado no teste). O teste duplicado `crates/ticktape-core/tests/contrast.rs` foi removido.
- `main.rs` dividido: `main.rs` (bootstrap/tipos/estado), `view.rs` (view), `update.rs` (update/ações), `tests_ui.rs` (testes GUI/snapshots/no-blue), `config.rs` (fontes/tamanhos/simulador), `theme.rs` (paleta/estilos).

## Limites / não validado

- Não validei visualmente em desktop real com compositor/HiDPI; validação visual feita por inspeção de pixels das capturas geradas e pelos testes headless.
- Ociosidade no Windows: implementação existente, não testada neste ambiente Linux.
- Atalho global: não registrado pelo app; documentado por `ttape serve-shortcut-help`.
- Bandeja do sistema: não implementada (documentada).
- Empacotamento AppImage/.deb/MSI: não construído aqui.
- Não rodei build de release/instaladores nesta rodada.
