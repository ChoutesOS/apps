# Version read from VERSION: plain, an epoch refused, broken file,
# missing file; and the digits-only form project() takes.
#   cmake -DWORK=<dir> -P test_version.cmake
include(${CMAKE_CURRENT_LIST_DIR}/../ChoutesVersion.cmake)

set(failures 0)
macro(expect what got want)
    if(NOT "${got}" STREQUAL "${want}")
        message(SEND_ERROR "${what}: got '${got}', want '${want}'")
        math(EXPR failures "${failures} + 1")
    endif()
endmacro()

file(MAKE_DIRECTORY ${WORK})

file(WRITE ${WORK}/plain "0.1~dev1\n")
choutes_version_from_file(${WORK}/plain v FALLBACK 9.9)
expect("plain" "${v}" "0.1~dev1")

file(WRITE ${WORK}/epoch "2:1.4.2\n")
choutes_version_from_file(${WORK}/epoch v FALLBACK 9.9)
expect("epoch is not a pkgver" "${v}" "9.9")

# only the first line counts, blanks around it go
file(WRITE ${WORK}/two "  0.3  \n0.2\n")
choutes_version_from_file(${WORK}/two v FALLBACK 9.9)
expect("first line" "${v}" "0.3")

file(WRITE ${WORK}/broken "this is not a version\n")
choutes_version_from_file(${WORK}/broken v FALLBACK 9.9)
expect("broken" "${v}" "9.9")

choutes_version_from_file(${WORK}/does-not-exist v FALLBACK 9.9)
expect("missing" "${v}" "9.9")

choutes_numeric_version("0.1~dev1" n)
expect("numeric tilde" "${n}" "0.1")
choutes_numeric_version("2:1.4.2-3" n)
expect("numeric epoch" "${n}" "1.4.2")
choutes_numeric_version("1.2.3.4.5" n)
expect("numeric four parts at most" "${n}" "1.2.3.4")
choutes_numeric_version("7" n)
expect("numeric one part" "${n}" "7")
choutes_numeric_version("dev" n)
expect("numeric none" "${n}" "0")
choutes_numeric_version("" n)
expect("numeric empty" "${n}" "0")

if(failures)
    message(FATAL_ERROR "${failures} check(s) failed")
endif()
message(STATUS "version: all checks passed")
