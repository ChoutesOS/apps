# Tests of the share picker, and a harness to look at it (not installed).

set(picker_test_defines
    CHOUTES_THEME_QML_DIR="${PROJECT_SOURCE_DIR}/../theme/qml"
    CHOUTES_UI_STUB_DIR="${CMAKE_CURRENT_SOURCE_DIR}/stub"
    CHOUTES_PICKER_TESTS_DIR="${CMAKE_CURRENT_SOURCE_DIR}"
    CHOUTES_PICKER_MO="${CMAKE_BINARY_DIR}/portal/po/po/fr/${CHOUTES_APP_DOMAIN}.mo")

add_library(choutes-portal-picker-testlib STATIC
    fakesources.cpp fakesources.h
    pickerloader.cpp pickerloader.h)
target_compile_definitions(choutes-portal-picker-testlib PUBLIC ${picker_test_defines})
target_link_libraries(choutes-portal-picker-testlib PUBLIC
    Qt::Core Qt::Gui Qt::Qml Qt::Quick KF6::I18n choutes-portal-pickerplugin)

choutes_add_qtest(sharepicker SOURCES test_sharepicker.cpp LIBRARIES choutes-portal-picker-testlib)
if(TARGET ${CHOUTES_APP_DOMAIN}-translations)
    add_dependencies(${CHOUTES_APP_PACKAGE}-test-sharepicker ${CHOUTES_APP_DOMAIN}-translations)
endif()
set_tests_properties(${CHOUTES_APP_PACKAGE}/sharepicker PROPERTIES
    ENVIRONMENT "QT_QPA_PLATFORM=offscreen;QT_QUICK_BACKEND=software;LC_ALL=C.UTF-8")

add_executable(choutes-portal-picker-harness picker-harness.cpp)
target_link_libraries(choutes-portal-picker-harness PRIVATE choutes-portal-picker-testlib)
