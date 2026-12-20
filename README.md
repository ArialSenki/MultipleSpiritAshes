# Multiple Spirit Ashes

**[Download 1.0.7](https://github.com/ArialSenki/MultipleSpiritAshes/releases/download/v1.0.7/MultipleSpiritAshes-1.0.7-ER-1.17-1.17.1-1.17.2.zip)** · [Compatibility ZIP](https://github.com/ArialSenki/MultipleSpiritAshes/releases/download/v1.0.7/MultipleSpiritAshes-1.0.7-Compatibility-ER-1.17-1.17.1-1.17.2.zip) · [Setup and controls](standalone/README.md) · [All 15 versions](HISTORY.md)

Summon several spirits in Elden Ring and dismiss them one at a time. For example, summon the wolves and then the jellyfish. Use the jellyfish ashes again to dismiss just the jellyfish with the default settings.

**Offline only, with Easy Anti-Cheat disabled.** On PC, the same DLL supports 1.17, 1.17.1 and 1.17.2, including the Japanese 1.17.1 and 1.17.2 executables. The [player guide](standalone/README.md) distinguishes in-game tests from file checks.

## Choose a download

| Already using… | Use |
| --- | --- |
| [NativeTweaks](https://github.com/ArialSenki/NativeTweaks) r135 or later | **Vanilla Settings → Spirit Ashes**. Loading the standalone DLL disables the built-in copy. |
| The usual game HUD | [Standard ZIP](https://github.com/ArialSenki/MultipleSpiritAshes/releases/download/v1.0.7/MultipleSpiritAshes-1.0.7-ER-1.17-1.17.1-1.17.2.zip) for compact rows with each spirit’s name and HP. |
| Another mod that changes the spirit panel | [Compatibility ZIP](https://github.com/ArialSenki/MultipleSpiritAshes/releases/download/v1.0.7/MultipleSpiritAshes-1.0.7-Compatibility-ER-1.17-1.17.1-1.17.2.zip) to keep the original HUD. |

The two standalone DLLs in 1.0.7 are identical. The Compatibility INI sets `HudRows=false`. Check the setting if you reuse an older INI.

1. Back up your save and configuration. Install one archive with MO2 Revamped, choose **Use standard MO2 layout**, enable the mod and run the game through MO2.
2. For other loaders, follow [Installation](standalone/README.md#installation). Keep `MultipleSpiritAshes.dll` and `MultipleSpiritAshes.ini` together. Set `MaxActiveAshes` to limit summons, or `RepeatSameAsh=true` to summon another copy when reusing an ash.
3. To uninstall, close the game and disable the mod or remove that DLL and INI. Keep a backup before changing a modded save.

[Release notes](https://github.com/ArialSenki/MultipleSpiritAshes/releases/tag/v1.0.7) · [Nexus Mods](https://www.nexusmods.com/eldenring/mods/11158?tab=files) · [Report a problem](https://github.com/ArialSenki/MultipleSpiritAshes/issues) · [Build from source](#building)

If you report an issue, include the game build, loader, ZIP and ashes you used. If logging is on, check `overwrite\DLLs\MultipleSpiritAshes.log` in MO2. Remove personal information before posting an excerpt.

## How it works, briefly

- `src/lib.rs` hooks the summon and dismiss paths so a new ash doesn't replace
  the ones already out, and keeps track of each ash's FP cost.
- `src/area_follow.rs` brings the ashes along through doors, fog walls, lifts
  and area changes using the game's own warp, and through boss fog gates. It
  also handles free fighting (off by default): during a boss fight, and in
  other fights on foot, the ashes fight where their target is instead of
  walking back to the player (the game's warp distances are raised and a "no
  follow" marker is put on each ash; both are put back afterwards, and ashes
  left far away are warped back when the fight ends).
- `src/hud.rs` and `src/hud_movie.rs` replace the single spirit panel with one
  row per ash. The HUD movie is patched in memory, so no game files are shipped.
- `src/native_prompt.rs` skips the summon/replace confirmation boxes.
- `src/extras.rs` has the summoning-monument rules, the extra costs and the
  damage per extra ash.
- `src/engine_patches.rs` holds the game patches the standalone DLL applies
  for up to 500 spirits and for summoning anywhere (NativeTweaks applies the
  same ones itself).

Every hook checks the game version and the bytes it is about to change before
touching anything.

## Building

Requirements: Rust (stable, `x86_64-pc-windows-msvc` target) and the MSVC
2022 build tools.

```bat
build.cmd standalone        rem MultipleSpiritAshes.dll
build.cmd                   rem static library used by NativeTweaks
build.cmd test              rem unit tests
```

`src/melina.rs` (Melina as a companion) is unfinished and only built with
`cargo build --features melina`; release builds leave it out.

The output goes to `%LOCALAPPDATA%\MultipleSpiritAshes-standalone-build` (and
`NativeTweaks-msa-build` for the library). See the top of `build.cmd` for the
environment variables it accepts.

The HUD tests use local files from the supported game versions. For the executable checks, set `MSA_TEST_EXE_DIR` or use `test-gfx\exe` with the folders listed in [hud.rs](src/hud.rs). The version test fails if an executable is missing. For the interface tests, provide the `01_000_fe.gfx` samples listed in [hud_movie.rs](src/hud_movie.rs). Missing samples can produce a skip message inside a passing test. Keep game files out of the repository.

## Third-party code

`vendor/fromsoftware-rs` is a copy of
[fromsoftware-rs](https://github.com/vswarte/fromsoftware-rs) by Vincent
Swarte and contributors, with address tables added for 2.7.2.0, 2.7.2.1 and
2.7.1.1.
It keeps its own MIT / Apache-2.0 licenses. The rest of the dependencies come
from crates.io. See [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

## Downloads and changelog

The [version index](HISTORY.md) matches every Nexus number to its download and source. For example, Nexus `0.1.5.8` is Alpha 4 and its DLL reports `0.2.0.0`. See the [changelog](CHANGELOG.md) for the changes.

I’ve kept [Multiple Spirit Ashes 0.1.5.6](https://www.nexusmods.com/eldenring/mods/11158?tab=files) on Nexus only. Those downloads include modified Elden Ring menu files (`.gfx`). I haven’t confirmed permission to redistribute the game’s original interface assets on GitHub. Starting with Alpha 3, the DLL changes the HUD in memory.

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE),
at your option.

Elden Ring is a trademark of FromSoftware / Bandai Namco. This is a fan-made
mod, not affiliated with them.
