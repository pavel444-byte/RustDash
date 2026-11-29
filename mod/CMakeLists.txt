cmake_minimum_required(VERSION 3.25)
set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_VISIBILITY_PRESET hidden)
if(IOS OR CMAKE_SYSTEM_NAME STREQUAL "iOS")
    set(CMAKE_OSX_ARCHITECTURES "arm64")
else()
    set(CMAKE_OSX_ARCHITECTURES "arm64;x86_64")
endif()

project(RustDashMod VERSION 1.3.0 LANGUAGES CXX)
set(FMT_MODULE OFF CACHE BOOL "Build the fmt C++ module")

if(NOT DEFINED ENV{GEODE_SDK})
    message(FATAL_ERROR "Set GEODE_SDK to the Geode 6.0.0 SDK directory")
endif()

add_library(${PROJECT_NAME} SHARED
    src/main.cpp
    src/ServerUrl.cpp
    src/HubBrowser.cpp
    src/ServerManager.cpp
    src/SaveProfiles.cpp
)
add_subdirectory("$ENV{GEODE_SDK}" "${CMAKE_CURRENT_BINARY_DIR}/geode")
setup_geode_mod(${PROJECT_NAME})
