# Every file here must be named below (cmake/tests/test_registration.cmake).

find_package(Python3 REQUIRED COMPONENTS Interpreter)
add_test(NAME choutes-scan/french
         COMMAND ${Python3_EXECUTABLE} -B ${CMAKE_CURRENT_SOURCE_DIR}/test_french.py)
