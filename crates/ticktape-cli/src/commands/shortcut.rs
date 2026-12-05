pub(crate) fn print_shortcut_help() {
    println!(
        r#"Ticktape global shortcut setup

Ticktape does not register a portable global hotkey inside the desktop app.
On Wayland, global shortcuts must be configured by the desktop environment or
compositor. This is intentional and honest: the app does not fake a shortcut
that only works on some systems.

Use the CLI binary `ttape` with the same database as the GUI.

Default database path:
  Linux:   $XDG_DATA_HOME/ticktape/ticktape.db (or ~/.local/share/ticktape/ticktape.db)
  Windows: %APPDATA%\ticktape\ticktape.db

Commands for shortcuts:
  ttape start "Project name" "optional note"
  ttape stop
  ttape status

GNOME (Wayland/X11):
  Settings -> Keyboard -> Keyboard Shortcuts -> Custom Shortcuts
  Name: Ticktape start/stop
  Command: sh -c 'ttape status >/dev/null 2>&1 && ttape stop || ttape start "My Project"'
  Shortcut: choose your key combination

KDE Plasma:
  System Settings -> Shortcuts -> Custom Shortcuts -> Edit -> New -> Global Shortcut -> Command/URL
  Command: sh -c 'ttape status >/dev/null 2>&1 && ttape stop || ttape start "My Project"'

Windows:
  Create a shortcut (.lnk) or PowerShell script:
    powershell -WindowStyle Hidden -Command "ttape status; if ($LASTEXITCODE -eq 0) {{ ttape stop }} else {{ ttape start 'My Project' }}"
  Then assign a Shortcut key in the .lnk properties, or use AutoHotkey/PowerToys Run.

Notes:
  - Use the same --db path in the shortcut if you use a custom database location.
  - `ttape status` exits 0 when a timer is running and 1 when stopped.
  - This command only prints help. It does not change system settings.
"#
    );
}
