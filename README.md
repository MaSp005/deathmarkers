> [!WARNING]
> **DeathMarkers has ceased development.** Update 2.209 to the vanilla game has implemented the same features. This mod will not be updated to said version and the official server is no longer online. A standalone hostable server is available for GDPS running on older versions where the client mod is available. See [the self-hosting documentation](docs/server-hosting.md).

It's been an honor to provide this mod for the community and I'm very grateful for my mod to have made such an impact as to get integrated into vanilla. (Though it's a shame Rob didn't contact or even credit the creators of the mods he implemented)

<details>
  <summary><strong>Repository Structure for forks</strong></summary>

**Documentation**

| Directory | Contents
| - | -
| `docs` | Documentation
| `pdns` | Paint.net project files for images
| `previews` | Preview Images (grabbed by [Mod Previews](https://geode-sdk.org/mods/cheeseworks.modpreviews))

**Sub-Projects**

| Directory | Contents
| - | -
| `guide` | Resources for building the Web Guide (TypeScript)
| `server` | Everything concerning the server (Rust)

**Mod Files**

| Directory | Contents
| - | -
| `.` | Mod & CMake Data
| `src` | C++ Source Files
| `resources` | Images for the mod

</details>

---

<p align="center"><img src="./logo.png" width="120" alt="Logo"></p>
<h1 align="center">DeathMarkers</h1>
<div align="center">
  
**Online death collection**, not only for fun Mario Maker-style Death Markers, but also for in-depth analysis of gameplay.

### » [View Guide](https://deathmarkers.lol) ⫶ [Install on Geode](https://geode-sdk.org/mods/freakyrobot.deathmarkers) ⫶ [Join the Discord](https://discord.gg/hzDFNaNgCf) «

[![Mod Version](https://api.geode-sdk.org/v1/mods/freakyrobot.deathmarkers/status_badge?stat=version) ![Downloads](https://api.geode-sdk.org/v1/mods/freakyrobot.deathmarkers/status_badge?stat=downloads) ![GD Version](https://api.geode-sdk.org/v1/mods/freakyrobot.deathmarkers/status_badge?stat=gd_version) ![Geode Version](https://api.geode-sdk.org/v1/mods/freakyrobot.deathmarkers/status_badge?stat=geode_version)](https://geode-sdk.org/mods/freakyrobot.deathmarkers)

</div>

---

## Installation

DeathMarkers is installed through [Geode](https://geode-sdk.org/), the mod can be found in its in-game mod browser or on the [Mod Index](https://geode-sdk.org/mods/freakyrobot.deathmarkers)

## Features

- Show **other players' deaths** when you die
- **Analyze** player deaths in your levels
- Help creators **improve** their levels
- **Track your deaths** in great detail for practice

**Planned Features:**

- Built-in analysis **helper tools**
- (minimal) Player path tracing

<img src="./previews/preview-1.png" width="800" alt="Preview image, showing death markers on the third coin route of Stereo Madness">

## User identification

The mod makes use of your *username and user ID* to create an identifier for you. **This identifier can not be traced back to you**; it is unique to you for the purpose of grouping together attempts (/deaths) that were from the same player. Your identifier is *different* for every level you play, so your deaths **cannot be grouped together across levels**, your account cannot be traced back from a given death, and your specific deaths cannot be determined by anybody.

Extensive documentation of how this works can be found in [doc.md](./docs/doc.md).

## Private Servers

The official server at <https://deathmarkers.lol>, which is used by the mod by default, only serves the official GD Server (`https://www.boomlings.com/database`). To prevent collisions between levels across servers, if you're using a different GDPS, your requests will be denied. It is encouraged for operators of a public GDPS to host their own DeathMarkers server. [See instructions here](./docs/server-hosting.md).
