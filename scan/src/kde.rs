// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! KDE's translations and single window, see `kde.h`.

use cxx_qt_lib::QString;

use crate::words::Text;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qqmlapplicationengine.h");
        type QQmlApplicationEngine = cxx_qt_lib::QQmlApplicationEngine;

        include!("kde.h");
        #[rust_name = "set_translation_domain"]
        fn setTranslationDomain(domain: &QString);
        fn translated(context: &QString, text: &QString, argument: &QString) -> QString;
        #[rust_name = "join_desktop"]
        fn joinDesktop(engine: Pin<&mut QQmlApplicationEngine>);
        #[rust_name = "has_window"]
        fn hasWindow(engine: &QQmlApplicationEngine) -> bool;
    }
}

/// The sentence in the system's language.
pub fn translate(text: &Text) -> QString {
    let argument = text.argument.as_deref().map(QString::from);
    ffi::translated(
        &text.context.into(),
        &text.text.into(),
        &argument.unwrap_or_default(),
    )
}
