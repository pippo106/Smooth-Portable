# Smooth Portable

An unofficial Windows 11 fork of [Smooth v0.5.0 by fursonek and contributors](https://github.com/fursonek/smooth/tree/v0.5.0). This native Rust desktop shell brings apps, media controls and system stats together on a floating bar.

![Original Smooth interface in dark mode, shown for reference](docs/images/dark.jpg)

*Upstream screenshot. The portable edition changes the settings and integrations.*

## Try it alongside Windows

Download **smooth.exe** from [Releases](../../releases) and put it in a writable folder outside cloud sync. In PowerShell, open that folder and run:

```powershell
.\smooth.exe --try
```

Trial mode leaves the Windows taskbar visible. Quit the trial before launching normally. Normal mode replaces the taskbar and uses keyboard hooks for shortcuts. A helper process restores the taskbar on exit. Use these commands to quit or recover the taskbar:

```powershell
.\smooth.exe --quit
.\smooth.exe --restore
```

## Portable changes · 27 December 2026

| Feature | Upstream 0.5.0 | Portable |
| --- | --- | --- |
| Installation | Optional installer and startup registration | Run from a writable folder |
| Updates | Built-in update checks | Manual releases only |
| Data | Local app data by default | SmoothData beside the executable by default |
| Clipboard | Separate limits for pictures and other items | 50 total, including pins, with 24-hour expiry |
| Integrations | GitHub contributions and AI usage | Account readers disabled |

Screen-time recording and notification code detection default to off. Some unused settings and labels from upstream may remain.

**Clipboard privacy.** History starts on. Turn off **Settings → Privacy → Remember what I copy** to pause recording. Use **Home → Stash → Clear everything** to remove saved items, including pins. The app checks expiry every minute and at startup. Expired data may remain on disk while the app is closed. Clipboard data is stored locally without app-level encryption. Sensitive content can be captured when the sending app omits exclusion flags. Avoid sharing SmoothData. Weather and calendar feeds can make network requests when configured.

## Build from source

Use Windows x64, stable Rust with the MSVC target (1.90 or newer), Visual Studio C++ Build Tools and the Windows SDK.

```powershell
cargo test --locked -p smooth-core --lib
cargo check --locked --workspace --all-targets
cargo build --locked --release -p smooth-shell --bin smooth
```

The default output is `target/release/smooth.exe`. Releases are unsigned. Keep Windows security protections enabled. Report detections with the release version and file hash, without any private paths or clipboard data.

## License and credits

This fork retains the [GNU GPL v3](LICENSE) (GPL-3.0-only) and upstream copyright notices. Original design, screenshots and code by Smooth contributors. Changes include the portable data path, clipboard retention, privacy controls, removal of automatic installation and update functions, documentation and CI. See [upstream history](CHANGELOG.md) for the original project's changes.
