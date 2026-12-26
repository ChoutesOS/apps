// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: LGPL-2.1-or-later

// Which window asks what to share: the Choutes picker when it is built in,
// the desktop's own chooser otherwise, or when the user asked for it in
// ~/.config/xdg-desktop-portal-choutesrc:
//
//   [Picker]
//   Style=kde
//
// CHOUTES_PORTAL_PICKER=kde in the environment does the same, for tests.

#pragma once

#include <QByteArray>
#include <QString>
#include <QVariant>

namespace Choutes
{

struct PickerChoice {
    QString module; // QML module the dialog is loaded from
    QString component; // its root component, a Window
    QString domain; // translation domain of its words
    bool choutes = false;
};

PickerChoice choosePicker(bool choutesPickerBuilt, const QString &configuredStyle, const QByteArray &environment);

// The choice for this build, config and environment.
PickerChoice currentPicker();

// The cursor mode to use: the one the app asked for, unless the Choutes
// picker offered "Share the pointer" and the user turned it off.
// showPointer is the dialog's "showPointer" property (invalid when the
// dialog has none). Modes as in the ScreenCast portal: 1 hidden,
// 2 embedded, 4 metadata.
uint effectiveCursorMode(uint askedMode, const QVariant &showPointer);

} // namespace Choutes
