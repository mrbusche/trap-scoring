# Trap Scoring (Rust)

This directory contains a Rust port of the Java application.

Build and run:

```powershell
cd rust
cargo run
```

On Windows, the GNU Rust toolchain requires a GCC-based MinGW toolchain. If
`cargo run` reports `unable to find library -lgcc`, ensure GCC's `bin` directory
precedes LLVM MinGW on `PATH`. For a WinGet installation of WinLibs POSIX
MSVCRT, run the following in the same terminal before `cargo run`.

PowerShell:

```powershell
$mingw = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.MSVCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin"
$env:PATH = "$mingw;$env:PATH"
```

Command Prompt:

```cmd
set "PATH=%LOCALAPPDATA%\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.MSVCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin;%PATH%"
```

These commands affect only the current terminal session.

The executable downloads the configured Metabase CSV reports and writes a dated
`.xlsx` report in the current working directory.
