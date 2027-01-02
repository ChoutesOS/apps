// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    println!("cargo::rerun-if-changed=../VERSION");
    let version = std::fs::read_to_string("../VERSION").expect("../VERSION is readable");
    println!("cargo::rustc-env=CHOUTES_APPS_VERSION={}", version.trim());

    for library in ["KF6I18n", "KF6DBusAddons"] {
        println!("cargo::rustc-link-lib={library}");
    }
    CxxQtBuilder::new_qml_module(QmlModule::new("org.choutes.scan").qml_file("src/qml/Main.qml"))
        .qt_module("Widgets")
        .include_dir("src")
        .include_dir("/usr/include/KF6/KI18n")
        .include_dir("/usr/include/KF6/KDBusAddons")
        .files(["src/controller.rs", "src/kde.rs"])
        .build();
}
