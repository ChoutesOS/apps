# The logic is linked against Qt::Core and dconf alone, and the helper
# that runs as root uses nothing else.
add_library(choutes-regedit-logic STATIC
    settingsfile.cpp settingsfile.h
    edits.cpp edits.h
    locations.cpp locations.h
    dconfstore.cpp dconfstore.h
    regfile.cpp regfile.h
    helperargs.cpp helperargs.h)
target_include_directories(choutes-regedit-logic PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(choutes-regedit-logic PUBLIC Qt6::Core PkgConfig::DCONF)

add_executable(choutes-regedit-helper helper.cpp)
target_link_libraries(choutes-regedit-helper PRIVATE choutes-regedit-logic)
# pkexec and the policy name /usr/libexec/choutes-regedit-helper
install(TARGETS choutes-regedit-helper DESTINATION libexec)
install(FILES org.choutes.regedit.policy DESTINATION ${KDE_INSTALL_DATADIR}/polkit-1/actions)

# the window's model, apart so tests reach it without loading any QML
add_library(choutes-regedit-model STATIC registry.cpp registry.h)
target_include_directories(choutes-regedit-model PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_compile_definitions(choutes-regedit-model PRIVATE
    TRANSLATION_DOMAIN="${CHOUTES_APP_DOMAIN}"
    CHOUTES_REGEDIT_HELPER="${CMAKE_INSTALL_PREFIX}/libexec/choutes-regedit-helper")
target_link_libraries(choutes-regedit-model PUBLIC choutes-regedit-logic Qt6::Core Qt6::Qml KF6::I18n)

add_executable(choutes-regedit)
qt_add_qml_module(choutes-regedit
    URI org.choutes.regedit
    VERSION 1.0
    SOURCES
        main.cpp
        registry.h
    QML_FILES
        Main.qml
        Glyph.qml
        MenuButton.qml
        ContextMenu.qml
        Sheet.qml
        TextBox.qml
        CheckRow.qml
        TreeRow.qml
        ValueRow.qml)
target_compile_definitions(choutes-regedit PRIVATE TRANSLATION_DOMAIN="${CHOUTES_APP_DOMAIN}")
target_link_libraries(choutes-regedit PRIVATE
    Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::QuickControls2
    KF6::I18n KF6::DBusAddons Choutes::Version choutes-regedit-model)

install(TARGETS choutes-regedit ${KDE_INSTALL_TARGETS_DEFAULT_ARGS})
install(FILES org.choutes.regedit.desktop DESTINATION ${KDE_INSTALL_APPDIR})
install(FILES org.choutes.regedit.mime.xml DESTINATION ${KDE_INSTALL_MIMEDIR})
install(FILES org.choutes.regedit.svg DESTINATION ${KDE_INSTALL_ICONDIR}/hicolor/scalable/apps)
