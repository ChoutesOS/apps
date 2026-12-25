# Installs every app's CMake component into its package folder,
# then checks the result. Run by packaging/PKGBUILD instead of dh_auto_install:
#   cmake -DBUILD_DIR=<build> -DSTAGE_DIR=<stage> -DPKGBUILD=<packaging/PKGBUILD>
#         -P ChoutesPackageInstall.cmake
#
# Fails when packaging/PKGBUILD and the choutes_add_app() lines disagree -- and the
# agreement is asymmetrical, see the three rules below -- when a file was
# installed but belongs to no package (a typo in a COMPONENT name, or the
# shared chrome installing something), when two packages ship the same
# file, or when a package lacks a file named by REQUIRES in
# choutes_add_app().

# Run with "cmake -P", so this file is its own policy scope: nothing above
# it sets one. Without this line CMP0057 stays OLD, the IN_LIST below is
# not an operator, and every check dies with "Unknown arguments specified"
# -- measured 2026-11-06 with cmake 3.31.6, where it made build/packaging
# and build/package-install red outside a build chroot while both were green
# inside one. The version is the project's own (CMakeLists.txt line 1).
cmake_minimum_required(VERSION 3.22)

foreach(var BUILD_DIR STAGE_DIR PKGBUILD)
    if(NOT ${var})
        message(FATAL_ERROR "ChoutesPackageInstall: ${var} is not set")
    endif()
    get_filename_component(${var} "${${var}}" ABSOLUTE)
endforeach()

set(list_file "${BUILD_DIR}/choutes-packages.list")
if(NOT EXISTS "${list_file}")
    message(FATAL_ERROR "ChoutesPackageInstall: ${list_file} is missing; configure first")
endif()

file(STRINGS "${list_file}" lines)
set(present "")
set(absent "")
set(requires "")
foreach(line IN LISTS lines)
    if(line MATCHES "^package ([^ ]+) present$")
        list(APPEND present ${CMAKE_MATCH_1})
    elseif(line MATCHES "^package ([^ ]+) absent$")
        list(APPEND absent ${CMAKE_MATCH_1})
    elseif(line MATCHES "^require ([^ ]+) (/.+)$")
        list(APPEND requires "${CMAKE_MATCH_1}|${CMAKE_MATCH_2}")
    elseif(NOT line STREQUAL "")
        message(FATAL_ERROR "ChoutesPackageInstall: bad line in ${list_file}: ${line}")
    endif()
endforeach()

function(install_into destdir)
    execute_process(
        COMMAND ${CMAKE_COMMAND} -E env DESTDIR=${destdir}
                ${CMAKE_COMMAND} --install ${BUILD_DIR} ${ARGN}
        RESULT_VARIABLE rc)
    if(NOT rc EQUAL 0)
        message(FATAL_ERROR "ChoutesPackageInstall: cmake --install ${ARGN} failed")
    endif()
endfunction()

function(files_under dir out)
    set(result "")
    if(IS_DIRECTORY "${dir}")
        file(GLOB_RECURSE result LIST_DIRECTORIES false RELATIVE "${dir}" "${dir}/*")
    endif()
    set(${out} "${result}" PARENT_SCOPE)
endfunction()

set(errors "")

# The two lists must agree, and in a way that cannot ship an empty package.
# makepkg builds a package for EVERY package function of packaging/PKGBUILD, whatever the app
# ledger says, so the three rules below are not symmetrical:
#   - a package whose folder is present MUST have a package function, or everything
#     that folder installs goes into no package at all;
#   - a package whose folder is NOT written MUST NOT have a package function, because
#     that package function alone builds a package holding nothing but /usr/share/doc
#     while still pulling in its Depends -- eleven of those shipped from
#     this repository until 2026-11-06, every build green;
#   - so every package function must name a package that is present.
# PACKAGE on an unwritten folder in CMakeLists.txt stays legitimate: it
# reserves the name and keeps its maintainer scripts meaningful. The package function
# is what waits. cmake/tests/test_control_ships_files.cmake holds the red
# without needing a build.
if(NOT EXISTS "${PKGBUILD}")
    message(FATAL_ERROR "ChoutesPackageInstall: ${CONTROL} does not exist")
endif()
file(STRINGS "${PKGBUILD}" pkgfunc_lines REGEX "^package_")
set(control_packages "")
foreach(line IN LISTS pkgfunc_lines)
    if(line MATCHES "^package_([a-z0-9][a-z0-9.+-]*)\\(\\)[ \t]*{?[ \t]*$")
        list(APPEND control_packages ${CMAKE_MATCH_1})
    endif()
endforeach()
# A package_*() line this regex cannot read is a package none of the three
# rules below examines, and makepkg builds its package all the same. A CR left
# by an editor, or a trailing comment, is enough to do it.
list(LENGTH pkgfunc_lines pkgfunc_line_count)
list(LENGTH control_packages control_count)
if(NOT pkgfunc_line_count EQUAL control_count)
    list(APPEND errors "packaging/PKGBUILD has ${pkgfunc_line_count} package_*() line(s) but only ${control_count} could be read: a package function that cannot be read is a package no check here looks at, while makepkg still builds it")
endif()
foreach(package IN LISTS present)
    if(NOT package IN_LIST control_packages)
        list(APPEND errors "${package} is named by a folder that IS in the tree and has no package function in packaging/PKGBUILD: everything that folder installs goes into no package at all")
    endif()
endforeach()
foreach(package IN LISTS absent)
    if(package IN_LIST control_packages)
        list(APPEND errors "packaging/PKGBUILD declares ${package} while its folder is not written: makepkg builds a package for every package function, so this one ships /usr/share/doc and nothing else with its full Depends. Take the package function out until the folder is written -- NOT_WRITTEN_YET in CMakeLists.txt does not stop the package from being built")
    endif()
endforeach()
foreach(package IN LISTS control_packages)
    if(NOT package IN_LIST present AND NOT package IN_LIST absent)
        list(APPEND errors "packaging/PKGBUILD has ${package}, which no app folder in CMakeLists.txt names")
    endif()
endforeach()
if(errors)
    list(JOIN errors "\n  " text)
    message(FATAL_ERROR "ChoutesPackageInstall:\n  ${text}")
endif()

set(shipped "")
foreach(package IN LISTS present)
    set(dest "${STAGE_DIR}/${package}")
    install_into("${dest}" --component ${package})
    files_under("${dest}" files)
    list(LENGTH files count)
    message(STATUS "${package}: ${count} file(s)")
    # The other half of "declared but empty", and the half no ledger
    # entry excuses: the folder IS in the tree, so there is nothing left
    # to wait for. This was a message(WARNING) until 2026-11-06, which in
    # an 8 MB build log is the same as saying nothing.
    if(count EQUAL 0)
        list(APPEND errors
             "${package}: its folder is in the tree and yet the package installs nothing, so it would ship as an empty package. A folder marked NOT_WRITTEN_YET in choutes_add_app() is expected to be empty; this one is not marked, so either it must install something or its install() calls name the wrong component.")
    endif()
    foreach(f IN LISTS files)
        if(f IN_LIST shipped)
            list(APPEND errors "/${f} is in two packages (one of them ${package})")
        endif()
    endforeach()
    list(APPEND shipped ${files})
endforeach()

# Named one by one, and counted: the count is the figure to watch, and
# it is the figure nobody had until 2026-11-06.
list(LENGTH absent absent_count)
foreach(package IN LISTS absent)
    message(STATUS "${package}: its folder is marked NOT_WRITTEN_YET; the name is reserved and no package is built for it")
endforeach()
if(absent_count GREATER 0)
    message(STATUS "ChoutesPackageInstall: ${absent_count} package name(s) reserved for folders not written yet, none of them built")
endif()

foreach(item IN LISTS requires)
    string(REPLACE "|" ";" item "${item}")
    list(GET item 0 package)
    list(GET item 1 path)
    if(NOT EXISTS "${STAGE_DIR}/${package}${path}" AND NOT IS_SYMLINK "${STAGE_DIR}/${package}${path}")
        list(APPEND errors "${package} must ship ${path} (its maintainer scripts use it)")
    endif()
endforeach()

# everything, every component: what is left over belongs to no package
set(all "${BUILD_DIR}/choutes-install-all")
file(REMOVE_RECURSE "${all}")
install_into("${all}")
files_under("${all}" every)
foreach(f IN LISTS every)
    if(NOT f IN_LIST shipped)
        list(APPEND errors "/${f} is installed but in no package (check its COMPONENT)")
    endif()
endforeach()
file(REMOVE_RECURSE "${all}")

if(errors)
    list(JOIN errors "\n  " text)
    message(FATAL_ERROR "ChoutesPackageInstall:\n  ${text}")
endif()
message(STATUS "ChoutesPackageInstall: every file is in its package")
