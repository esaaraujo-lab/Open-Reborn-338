# Open Reborn 338 — Project Manual

What Open Reborn 338 is, how its apps work, and how to play it live. For building and
developing, see the [engineering manual](engineering-manual.md). For the full MIDI tables,
see the [Standard MIDI Mapping](standard_midi_mapping.md) and the
[plugin guide](plugin_usage.md).

## 1. What it is

Open Reborn 338 is the open continuation of [OpenRB-338](https://github.com/pingw33n/OpenRB-338)
by pingw33n, itself a reimplementation of Propellerhead's ReBirth RB-338 (1997): two TB-303
bass lines, a TR-808 and a TR-909 in one rack, with mixer, delay, distortion, PCF and
compressor. The continuation, by Black Tie, adds the RBR 707 drum row and
sampler, three skins, the Live PA live-performance app, a VST3 suite (full rack + one-machine
singles), live playing from keyboard and controllers, note streaming and MIDI export to a
DAW, a catalog of 11,508 songs and 845 mods with style radio, and installers for macOS,
Windows and Linux.

The 303s' main engine is the DW-303 circuit model by mo0kid (GPL-3.0,
credit in About; `docs/dw303.md`). The ReBirth engine stays selectable
(Options > "DW-303 Circuit Engine (303)" unchecked, `orb render
--rebirth-303`): on it, exporting a song's loop produces the same bytes
as the original's "Export Loop as Audio File", verified by a golden
corpus over thousands of songs and mods. The engine choice is session
state, never written to the .rbs. Realtime DW oversampling is 4x on
macOS/Linux and capped at 2x on Windows/web/Android; sustained callback
load steps it down (2x, 1x, then the ReBirth fallback), faster after a
missed deadline, and Play retries one step up. Plugin bounce/export
never use the adaptive guard and keep deterministic 4x.

## 2. The machines and skins

- **RBR 303-1 / 303-2**: pattern sequencer with accent and slide, cutoff/resonance/env-mod/
  decay/accent knobs, tuning and waveform switch. Clicking a piano key plays
  the note it writes (audition, as in ORB-338X): at any time outside pitch mode,
  only while stopped in pitch mode. Available in standalone, web, plugin and
  Live PA, with the knobs as they are; the pattern changes only in the note
  the click writes. Both 303s (and module 303s) play the DW-303 circuit
  engine by default in standalone, web, Live PA, VST3 and APK.
- **RBR 808 / 909**: 16-step drum sequencers, per-voice level/pan (and tuning/decay where
  the originals have them), accent row, shuffle.
- **RBR 707**: PCM-style row; each lane loads a sample. The sampler single plugin is called Reborn 707; it was called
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
Themes (View): four — **Classic** in Danubio's (deenbee/OpenRB-F38,
GPL-3.0) style and palettes (the old Classic is out; no 707 row),
**Classic Modern**, **Modern** (cream) and **Modern Grafite**
(graphite) ours, same geometry and controls under any finish. His finish axes combine with all three:
**Grain Tone** (Classic, Purple, Pink, Brown, Green, Gray, Black,
Custom hue 0–360°) on the plates, **Wood Border** (Original, Oak,
Walnut, Cherry, Ebony) on the cheeks and **Desk Texture** around the
rack; choices saved in settings (`grain_tone`/`grain_hue`/`wood_border`/
`desk_texture`), never in the .rbs. Credit in About.
Dialogs and windows open centered on screen and constrained to it.
The panel is vector artwork and scales to any window size. Status and error messages are
floating overlays: they never move or resize the skin, and they stay
contained on narrow screens (a long word, path or URL wraps). The
error banner's Copy/Close buttons consume the click, so the control
underneath is never triggered along with them. Double-tap focus
works on the Modern/Modern Grafite skins; on the others it shows a
status notice instead of doing nothing silently. About links the
repository, the web app and the operation manual (Portuguese).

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
- Audio export: loop to WAV, FLAC or Ogg Vorbis. No AIFF export. Exporting
  renders what plays (desktop, APK and web): with one mod kit on the 808 and
  another on the 909, the file carries each kit's half, mastered per voice —
  never a single mod on both machines — and comes out with the chosen
  mastering (style + rack + character, machine/voice strips and bitcrusher),
  never unmastered. The export dialog opens with the track's automatic name
  (the song's name with the format's extension — switching the format swaps
  the extension; the same holds for Export Standard .rbs and Convert to MIDI
  in the plugin). During the export, the status line shows each step's
  percentage on desktop, APK and web — "Exporting name.flac ... N%" while
  rendering, "Encoding name.flac ... N%" while encoding (FLAC is the slow
  step) and "Writing name.flac ... N%" while writing the file — floating
  over the skin, never moving it. In the VST3, the DAW bounce already renders the live
  engine with the same composed kits and the same chain.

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
The app icon is the golden phoenix on a dark background that runs to every edge, with no white border, the same on every surface: the Android app, macOS (**OpenRB-338.app** in the DMG and the standalone; Finder, Dock and on launch), Windows, Linux, web/Live PA, the app window and About.
**Desktop self-update (complete package, 2026-12-18):** on startup,
every 6 h of session and 30 min after a check that failed on the
network, it checks `update.json` at the root of this repository
(raw GitHub first — a branch index must not come from jsDelivr's up-to-12h cache —, jsDelivr fallback, with retries); when a version newer than the
build's (`YYYY.MMDD.HHMM`) exists, a centered "Update available" prompt
(PT/EN by device language) appears. "Later" silences that version for
the session (a still newer one prompts again). "Download now" downloads
the platform's complete universal package **inside the app** — universal
DMG on macOS, universal setup.exe on Windows (x64+arm64, installs the
PC's build), universal file on Linux (both AppImages, runs the
machine's one) — into Downloads, with a progress bar (MB/total),
Cancel, retries on the same URL, and SHA-256 + size verification
against the manifest before any install: a wrong hash deletes the file
and warns; if the server sends more bytes than the manifest size, the
download aborts and deletes the partial file. At install time the
file in Downloads is re-checked (size + SHA-256): if it changed since
the download, it is deleted and nothing is launched. A manifest without `sha256` never launches an installer by
itself: the prompt explains and offers opening the download in the
browser. Once downloaded and verified, installing is a separate click:
Windows runs the setup and closes the app, Linux chmod +x and runs the
.sh (extracts and opens the new version) and closes the old one — on
both, a song with unsaved changes goes through Save / Discard / Cancel
first; from Live PA the click asks to go back to the studio, where that
closing happens. macOS opens the downloaded DMG and the app stays open
for the drag. Nothing downloads or installs by itself; songs and
settings stay. The release phase regenerates the manifest with
`scripts/update-manifest.sh v<version>` (sha256/size read from the
release) and commits it; with no published release, no prompt appears.
The web app has no prompt (it is always the served version) and neither
does the plugin (the host/standalone updates it).
**Windows:** the executable needs no Visual C++ Redistributable
(static CRT) and reserves a 32 MiB main-thread stack; audio opens only
after the window is created, so a slow or failing driver shows the
window and a warning instead of closing silently (fixed 2026-12-18,
when installed and portable builds died with a stack overflow before
opening and only `--demo` opened). A radio download error no longer
closes the app either: it becomes a banner warning.

### Live PA
Opens from inside Reborn: **Live PA > Open Live PA** in the top bar
switches internally in the same window/process on desktop, web and
Android — no external binary or separate page needed. **← Reborn**
in the Live PA top strip switches back; both sides keep their state,
and the side you leave stops its transport and releases audio/MIDI.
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
library** lists every map in the GitHub index (206; raw first, being a branch index, jsDelivr
fallback, retries and an on-disk cache for offline use) with search by
name/manufacturer/model and, on each row, name, control count, confidence
(verified/community/unverified), license and credit — the same list and
the same loading as the standalone's Controller window. The desktop
self-update above applies to Live PA the same way.

### Web app
The instrument in the browser (`/web/`), with catalog and radio, save/export of songs. Radio
mode moves to the next song at the loop end even with the browser window in the background
or inactive (a 1s clock drives the switch without depending on screen drawing). No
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
machine plate (KIT 808/KIT 909, wide name), aligned to the machine
plate's width, never covering knobs or labels; the KIT 808/KIT 909
label is laser-engraved into the strip's wood, in uppercase script.
The strip uses the rack border's own wood — the border art itself,
no new grain (change the wood and it follows), at the default finish too. The Pattern
and Mixer plates extend across the strip in their own plate art and
color (following the theme), and Pattern, MIX and effects shift
down aligned in every skin and app. In Classic, the DELAY step display sits in the plate's
printed window, readable over the STEP label. The 808/909 kit list
is the same in the webapp, the APK and the standalone, and shows
only our kits (Black Tie, DnB, Hard Drum & Bass and Especial) from
the kit index — not the mods list — plus the song's current kit so
the bar names what plays. Community and original kits are mods:
they stay in the Mods menu, downloadable when wanted; only our own
mods leave the Mods menu, because they are the kits already, and
every other mod — community, Propellerhead, third-party — stays
there. A GLOB mod outside the collection never banners when the
RKIT resolves on both machines (index pack or local mod): the
banner is only for a machine neither pack nor mod resolves
(gate E-KIT-11). A
song naming a community kit still
resolves — it downloads only that kit's samples on demand, caches
them for offline opening, and without network looks in the installed
mods before falling back to Standard, with an on-screen notice. A
new kit or mod arrives on its own through the online index of the
samples/mods repository, without updating the app. A
non-recrypted variant of the same
name never takes the recrypted one's place. Choosing the same kit again retries
a failed load or download. Switching from a loaded kit to an absent one
applies the new kit as soon as its download lands, on both machines if
both chose it; if the collection index fails, the queue is freed and
choosing the kit again retries the download instead of staying stuck. Every playable mod kit is **voice-mastered**: playable mods were
extracted and measured voice by voice (763 kits of 845 mods; 81 non-playable out), and the `drum-kits/index.json` index in
the samples repository carries gain/high-pass/drive per 808/909 voice; the
selector loads the mastered kit (processed in memory, original file intact,
303s untouched). A new index arrives on its own; offline the cache applies,
and with neither cache nor network the index embedded in the program
(a compact copy of the published one) — the treated kit plays from the
first launch and a network failure never becomes an error banner; the
fetch retries in the background until it lands and replaces the embedded copy.
This holds in every version — standalone, web, Live PA, plugin and APK:
the full catalog loads on open, a missing kit downloads in the
background, a short touch on a kit row chooses it, and the mastered
load never freezes the screen. A listed kit loads from wherever the
catalog found it — the scanned Mods list, the implicit Mods folder or
`ORB_MOD_DIR`, not only the settings/download folders — and a stale
cached collection index forces one fresh fetch instead of failing every
kit. Per-machine kits ride in the RKIT chunk,
which stock ReBirth ignores.
**Sample pack without a mod (18/12):** with the v2 index, each kit
slot also points at the extracted AIFF sample, published sample by
sample on GitHub (`drum-kits/pack/<sha256>.aif`). A song whose kit is
not installed downloads only the samples the machine needs, checks
each size/SHA-256 and caches them
(`~/.cache/reborn-338/drum-kits/pack/`) — downloaded once, it stays
and the next open is offline, with no re-download and no `.rbm` file
needed. This holds in every version: standalone/APK (selector and
song open, disk cache), web (browser Cache API, sample by sample,
without downloading the collection `.rbm`), Live PA (cache first for
the fallback mod too: an already downloaded mod loads directly,
download only when missing) and VST (the pack's raw AIFFs ride in
the project state, like the mod bytes — it reopens offline). The 707
already works this way: sample-by-sample kits from GitHub with a
cache (disk/Cache API), downloaded once and kept.
With no published pack or a failed download, it falls back to the
local/downloaded mod and then to Standard with a warning, as before.
Export never silently delivers Standard instead of a chosen pack:
a pending or failed pack names the kit and stops the export.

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
cutting names. **Auto-update:** on startup, every 6 h of session and
30 min after a check that failed on the network, the APK checks
`android/update.json` (raw first, jsDelivr fallback); a newer version shows
an update prompt and the button opens the latest APK (the `apk-latest`
release) for the system installer to confirm over the current one.
Downloading the APK inside the app and handing the file to the
installer needs a FileProvider + ACTION_VIEW with a content URI on the
APK side (declared pending 2026-12-18; the current hook only opens
URLs). The signing key is always the same (CI secret, never
regenerated), so updates keep songs and settings.

### VST3 suite
Five plugins from one installer: the full rack and four focused singles (303, 808, 909,
Reborn 707). Each single builds only its own machine's engine (the other machines
are silent placeholders, never constructed; a module single keeps the rack engine),
with its dedicated FX and Master; loading a song loads one machine's motor, not the
whole rack's. The Reborn 707 rename keeps the sampler single's class id, so saved
projects still find it. The rack exposes the Mix plus 26 aux outputs besides
it (4 per-device + 22 drum). A single shows only its machine, with a compact transport strip
on top (preview play/stop, tempo, shuffle, mode selector) and no rack leftovers; the picked
303 instance is saved in the state. For one DAW track per
machine, load singles — in Ableton a rack recording collapses to a single clip; Reaper can
separate the rack by MIDI channel. Ableton hides multiple plugin windows by default:
Settings > Plug-Ins > Plug-In Windows — Multiple Plug-In Windows On, Auto-Hide Off.
**Latency reported to the DAW** (automatic compensation, re-reported on toggle):
64-frame block + DW-303 decimator 22.5 samples (303 path only, declared — drums are
not delayed to match, a 22.5-sample/0.51 ms internal skew; a drum/sampler single does
not declare it) + mastering limiter 65 when on + Master Rack vinyl 1024 when an old
song's MRCK chunk or `mr16` automation switches it on (the GUI no longer shows it).
At 44.1 kHz: 87 by default, 152 with mastering, 1111 with vinyl, 1176 with both.
At 48 kHz: 129/200/1244/1315. Aux outputs do not pass the Master Rack/mastering, so
compensating by the Mix hears a drum tap early by the master-path part; the Mix is exact.

### `orb` CLI
`orb render` (song loop to WAV/FLAC/Ogg, far faster than real time), `orb play`, `orb info`
(also `--json`), `orb to-json` / `from-json`, `orb mod` (recrypt, unpack, pack). `orb` itself
uses no audio output, so it runs on servers and in containers. By default `orb render`
composes the same chain the app plays and exports: each machine's kit from RKIT (or the
GLOB mod) treated by voice, the dedicated FX racks and the mastering chunks
(MBUS/MRCK/MSTR/VSTR/BCSH) saved in the song; no chunk means off. `--raw` renders the
bare corpus chain instead. `--master-preset NAME` (hard-techno, techno, drum-and-bass,
liquid-dnb, neurofunk, acid, house, minimal-deep, melodic-techno, hardstyle, trance,
psytrance, electro, dubstep) declares a family starting preset for that one render,
announced on stderr, the song file unchanged; the preset aims at the family target and
the song decides how close it lands. A kit that only exists in the sample pack is not
downloaded by the CLI: pass its `.rbm` with `--mod`/`--mod-dir`.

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
- **Ports**: controllers are recognized directly on every platform, Windows included —
  with "All ports" (the default) every real input port opens and a plugged-in keyboard or
  controller plays at once, hot-plug included; no loopback driver is needed for hardware.
  The virtual "Reborn 338 Virtual In/Out" ports exist only on macOS/Linux, as the
  fallback when no real port is present (software-to-software routing); on Windows that
  routing still needs a loopback driver such as loopMIDI, chosen by name in Options >
  MIDI, and the clock master sends nowhere until a real output port is chosen there.
  A saved port that is absent or renamed falls back to all real ports on Windows (the
  explicit choice stays explicit on macOS/Linux); several ports sharing one name — common
  on Windows — all open, told apart by a ` (2)`, ` (3)` label suffix, in the standalone
  and Live PA alike. A chosen clock output that appears later opens on the re-scan, and
  one that disappears is dropped and retried.

### Controllers: library, scanner and map generator

206 controller maps ship in [`controllers/`](../controllers/README.md), one JSON per device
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
Every map carries a deterministic best patch (10,468 of 19,553 controls bound): curated
bindings stay, unbound controls fill in physical order — both complete 303 rows first, then
tempo/shuffle/master, mixer, drum voices and FX. The BCD3000/BCD2000 recognize straight
into the full Reborn patch (94 controls, 93 bound, KEY is the page setter); `fx.toggle`
alternates its unit per press and `pattern.select` 8–31 picks the pattern directly.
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
nothing downloads twice). A new song or mod in the collection reaches the
catalog by itself within about 15 minutes, with no app update; a new song
in a style folder lists under that style at once. Closing and reopening
the app fetches the fresh index. **File > Open from Collection...** lists the
GitHub tracks with search and style filter; tapping one downloads only
that track and its mod. With unsaved changes, opening from the
collection asks **Save / Discard / Cancel** like File > Open — never an
error telling you to save first: Save writes and then opens the chosen
track, Discard opens it at once, Cancel stays on the current song. In portrait on a phone the window fits the
screen, search full width with the style filter below it.
Collections: [rb-songs](https://github.com/esaaraujo-lab/rb-songs) and
[rb-mods](https://github.com/esaaraujo-lab/rb-mods), forks of pingw33n's originals.

## 8. Installing

From [Releases](https://github.com/esaaraujo-lab/Open-Reborn-338/releases): one universal
macOS `.dmg` (`OpenRB-338-<version>-universal-apple-darwin.dmg`, Intel + Apple silicon in
the same image), one universal Windows NSIS installer (x64 + ARM64), one universal
Linux `.sh` (both AppImages; `chmod +x` and run it) plus tarballs and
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

Collection downloads (song, mod, kit, preset) at a fixed commit go through
the jsDelivr CDN first with raw GitHub as fallback; branch indices and files
(`main`: kits, presets, drum-kits, update) go raw first with jsDelivr as
fallback — the CDN caches a branch for up to 12 h and a stale index hid a
just-published kit (fixed 2026-12-21). Two attempts on each with a
short pause when the network fails midway ("network error"): a large mod
like INFERNALIZER.rbm (5.4 MB) is not lost to a transient failure, and the
error only shows after every attempt. Bytes always check against the index
hash, wherever they came from. A 404 everywhere means the collection
changed; reloading the page resolves it.

**Parity in everything, everywhere it fits**: every function, fix and window behaves the same in standalone,
web, Live PA, VST3 plugins and the Android APK wherever it fits; a fix in
one is a fix in all, in the same phase, with the manual updated.

## 10. Mastering presets

Where: the **Master** menu in the top bar > **Open Master panel...** —
a centered window titled Master (sanitized 17/12/2026: the menu shows
only "Master"; the Vinyl simulation and the rear patch were removed from
the GUI — the 71 style presets already do that job and the rack stays
simple; old songs' `MRCK` fields are neutralized on open, nothing
invisible colors the sound),
presets at the top under **Mastering preset**; the **Our presets
(style)** submenu comes first and **Rack presets (Danubio + famous)**
after it, applying without opening the window — his presets plus the
crossing with famous mastering plugins (Ozone/FabFilter/SSL-Waves/
T-RackS/bx/LANDR-style concepts, our values, nothing copied).

71 mastering presets by style (the original 38 plus transparent/warm/loud variants for 11 styles) (hard techno/schranz, drum and bass and its substyles,
techno, house, acid, trance, trap, hip-hop, lo-fi, synthwave, industrial, gabber and
more), calibrated by measuring the song/mod/kit collections: each preset carries the
full chain (EQ, glue compression, multiband, saturation, clipper, stereo image, true-peak
limiter), a calibrated input gain per style — the raw collection already clips — and
club/streaming ceilings, with per-machine and per-voice (808/909) strips. Presets live in
a live GitHub index, so a new preset appears in the apps without updating the program;
the chosen preset is saved inside the `.rbs` (extra chunk stock ReBirth ignores), so the
song carries its mastered sound with it. Songs saved before mastering open exactly as
before, mastering off.
**Master Rack** (same window, top section; concept by Danubio/deenbee,
GPL-3.0, adapted): a front layer Trim → Sub Clean → 6-band stereo/mid/side
EQ → width/mono bass, before the BCSH bitcrusher and the bus
(saturation/comp/limiter/meter are the bus's, not duplicated). His factory
presets (Console Glue, Acid Club Punch, 90s Warehouse Rave, Wide & Loud,
Clean & Transparent, Warm Analog Tape) and the famous-suite concepts are
the **character** axis; our style presets are the **genre** axis; the
front rack is the third axis. The three are independent and simultaneous
in any order (2026-12-18): choosing a character after a style keeps the
style's EQ/multiband/clip/imager/ceilings and overlays only the
character's glue+saturation (one limiter only, the lower ceiling wins);
switching style reapplies the character stored in the `MRCK` chunk over
the new style; rack bypass does not erase the style. Tweaking the Master
and saving the song saves everything in the `.rbs` (`MRCK` + `MBUS` +
`MSTR`/`VSTR` strips + `BCSH`; stock ReBirth ignores the chunks).
Transparent/Warm/Loud variants derive from each embedded style without
raising the style ceiling (Transparent may lower it). EQ presets (12)
swap only that unit. Strips carry named presets: 12 for each 303 (Clean,
Chicago 86, Acid Bite, Warehouse, Hard Acid, Dub/Deep, Liquid, Neuro,
Trance/Psy, Lo-Fi Tape, Sub Bass, Cutting Lead), per voice BD/SD/CP/hats
of the 808/909 and for the whole 707 in the Master window, under
"Machine channels"/"Voice channels" — they apply to the chosen strip and
save with the song; 808/909 kits already carry per-sample mastering and
707 kits are tuned per lane. Toms/cymbals/707 lanes still have no strip
of their own in the current format (role presets exist in the library,
without a selector). Off = bit-identical original
sound; on saves in the song (`MRCK` chunk, stock ReBirth ignores it).
In the window the rack is complete: band-by-band 6-band EQ (freq/gain/Q/
stereo-mid-side target, cuts), a correlation meter and **24-bit WAV**
export (export menu; `orb render --wav24`). In the VST3, 22 rack
parameters appended after the 417 (ids `mr0..mr21`).
Top bar (17/12/2026): File, Master, Live PA (one click, inside Reborn)
and Help on the left, status on the right. Live PA is out of the Android
APK (menu hidden and command blocked there; desktop/web keep it).
808/909 kit list: tap the kit name or the wooden strip (or the arrows/V)
to open it; scrolling the list with a finger and lifting keeps it open at
the scrolled page — a tap on a row chooses. The choice applies in the
same frame (status "Loading/Downloading kit..." at once), the downloaded
kit applies over the kit already playing, and the sound swaps when it
lands; parity standalone/web/Live/plugin/APK.
DW-303 on the web runs at 2x oversampling (macOS/Linux realtime and plugin/export keep 4x; Windows realtime is capped at 2x) with
256-frame worklet calls, so the web app does not stutter, with or without
DW checked.
In **Live PA**, the top drawer carries the desk texture and **1 Master
Rack on the sum** of both instances (factory preset or off; native — on
the web the sum rack does not sound yet).

## 11. This manual

This is the complete operation manual for the standalone, Live PA, plugins and web app.
Standing rule (2026-12-14): every deploy that adds or changes a user-facing function
updates this manual in the same phase, in both repositories (Portuguese in the
development repository, English here), before the deploy is reported done.

## 12. Credits

OpenRB-338 by **pingw33n** (engine, UI, formats, original site, rb-songs/rb-mods
collections); continuation by **Black Tie**; nice-plug and egui frameworks;
Desk texture and Master Rack: concept by Danubio (deenbee/OpenRB-338-F38). Mixxx as behavioural reference (reimplemented, no code copied); DW-303 by mo0kid audited as
reference only. Full credits in the [README](../README.md#credits). ReBirth RB-338 is a
trademark of Reason Studios; this project is not affiliated with or endorsed by them or by
Roland. GPL-3.0-only.


Desk Texture (View menu): Fine, Coarse, Brushed, Carbon, Dots or Clean around the rack, any theme (concept by Danubio/deenbee, GPL-3.0; Houndstooth excluded).
