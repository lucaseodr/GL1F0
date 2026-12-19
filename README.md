![GL1F0](docs/banner.png)

# GL1F0 Studio

**Animated ASCII wallpapers for Windows x64.** A native Rust desktop player, a media converter and a local MCP server. Available in English, Brazilian Portuguese and Spanish.

[Download for Windows](https://github.com/lucaseodr/GL1F0/releases/latest) · [Português](README.pt-BR.md) · [User guide (PT-BR)](docs/studio.md) · [Changelog](CHANGELOG.md)

![GL1F0's scene library and live preview](docs/Library.png)

## Choose a wallpaper

The app follows your Windows display language, with English as the fallback. Change it instantly in **Preferences → Language**. The installer has its own language selector.

Select a monitor in **Library**, choose one of 17 built-in scenes, then click **Apply to display**. Pick **Panorama** to span displays. Use the tray icon to reopen or quit the player.

- Six Seven and Ronin are embedded ASCII scenes by Lucas Reis. Six Seven plays the nine-frame summoning loop. In Ronin, only the leaves move.
- Set speed, color, glyphs and frame rate per display. Schedule playlists or switch scenes at random.
- Convert an image, GIF or video into ASCII. Use **Studio** to combine layers and keyframes.
- Enable audio response or pointer effects. Playback runs offline. The optional converter can use an AI provider you configure.
- Use Direct3D 11 or the GDI fallback. A 1080p frame at the small character size carries 320 × 120 cells, one packed 32-bit word per cell.

## Install or run from a folder

| Download | How to use it |
| --- | --- |
| `setup-x64.exe` | Choose the application and data folders separately. Use the Start menu to launch Studio. Uninstalling keeps the data folder. |
| `windows-x64.zip` | Extract the entire archive into a writable directory. Run `GL1F0-Studio.exe`. Keep the companion executables with the player. |

Before updating, quit GL1F0 from the tray and close connected MCP clients. Keep the existing data folder to reuse your work. Changing the path leaves your previous data in place. The installer can copy projects and wallpapers from a portable folder. [Portable update instructions](docs/portable.txt).

## Build on Windows

Install stable Rust for `x86_64-pc-windows-msvc`, Visual Studio C++ Build Tools and the Windows SDK.

```powershell
cargo build --release --locked --workspace --all-features
.\target\release\glifo.exe
```

To automate a project, point an MCP client at `glifo-mcp.exe` using stdio. Use `--workspace <folder>` to restrict the server to a dedicated project directory. [Tools and setup](docs/studio.md).

[Code signing policy](SECURITY.md#code-signing-policy) · [Privacy policy](SECURITY.md#privacy-policy) · [Contributing and packaging](CONTRIBUTING.md) · [Report a vulnerability](SECURITY.md)

Copyright © 2026 Lucas Reis - lucaseodr · [GPL-3.0-only](LICENSE) · [Credits](COPYRIGHT)
