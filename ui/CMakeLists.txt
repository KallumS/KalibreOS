cmake_minimum_required(VERSION 3.22)
project(kos-ui LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)
find_package(Qt6 REQUIRED COMPONENTS Quick Network Test)
find_package(LayerShellQt REQUIRED)
include(GNUInstallDirs)

add_library(kos-parts STATIC host/look.cpp host/look.h host/bus.cpp host/bus.h host/files.cpp host/files.h)
target_include_directories(kos-parts PUBLIC host)
target_link_libraries(kos-parts PUBLIC Qt6::Quick Qt6::Network)

add_executable(kos-ui host/main.cpp)
target_link_libraries(kos-ui PRIVATE kos-parts LayerShellQt::Interface)
target_compile_definitions(kos-ui PRIVATE KOS_QML="${CMAKE_INSTALL_FULL_DATADIR}/kalibre/ui")

enable_testing()
add_executable(kos-ui-test host/test.cpp)
target_link_libraries(kos-ui-test PRIVATE kos-parts Qt6::Test)
add_test(NAME ui COMMAND kos-ui-test)

install(TARGETS kos-ui RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR})
install(DIRECTORY qml/ DESTINATION ${CMAKE_INSTALL_DATADIR}/kalibre/ui)
