# Credits

ChoutesOS apps is based on the open-source `apps` project by techoraye.

Original work: copyright 2026 techoraye and contributors.
License: GPL-3.0-or-later; some files LGPL-2.1-or-later or CC0-1.0, as their headers say. The license texts are in `LICENSE`, `LICENSES/`.
The copyright lines at the top of each source file name the same authors.

## Changes made by ChoutesOS

Modified by ChoutesOS on 25 December 2026:

- Renamed everything to ChoutesOS: package names, paths, identifiers and texts.
- Replaced the old packaging with packaging/PKGBUILD: one package per app, split by CMake component.
- The version comes from the VERSION file.
- The stock app names are refreshed by a pacman hook.
- Registry Editor reads pacman's database to find files a package keeps on update, and hides .pacnew, .pacsave and .pacorig files.
- The windows depend on choutes-ui for the org.choutes.ui module.

Modified by ChoutesOS on 2 January 2027:

- Scan is rewritten in Rust. It is built with these Rust libraries, all under MIT or Apache-2.0: cxx, cxx-qt, cxx-qt-lib, cxx-qt-lib-extras, flate2, image, pdf-writer, png, rustix and tempfile.

ChoutesOS's changes are released under the same license as the original work.
