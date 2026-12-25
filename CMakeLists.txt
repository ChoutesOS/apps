cmake_minimum_required(VERSION 3.22)

# The version every app shows in its About card is the package version,
# read from VERSION. project() only takes digits and dots.
list(APPEND CMAKE_MODULE_PATH ${CMAKE_CURRENT_SOURCE_DIR}/cmake)
include(ChoutesVersion)
choutes_version_from_file(${CMAKE_CURRENT_SOURCE_DIR}/VERSION CHOUTES_APPS_VERSION FALLBACK 0)
choutes_numeric_version("${CHOUTES_APPS_VERSION}" CHOUTES_APPS_NUMERIC_VERSION)

project(choutes-apps VERSION ${CHOUTES_APPS_NUMERIC_VERSION} LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_AUTOMOC ON)

find_package(ECM 6.0 REQUIRED NO_MODULE)
list(APPEND CMAKE_MODULE_PATH ${ECM_MODULE_PATH})
include(KDEInstallDirs)
include(KDECMakeSettings)
include(KDECompilerSettings NO_POLICY_SCOPE)
include(FeatureSummary)

# What every app needs. An app finds the rest itself, in its own folder,
# so a missing development package only stops the app that uses it.
find_package(Qt6 6.6 REQUIRED COMPONENTS Core)
find_package(KF6 6.0 REQUIRED COMPONENTS I18n)
if(BUILD_TESTING)
    find_package(Qt6 REQUIRED COMPONENTS Test)
endif()
# QML modules go under qrc:/qt/qml, where the engine looks for them.
# The policy comes with the Qml module, which the widget apps do not need.
find_package(Qt6 QUIET OPTIONAL_COMPONENTS Qml)
if(Qt6Qml_FOUND)
    qt_policy(SET QTP0001 NEW)
endif()

include(ChoutesApps)
include(ChoutesTranslations)

# choutes-apps-version.h: CHOUTES_APPS_VERSION, for the About cards
configure_file(cmake/choutes-apps-version.h.in ${CMAKE_CURRENT_BINARY_DIR}/include/choutes-apps-version.h @ONLY)
add_library(choutes-apps-version INTERFACE)
target_include_directories(choutes-apps-version INTERFACE ${CMAKE_CURRENT_BINARY_DIR}/include)
add_library(Choutes::Version ALIAS choutes-apps-version)

# The window chrome is linked into every app, and so are its words: its
# po/<lang>/*.po fragments go into every app's catalog.
set(CHOUTES_SHARED_PO_DIRS ${CMAKE_CURRENT_SOURCE_DIR}/chrome/po)

# One folder per app. PACKAGE is the package its files go to; REQUIRES
# the files that package cannot ship without. A package whose folder is
# HERE needs its package_<name>() function in packaging/PKGBUILD; a
# package whose folder is NOT WRITTEN YET must not have one, because
# makepkg builds a package for every package function, and that package
# would hold nothing while still pulling in its depends.
#
# NOT_WRITTEN_YET is the ledger of folders that do not exist yet. The
# marker makes the configure refuse a missing folder that is NOT listed,
# and refuse a listed folder that exists -- so the list can only shrink.
# See cmake/tests/test_app_ledger.cmake. PACKAGE on a marked folder
# reserves the package name.
#
# So writing a folder is two things in the same commit: delete its marker
# here, and add its package function to packaging/PKGBUILD. The build says
# so if either is forgotten -- cmake/tests/test_control_ships_files.cmake
# holds that red, and ChoutesPackageInstall.cmake holds it again in a real
# build.
choutes_add_app(chrome NOT_WRITTEN_YET)
choutes_add_app(terminal       PACKAGE choutes-terminal       REQUIRES bin/choutes-terminal NOT_WRITTEN_YET)
choutes_add_app(notepad        PACKAGE choutes-notepad NOT_WRITTEN_YET)
choutes_add_app(taskmanager    PACKAGE choutes-taskmanager)
choutes_add_app(calendar       PACKAGE choutes-calendar)
choutes_add_app(clock          PACKAGE choutes-clock)
choutes_add_app(scan           PACKAGE choutes-scan)
choutes_add_app(graphics       PACKAGE choutes-graphics)
choutes_add_app(snip           PACKAGE choutes-snip NOT_WRITTEN_YET)
choutes_add_app(calculator     PACKAGE choutes-calculator NOT_WRITTEN_YET)
choutes_add_app(camera         PACKAGE choutes-camera NOT_WRITTEN_YET)
choutes_add_app(photos         PACKAGE choutes-photos NOT_WRITTEN_YET)
choutes_add_app(devicemanager  PACKAGE choutes-devicemanager NOT_WRITTEN_YET)
choutes_add_app(controlpanel   PACKAGE choutes-controlpanel)
choutes_add_app(regedit        PACKAGE choutes-regedit)
choutes_add_app(portal         PACKAGE xdg-desktop-portal-choutes)
choutes_add_app(notes          PACKAGE choutes-notes NOT_WRITTEN_YET)
choutes_add_app(gamebar        PACKAGE choutes-gamebar NOT_WRITTEN_YET)
choutes_add_app(hung           PACKAGE choutes-killer-helper  REQUIRES ${KDE_INSTALL_LIBEXECDIR}/kwin_killer_helper NOT_WRITTEN_YET)
# names and defaults of the stock apps: data and a generator, no C++
choutes_add_app(identity       PACKAGE choutes-app-identity   REQUIRES libexec/choutes-app-identity/choutes-app-overrides)
choutes_add_app(defaults       PACKAGE choutes-app-identity NOT_WRITTEN_YET)
choutes_write_package_list()

if(BUILD_TESTING)
    add_subdirectory(tests)
endif()

feature_summary(WHAT ALL INCLUDE_QUIET_PACKAGES FATAL_ON_MISSING_REQUIRED_PACKAGES)
