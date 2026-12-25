# Credits

ChoutesOS apps is based on the open-source `apps` project of Raye Linux:
https://github.com/Raye-Linux/apps

Original work: copyright 2026 Raye Linux (techoraye and contributors).
License: GPL-3.0-or-later; some files LGPL-2.1-or-later or CC0-1.0, as their headers say. The license texts are in `LICENSE`, `LICENSES/`.
The copyright lines at the top of each source file are kept as they were.

## Changes made by ChoutesOS

Modified by ChoutesOS on 25 December 2026:

- Renamed everything to ChoutesOS: package names, paths, identifiers and texts.
- Replaced the old packaging with packaging/PKGBUILD: one package per app, split by CMake component.
- The version comes from the VERSION file.
- The stock app names are refreshed by a pacman hook.
- Registry Editor reads pacman's database to find files a package keeps on update, and hides .pacnew, .pacsave and .pacorig files.
- The windows depend on choutes-ui for the org.choutes.ui module.

ChoutesOS's changes are released under the same license as the original work.
