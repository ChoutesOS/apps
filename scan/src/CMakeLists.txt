# The logic is a library linked against Qt Core and Gui alone (images and
# the PDF writer need no display), so the tests reach it without a screen.
# It says no word to the user: the window words come from ki18n.
add_library(choutes-scan-logic STATIC
    scanlogic.cpp scanlogic.h
    scandocument.cpp scandocument.h
    scancontroller.cpp scancontroller.h)
target_include_directories(choutes-scan-logic PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_compile_definitions(choutes-scan-logic PRIVATE TRANSLATION_DOMAIN="${CHOUTES_APP_DOMAIN}")
target_link_libraries(choutes-scan-logic PUBLIC Qt6::Core Qt6::Gui KF6::I18n)

add_executable(choutes-scan main.cpp)
qt_add_qml_module(choutes-scan
    URI org.choutes.scan
    VERSION 1.0
    QML_FILES
        qml/Main.qml)
target_compile_definitions(choutes-scan PRIVATE TRANSLATION_DOMAIN="${CHOUTES_APP_DOMAIN}")
target_link_libraries(choutes-scan PRIVATE
    Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::QuickControls2 Qt6::Widgets
    KF6::I18n KF6::I18nLocaleData KF6::DBusAddons Choutes::Version choutes-scan-logic)

install(TARGETS choutes-scan ${KDE_INSTALL_TARGETS_DEFAULT_ARGS})
install(FILES org.choutes.scan.desktop DESTINATION ${KDE_INSTALL_APPDIR})
install(FILES org.choutes.scan.svg DESTINATION ${KDE_INSTALL_ICONDIR}/hicolor/scalable/apps)
