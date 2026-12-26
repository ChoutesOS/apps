// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: GPL-3.0-or-later

// choutes-calendar. Started from Start, from the clock's calendar on the
// taskbar ("choutes-calendar:?new=2026-11-11" opens the editor on that day,
// "?day=" opens the day) and from a reminder. A .ics file given here is
// imported.

#include "choutes-apps-version.h"

#include <KDBusService>
#include <KLocalizedContext>
#include <KLocalizedString>

#include <QDir>
#include <QGuiApplication>
#include <QIcon>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QUrl>
#include <QUrlQuery>
#include <QWindow>

namespace
{
// hands what the command line asks to the window: day, new event, or a file
void deliver(QQmlApplicationEngine &engine, const QStringList &args, const QString &cwd)
{
    QObject *root = engine.rootObjects().value(0);
    if (!root)
        return;
    for (const QString &arg : args.mid(1)) {
        const QUrl url = QUrl::fromUserInput(arg, cwd, QUrl::AssumeLocalFile);
        if (url.scheme() == QLatin1String("choutes-calendar")) {
            const QUrlQuery q(url);
            const bool isNew = q.hasQueryItem(QStringLiteral("new"));
            const QString day = q.queryItemValue(isNew ? QStringLiteral("new") : QStringLiteral("day"));
            QMetaObject::invokeMethod(root, "showDay", Q_ARG(QVariant, day), Q_ARG(QVariant, isNew));
        } else if (url.isLocalFile()) {
            QMetaObject::invokeMethod(root, "importFile", Q_ARG(QVariant, url));
        }
    }
}
} // namespace

int main(int argc, char **argv)
{
    QGuiApplication app(argc, argv);
    QGuiApplication::setApplicationName(QStringLiteral("choutes-calendar"));
    QGuiApplication::setOrganizationName(QStringLiteral("choutes"));
    QGuiApplication::setOrganizationDomain(QStringLiteral("choutes.org"));
    QGuiApplication::setApplicationVersion(QStringLiteral(CHOUTES_APPS_VERSION));
    KLocalizedString::setApplicationDomain(QByteArrayLiteral(TRANSLATION_DOMAIN));
    QGuiApplication::setApplicationDisplayName(i18n("Calendar"));
    QGuiApplication::setDesktopFileName(QStringLiteral("org.choutes.calendar"));
    QGuiApplication::setWindowIcon(QIcon::fromTheme(QStringLiteral("org.choutes.calendar")));

    // one window: a second start hands its arguments over here and exits
    KDBusService service(KDBusService::Unique | KDBusService::NoExitOnFailure);

    QQmlApplicationEngine engine;
    engine.rootContext()->setContextObject(new KLocalizedContext(&engine));
    engine.loadFromModule("org.choutes.calendar", "Main");
    if (engine.rootObjects().isEmpty())
        return 1;
    deliver(engine, app.arguments(), QDir::currentPath());

    QObject::connect(&service, &KDBusService::activateRequested, &engine,
                     [&engine](const QStringList &args, const QString &cwd) {
                         if (auto *window = qobject_cast<QWindow *>(engine.rootObjects().constFirst())) {
                             window->show();
                             window->raise();
                             window->requestActivate();
                         }
                         deliver(engine, args, cwd);
                     });

    return QGuiApplication::exec();
}
