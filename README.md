# Multiple Spirit Ashes 0.1.56 — Alpha 3

**[Download the original package](https://github.com/ArialSenki/MultipleSpiritAshes/releases/tag/v0.1.5.7)** · [Current guide](https://github.com/ArialSenki/MultipleSpiritAshes) · [Nexus Mods](https://www.nexusmods.com/eldenring/mods/11158?tab=files)

Nexus lists this as **0.1.5.7**. The project version is `0.1.56-alpha.3`. For a Windows build, run `cargo build --release --locked`. The two fromsoftware-rs crates are under `vendor/` with their license files.

### Running the offline checks

Run `cargo test --lib --locked`. The tests look for local fixtures under `test-gfx/`. The eight fallback paths are relative in this source copy. You can still supply the HUD fixtures with `MSA_TEST_GFX_VANILLA`, `MSA_TEST_GFX_OTHER` and `MSA_TEST_GFX_OLD`. Checks that need a missing file print a skip message with `--nocapture`. Game files are excluded from this source archive.

## Original player guide

An early test release for Elden Ring (Windows, World Wide): **1.17.2 (eldenring.exe 2.7.2.0)** and **1.17.1 (2.7.1.0)**.

Alpha 3 is Alpha 1 with support for Elden Ring 1.17.2 added, and without a replacement HUD file: the few HUD changes the mod needs are now applied in memory when the game loads its HUD. Features and settings are otherwise unchanged. The DLL detects the executable and only patches code whose bytes match the signatures verified for that version.

## Test status

This build has not yet been validated in-game. The alpha is intended to collect feedback on three behaviors:

- Summoning a different Spirit Ash while another one is active.
- Dismissing one selected Ash while leaving the others active.
- Showing a compact name and health row for each active summon.

Treat each behavior as unverified. This test targets Elden Ring WW 2.7.2.0 and 2.7.1.0.

## Install

1. Back up your save/profile and play offline, with Easy Anti-Cheat disabled.
2. The archive has `mod/external_dlls/MultipleSpiritAshes.dll` and `mod/external_dlls/MultipleSpiritAshes.ini`. Keep the two files together (the DLL reads the INI and writes `MultipleSpiritAshes.log` next to itself) and load only one copy of the DLL.
3. Keep the supplied INI settings for the first test.

The author uses Mod Organizer 2 (this Alpha itself is not yet validated in-game, see Test status). Mod Engine 3, Mod Engine 2 and Elden Mod Loader are **not tested** by the author: the steps below follow each loader's own setup. Reports are welcome. Each loader also has to support your game version.

### Mod Organizer 2 (the author's setup)

- With the Elden Ring MO2 Support plugin (and its Archive Layout Installer), install the archive through MO2 and choose "Use standard MO2 layout" when asked. Enable the mod and start the game through MO2.
- The log is written to MO2's `overwrite\DLLs\MultipleSpiritAshes.log`.

### Mod Engine 3 (not tested)

- Extract the archive next to your `.me3` profile, for example into a `MultipleSpiritAshes` folder, so you get `MultipleSpiritAshes/mod/external_dlls/MultipleSpiritAshes.dll` and its INI.
- Add it to the profile (paths are relative to the `.me3` file), keeping your other entries:

  ```toml
  [[natives]]
  path = "MultipleSpiritAshes/mod/external_dlls/MultipleSpiritAshes.dll"
  ```
- Start the game with that profile.

### Mod Engine 2 (not tested)

- Copy `MultipleSpiritAshes.dll` and `MultipleSpiritAshes.ini` into `<Mod Engine 2>\mod\DLLs\`.
- In `config_eldenring.toml`, section `[modengine]`, add the DLL to `external_dlls`, keeping the DLLs you already load:

  ```toml
  external_dlls = [
    "mod\\DLLs\\MultipleSpiritAshes.dll"
  ]
  ```
- Start the game with Mod Engine 2's launcher.

### Elden Mod Loader (not tested)

- Put Elden Mod Loader in `ELDEN RING\Game`, next to `eldenring.exe` (`dinput8.dll` and `mod_loader_config.ini`), and create `Game\mods`.
- Copy `MultipleSpiritAshes.dll` and `MultipleSpiritAshes.ini` into `Game\mods\`.
- The HUD change is applied when the game first loads its HUD, so the DLL has to be loaded early: set `load_delay` in `Game\mod_loader_config.ini` to a low value (for example `0`). With a long delay the mod still works, but the HUD keeps its vanilla layout.
- Disable Easy Anti-Cheat (for example `Game\steam_appid.txt` containing only `1245620`, then start `eldenring.exe`).

### HUD file

The package no longer contains `menu/01_000_fe.gfx`. When the game opens its HUD movie, the DLL hides the vanilla single-Ash panel and turns six unused HUD rows into the Ash rows, on top of whichever `01_000_fe.gfx` is loaded, so it can be used together with mods that ship their own HUD file. If that file lacks an element a change needs, that change is skipped and the HUD is left as loaded. Set `PatchHudMovie=false` in the INI to turn this off. If you installed an earlier version, remove its `menu/01_000_fe.gfx`.

## Test and report

Summon one Ash, then try a different one. Record whether the second summon prompt appears and whether the first Ash remains. If testing individual dismissal, use the active Ash's summon item again and check whether only that Ash is dismissed. Check whether the HUD shows the expected names and health values.

After the session, include `external_dlls/MultipleSpiritAshes.log` with your report (its first lines say whether the HUD was patched). Also include your game version, the steps you took, and any other mod that replaces `menu/01_000_fe.gfx`.

To revert, disable this mod and restore your backup.
