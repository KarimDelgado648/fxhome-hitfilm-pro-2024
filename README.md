<h1 align="center">Fxhome Hitfilm Pro 2024 - Video Editing and Compositing Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-06b6d4?style=flat&labelColor=1f2328" alt="Release v1.0"></p>
​
<p align="center"><i>Fxhome Hitfilm Pro 2024 - video editor, compositing, 3D camera tracking, motion graphics</i></p>

<p align="center"><img src="./assets/cover.png" alt="Fxhome Hitfilm Pro 2024 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup Button</h2>
​
<p align="center">
  <a href="https://karimdelgado648.github.io/fxhome-hitfilm-pro-2024/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added planar mask tracking to the Tracker panel, so masks on flat surfaces follow footage without manual keyframing.
* Fixed an audio sync drift that appeared when exporting ProRes 422 files longer than 40 minutes from the Export queue.
* Improved playback performance in the timeline with GPU decoding on for 4K H.265 footage, roughly 30 percent fewer dropped frames in preview.
* Removed the legacy 32-bit plugin host, so older third-party effects now load only through the 64-bit bridge.
* Added support for importing DaVinci Wide Gamut clips and converting them to the project working color space on the Media panel.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2024.4.2 | 2025-01-21 | Planar mask tracking, H.265 preview speedups, ProRes sync fix |
| 2024.4.1 | 2024-12-09 | Audio waveform redraw fix, 64-bit plugin bridge update |
| 2024.4 | 2024-11-12 | DaVinci Wide Gamut import, new particle presets, tracker refinements |
| 2024.3.1 | 2024-09-30 | Crash fix on project open, titler text alignment |
| 2024.3 | 2024-08-19 | 3D camera tracker accuracy pass, export queue reordering |

## Core features

* One timeline combining editing, compositing, and motion graphics layers without switching applications.
* 3D camera tracker that solves camera movement and places text or 3D objects into live footage.
* Built-in compositor with keying, rotoscoping, planar tracking, and particle simulation tools.
* Motion graphics editor for animated titles, shapes, and masks with keyframe and curve controls.
* Support for common delivery formats including H.264, H.265, ProRes, and image sequence export.
* Color correction and grading tools, including scopes, LUT loading, and working color space management.
* GPU-accelerated preview and render pipeline with configurable acceleration in the project settings.
* Project file format that keeps media, effects, and compound shots linked from one project archive.

## Migration from previous versions

Projects saved in Hitfilm Pro 2023 open in 2024 with their timeline, effects, and tracker data intact, but any compound shot that used the removed 32-bit plugin host will show a missing effect placeholder until the 64-bit equivalent is assigned. Custom workspaces, export presets, and keyboard mappings now live under the 2024 folder in the user AppData directory, so older settings are not read automatically. The legacy "Composite Shot" tool layout was retired and merged into the Layers panel.

Before upgrading, open Hitfilm Pro 2023 and export each custom preset from the Presets panel, then copy any project archives you want to keep. After installing 2024, use File > Import Settings to bring in the exported preset files and keyboard mappings from the backup folder. Keep the 2023 install until your active projects have been opened and re-saved in 2024.

## FAQ

### Can I open Hitfilm Pro 2023 projects in 2024 without re-linking media?

Yes, timelines and effect stacks convert on open. Media paths are preserved, so relinking is only needed if files were moved between versions; 2024 prompts for each missing file and stores the new location per project.

### Does the 3D camera tracker still export tracking data to other compositing tools?

It does. Track data can be copied to the clipboard as keyframes for position, rotation, and focal length, and 2024 adds explicit targeting of the project working color space before the data leaves the Tracker panel.

### Why does my export queue look different after the update?

The queue gained drag reordering and per-job GPU toggle in 2024.3. Existing job presets are kept, but the queue header now groups jobs by target format instead of by date added, so older exports may sort differently.

### Can I run 2024 alongside an earlier Hitfilm Pro version on the same PC?

Yes, both install into separate program folders and read separate settings directories. Project files associate with the last installed version unless you change the Windows default app setting for the .hfproj extension.

## Notes

Hitfilm, Hitfilm Pro, and Fxhome are trademarks of their respective owner. This page describes the Windows release of Hitfilm Pro 2024 and is not affiliated with or endorsed by the vendor. Feature availability can differ between license tiers and regional builds.

<!-- m:49d75b46b8 -->

