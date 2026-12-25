# Tests of Scan's logic: no display, no scanner. A stand-in scanimage, put
# first in PATH by the tests, plays the scanner.
#
# Every file here must be named below (cmake/tests/test_registration.cmake).

# plain "text" literals read better in tests than QStringLiteral everywhere
remove_definitions(-DQT_NO_CAST_FROM_ASCII -DQT_NO_CAST_TO_ASCII -DQT_NO_CAST_FROM_BYTEARRAY)

choutes_add_qtest(logic SOURCES test_scanlogic.cpp LIBRARIES choutes-scan-logic)
choutes_add_qtest(document SOURCES test_scandocument.cpp LIBRARIES choutes-scan-logic)
choutes_add_qtest(controller SOURCES test_scancontroller.cpp LIBRARIES choutes-scan-logic)

find_package(Python3 REQUIRED COMPONENTS Interpreter)
add_test(NAME choutes-scan/french
         COMMAND ${Python3_EXECUTABLE} -B ${CMAKE_CURRENT_SOURCE_DIR}/test_french.py)
