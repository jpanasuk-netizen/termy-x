# Launch and build

Termy, Termy X, and Ignition are one program: `termy` / `termy.exe`. It launches as the terminal. The **X** button on the right rail opens the Termy X panel. The **Ign** button docks Ignition in the same window. `scripts/windows/install-unified.ps1` is the Windows install. `install-termy-xl.ps1` forwards to it. This does not restart anything listening on port 3489.

## Prerequisites

- Rust 1.98.1 or newer (`rustup default 1.98.1`). The desktop crate uses Cargo edition 2024.
- A C toolchain linker. Linux GPU/UI builds also need `libxkbcommon`, `libxkbcommon-x11`, and `libstdc++`.
- For a live column: OpenCLI 2.x on `PATH` (`opencli`, or `opencli.cmd` on Windows). Auth is the logged-in browser session OpenCLI already uses. This repo does not read cookies or sign you in.
- Optional: `OPENCLI_HERMES_NODE_DIR` set to the directory that contains `node.exe` and `node_modules/@jackwener/opencli/dist/src/main.js`. The desk starts `node` with a relative script path and that directory as the working directory, which is the layout that avoids WSL path rewriting. It still does not use a shell.
- Windows video in the main X panel still needs the VLC runtime described in the repository README. Trends Desk does not play video.
- Do not run `x.exe`. The packaged Termy X CLI is `termy-xcli.exe`.

The official X API stays off. No new paid provider is added, and a failed OpenCLI search does not switch to one.

## Build

From the repository root:

```sh
cargo test -p termy_x --lib trends_desk
cargo build -p termy --bin trends_desk
cargo build -p termy_x_cli --bin termy-xcli
```

Release:

```sh
cargo build --release -p termy --bin trends_desk
cargo build --release -p termy_x_cli --bin termy-xcli
```

On Windows, build in a Visual Studio x64 prompt. The desktop binary is `termy.exe`. The headless helper is `termy-xcli.exe`. Do not build or run `x.exe`.

```powershell
cargo build --release -p termy -p termy_cli -p termy_x_cli --target x86_64-pc-windows-msvc
powershell -File scripts\windows\install-unified.ps1 -SourceDir target\x86_64-pc-windows-msvc\release
```

The script copies `termy.exe`, `termy-cli.exe`, and `termy-xcli.exe` into `%LOCALAPPDATA%\Programs\Termy\` and points the Termy shortcut at `termy.exe`. It removes the old Termy XL, TermyXUnified, and ignition program files and shortcuts. It does not delete settings.

AppUserModelID stays `lassejlv.Termy`.

Settings live under `%APPDATA%\termy`. Ignition's files are in `%APPDATA%\termy\ignition`. The first launch copies an existing `%APPDATA%\Ignition` or `%APPDATA%\Termy XL` folder into that directory and does not overwrite files already there. `IGNITION_DATA_DIR` or `TERMY_XL_DATA_DIR` still overrides the folder. Sign in to X in the app. The build does not contain an account.

## Windows build from a source archive

Use the immutable GitHub archive for the commit SHA. Do not clone or reuse an existing Termy checkout. Rust 1.98.1 and the Visual Studio 2022 x64 environment (`vcvars64.bat`) are required. An RTX 4070 is a normal GPU for this build; Cargo still needs the MSVC environment.

```bat
rustup default 1.98.1
mkdir D:\termyxl
curl -L -o D:\termyxl\termy-xl-src.zip https://github.com/jpanasuk-netizen/termy-x/archive/<FULL_SHA>.zip
tar -xf D:\termyxl\termy-xl-src.zip -C D:\termyxl
cd /d D:\termyxl\termy-x-<FULL_SHA>
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat"
cargo build --release -p termy --bin trends_desk -p termy_x_cli --bin termy-xcli
powershell -NoProfile -File scripts\windows\install-termy-xl.ps1 -SourceDir target\release
```

If Visual Studio is installed as Build Tools, call `vcvars64.bat` from `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\` instead. The archive includes `Cargo.lock` and the crate sources. It does not include browser sessions, cookies, or API keys. `Termy-*-Setup.exe` from a Termy release is the Termy app, not this window. This branch does not publish a separate installer binary.

## Open

```sh
cargo run -p termy
cargo run -p termy -- --trends-desk
termy-xcli trends-desk status
termy-xcli trends-desk run --topic all --focus AI
```

The window opens at the saved size, or, on a first launch with the stock 1280×820 setting, nearly the width of the monitor up to 3440px. It does not maximize itself and it does not resize itself to chase another window. The right-hand rail is always there: **X** toggles the Termy X panel, **Ign** docks Ignition beside it. On a narrower window the Ignition pane shrinks (down to 420px) and the terminal keeps the rest. Clicking a post still opens a fixed-height reply box. `termy --trends-desk` opens Ignition in its own window for an old shortcut. `--fixture` is labeled sample data.

Inside Termy, use the **Ign** rail button, **Ignition** in the command palette or View menu, or **Open Ignition** on the X panel's Trends tab.

A run is successful only when the column says **Fresh**, the report file exists, and the cards contain `https://x.com/.../status/...` links from that call. HTTP 200 from the old browser desk is not this check. Fixture cards are not a successful live run.

## What this environment verified

Commands actually run for this change are recorded in the pull request. A Windows desktop, Chrome, and a logged-in OpenCLI session were not available here, so the shortcut script and a live column were not executed in this session.

GitHub release assets are the Termy setup packages. They install `termy.exe`. There is no separate Termy XL or Ignition installer.
