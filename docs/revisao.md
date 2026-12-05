# Revisão honesta

## Medições reais (ambiente Linux, 2026-12-05, esta rodada)

Executado com limite de memória (um comando por vez):
`systemd-run --user --scope -p MemoryMax=2G -p MemorySwapMax=0 env CARGO_BUILD_JOBS=2 <comando>`

- `cargo fmt --all -- --check`: ok (depois de `cargo fmt --all`).
- `cargo clippy --workspace --all-targets -- -D warnings`: ok.
- `cargo test --workspace`: ok (41 testes, 0 falhas, 0 ignorados).

Contagem por suíte (saída real de `cargo test --workspace`):
- `ticktape` (bin, GUI + tema + geração/validação de screenshots): 16 passed.
- `ticktape-cli` (integração): 3 passed.
- `ticktape-core` (lib, i18n): 3 passed.
- `ticktape-core` (domain): 19 passed.
- doc-tests: 0.
- Total: 41 passed, 0 failed, 0 ignored.

## O que esta rodada corrigiu

- Seletores de estado: novo widget `segmented_choice` no tema (item ativo com fundo de tinta/papel invertido e borda; inativo com hairline; foco/hover por contorno). Aplicado em projeto (topo e edição), formato de exportação, idioma, tema, início da semana, minutos de arredondamento, modo de arredondamento e escala de fonte. Remove os marcadores de texto cru `[valor]`.
- Ações comuns neutras: `button_primary` passou a ser neutro (tinta/papel). `button_punch` (vermilion) só para PUNCH IN/STOP. `button_danger` (vermilion de perigo, com confirmação) só para apagar; confirmação de arquivar usa primário neutro. Varredura de testes garante vermilion apenas em `button_punch`/`button_danger`.
- Fontes: helpers `mono_input`/`sans_input` (definem fonte explicitamente) e `txt()` (sans por padrão) usados nas views; valores/datas/campos técnicos em JetBrains Mono, texto livre em Inter. Sem `text_input()` bruto fora dos helpers.
- i18n: placeholders/rótulos/resumos de importação movidos para o catálogo (data/hora, fuso, caminho do Git, arquivo CSV, origem/candidatos/novos projetos, taxa inválida, data/hora inválida, ajustes salvos, ajuda de teclado, licença). Resumo de importação montado com chaves localizadas. Rótulos curtos de arredondamento (pt-BR: Acima/Próximo; es: Arriba/Cercano) para não quebrar linha.
- Edição de apontamento: rótulos mono em maiúsculas (projeto/nota/início/fim), placeholder de data/hora localizado, erro de validação em linha (formato inválido e fim antes do início) com cor de aviso, botões Salvar (primário neutro), Cancelar (secundário), Apagar (perigo com confirmação).
- Ajustes: agrupado em seções com títulos mono; seletores segmentados (sem `[valor]`); placeholders localizados (fuso/caminho Git).
- Capturas regeneradas (fixture fixa 2026-12-04T14:00:00Z): Hoje, ociosidade, Semana, Projetos, confirmação de arquivar, Importar/Exportar, Ajustes, Sobre, edição e confirmação de apagar — em 460x720, 3 idiomas (en/pt-BR/es) e 2 temas (dark/light). `today-min` também regenerado.

## Limites / não validado

- Não validei visualmente em desktop real com compositor/HiDPI; validação por testes headless (iced_test) e varreduras de código/fonte. Capturas PNG foram regeneradas pelo teste headless.
- Ociosidade no Windows: não testada neste ambiente Linux.
- Atalho global: não registrado pelo app; documentado por `ttape serve-shortcut-help`.
- Bandeja do sistema: não implementada (documentada).
- Empacotamento AppImage/.deb/MSI: não construído.
- Não rodei build de release/instaladores.

## Testes adicionados nesta rodada (prova sem inspeção visual)

- Varredura de `view.rs`: falha se houver string de estado entre colchetes (`[valor]`).
- `button_segmented` dark: item ativo tem fundo/texto diferentes do inativo.
- Varredura de estilos de botão em `theme.rs`: `vermilion` só em `button_punch`/`button_danger`.
- Varredura de `view.rs`: sem `text_input()` bruto fora dos helpers `mono_input`/`sans_input`; sem literal alfabético passado direto a `txt()`/placeholder (fora allowlist de símbolos/unidades).
- Render headless de todas as telas em pt-BR e es: falha se aparecer palavra de UI em inglês (Import/Export/Preview/Apply/From/To/Format/Client/New/Save/Cancel/Delete/Project/Settings/About/Week/Today), com exceção de token dentro de palavra localizada (ex.: Importar contém Import).
- Edição de apontamento: erro de validação em linha para fim antes do início; labels localizados renderizados (pt-BR).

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


## Segunda revisão externa
- Rodado por revisor: cargo test --workspace, 41 testes (16 GUI + 3 CLI + 3 i18n + 19 domínio), todos passando.
- Capturas revisadas a olho (Ajustes pt-BR claro, edição de apontamento pt-BR claro): a seleção agora é um controle segmentado marcado (sem colchetes), o vermilion ficou só no PARAR, Salvar é primário neutro e Apagar tem estilo de perigo, campos e datas usam JetBrains Mono, edição tem rótulos, Ajustes agrupado com rolagem estilizada pelo tema.
- Restam: cabeçalho "PROJETO / TAREFA / NOTA" da fita ainda quebra em duas linhas em 460px; desktop real/HiDPI, ociosidade no Windows, integração X11/GNOME e empacotamento seguem sem teste.
- Nota: 8,4 (antes 7,8).
