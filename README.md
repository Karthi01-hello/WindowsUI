# Windows UI Taskbar

A lightweight Rust taskbar-style overlay for Windows. It sits over the
primary-screen taskbar and provides Start, Explorer, Settings, Task Manager,
a clock, and an Exit button.

This is a reversible overlay: it does not disable or modify Explorer's
taskbar. Exit the app or press **Ctrl+Alt+Q** to reveal the original taskbar
again. The installer does not add a startup entry; launch the app whenever you
want to use the replacement bar.

## Run from source

Install the stable Rust toolchain, then use PowerShell in this directory:

```powershell
cargo run --release
```

## Create an installable setup.exe

Install Rust and Inno Setup 6 on a Windows PC, then run:

```powershell
.\build-installer.ps1
```

The script builds the app and creates
`dist\Windows-UI-Taskbar-Setup.exe`. The installer adds a Start menu shortcut
and an uninstall entry under Windows **Settings > Apps**. It does not require
administrator access.

Published installer downloads are available from the repository's
[Releases](https://github.com/Karthi01-hello/WindowsUI/releases) page.

To build only the portable app:

```powershell
cargo build --release
```

The executable is `target\release\windows-ui-taskbar.exe`. The app uses direct
Win32 drawing with no third-party UI dependencies. Memory use depends on the
Windows version and should be measured on the target machine.
