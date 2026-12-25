# Choutes apps

ChoutesOS's own small apps, in one repo: Task Manager, Calendar, Clock,
Scan, the graphics card panel, Control Panel, Registry Editor, the screen
sharing backend, and the names and icons given to the stock apps of the
desktop. The folders marked NOT_WRITTEN_YET in `CMakeLists.txt` are apps
still to come.

`packaging/PKGBUILD` makes one package per app. Each app
has its own folder; `tests/` holds the checks that cover all of them.

## Build

    cmake -S . -B build -G Ninja -DBUILD_TESTING=ON
    cmake --build build

Needs Qt 6, KDE Frameworks 6 and the Plasma 6 development packages.

## Test

    ctest --test-dir build --output-on-failure

To build the packages: `cd packaging && makepkg -s`. The version is in
`VERSION`; `pkgver` in the PKGBUILD must match it.

The app windows are drawn with `org.choutes.ui`, from the `choutes-ui`
package (repository `ChoutesOS/ui`).

## License

GPL-3.0-or-later (`LICENSE`). Some files carry LGPL-2.1-or-later or CC0,
as their header says; the texts are in `LICENSES/`. See `CREDITS.md`.

## Links

- Website: https://choutes.com
