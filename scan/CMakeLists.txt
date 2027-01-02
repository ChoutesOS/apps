# choutes-scan: scan a page or a whole document to a PDF or a picture.
#
# src/      the window in QML, and everything behind it in Rust
# tests/    the French words; the other tests are beside the Rust they test
# po/       the translations

find_package(KF6 6.0 REQUIRED COMPONENTS I18n DBusAddons)
find_program(CHOUTES_CARGO cargo REQUIRED)

# The Rust linker takes no objects the C++ compiler left half built for
# link time optimization, which is how packages are compiled.
set(cargo ${CMAKE_COMMAND} -E env "CXXFLAGS=$ENV{CXXFLAGS} -fno-lto" ${CHOUTES_CARGO})
set(cargo_options --release --locked
    --manifest-path ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml --target-dir ${CMAKE_CURRENT_BINARY_DIR}/cargo)

# cargo knows itself what is out of date
add_custom_target(choutes-scan ALL COMMAND ${cargo} build ${cargo_options} USES_TERMINAL VERBATIM)
install(PROGRAMS ${CMAKE_CURRENT_BINARY_DIR}/cargo/release/choutes-scan DESTINATION ${KDE_INSTALL_BINDIR})
install(FILES src/org.choutes.scan.desktop DESTINATION ${KDE_INSTALL_APPDIR})
install(FILES src/org.choutes.scan.svg DESTINATION ${KDE_INSTALL_ICONDIR}/hicolor/scalable/apps)

add_subdirectory(po)

if(BUILD_TESTING)
    add_test(NAME choutes-scan/rust COMMAND ${cargo} test ${cargo_options})
    add_subdirectory(tests)
endif()
