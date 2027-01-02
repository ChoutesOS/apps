// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// What Scan asks of KDE's own libraries, which have no Rust interface of
// their own: words in the system's language, and one window at a time.
#pragma once

#include <KDBusService>
#include <KLocalizedContext>
#include <KLocalizedString>

#include <QGuiApplication>
#include <QIcon>
#include <QQmlApplicationEngine>
#include <QQmlContext>

inline void setTranslationDomain(const QString &domain)
{
    KLocalizedString::setApplicationDomain(domain.toUtf8());
}

inline QString translated(const QString &context, const QString &text, const QString &argument)
{
    const QByteArray said = text.toUtf8();
    const KLocalizedString words =
        context.isEmpty() ? ki18n(said.constData()) : ki18nc(context.toUtf8().constData(), said.constData());
    return (argument.isNull() ? words : words.subs(argument)).toString();
}

// Ends this process when Scan is already running: that window gets the
// command line, in its activated(arguments).
inline void joinDesktop(QQmlApplicationEngine &engine)
{
    QGuiApplication::setWindowIcon(QIcon::fromTheme(QGuiApplication::desktopFileName()));
    engine.rootContext()->setContextObject(new KLocalizedContext(&engine));
    auto *service = new KDBusService(KDBusService::Unique | KDBusService::NoExitOnFailure, &engine);
    QObject::connect(service, &KDBusService::activateRequested, &engine, [&engine](const QStringList &arguments) {
        if (!engine.rootObjects().isEmpty())
            QMetaObject::invokeMethod(engine.rootObjects().constFirst(), "activated", Q_ARG(QVariant, arguments));
    });
}

inline bool hasWindow(const QQmlApplicationEngine &engine)
{
    return !engine.rootObjects().isEmpty();
}
