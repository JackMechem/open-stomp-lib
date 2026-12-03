---
layout: home
title: Open Stomp

hero:
  name: Open Stomp
  text: Your Dual Stomp Lite, opened up
  tagline: NAM amp models and cab IRs that sound like the originals, about four times closer than the official app's conversion. A desktop editor for Linux, macOS and Windows, and a library for your own tools.
  image:
    src: /hero.png
    alt: Open Stomp
  actions:
    - theme: brand
      text: Get the app
      link: "#installation"
    - theme: alt
      text: See the NAM results
      link: /nam/
    - theme: alt
      text: Use the library
      link: /library/

features:
  - icon: 🔊
    title: NAM and IR imports
    details: Any .nam model and any cab IR, converted by fitting the pedal's filters to the original instead of copying the official app's shortcut.
    link: /nam/
    linkText: See the results
  - icon: 🎛️
    title: Open Stomp Manager
    details: A desktop editor for the pedal. Presets, every knob, the signal chain, NAM and IR imports, backups.
    link: /manager/
    linkText: User guide
  - icon: 🦀
    title: open-stomp library
    details: The pedal's protocol as a Rust crate with Python bindings. Connect, follow the pedal, edit, upload.
    link: /library/
    linkText: Library docs
  - icon: 📡
    title: The protocol
    details: Every MIDI CC and SysEx message, the record layouts, and how they were reverse engineered.
    link: /protocol/
    linkText: Protocol reference
---

<script setup>
import { useData } from "vitepress";

const { theme } = useData();
const v = theme.value.appVersion;
const dl = (platform) =>
  `https://github.com/JackMechem/open-stomp-manager/releases/download/v${v}/open-stomp-manager-v${v}-${platform}`;
</script>

## Compatibility

<div class="pedals">
  <div class="pedal">
    <span class="badge ok">Tested</span>
    <b>Dual Stomp Lite</b>
    <span class="brand">SORAN</span>
  </div>
  <div class="pedal">
    <span class="badge ok">Tested</span>
    <b>Master Tone</b>
    <span class="brand">Strich · a rebranded Dual Stomp Lite</span>
  </div>
  <div class="pedal">
    <span class="badge maybe">Should work</span>
    <b>Dual Stomp</b>
    <span class="brand">SORAN · expression pedal not supported yet</span>
  </div>
  <div class="pedal">
    <span class="badge maybe">Should work</span>
    <b>Tiny Stomp</b>
    <span class="brand">SORAN</span>
  </div>
</div>

[Details, and how to report your pedal →](/compatibility)

## Installation

**Open Stomp Manager {{ v }}**

<div class="downloads">
  <a :href="dl('linux-x86_64.deb')"><b>Linux</b><span>.deb · Debian, Ubuntu</span></a>
  <a :href="dl('linux-x86_64.rpm')"><b>Linux</b><span>.rpm · Fedora, openSUSE</span></a>
  <a :href="dl('linux-x86_64.AppImage')"><b>Linux</b><span>AppImage · any distribution</span></a>
  <a :href="dl('macos-universal.dmg')"><b>macOS</b><span>.dmg · Apple Silicon and Intel</span></a>
  <a :href="dl('windows-x86_64-setup.exe')"><b>Windows</b><span>Installer · .exe</span></a>
</div>

- **Nix:** `nix run github:JackMechem/open-stomp-manager/stable`
- **All files and older versions:** [releases page](https://github.com/JackMechem/open-stomp-manager/releases). First-run steps for each system: [Install](/manager/install).
- **The library:** [Rust quick start](/library/rust) · [Python quick start](/library/python)

## NAM and IR imports

A bass DI played through the pedal, compared with the original NAM model and IR run in software:

<img class="graph light-only" src="/images/nam-reamp-difference.png" alt="Difference from the original model and IR by frequency: open-stomp stays within about 2 dB above 150 Hz, the official app's conversion is up to 16 dB too dark">
<img class="graph dark-only" src="/images/nam-reamp-difference-dark.png" alt="Difference from the original model and IR by frequency: open-stomp stays within about 2 dB above 150 Hz, the official app's conversion is up to 16 dB too dark">

- **2.1 dB** from the original model and IR, against **9.4 dB** for the official app's conversion.
- **Closer in 91%** of a 3-minute recording.
- **Cab IRs** keep their whole tone in the 8 ms the pedal plays, instead of being cut off.

[See every chart and the full results →](/nam/)

<style>
.downloads {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
  gap: 12px;
  margin: 16px 0 20px;
}
.downloads a {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 14px 16px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
  background: var(--vp-c-bg-soft);
  color: var(--vp-c-text-1);
  text-decoration: none;
  transition: border-color 0.2s, transform 0.2s;
}
.downloads a:hover {
  border-color: var(--vp-c-brand-1);
  transform: translateY(-2px);
}
.pedals {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
  gap: 12px;
  margin: 16px 0 20px;
}
.pedal {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 14px 16px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
  background: var(--vp-c-bg-soft);
}
.pedal b {
  font-size: 16px;
}
.pedal .brand {
  color: var(--vp-c-text-2);
  font-size: 13px;
  line-height: 1.4;
}
.pedal .badge {
  align-self: flex-start;
  margin-bottom: 8px;
  padding: 1px 9px;
  border-radius: 999px;
  font-size: 12px;
  font-weight: 600;
}
.badge.ok {
  color: var(--vp-c-green-1);
  background: var(--vp-c-green-soft);
}
.badge.maybe {
  color: var(--vp-c-brand-1);
  background: var(--vp-c-brand-soft);
}
.downloads a span {
  color: var(--vp-c-text-2);
  font-size: 13px;
}
</style>
