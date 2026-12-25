# Tests of the screen-sharing backend. AP-18's checklist lives in matrix/.

choutes_add_qtest(appidentity SOURCES test_appidentity.cpp LIBRARIES choutes-portal-logic)
target_compile_definitions(${CHOUTES_APP_PACKAGE}-test-appidentity PRIVATE
    FIXTURES="${CMAKE_CURRENT_SOURCE_DIR}/fixtures")

choutes_add_qtest(pickerchoice SOURCES test_pickerchoice.cpp LIBRARIES choutes-portal-logic)

choutes_add_qtest(sharesessions SOURCES test_sharesessions.cpp LIBRARIES choutes-portal-logic)
# with a session bus of its own, the D-Bus part runs too
find_program(CHOUTES_DBUS_RUN_SESSION dbus-run-session)
if(CHOUTES_DBUS_RUN_SESSION)
    add_test(NAME ${CHOUTES_APP_PACKAGE}/sharesessions-bus
        COMMAND ${CHOUTES_DBUS_RUN_SESSION} -- $<TARGET_FILE:${CHOUTES_APP_PACKAGE}-test-sharesessions> onTheBus)
    set_tests_properties(${CHOUTES_APP_PACKAGE}/sharesessions-bus PROPERTIES
        ENVIRONMENT "QT_QPA_PLATFORM=offscreen;LC_ALL=C.UTF-8")
endif()

find_package(Python3 REQUIRED COMPONENTS Interpreter)
add_test(NAME ${CHOUTES_APP_PACKAGE}/files
    COMMAND Python3::Interpreter ${CMAKE_CURRENT_SOURCE_DIR}/test_portal_files.py
            ${PROJECT_SOURCE_DIR}/portal ${CMAKE_BINARY_DIR}/portal/data
            ${KDE_INSTALL_FULL_LIBEXECDIR} ${CHOUTES_PORTAL_ACCESS}
            /usr/share/xdg-desktop-portal/kde-portals.conf)

add_test(NAME ${CHOUTES_APP_PACKAGE}/sync-upstream
    COMMAND sh ${CMAKE_CURRENT_SOURCE_DIR}/test_sync_upstream.sh
            ${PROJECT_SOURCE_DIR}/portal/sync-upstream.sh ${CMAKE_CURRENT_BINARY_DIR}/sync-work)

add_test(NAME ${CHOUTES_APP_PACKAGE}/restore-off-by-default
    COMMAND Python3::Interpreter -I -B ${CMAKE_CURRENT_SOURCE_DIR}/test_restore_off_by_default.py)
