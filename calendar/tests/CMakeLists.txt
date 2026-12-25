# Tests of the calendar's logic: no display, no session, no systemd.
#
# Every file here must be named below (cmake/tests/test_registration.cmake).

choutes_add_qtest(ical SOURCES test_ical.cpp LIBRARIES choutes-calendar-logic)
choutes_add_qtest(recurrence SOURCES test_recurrence.cpp LIBRARIES choutes-calendar-logic)
choutes_add_qtest(reminders SOURCES test_reminders.cpp LIBRARIES choutes-calendar-logic)
choutes_add_qtest(store SOURCES test_store.cpp LIBRARIES choutes-calendar-logic)
# the zone the expected local times are written in
set_property(TEST choutes-calendar/ical choutes-calendar/recurrence choutes-calendar/reminders choutes-calendar/store
             APPEND PROPERTY ENVIRONMENT "TZ=America/Toronto")

find_package(Python3 REQUIRED COMPONENTS Interpreter)
add_test(NAME choutes-calendar/dates
         COMMAND ${Python3_EXECUTABLE} -B ${CMAKE_CURRENT_SOURCE_DIR}/test_dates.py)
add_test(NAME choutes-calendar/french
         COMMAND ${Python3_EXECUTABLE} -B ${CMAKE_CURRENT_SOURCE_DIR}/test_french.py)
