#!/usr/bin/env python3
"""A package whose QML imports org.choutes.ui depends on choutes-ui, which
ships that module: without it the window never loads.

    python3 tests/test_style_depends.py
"""
import pathlib
import re
import sys
import unittest

REPO = pathlib.Path(__file__).resolve().parent.parent
APP = re.compile(r"^choutes_add_app\((\w+)\s+PACKAGE\s+([\w.-]+)(?![^)]*NOT_WRITTEN_YET)", re.M)
EXTRA = {"portal": "xdg-desktop-portal-choutes"}


def depends(package):
    pkgbuild = (REPO / "packaging" / "PKGBUILD").read_text()
    body = re.search(rf"^package_{re.escape(package)}\(\) {{\n(.*?)^}}", pkgbuild, re.M | re.S)
    if not body:
        return ""
    m = re.search(r"^\s*depends=\((.*?)\)", body.group(1), re.M | re.S)
    if not m:
        return ""
    # "${_qml[@]}" stands for the list every window needs
    shared = re.search(r"^_qml=\((.*?)\)", pkgbuild, re.M | re.S)
    return m.group(1).replace('"${_qml[@]}"', shared.group(1) if shared else "")


class StyleDepends(unittest.TestCase):
    def test_apps_using_the_style_depend_on_it(self):
        folders = dict(APP.findall((REPO / "CMakeLists.txt").read_text()))
        folders.update(EXTRA)
        self.assertIn("taskmanager", folders)
        missing = []
        for folder, package in sorted(folders.items()):
            uses = any("import org.choutes.ui" in q.read_text() for q in (REPO / folder).rglob("*.qml")
                       if "tests" not in q.relative_to(REPO).parts)
            if uses and not re.search(r"'choutes-ui'", depends(package)):
                missing.append(package)
        self.assertEqual(missing, [])


if __name__ == "__main__":
    sys.exit(unittest.main())
