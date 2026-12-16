# Open Reborn 338 — Project Manual

What Open Reborn 338 is, how its apps work, and how to play it live. For building and
developing, see the [engineering manual](engineering-manual.md). For the full MIDI tables,
see the [Standard MIDI Mapping](standard_midi_mapping.md) and the
[plugin guide](plugin_usage.md).

## 1. What it is

Open Reborn 338 is the open continuation of [OpenRB-338](https://github.com/pingw33n/OpenRB-338)
by pingw33n, itself a reimplementation of Propellerhead's ReBirth RB-338 (1997): two TB-303
bass lines, a TR-808 and a TR-909 in one rack, with mixer, delay, distortion, PCF and
compressor. The continuation, by Black Tie (Elton Matic), adds the RBR 707 drum row and
sampler, three skins, the Live PA live-performance app, a VST3 suite (full rack + one-machine
singles), live playing from keyboard and controllers, note streaming and MIDI export to a
DAW, a catalog of 11,508 songs and 845 mods with style radio, and installers for macOS,
Windows and Linux.

The audio engine is bit-exact against ReBirth 2.01: exporting a song's loop produces the
same bytes as the original's "Export Loop as Audio File", verified by a golden corpus over
thousands of songs and mods. Everything else — new machines, skins, live features — is built
so that, with the new features inactive, rendering stays byte-identical.

## 2. The machines and skins

- **RBR 303-1 / 303-2**: pattern sequencer with accent and slide, cutoff/resonance/env-mod/
  decay/accent knobs, tuning and waveform switch. Clicking a piano key plays
  the note it writes (audition, as in ORB-338X): at any time outside pitch mode,
  only while stopped in pitch mode. Available in standalone, web, plugin and
  Live PA, with the knobs as they are; the pattern changes only in the note
  the click writes.
- **RBR 808 / 909**: 16-step drum sequencers, per-voice level/pan (and tuning/decay where
  the originals have them), accent row, shuffle.
- **RBR 707**: PCM-style row; each lane loads a sample. The sampler single plugin is called
  **Reborn 3-M4T1C**.
- **Mixer + FX**: per-channel level/pan, delay, distortion, PCF (pattern-controlled filter)
  and compressor, master level.

Skins: **Classic** is the original layout (no 707 row — the loaded mod's panel art can
show), **Classic Modern** and **Modern** both stack 303-1, 303-2, 808, 909 and the 707
last, below the 909, with the FX column and Mixer on the right; Modern uses the modern
cream-gray pattern. The 707 row is identical in both modern skins, step buttons included. The
303 rows wear the ORB face (ORB-338X/Minikod fork): in Classic Modern on
the Classic plate, same background color; in Modern wide, keeping the
Modern identity colors. There is no standalone ORB theme.
Themes (View): **Modern** is the cream (warm beige whole, bronze, wine,
graphite displays) by default; **Graphite premium** (brushed graphite,
warm silver, amber) is the alternative, both over the whole rack — same
geometry, 707 last; on the web, `?skin=modern` or
`?skin=grafite-premium` (an old `creme-premium` falls back to Modern).
Dialogs and windows open centered on screen and constrained to it.
The panel is vector artwork and scales to any window size. Status and error messages are
floating overlays: they never move or resize the skin.

## 3. Songs, mods and compatibility

- Opens ReBirth 2.x songs (`.rbs`, format 4.0–4.2) and ReBirth 1.x songs; saves RBS 4.2
  files the original ReBirth opens with defaults and no error. Extensions used by this
  project (`.rbse`/`.rbsx` containers, sampler chunks) degrade gracefully in the original.
- Mods (`.rbm`) replace the drum samples and panel art per song. The standard kit is built
  in. Community-collection mods work as they are; other mods first need
  `orb mod recrypt` (see `orb help mod`), which re-encrypts samples with the key part the
  app carries — no original CD file needed afterwards.
- File > Info edits title, text, web page and copyright. Pattern commands (cut/copy/paste/
  duplicate, one undo level) live in the Edit menu. The computer keyboard plays and programs
  (Help > Keyboard Shortcuts).
- Audio export: loop to WAV, FLAC or Ogg Vorbis. No AIFF export.

## 4. The apps

**Bilingual build description (rule, 2026-12-15):** every new version of
every app (standalone, Live PA, web, plugin, APK) describes what changed in
Portuguese AND English — in About (both texts), in the Live PA drawer, in
the update prompt (device language, `notes_pt`/`notes_en` from the
manifest) and in the release changelog (bilingual title, intro and
sections). Single source: `BUILD_NOTES_PT`/`BUILD_NOTES_EN` in
`crates/orb-ui/src/about.rs`, updated in the same phase as this manual.
**Device language (rule, 2026-12-15):** a Portuguese device gets
Portuguese; any other language gets English, in standalone, Live PA, web,
APK and the VST3 plugin editor — one detection only
(`crates/orb-ui/src/locale.rs`: `navigator.language` on the web,
`ORB_UI_LANGUAGE` on the APK, locale variables on Linux, the system locale
on macOS/Windows); the device-language text comes first in About.

**Parity rule (2026-12-15):** every function/fix applies, where it fits,
to standalone, web, Live PA, plugin and APK — same list, same loading,
same label; exceptions only when declared (e.g. web without MIDI,
plugin without Save).

### Standalone (macOS / Windows / Linux)
The full rack, three skins, catalog browsing, MIDI Clock master/slave, Standard MIDI
Mapping, MIDI Learn, live playing. This is where keyboards and controllers connect.
**Desktop self-update:** on startup it checks `update.json` at the root of
this repository (jsDelivr, raw fallback, with retries); when a version
newer than the build's (`YYYY.MMDD.HHMM`) exists, a centered "Update
available" prompt (PT/EN by device language) offers the platform
installer's download — DMG on macOS, setup.exe on Windows, AppImage on
Linux. Nothing installs by itself; songs and settings stay. The release
phase regenerates the manifest with `scripts/update-manifest.sh
v<version>` and commits it; with no published release, no prompt appears.
The web app has no prompt (it is always the served version) and neither
does the plugin (the host/standalone updates it).

### Live PA
Two complete instances side by side inside one window — left side instance A, right side
instance B, each a full Classic-skin rack with a compact 707 strip, its own song, mod and
controls — locked to the same tempo and sync, for playing live together with the running
patterns. One thin neutral strip on top, on a single line with a collapsible drawer,
carries tempo, sync, the master instance and device status — nothing duplicated from the
panels below. Loading a song works exactly as in the standalone (each instance's File menu).
There is deliberately **no DJ mode** (no decks, crossfader, cue, waveform or Auto Mix) and
no black DJ-style theme. On a phone, pinch to zoom, drag to pan, double-tap an instrument
to focus it. The browser version at `/live/` plays both instances but has no MIDI (Web MIDI
is unavailable there); use the native app for controllers and keyboards, where the focused
instrument per side switches from the controller or by touch.
In the MIDI panel, below the connected-device scanner, the **controller
library** lists every map in the GitHub index (205; jsDelivr first, raw
fallback, retries and an on-disk cache for offline use) with search by
name/manufacturer/model and, on each row, name, control count, confidence
(verified/community/unverified), license and credit — the same list and
the same loading as the standalone's Controller window. The desktop
self-update above applies to Live PA the same way.

### Web app
The instrument in the browser (`/web/`), with catalog and radio, save/export of songs. No
MIDI in the browser. Work autosaves in the browser (IndexedDB) and is restored on reload;
a `?song=`/`?mod=` link or radio wins over the restore without erasing work in progress.
File > **Save to GitHub...** saves to your own repository with your personal token (kept
only in your browser, sent only to `api.github.com`, remembering is opt-in), or
contributes via fork + pull request with author credit and merge moderation — any user
can leave a track on GitHub, nobody writes directly to the main repository.

### Kits: 707, 808 and 909
The 707 kit bar (`KIT < name >` plus the named list) browses **240 kits** hosted on
GitHub: 24 styles tuned sample by sample to the Camelot wheel (the kit name carries its
key, e.g. "Hard Techno 2A 01"; the kick sits on the tonic). Selecting a kit downloads its
11 lanes with size + SHA-256 verification and caches them offline; a new kit published to
the index appears in the app without updating the program. **LOAD SAMPLE** and drag-drop
load a sample per lane ("User" kit). ORG is the per-lane mixer, PANEL 1 tune/decay/flam,
PANEL 2 last step/scale/shuffle, and **ALT** writes the alternate sample hit (BD2/SD2/
RS2/CP2) on a step. The 808 and 909 have the same kit system fed by mod kits: saving a
song saves its kit/mod selection with it, opening another `.rbs` loads that song's own
mod (or Standard, with a warning, when the mod is missing), and switching kits never
deforms patterns, mix or effects. The 808/909 kit selector has its own strip above the
machine plate (KIT 808/KIT 909, wide name), never covering knobs or labels;
Pattern, MIX and effects shift down aligned in every skin and app. The list
only offers mods that load (recrypted); a non-recrypted variant of the same
name never takes the recrypted one's place. Choosing the same kit again retries
a failed load or download. Every playable mod kit is **voice-mastered**: playable mods were
extracted and measured voice by voice (763 kits of 845 mods; 81 non-playable out), and the `drum-kits/index.json` index in
the samples repository carries gain/high-pass/drive per 808/909 voice; the
selector loads the mastered kit (processed in memory, original file intact,
303s untouched). A new index arrives on its own; offline the cache applies,
and without the index the raw kit plays with the status line saying so.
This holds in every version — standalone, web, Live PA, plugin and APK:
the full catalog loads on open, a missing kit downloads in the
background, a short touch on a kit row chooses it, and the mastered
load never freezes the screen. Per-machine kits ride in the RKIT chunk,
which stock ReBirth ignores.

### Android APK (native, fullscreen)

Native APK, no WebView: the Rust engine on the phone (NativeActivity,
AAudio, AMidi USB/Bluetooth), the same panel as the standalone,
immersive fullscreen with cutout in both orientations. The rack opens
filling the whole screen without deforming (same scale on both axes;
the excess is reached by dragging or two fingers); pinch zooms out to
the whole rack or closer, double-tap on the background toggles
fullscreen/whole rack, rotating reframes. Double-tap a module for
focus: in landscape the instrument covers the whole screen with no
menu over it; Back or double-tap leaves focus. Package
`lab.esaaraujo.reborn338`, arm64, Android 10+. Built by the GitHub
Actions `apk` workflow or locally with `sh android/build-native-apk.sh`
(see `android/README.md`); sideload install.
In the file picker, Places offers Songs/Mods (app folders) and
Downloads/Documents (shared folders). The first time, tap **Allow
folder access** and grant it on the system screen to browse
Downloads/Documents; without the grant the picker explains instead of
showing a raw error — `Android/data` is not listable by any app. In
portrait the Places are buttons above the full-width list. The 707
**LOAD SAMPLE** opens the same picker in Downloads, audio files only
(wav/aiff/mp3/flac/ogg), decoding off-screen into the lane (64 MiB
limit per file). Switching an 808/909 kit resolves, loads and
voice-masters off-screen, with "Loading kit…" in the status line
until the sound changes. Every secondary window (collection,
Mastering, MIDI, download by style, editors, plugin) stays centered
and contained on screen, portrait or landscape, with or without a
style filter: wide content wraps, never pushes the window off-screen
cutting names. **Auto-update:** on startup the APK checks
`android/update.json` (jsDelivr, raw fallback); a newer version shows
an update prompt and downloads the latest APK (the `apk-latest`
release) installing over the current one. The signing key is always
the same (CI secret, never regenerated), so updates keep songs and
settings.

### VST3 suite
Five plugins from one installer: the full rack and four focused singles (303, 808, 909,
sampler/Reborn 3-M4T1C), same engine. The rack exposes the Mix plus 26 aux outputs besides
it (4 per-device + 22 drum). A single shows only its machine, with a compact transport strip
on top (preview play/stop, tempo, shuffle, mode selector) and no rack leftovers; the picked
303 instance is saved in the state. For one DAW track per
machine, load singles — in Ableton a rack recording collapses to a single clip; Reaper can
separate the rack by MIDI channel. Ableton hides multiple plugin windows by default:
Settings > Plug-Ins > Plug-In Windows — Multiple Plug-In Windows On, Auto-Hide Off.

### `orb` CLI
`orb render` (song loop to WAV/FLAC/Ogg, far faster than real time), `orb play`, `orb info`
(also `--json`), `orb to-json` / `from-json`, `orb mod` (recrypt, unpack, pack). `orb` itself
uses no audio output, so it runs on servers and in containers.

## 5. Playing live (MIDI)

Shared behaviour across plugin, standalone and Live PA, where it fits each app:

- **Modes**: Song (patterns play as written), Latch, Gate and Note (keyboard plays the
  machine). A new single plugin starts in Note mode on the omni channel, ready to play; the
  rack starts in Song mode.
- **Transpose while playing**: in Song mode, holding a note on a 303 section channel
  transposes that 303's pattern by the note's distance from the root (note 36), ±24
  semitones, last note wins; releasing returns to the written pitch (optional latch keeps
  it). In Latch/Gate, notes above 31 transpose. Drums and the other 303 keep playing as
  written. No transpose held = byte-identical render.
- **Knobs**: each section channel accepts that machine's Standard Mapping knobs plus common
  aliases — CC 71 resonance, CC 74 cutoff, CC 75 decay on a 303 section; CC 7 level and
  CC 10 pan on the mixer section. A remote channel (default 16, configurable) carries the
  full Standard Mapping. On the 909 channel CC 71/74/75 keep their Standard meaning.
- **Wheels and pedal**: pitch bend ±2 semitones by default (±12 in the menu), mod wheel and
  aftertouch assignable to a target (cutoff by default), sustain pedal CC 64 holds the
  gate, CC 120/123 clears a section. These act even with remote control switched off.
- **Velocity**: accent threshold at velocity 100 by default; optional continuous velocity.
  Very high notes fold down by octaves instead of going silent.
- **MIDI Learn**: in the standalone/Live PA, bind a controller CC or note/pad to a panel
  control; in the plugin, right-click a knob or fader and choose Learn. Bindings capture the
  exact channel, use soft takeover so values don't jump, persist (in the plugin state, in
  the standalone/Live profile), and can be removed one by one or cleared. The Studio (707,
  per-machine FX racks, bitcrusher, reverb) and the mode are plugin host parameters, so the
  DAW automates them like any other knob; parameter IDs are append-only.
- **Clock**: standalone and Live PA follow or send MIDI Clock; two instances sync over
  MIDI, and Live PA's two instances are locked internally.

### Controllers: library, scanner and map generator

205 controller maps ship in [`controllers/`](../controllers/README.md), one JSON per device
with source credit, license and confidence. The standalone and Live PA recognize a connected
device by port name, download its map from this repository (SHA-256 checked, cached offline)
and apply it per source and instance; unknown devices fall back to generic + Learn. The
plugin cannot see which device sent a message (VST3 events carry no origin), so there you
pick the map manually in Options > Controller; it is embedded in the plugin state and
reopens offline, and actions with no plugin equivalent are listed as having no function
there. Precedence everywhere: Learn > map > Standard Mapping/aliases, exact channel, soft
takeover, ~5 ms smoothing. The **device scanner** (Options > Controller) lists connected
devices and their map state, tests a found map control by control, and — for an unknown
device or a misbehaving map — opens a guided generator: move each control when asked and it
writes a validated map file, saved in the instance/profile and exportable/importable in any
app. Nothing is uploaded; offering a generated map to the public library is your move.
Format and rules: [docs/controllers.md](controllers.md).

## 6. Send notes to track and MIDI export

**Send notes to track** (plugin Options menu) streams the loaded song's notes to the DAW
while the host transport plays, so you can record them into clips and edit. The status line
always says what is happening: waiting for the host Play, panel preview suppressing sending
(press the DAW's Play, not the panel preview), no song loaded, or how many notes are
prepared/sending. It covers 303-1, 303-2, 808 and 909; the 707/sampler send no notes.
Live sending carries notes only; **MIDI export** writes a type-1 `.mid` with per-machine
tracks, velocities (accent = 127, slide = legato overlap), CC automation, tempo and markers
(the sampler track is empty).

## 7. Catalog and radio

11,508 songs and 845 mods, classified by style from song metadata, file names, folders,
named packs, identical-file propagation and mod identity — never from tempo alone. Radio
draws by style (Hard Techno including schranz, Trance, Acid, House, Drum & Bass, Electro,
Goa/Psytrance, Hip-Hop, Dub, Detroit, Melodic, Ambient, Hardcore, Techno family, All),
deduplicated by file hash so copies don't weigh double, and never repeating the open song.
If a drawn song's mod fails to load, the standard kit loads instead and playing continues.
Radio always moves to the next song at the loop end, ignoring unsaved
changes. The collection index is cached: radio and the collection
browser open instantly and offline, refreshing in the background; the
pick and download run off the UI thread with elapsed time and the 60 s
limit in the status line. **File > Download songs by style...** lists
the styles in the GitHub collection index and downloads the checked
`.rbs` songs into the Songs folder with SHA-256 verification (cached,
nothing downloads twice). **File > Open from Collection...** lists the
GitHub tracks with search and style filter; tapping one downloads only
that track and its mod. In portrait on a phone the window fits the
screen, search full width with the style filter below it.
Collections: [rb-songs](https://github.com/esaaraujo-lab/rb-songs) and
[rb-mods](https://github.com/esaaraujo-lab/rb-mods), forks of pingw33n's originals.

## 8. Installing

From [Releases](https://github.com/esaaraujo-lab/Open-Reborn-338/releases): one universal
macOS `.dmg` (`OpenRB-338-<version>-universal-apple-darwin.dmg`, Intel + Apple silicon in
the same image), Windows NSIS installer (x64 / ARM64), Linux tarballs/AppImages and
the Linux plugin tarball, plus `SHA256SUMS.txt` and `desktop-update.json` (the desktop
update manifest). Standalone, Live PA and the five VST3 plugins ship together. The
Android APK is not a tag-release asset: it is built and signed by the APK front (same
signing key as its auto-update) and published separately as the `apk-latest` release.
Builds are ad-hoc signed (macOS, not notarized) and unsigned (Windows): first launch needs
Privacy & Security > Open Anyway on macOS, SmartScreen > More info > Run anyway on Windows.
If the Windows app exits silently on an Intel GPU, set `WGPU_BACKEND=dx12`.

## 9. Known issues

- Plugin editor can intermittently panic in some headless hosts (texture lifetime in the
  editor stack); reopening the editor in a DAW recovers.
- 707/sampler: no live or exported notes yet.
- VST3 only — no AU (Logic), AAX (Pro Tools), LV2 or ReWire.
- Mod panel art is drawn as-is; no higher-resolution theme sets.

Collection downloads (song, mod, kit, preset, index) go through the
jsDelivr CDN first with raw GitHub as fallback, two attempts on each with a
short pause when the network fails midway ("network error"): a large mod
like INFERNALIZER.rbm (5.4 MB) is not lost to a transient failure, and the
error only shows after every attempt. Bytes always check against the index
hash, wherever they came from. A 404 everywhere means the collection
changed; reloading the page resolves it.

**Golden rule — parity in everything, everywhere it fits** (Elton,
15/12/2026): every function, fix and window behaves the same in standalone,
web, Live PA, VST3 plugins and the Android APK wherever it fits; a fix in
one is a fix in all, in the same phase, with the manual updated.

## 10. Mastering presets

Where: **Options > Mastering (Master)...** — a centered window with the
presets at the top under **Mastering preset**.

38 mastering presets by style (hard techno/schranz, drum and bass and its substyles,
techno, house, acid, trance, trap, hip-hop, lo-fi, synthwave, industrial, gabber and
more), calibrated by measuring the song/mod/kit collections: each preset carries the
full chain (EQ, glue compression, multiband, saturation, clipper, stereo image, true-peak
limiter), a calibrated input gain per style — the raw collection already clips — and
club/streaming ceilings, with per-machine and per-voice (808/909) strips. Presets live in
a live GitHub index, so a new preset appears in the apps without updating the program;
the chosen preset is saved inside the `.rbs` (extra chunk stock ReBirth ignores), so the
song carries its mastered sound with it. Songs saved before mastering open exactly as
before, mastering off. In the VST3 plugins the limiter's 71-sample latency is reported
to the host dynamically (toggling mastering re-reports it, so the DAW's delay
compensation stays aligned) — the latency-where-paths-join concept from deenbee's
OpenRB-338 Master Rack (Danubio, GPL-3.0).

## 11. This manual

This is the complete operation manual for the standalone, Live PA, plugins and web app.
Standing rule (2026-12-14): every deploy that adds or changes a user-facing function
updates this manual in the same phase, in both repositories (Portuguese in the
development repository, English here), before the deploy is reported done.

## 12. Credits

OpenRB-338 by **pingw33n** (engine, UI, formats, original site, rb-songs/rb-mods
collections); continuation by **Black Tie (Elton Matic)**; nice-plug and egui frameworks;
Mixxx as behavioural reference (reimplemented, no code copied); DW-303 by mo0kid audited as
reference only. Full credits in the [README](../README.md#credits). ReBirth RB-338 is a
trademark of Reason Studios; this project is not affiliated with or endorsed by them or by
Roland. GPL-3.0-only.
