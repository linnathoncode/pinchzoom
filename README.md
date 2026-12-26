# pinchzoom

Hold your shortcut keys and scroll to zoom the whole Windows screen around your cursor, like macOS accessibility zoom or a touchpad pinch.

**[Download latest release (pinchzoom.exe)](https://github.com/linnathoncode/pinchzoom/releases/latest)**

![pinchzoom settings](assets/screenshot.png)

## Controls

- **Zoom in / out:** `Ctrl + Alt + Scroll wheel` (or switch to `Numpad + / -` in settings)
- **Reset zoom:** `Ctrl + Alt + Middle click` (or `Numpad *`)
- **Custom modifiers:** click the shortcut card or pick `Custom` to record any combination of `Ctrl`, `Alt`, `Shift`, and `Win`
- **Follow mouse:** pans the zoomed view with your cursor when on, or locks the focal point in place when off
- **Tray app:** runs in the system tray; click the icon or launch the exe again to open settings, or pass `--background` to start hidden
- **Touchpad pinch apps:** on supported Windows 11 builds, open an app and check it under **Touchpad pinch apps** in the tray menu. The zoom shortcut sends a native pinch to the selected app under the pointer. Unchecked apps use desktop zoom. If desktop zoom is already active, reset it before using native pinch. Native pinch depends on the app's gesture support. The reset shortcut and **Follow mouse** apply to desktop zoom.
- **Updates:** once a day it asks GitHub whether a newer release is out. If so, **Update** shows in the menu under the app icon at the top left of the settings and in the tray menu, and opens the release page.

## Lightweight by design

Written in Rust directly against Win32, GDI+, DWM, and the Windows Magnification API (`Magnification.dll`) with zero external crates:

- ~500 KB standalone executable (most of it is the bundled Inter and Martian Mono fonts)
- ~2 to 6 MB private RAM
- 0% idle CPU when zoomed out to 100%

## Build

Requires Windows and the Rust MSVC toolchain:

```powershell
cargo build --release
```

The compiled binary is at `target\release\pinchzoom.exe`.
