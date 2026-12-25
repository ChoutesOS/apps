# The logic is a library linked against Qt::Core alone, so the tests reach
# it without a display or a session bus. It says no word to the user.
add_library(choutes-calendar-logic STATIC
    ical.cpp ical.h
    recurrence.cpp recurrence.h
    reminders.cpp reminders.h
    holidays.cpp holidays.h
    calstore.cpp calstore.h)
target_include_directories(choutes-calendar-logic PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(choutes-calendar-logic PUBLIC Qt6::Core)

# The words of the holidays, shared by the window and the tool
add_library(choutes-calendar-names STATIC holidaynames.cpp holidaynames.h)
target_compile_definitions(choutes-calendar-names PRIVATE TRANSLATION_DOMAIN="${CHOUTES_APP_DOMAIN}")
target_link_libraries(choutes-calendar-names PUBLIC Qt6::Core KF6::I18n)

set(CHOUTES_CALENDAR_TOOL_PATH "${KDE_INSTALL_FULL_LIBEXECDIR}/choutes-calendar-tool")

# Reminders, the agenda of the clock's calendar, and the timer: no window,
# so no Qt Gui. It is what runs at the time of a reminder.
add_executable(choutes-calendar-tool tool.cpp)
target_compile_definitions(choutes-calendar-tool PRIVATE
    TRANSLATION_DOMAIN="${CHOUTES_APP_DOMAIN}"
    CHOUTES_CALENDAR_APP="${KDE_INSTALL_FULL_BINDIR}/choutes-calendar")
target_link_libraries(choutes-calendar-tool PRIVATE Qt6::Core Qt6::DBus KF6::I18n choutes-calendar-logic choutes-calendar-names)
install(TARGETS choutes-calendar-tool DESTINATION ${KDE_INSTALL_LIBEXECDIR})

configure_file(choutes-calendar-reminder.service.in ${CMAKE_CURRENT_BINARY_DIR}/choutes-calendar-reminder.service @ONLY)
install(FILES ${CMAKE_CURRENT_BINARY_DIR}/choutes-calendar-reminder.service DESTINATION ${KDE_INSTALL_SYSTEMDUSERUNITDIR})

add_executable(choutes-calendar)
qt_add_qml_module(choutes-calendar
    URI org.choutes.calendar
    VERSION 1.0
    SOURCES
        main.cpp
        calendarmodel.cpp calendarmodel.h
    QML_FILES
        qml/Main.qml
        qml/datelogic.js
        qml/Glyph.qml
        qml/FlatButton.qml
        qml/ViewSwitch.qml
        qml/MiniMonth.qml
        qml/MonthView.qml
        qml/TimeGrid.qml
        qml/AgendaView.qml
        qml/EventChip.qml
        qml/EventSheet.qml
        qml/ChoiceBox.qml
        qml/DateField.qml
        qml/TimeField.qml
        qml/MenuPopup.qml)
target_compile_definitions(choutes-calendar PRIVATE
    TRANSLATION_DOMAIN="${CHOUTES_APP_DOMAIN}"
    CHOUTES_CALENDAR_TOOL="${CHOUTES_CALENDAR_TOOL_PATH}")
target_link_libraries(choutes-calendar PRIVATE
    Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::QuickControls2
    KF6::I18n KF6::DBusAddons Choutes::Version choutes-calendar-logic choutes-calendar-names)

install(TARGETS choutes-calendar ${KDE_INSTALL_TARGETS_DEFAULT_ARGS})
install(FILES org.choutes.calendar.desktop DESTINATION ${KDE_INSTALL_APPDIR})
install(FILES org.choutes.calendar.svg DESTINATION ${KDE_INSTALL_ICONDIR}/hicolor/scalable/apps)
