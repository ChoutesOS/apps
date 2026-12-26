// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: LGPL-2.1-or-later

#include "choutes/pickerchoice.h"

#include <QTest>

using namespace Choutes;
using namespace Qt::StringLiterals;

class TestPickerChoice : public QObject
{
    Q_OBJECT
private Q_SLOTS:
    void choutesWhenBuilt()
    {
        const PickerChoice choice = choosePicker(true, QString(), QByteArray());
        QVERIFY(choice.choutes);
        QCOMPARE(choice.module, u"org.choutes.portal.picker"_s);
        QCOMPARE(choice.component, u"SharePicker"_s);
        QCOMPARE(choice.domain, u"xdg-desktop-portal-choutes"_s);
    }

    void desktopWhenNotBuilt()
    {
        const PickerChoice choice = choosePicker(false, QString(), QByteArray());
        QVERIFY(!choice.choutes);
        QCOMPARE(choice.module, u"org.kde.xdgdesktopportal"_s);
        QCOMPARE(choice.component, u"ScreenChooserDialog"_s);
        QCOMPARE(choice.domain, u"xdg-desktop-portal-kde"_s);
    }

    void userAsksForTheDesktopChooser()
    {
        QVERIFY(!choosePicker(true, u"kde"_s, QByteArray()).choutes);
        QVERIFY(!choosePicker(true, u" KDE "_s, QByteArray()).choutes);
        QVERIFY(!choosePicker(true, QString(), "kde").choutes);
        // anything else keeps the Choutes picker
        QVERIFY(choosePicker(true, u"choutes"_s, QByteArray()).choutes);
        QVERIFY(choosePicker(true, u"something"_s, "other").choutes);
    }

    void cursorMode_data()
    {
        QTest::addColumn<uint>("asked");
        QTest::addColumn<QVariant>("showPointer");
        QTest::addColumn<uint>("expected");
        QTest::newRow("no toggle, embedded") << 2u << QVariant() << 2u;
        QTest::newRow("no toggle, metadata") << 4u << QVariant() << 4u;
        QTest::newRow("on, embedded") << 2u << QVariant(true) << 2u;
        QTest::newRow("off, embedded") << 2u << QVariant(false) << 1u;
        QTest::newRow("off, metadata") << 4u << QVariant(false) << 1u;
        QTest::newRow("hidden stays hidden") << 1u << QVariant(true) << 1u;
        QTest::newRow("unset stays unset") << 0u << QVariant(false) << 0u;
    }
    void cursorMode()
    {
        QFETCH(uint, asked);
        QFETCH(QVariant, showPointer);
        QFETCH(uint, expected);
        QCOMPARE(effectiveCursorMode(asked, showPointer), expected);
    }
};

QTEST_GUILESS_MAIN(TestPickerChoice)
#include "test_pickerchoice.moc"
