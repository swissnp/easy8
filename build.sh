#!/bin/sh
set -eu
test "$(uname -sm)" = 'Linux x86_64'
c++ -O1 -std=c++17 -Iinclude probe.cpp -Llib -lnvssdk -pthread -ldl -Wl,-rpath,'$ORIGIN/lib' -o probe
