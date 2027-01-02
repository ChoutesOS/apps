<p align="center">
  <img src="https://raw.githubusercontent.com/ChoutesOS/.github/main/assets/banner.png" alt="ChoutesOS" width="100%">
</p>

<p align="center">
  <a href="https://choutes.com">Website</a> &nbsp;&middot;&nbsp;
  <a href="https://choutes.com/download.html">Download</a> &nbsp;&middot;&nbsp;
  <a href="https://help.choutes.com">Help Center</a> &nbsp;&middot;&nbsp;
  <a href="https://blog.choutes.com">News</a> &nbsp;&middot;&nbsp;
  <a href="https://discord.gg/nYdsKv7Fra">Discord</a> &nbsp;&middot;&nbsp;
  <a href="https://www.youtube.com/@ChoutesOS">YouTube</a> &nbsp;&middot;&nbsp;
  <a href="https://www.facebook.com/ChoutesOS">Facebook</a> &nbsp;&middot;&nbsp;
  <a href="https://www.tiktok.com/@choutesproject">TikTok</a> &nbsp;&middot;&nbsp;
  <a href="https://choutes.com/donate.html">Donate</a>
</p>

# ChoutesOS apps

ChoutesOS's own smaller apps, in one repository: Task Manager (Ctrl+Shift+Esc), Calendar, Clock, Scan, the graphics card panel, Control Panel and Registry Editor (familiar Windows-style views of the system settings), the screen sharing backend, and the names and icons of the desktop's built-in apps. Each app has its own folder, and `packaging/PKGBUILD` makes one package per app.

The app windows are drawn with `org.choutes.ui` from [ChoutesOS/ui](https://github.com/ChoutesOS/ui).

## Build

```
cmake -S . -B build -G Ninja -DBUILD_TESTING=ON
cmake --build build
```

Needs Qt 6 and the KDE Frameworks 6 development packages, and Rust for Scan. The folders marked `NOT_WRITTEN_YET` in `CMakeLists.txt` are apps still to come.

## Test

```
ctest --test-dir build --output-on-failure
```

`tests/` holds the checks for every app.

## Package

```
cd packaging && makepkg -s
```

The version is in `VERSION`, and `pkgver` in the PKGBUILD must match it.

## Help and bug reports

Ask on the [ChoutesOS Discord server](https://discord.gg/nYdsKv7Fra) or open an issue in this repository. To report a security problem, follow the [security policy](https://github.com/ChoutesOS/.github/blob/main/SECURITY.md). You can also write to me at [admin@choutes.com](mailto:admin@choutes.com).

## License

GPL-3.0-or-later ([LICENSE](LICENSE)). Some files carry LGPL-2.1-or-later or CC0, as their header says; the texts are in `LICENSES/`. Credits for the original work are in [CREDITS.md](CREDITS.md).

---

<sub>ChoutesOS is developed by Wafiq (Choutes Project) in Malaysia. The ChoutesOS name, logo and artwork are not covered by the license of this repository.</sub>
