#!/bin/bash
set -eu
cd "$(dirname "$0")"
bash p2pa_native/build.sh
clang++ -O2 -I../include -std=c++17 receive.cpp -o direct
clang++ -O2 -I../include -std=c++17 -Wl,-rpath,@executable_path/p2plib -Wl,-rpath,@executable_path p2p_direct.cpp -o p2p_direct
env/lib/python*/site-packages/ziglang/zig c++ -target x86_64-linux-gnu.2.31 -O2 -I../include -std=c++17 receive.cpp -ldl -pthread -o remote
COPYFILE_DISABLE=1 tar czf remote.tgz remote -C .. lib
