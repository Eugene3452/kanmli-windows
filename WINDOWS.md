# Kanmli for Windows (TSF IME)

This workspace adapts [Kanmli](https://github.com/marouane53/Kanmli) to build a native, offline **Windows Text Services Framework (TSF)** input method on top of Kanmli's vendored and Darija-patched Type3arabi 1.1.5 engine (`vendor/type3arabi-1.1.5`).

## What was added / changed

1. **Isolated Windows Identity (coexists safely with Type3arabi)**
   - Brand-new unique COM/TSF/MSI GUIDs in `vendor/type3arabi-1.1.5/crates/t3a-tip/src/ids.rs`, `docs/02-tsf-integration.md`, `t3a-hotkey/src/profile.rs`, and `installer/Type3arabi.wxs`.
   - Separate install/data paths (`%ProgramFiles%\Kanmli`, `%LOCALAPPDATA%\Kanmli`), mutexes (`Local\Kanmli.UserStore`, `Local\Kanmli.Hotkey`), window classes (`Kanmli_CandidateWindow`, `Kanmli_Hotkey`), and registry keys.
2. **French AZERTY support + unshifted Arabizi digit row**
   - New portable module `vendor/type3arabi-1.1.5/crates/t3a-tip/src/azerty.rs` wired into `win/keys.rs`.
   - Top row `2 3 5 6 7 8 9` types digits without Shift on French AZERTY; Shift gives `é " ( - è _ ç`; `1` (`&`) and `0` (`à`) become digits inside numbers; `4` stays `'` (`3'`, `7'`) except inside numbers; AltGr passes through untouched.
   - Configurable layout override (`auto`, `azerty`, `us`) and digit-row toggle in both the tray menu and Settings.
3. **Darija-first defaults + `Ctrl+Shift+D` dialect switcher**
   - Default dialect is `MAG` (Darija / Moroccan), toggling with `MSA` (Standard Arabic) or whichever dialect you used previously via `Ctrl+Shift+D` (`[keys] toggle_dialect`, `[dialect] previous`).
   - Reordered dialect menu puts **Darija (Moroccan)** first.
4. **Kanmli learning model, default words, accuracy score & `.kanmli` writing profiles**
   - `t3a-tip` reuses `kanmli-core` (`profile`, `score`, `words`, `learn`) directly:
     - Loads `default-words.tsv` (`set_defaults`) and `base.kanmli` (`set_base`) automatically (reloads on file change).
     - Plain Space/Enter/punctuation on rank 0 queues a weak vote (`Learner`) instead of outweighing explicit picks; Backspace re-edit cancels pending weak votes.
     - Records daily accuracy counts only (never typed text) in `%LOCALAPPDATA%\Kanmli\user\score.tsv`.
   - `Kanmli Settings.exe` adds:
     - 7-day accuracy score readout.
     - Recently learned list (last 20) with per-item **Forget**.
     - Save my writing (`.kanmli` + readable `.txt` listing to Downloads).
     - Promote writing to `base.kanmli`, load `.kanmli` as base or merge, and remove base (all with automatic backups in `%LOCALAPPDATA%\Kanmli\backups\`, keeping the last 10).
5. **Installer & Automated Windows Build**
   - `installer/Type3arabi.wxs` and `scripts/build-installer.ps1` bundle `default-words.tsv`, `type3arabi.dat`, `t3a_tip.dll` (x64 & x86), `t3a-hotkey.exe`, and `Kanmli Settings.exe` into `Kanmli-<version>-x64.msi`.
   - `.github/workflows/windows-build.yml` runs portable tests on Linux and builds the MSI on `windows-latest`.

## How to build on Windows

1. Install Visual Studio Build Tools (MSVC C++ x64 & x86), Rustup, .NET SDK + WiX 5.0.2 (`dotnet tool install --global wix --version 5.0.2`), and `cargo-about`.
2. Fetch the language model (62 MB, **CC BY-NC-SA 4.0 — non-commercial use only**):
   ```powershell
   cd vendor\type3arabi-1.1.5
   .\scripts\fetch-model.ps1 -Out target\type3arabi-release.dat
   ```
3. Build the DLLs, Settings app, and MSI installer:
   ```powershell
   .\scripts\build-installer.ps1 -Data target\type3arabi-release.dat
   ```
4. Output: `vendor\type3arabi-1.1.5\target\installer\Kanmli-1.1.5-x64.msi`.

Or push this repo to GitHub and trigger the **Windows Build (Kanmli TSF IME)** workflow to download the compiled `.msi` artifact directly.

## Licensing

- Kanmli & Type3arabi code: **Apache-2.0**.
- Language model (`type3arabi.dat`): **CC BY-NC-SA 4.0** (credit Type3arabi; non-commercial use only).
