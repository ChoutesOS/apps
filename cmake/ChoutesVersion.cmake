# The apps show the package version in their About card. It is read from
# the VERSION file, the same one packaging/PKGBUILD takes pkgver from, so
# the window and pacman agree.
#
#   choutes_version_from_file(<file> <out-var> FALLBACK <version>)

function(choutes_version_from_file path out)
    cmake_parse_arguments(ARG "" "FALLBACK" "" ${ARGN})
    set(version "${ARG_FALLBACK}")
    if(EXISTS "${path}")
        file(STRINGS "${path}" first LIMIT_COUNT 1)
        string(STRIP "${first}" first)
        # "1.0.6": a pacman version, no spaces, no hyphen (that is pkgrel)
        if(first MATCHES "^[0-9A-Za-z][0-9A-Za-z.+~_]*$")
            set(version "${first}")
        endif()
    endif()
    set(${out} "${version}" PARENT_SCOPE)
endfunction()

# The part of a package version project(VERSION) accepts: no epoch, digits
# and dots up to four parts, "0" when there is none.
#   choutes_numeric_version(<version> <out-var>)

function(choutes_numeric_version version out)
    string(REGEX REPLACE "^[0-9]+:" "" rest "${version}")
    set(numeric "0")
    if(rest MATCHES "^[0-9]+(\\.[0-9]+)?(\\.[0-9]+)?(\\.[0-9]+)?")
        set(numeric "${CMAKE_MATCH_0}")
    endif()
    set(${out} "${numeric}" PARENT_SCOPE)
endfunction()
