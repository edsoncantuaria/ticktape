# Revisão honesta

## Medições reais (ambiente Linux, 2026-12-04)

- Build release (`systemd-run --user --scope -p MemoryMax=2G -p MemorySwapMax=0 env CARGO_BUILD_JOBS=2 cargo build --release -p ticktape -p ticktape-cli`): **3m 22s** (wall clock).
- Tamanho dos binários release:
  - `target/release/ticktape`: **20 MB**
  - `target/release/ttape`: **6.1 MB**
- Memória (Max RSS, `/usr/bin/time -v`):
  - `cargo test --workspace` (cached): **120824 kB** (~118 MB) máximo residente.
  - `./target/release/ttape --db /tmp/ticktape-measure.db status`: **7108 kB** (~6.9 MB) máximo residente.
  - GUI (`ticktape`) não foi medida em sessão desktop interativa neste ambiente; o binário release tem 20 MB.
- Testes: **29 passando** (`cargo test --workspace`).
  - 5 GUI (iced_test headless)
  - 3 CLI (assert_cmd, inclui concorrência GUI+CLI no mesmo DB)
  - 19 domínio
  - 2 contraste AA

## O que foi validado

- `cargo fmt --all -- --check`: ok.
- `cargo clippy --workspace --all-targets -- -D warnings`: ok.
- `cargo test --workspace`: ok.
- Capturas PNG geradas por teste headless em `docs/screenshots/` (3 idiomas x 2 temas).
- Concorrência GUI+CLI: testada com dois acessos ao mesmo arquivo SQLite (WAL + busy_timeout).

## Ociosidade (honesto)

- Linux/X11: implementação via extensão XScreenSaver (`x11rb`), selecionada em tempo de execução quando disponível.
- Linux Wayland/GNOME: implementação via D-Bus `org.gnome.Mutter.IdleMonitor.GetIdletime` (`zbus`), selecionada em tempo de execução quando disponível.
- Windows: implementação via `GetLastInputInfo` (`windows-sys`), atrás de `cfg(windows)`. **Não testada** neste ambiente Linux.
- Quando nenhum backend funciona, a GUI mostra mensagem honesta: "Idle detection unavailable in this environment: use manual pause." (traduzida por idioma). Não há precisão inventada.
- O app nunca captura tela, teclas, título de janela ou conteúdo; apenas segundos sem entrada.

## Limites / não testado

- GUI não executada manualmente em sessão desktop real aqui; testes GUI foram headless (`iced_test`).
- Ociosidade Windows não testada (sem ambiente Windows).
- Ociosidade Linux real (X11/Mutter) não validada por teste automatizado de integração de desktop; a seleção/erro é tratada em tempo de execução.
- Atalho global não é registrado pelo app (limitação Wayland/portabilidade); `ttape serve-shortcut-help` documenta configuração.
- Bandeja do sistema não implementada.
- Empacotamento AppImage/.deb/MSI/CI de release não executado localmente; workflow CI e comandos estão documentados.
