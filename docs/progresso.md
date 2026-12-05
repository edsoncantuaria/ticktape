# Progresso

## Estado atual

- Etapa A (core + CLI): concluída.
- Etapa B (GUI + testes): concluída.
- Etapa C (docs/CI/empacotamento): em andamento.

## Contagens reais (verificadas nesta rodada)

- `cargo test --workspace`: 30 passed, 0 failed, 0 ignored.
  - `ticktape` (bin): 8
  - `ticktape-cli`: 3
  - `ticktape-core`: 19
  - doc-tests: 0
- Idiomas de UI: 3 (en, pt-BR, es).
- Capturas: 24 PNGs em `docs/screenshots/` (today/week/idle x 3 idiomas x 2 temas = 18, + today-min 380x560 x 3 idiomas x 2 temas = 6).

## Implementado

- Workspace Rust com `ticktape-core`, `ticktape` (GUI) e `ticktape-cli` (`ttape`).
- Domínio: projetos, apontamentos, uma entrada aberta por vez, proteção contra sobreposição, arredondamento só em relatório/exportação.
- SQLite com migração v1 e modo WAL.
- Relatórios dia/semana, exportação CSV/JSON/ICS/JSON de proposta, importação Toggl/Clockify por arquivo.
- Detecção de ociosidade por trait injetável: Windows (`GetLastInputInfo`), Linux X11 (`XScreenSaver`), Linux GNOME/Mutter (D-Bus). Fallback honesto quando indisponível.
- GUI iced/tiny-skia com tema escuro/carvão (claro opcional), fontes embutidas, fita do dia em colunas tabulares, telas Hoje/Semana/Projetos/Importar-Exportar/Ajustes/Sobre.
- Confirmações na própria interface (sem diálogo nativo).
- Recuperação de timer aberto ao reabrir.

## Pendências / limites conhecidos

- Ociosidade no Windows: implementação presente, não testada neste ambiente Linux.
- Atalho global: não registrado pelo app; `ttape serve-shortcut-help` documenta configuração no GNOME/KDE/Windows.
- Bandeja do sistema: não implementada (documentado).
- Empacotamento AppImage/.deb/MSI: não construído aqui; apenas documentado/CI.
- Validação visual final em desktop real/HiDPI não executada neste ambiente.
