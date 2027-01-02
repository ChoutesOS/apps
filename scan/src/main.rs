// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Scan: a page or a whole document to a PDF or a picture.
//! `--device NAME` starts with that scanner chosen.

mod controller;
mod document;
mod kde;
mod scanimage;
mod words;

use std::process::ExitCode;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use cxx_qt_lib_extras::QApplication;

use crate::words::i18n;

fn main() -> ExitCode {
    // widgets, for the file dialog of the desktop that fits
    let mut app = QApplication::new();
    let mut app = app.as_mut().expect("the application starts");
    app.as_mut().set_application_name(&"choutes-scan".into());
    app.as_mut().set_organization_name(&"choutes".into());
    app.as_mut().set_organization_domain(&"choutes.org".into());
    app.as_mut()
        .set_application_version(&env!("CHOUTES_APPS_VERSION").into());
    QGuiApplication::set_desktop_file_name(&"org.choutes.scan".into());
    kde::ffi::set_translation_domain(&"choutes-scan".into());
    app.as_mut()
        .set_application_display_name(&kde::translate(&i18n("Scan")));

    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if let Err(argument) = scanimage::device_argument(&arguments) {
        let asked = argument == "--help" || argument == "-h";
        if !asked {
            eprintln!("choutes-scan: {argument}?");
        }
        println!(
            "choutes-scan [--device NAME]  {}",
            kde::translate(&i18n("Scan with this scanner"))
        );
        return if asked {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }

    let mut engine = QQmlApplicationEngine::new();
    let mut engine = engine.as_mut().expect("the QML engine starts");
    kde::ffi::join_desktop(engine.as_mut());
    let window = QString::from("qrc:/qt/qml/org/choutes/scan/src/qml/Main.qml");
    engine.as_mut().load(&QUrl::from(&window));
    if !kde::ffi::has_window(&engine) {
        return ExitCode::FAILURE;
    }
    ExitCode::from(app.exec() as u8)
}
