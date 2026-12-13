cmake_minimum_required(VERSION 3.20)
project(order LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Protobuf CONFIG REQUIRED)
find_package(gRPC CONFIG REQUIRED)
find_package(SQLite3 REQUIRED)
find_package(httplib CONFIG REQUIRED)
find_package(nlohmann_json CONFIG REQUIRED)

set(PROTO_DIR ${CMAKE_CURRENT_SOURCE_DIR}/../proto)
set(GEN ${CMAKE_CURRENT_BINARY_DIR})
set(GEN_FILES
    ${GEN}/shop.pb.cc ${GEN}/shop.pb.h
    ${GEN}/shop.grpc.pb.cc ${GEN}/shop.grpc.pb.h)

# Generate C++ stubs from the shared contract
add_custom_command(
  OUTPUT ${GEN_FILES}
  COMMAND protobuf::protoc -I ${PROTO_DIR} --cpp_out=${GEN} --grpc_out=${GEN}
          --plugin=protoc-gen-grpc=$<TARGET_FILE:gRPC::grpc_cpp_plugin>
          ${PROTO_DIR}/shop.proto
  DEPENDS ${PROTO_DIR}/shop.proto)

add_executable(order main.cpp ${GEN_FILES})
target_include_directories(order PRIVATE ${GEN})
target_link_libraries(order PRIVATE gRPC::grpc++ protobuf::libprotobuf SQLite3::SQLite3
                      httplib::httplib nlohmann_json::nlohmann_json)
