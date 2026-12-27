# PawDeck  ·  Chen

A Rust desktop overlay for IIDX, BMS, osu!mania and O2Jam, with a separate OBS view. Chen faces the controller. In 1P her left hand scratches on the viewer’s right. K1 is the rightmost white key from the viewer’s side. Use 2P for Chen’s right-hand platter. The four white keys stay closest to her.

![Chen playing the seven-key controller](Chen.gif)

[Download the latest Windows or Linux release](https://github.com/acrawford0000/IIDX-Controller/releases/latest)

## First run

- **Windows x64** — Extract the whole ZIP and launch pawdeck.exe. Keep SDL2.dll beside it. The executable is unsigned.
- **Linux x86-64** — Extract the archive and run `./pawdeck` from a graphical session. The supplied build needs glibc 2.35 or newer, SDL2 and the desktop’s Wayland or X11 libraries. For Debian 12 or Ubuntu 24.04, install missing runtime packages with `sudo apt install libsdl2-2.0-0 libwayland-client0 libxkbcommon0 libxkbcommon-x11-0`. Run the app as your regular user.
- It starts with a simulated rhythm. Right-click → **Controller & OBS…** or press **F1**. Choose **Keyboard · focused window** to try Z S X D C F V for lanes 1–7 and A / G for scratch. Close setup and hold a chord while alternating A and G.
- Drag the artwork to move. Drag a corner to resize, or right-click and choose a width. The drawing grows to fit while preserving its proportions. Escape closes setup. Right-click → **Quit** exits.

## Choose a controller

Right-click → **Layout** or press **F1** and use the top dropdown. K1 is always on Chen’s left (viewer’s right). The straight key boxes have no platter. Each device remembers separate bindings for each layout. All osu!mania keycaps are white at rest and light up mint when pressed. O2Jam and IIDX retain their contrasting keycaps.

**Change bindings** — Press F1 and select a layout and input source. Click a lane or scratch button, then press its new key or controller button. Click again to cancel, right-click to clear, or use **Reset bindings** for this layout and source. Changes save automatically. The focused keyboard uses physical keys, with F1 and Escape reserved for setup. The following presets use US keyboard positions.

| Layout | Keyboard preset from Chen’s left to right |
| --- | --- |
| IIDX / BMS | Z S X D C F V with A and G for scratch |
| osu!mania 1K | Space |
| osu!mania 2K | F J |
| osu!mania 3K | F Space J |
| osu!mania 4K | D F J K |
| osu!mania 5K | D F Space J K |
| osu!mania 6K | S D F J K L |
| osu!mania 7K | S D F Space J K L |
| O2Jam 7K | S D F **Space** J K L with a wide center key closer to Chen |

These are PawDeck presets. Match the bindings to your game. On upgrade, refresh any existing OBS Browser Source to load the new artwork.

## Background color

Right-click the artwork and select **Background color…**. Pick a color or enter RGB values to switch to a solid background. Check **Transparent** to clear the background. Uncheck it to restore your last color. Both views update live, and PawDeck remembers your selection. Existing installations start transparent. If upgrading from 0.1.0, refresh the OBS Browser Source once.

## Connect a controller

1. Choose the PC joystick mode supported by your game and controller. Close setup utilities that take exclusive device access. Select the device by name in PawDeck. Plugging in later is supported. If two controllers share a GUID, check their numbered order after reconnecting.
2. Click **K1**, press and release the first white key, then repeat through **K7** in playing order. Right-click a binding to clear. The live display uses zero-based button numbers. Hat directions start at 256 in up, right, down, left order. The defaults assume buttons 0–6 and axis 0. Verify them.
3. **Rotating axis** — Turn the platter slowly and select the axis whose number changes. The app handles signed 16-bit wraparound. Increase Threshold for drift or lower it for missed slow movement. Speed changes the visual rotation. Reverse flips direction.
4. **Centered axis** — For a direction signal that returns to zero, enable Centered axis. Start with a threshold around 8000. **Two buttons or a hat** — Select Digital only and bind CCW and CW independently. If the controller reports both digital and analog scratch, clear the unused bindings.
5. **Keyboard mode** — Use **Keyboard · focused window** to test keys in PawDeck itself. To switch to your game, first select **Keyboard · background** on Windows or a Linux background option below. Bindings are saved independently for each source.
6. Settings save in %APPDATA%/PawDeck/settings.json or $XDG_CONFIG_HOME/PawDeck/settings.json (normally ~/.config/PawDeck/settings.json). Set PAWDECK_CONFIG to an absolute JSON file path to use a separate settings file. Switch back to Demo rhythm to stop monitoring the selected input. The background keyboard mode is opt-in and the choice persists. Avoid binding sensitive shortcuts. Raw typing is never written to a log.

A simultaneous chord lights and depresses every held key. The lower seven lamps remain visible under the sleeves. Each hand follows the newest hit in its half. While scratching, the free hand tracks all lanes. Short taps remain visible for about 54 ms after release and the scratch pose holds for 115 ms after motion.

## Linux keyboard setup

For an actual joystick such as **PowerA Controller INF&BMS #1**, select the controller directly. SDL processes its input in the background. If a controller emulates a keyboard or you play on a keyboard, choose one of the following in F1.

### Native Wayland

1. Press **F1** and click **Use Keyboard** for the suggested device, or choose **Keyboard · name · eventN** in the input list. Select the physical keyboard you play on. Use **Other keys** for specialized keypads. PawDeck prioritizes full keyboards and distinguishes multiple interfaces on the same device. It opens only the selected keyboard, read-only, without grabbing it. Neither X11 nor XWayland is required.
2. If you see **Permission denied**, check that the keyboard name and event number match using `ls -l /dev/input/by-id/*-event-kbd` or `cat /proc/bus/input/devices`. If you agree to the access described below, click **Copy keyboard permission command**, review it, and run it in your terminal. The button only copies text. The command requires the ACL utilities and administrator authorization. You can also ask your administrator for a device-specific seat rule. PawDeck retries automatically.
3. Tap a mapped key, release it, switch to the game and tap again. Return to setup. **Passed** means a new mapped hit arrived while the overlay was unfocused. **Input received but no lane matched** means you should rebind the lanes on this source. If you see **No keys detected**, try the other keyboard interface or check for a remapper grabbing the device. **Reset input test** clears test indicators. The test stores flags in memory, with no typed text or key history.
4. If the input test passes but you cannot see the desktop overlay above the game, check the compositor’s window rules or OBS source below.

### Optional X11 support

**Keyboard · X11 / XWayland games only** appears when DISPLAY is available. Like [JKPS](https://github.com/Tonetfal/JKPS/blob/main/Source/LogKey.cpp) with [SFML](https://github.com/SFML/SFML/blob/2.6.x/src/SFML/Window/Unix/KeyboardImpl.cpp), this checks X server key state. The compositor can restrict which keys XWayland receives. Use the direct device for native Wayland.

### Device permission

Raw device access can reveal all keys from that keyboard to processes with permission. Avoid running PawDeck as root or granting blanket access to all input devices. If you control the machine and choose a temporary ACL, use `sudo setfacl -m "u:$USER:r" /dev/input/eventN` with the verified node number. This grant lasts until removed or the device node is recreated. To remove a new grant, switch away from that input in PawDeck and run `sudo setfacl -x "u:$USER" /dev/input/eventN` on the same node. Event numbers can change after reconnecting.

## Stream and pin

With PawDeck running, add a Browser Source in OBS and paste **http://127.0.0.1:27879/** as the URL. Leave Local file off. Use **1600 × 960**, optionally at 60 FPS. The page follows the background setting and excludes setup, window controls and desktop hints. Refresh the source if OBS started before the app. One instance can serve the port at a time. Set PAWDECK_OBS_PORT to another available port for a second instance. Use Copy URL in setup. The local server serves artwork and drawing commands on loopback. Other local processes can observe the animation.

On Windows right-click → **Always on top**. Borderless games work best. Exclusive fullscreen may cover ordinary windows. Native Wayland gives the compositor control of stacking. On KDE Plasma use a window rule with Detect Window Properties, choose PawDeck and set **Keep above**. For other compositors use their own pinning policy if available. The app ID is pawdeck and the title is PawDeck. The OBS source works independently of stacking.

## Compatibility and limits

The input worker polls SDL2 joysticks separately from the renderer and consumes queued button presses. Ordinary buttons, hats, rotary axes, centered axes and keyboard output are supported. The mapper uses one input source at a time. Mouse-only platters, split keyboard-plus-joystick sources, double play, controller lighting and proprietary USB protocols are outside this version. Try an alternative controller firmware mode if available. No game memory access, input injection or device grabbing is needed.

The Windows build and loopback page were run on Windows. Tests include a virtual SDL joystick with multiple buttons, hat and axis, both deck layouts, scratch with a full chord, wraparound, jitter and release. The Linux build was tested under Weston in a virtual machine with X11 disabled, an unprivileged user and an emulated keyboard. It recovered from a denied device after read access was granted and reported subsequent chords through the OBS feed. No physical IIDX hardware was available. Actual device modes and simultaneous game access need verification on your setup.

## Memory and CPU check

The desktop uses a software renderer with transparent buffers. Sprite PNGs and the OBS page are generated at compile time. The window caches scaled sprites, drops the unused deck, and skips unchanged frames.

Run the bundled Python 3.11+ script from the extracted folder. It uses only the standard library, runs a fresh demo with temporary settings, then stops that demo. Use python3 on Linux or py on Windows.

```sh
python3 benchmark.py
python3 benchmark.py --pid 1234 --seconds 30
python3 benchmark.py --seconds 30 ./old/pawdeck ./new/pawdeck --json
```

PID mode observes a running process without closing it. Each result gives mean resident memory (Windows working set), lifetime peak, change during sampling and CPU as a percentage of one logical core. Compare identical window sizes, scaling and workloads. The default warmup is three seconds. On Wayland keep the window visible. The separate OBS browser process is excluded.

## Build from source

Use Rust 1.92 or newer with Cargo. On Windows x64 install the MSVC C++ build tools and run `./build-windows.ps1` in PowerShell. It downloads the official SDL2 development archive and checks its SHA-256. On Debian or Ubuntu install `build-essential pkg-config libsdl2-dev libwayland-dev libxkbcommon-dev libegl1-mesa-dev libgl1-mesa-dev`. Run `cargo test --release --locked` then `cargo build --release --locked`. The executable is in target/release. The layered SVG art is embedded at build time.

## Build and publish a release

Run `release.py` on Windows x64 with Python 3.11+, Git, stable Rust MSVC, rustfmt, Clippy and the MSVC C++ tools. Install the Linux target once with `rustup target add x86_64-unknown-linux-gnu`. The script downloads checksum-pinned SDL2 and Debian 12 build inputs. It runs formatting, lint and test checks, builds both binaries, packages the committed source and generates SHA-256 checksums.

1. Update the version in Cargo.toml, run `cargo check` to refresh Cargo.lock and commit your changes. Keep the checkout clean.
2. Run `py -3.12 release.py` to build locally. Inspect `target/dist/vX.Y.Z/` (or the equivalent under CARGO_TARGET_DIR).
3. Push the tested commit to main. With GitHub CLI authenticated, run `py -3.12 release.py --publish` to rebuild and publish to acrawford0000/IIDX-Controller. Add `--notes path/to/notes.md` for custom notes. The script checks remote main, refuses existing tags and verifies the uploaded asset digests.

## Design references

- [GAMO2 PHOENIXWAN](https://www.gamo2.com/en/product/phoenixwan/) and [arcin-infinitas firmware](https://github.com/kinetic-flow/arcin-infinitas) document different operating modes. These informed the mapper and do not certify individual controllers.
- [SDL joystick axes](https://wiki.libsdl.org/SDL2/SDL_JoystickGetAxis), [background events](https://wiki.libsdl.org/SDL2/SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS), [Windows key state](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getasynckeystate) and [Linux input events](https://docs.kernel.org/input/event-codes.html) describe the underlying inputs.
- [Nuklear](https://github.com/Immediate-Mode-UI/Nuklear) leaves window integration to its host. PawDeck uses winit, egui and an alpha-capable software buffer. See [winit window levels](https://docs.rs/winit/latest/winit/window/enum.WindowLevel.html), [KWin rules](https://docs.kde.org/stable_kf6/en/kwin/kcontrol/windowspecific/attributes.html) and [OBS Browser Source](https://obsproject.com/kb/Browser-Source).

Fan-made chibi artwork based on the supplied Chen reference. Chen is a Touhou Project character by ZUN / Team Shanghai Alice. PawDeck is an unofficial fan project.

