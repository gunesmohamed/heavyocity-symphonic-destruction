<h1 align="center">Heavyocity Symphonic Destruction - Hybrid Orchestral Library for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1f6feb?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Heavyocity Symphonic Destruction - hybrid orchestral library, distorted ensemble layers, film scoring instrument, game audio toolbox</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Heavyocity Symphonic Destruction on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://gunesmohamed.github.io/heavyocity-symphonic-destruction/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Distortion Amount macro on the Layer Mix page that scales all six processing chains from a single control.
* Fixed a sample loading stall when recalling snapshots saved with the Sub Layer muted in Kontakt 7.10.
* Improved voice allocation so 16-voice string clusters no longer drop notes during fast legato transitions.
* Removed the legacy 32-bit VST2 wrapper from the installer package; VST3 and AAX are now the only plug-in formats shipped.
* Updated the embedded Kontakt engine requirement to 7.10.5 and rebuilt all NKX containers with the current compression profile.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Distortion Amount macro, voice allocation fix, VST2 removal |
| 2026.1 | 2026-01-14 | New hybrid hits bank, snapshot browser indexing, installer rollback fix |
| 2025.4 | 2025-11-03 | Sub Layer solo, 24-bit sample set, NKA timestamp corrections |
| 2025.3 | 2025-09-22 | Arpeggiator rate sync, macro MIDI learn, reduced disk footprint |
| 2025.2 | 2025-07-08 | Ensemble layer crossfade curve, browser tag filtering, crash fix |

## Core features

* Layers distorted orchestral ensembles over clean recordings through six independent processing chains.
* Ships separate Brass, Strings, Woodwinds, Choir, and Percussion sections with per-section mixing.
* Provides a Distortion Amount control plus Drive, Tone, and Mix macros mapped to every layer.
* Includes a snapshot browser with tagged presets for hybrid hits, sustains, swells, and rhythmic pulses.
* Supports round-robin articulation switching and legato transitions driven by velocity and mod wheel.
* Runs as a VST3 or AAX plug-in inside Kontakt 7.10.5 or later on Windows 10 and 11.
* Offers per-layer solo, mute, and output routing to separate Kontakt channels for stem bounces.

## Migration from previous versions

Version 2026.2 retires the 32-bit VST2 wrapper and requires Kontakt 7.10.5, so projects that still reference the VST2 plug-in will open with a missing plug-in warning until the track is reinserted as VST3. Snapshot files moved from the old Documents folder into `%APPDATA%\Heavyocity\Symphonic Destruction\Snapshots`, and the legacy Distortion presets from 2025.x are no longer read.

Before upgrading, copy your existing snapshot folder to a backup location, then run the 2026.2 installer and use the Import Snapshots command in the instrument's File menu to pull the old presets into the new location. After the import completes, reopen each project and swap the VST2 instance for the VST3 version, then confirm the macro assignments survived the round trip.

## FAQ

### Does Symphonic Destruction require a specific version of Kontakt?

Yes. Version 2026.2 and later load only in Kontakt 7.10.5 or newer, and the library does not run in the free Kontakt Player.
​
### Can I move the sample content to a different drive after activation?

Use the Library Browser in Native Access to relocate the content folder, then point Kontakt at the new path. Snapshots and settings stay in the AppData location and are unaffected.

### How do the Distortion Amount macro and the per-layer Drive knob interact?

The macro scales all six chains proportionally, while each Drive knob offsets its own layer. A layer set to zero Drive stays clean regardless of the macro position.

### Are the 2025.x snapshot presets still usable in 2026.2?

They load after running Import Snapshots from the File menu, but any preset that relied on the removed VST2 wrapper will need its macro mappings reassigned manually.

## Notes
​
Symphonic Destruction is a product of Heavyocity Media. Kontakt and Native Access are trademarks of Native Instruments GmbH. Windows is a trademark of Microsoft Corporation. Version numbers and release dates listed here reflect the vendor's published build history.

<!-- m:a7b4d296f3 -->
