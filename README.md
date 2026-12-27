# PawDeck  ·  Chen

A Rust desktop overlay for one seven-key IIDX or BMS player, with a separate transparent OBS view. Chen faces the controller. In 1P her left hand scratches on the viewer’s right. K1 is the rightmost white key from the viewer’s side. Use 2P for Chen’s right-hand platter. The four white keys stay closest to her.

![Chen playing the seven-key controller](Chen.gif)

[Download the latest Windows or Linux release](https://github.com/acrawford0000/IIDX-Controller/releases/latest)

## First run

- **Windows x64** — Extract the whole ZIP and launch pawdeck.exe. Keep SDL2.dll beside it. The executable is unsigned.
- **Linux x86-64** — Extract the archive and run `./pawdeck` from a graphical session. The supplied build needs glibc 2.35 or newer, SDL2, OpenGL/EGL and the desktop’s Wayland or X11 libraries. For Debian 12 or Ubuntu 24.04, install missing runtime packages with `sudo apt install libsdl2-2.0-0 libegl1 libgl1 libwayland-client0 libxkbcommon0 libxkbcommon-x11-0`. Run the app as your regular user.
- It starts with a simulated rhythm. Right-click → **Controller & OBS…** or press **F1**. Choose **Keyboard · focused window** to try Z S X D C F V for lanes 1–7 and A / G for scratch. Close setup and hold a chord while alternating A and G.
- Drag the artwork to move. Drag a corner to resize, or right-click and choose a width. The drawing grows to fit while preserving its proportions. Escape closes setup. Right-click → **Quit** exits.

## Connect a controller

1. Choose the PC joystick mode supported by your game and controller. Close setup utilities that take exclusive device access. Select the device by name in PawDeck. Plugging in later is supported. If two controllers share a GUID, check their numbered order after reconnecting.
2. Click **K1**, press and release the first white key, then repeat through **K7** in playing order. Right-click a binding to clear. The live display uses zero-based button numbers. Hat directions start at 256 in up, right, down, left order. The defaults assume buttons 0–6 and axis 0. Verify them.
3. **Rotating axis** — Turn the platter slowly and select the axis whose number changes. The app handles signed 16-bit wraparound. Increase Threshold for drift or lower it for missed slow movement. Speed changes the visual rotation. Reverse flips direction.
4. **Centered axis** — For a direction signal that returns to zero, enable Centered axis. Start with a threshold around 8000. **Two buttons or a hat** — Select Digital only and bind CCW and CW independently. If the controller reports both digital and analog scratch, clear the unused bindings.
5. **Keyboard mode** — On Windows choose Keyboard · background. On Linux choose the readable input device shown with its /dev/input/event path. Use the same binding procedure. Linux needs read permission for that specific event device. Ask the system administrator for a device-specific seat rule if needed. Avoid granting access to every keyboard. The focused test keyboard needs no special permissions.
6. Settings save in %APPDATA%/PawDeck/settings.json or $XDG_CONFIG_HOME/PawDeck/settings.json (normally ~/.config/PawDeck/settings.json). Switch back to Demo rhythm to stop monitoring the selected input. The background keyboard mode is opt-in and the choice persists. Avoid binding sensitive shortcuts. Raw typing is never written to a log.

A simultaneous chord lights and depresses every held key. The lower seven lamps remain visible under the sleeves. Each hand follows the newest hit in its half. While scratching, the free hand tracks all lanes. Short taps remain visible for about 54 ms after release and the scratch pose holds for 115 ms after motion.

## Stream and pin

With PawDeck running, add a Browser Source in OBS and paste **http://127.0.0.1:27879/** as the URL. Leave Local file off. Use **1600 × 960**, optionally at 60 FPS. The page is transparent and excludes setup, window controls and desktop hints. Refresh the source if OBS started before the app. One instance can serve the port at a time. The local server serves artwork and drawing commands on loopback. Other local processes can observe the animation.

On Windows right-click → **Always on top**. Borderless games work best. Exclusive fullscreen may cover ordinary windows. Native Wayland gives the compositor control of stacking. On KDE Plasma use a window rule with Detect Window Properties, choose PawDeck and set **Keep above**. For other compositors use their own pinning policy if available. The app ID is pawdeck and the title is PawDeck. The OBS source works independently of stacking.

## Compatibility and limits

The input worker polls SDL2 joysticks separately from the renderer and consumes queued button presses. Ordinary buttons, hats, rotary axes, centered axes and keyboard output are supported. The mapper uses one input source at a time. Mouse-only platters, split keyboard-plus-joystick sources, double play, controller lighting and proprietary USB protocols are outside this version. Try an alternative controller firmware mode if available. No game memory access, input injection or device grabbing is needed.

The Windows build and loopback page were run on Windows. Tests include a virtual SDL joystick with multiple buttons, hat and axis, both deck layouts, scratch with a full chord, wraparound, jitter and release. Linux was cross-compiled and inspected, without a live compositor test. No physical IIDX hardware was available. Actual device modes and simultaneous game access need verification on your setup.

## Build from source

Use current stable Rust with Cargo. On Windows x64 install the MSVC C++ build tools and run `./build-windows.ps1` in PowerShell. It downloads the official SDL2 development archive and checks its SHA-256. On Debian or Ubuntu install `build-essential pkg-config libsdl2-dev libwayland-dev libxkbcommon-dev libegl1-mesa-dev libgl1-mesa-dev`. Run `cargo test --release --locked` then `cargo build --release --locked`. The executable is in target/release. The layered SVG art is embedded at build time.

## Design references

- [GAMO2 PHOENIXWAN](https://www.gamo2.com/en/product/phoenixwan/) and [arcin-infinitas firmware](https://github.com/kinetic-flow/arcin-infinitas) document different operating modes. These informed the mapper and do not certify individual controllers.
- [SDL joystick axes](https://wiki.libsdl.org/SDL2/SDL_JoystickGetAxis), [background events](https://wiki.libsdl.org/SDL2/SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS), [Windows key state](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-getasynckeystate) and [Linux input events](https://docs.kernel.org/input/event-codes.html) describe the underlying inputs.
- [Nuklear](https://github.com/Immediate-Mode-UI/Nuklear) leaves window integration to its host. Here eframe supplies the Rust window and rendering integration. See [winit window levels](https://docs.rs/winit/latest/winit/window/enum.WindowLevel.html), [KWin rules](https://docs.kde.org/stable_kf6/en/kwin/kcontrol/windowspecific/attributes.html) and [OBS Browser Source](https://obsproject.com/kb/Browser-Source).

Fan-made chibi artwork based on the supplied Chen reference. Chen is a Touhou Project character by ZUN / Team Shanghai Alice. PawDeck is an unofficial fan project.

