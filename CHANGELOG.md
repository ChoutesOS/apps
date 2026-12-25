# Changelog

## 2026.12.25

- First ChoutesOS release of ChoutesOS apps.
- Renamed everything to ChoutesOS: package names, paths, identifiers and texts.
- Replaced the old packaging with packaging/PKGBUILD: one package per app, split by CMake component.
- The version comes from the VERSION file.
- The stock app names are refreshed by a pacman hook.
- Registry Editor reads pacman's database to find files a package keeps on update, and hides .pacnew, .pacsave and .pacorig files.
- The windows depend on choutes-ui for the org.choutes.ui module.
