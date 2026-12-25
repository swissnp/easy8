#!/bin/bash
set -eu
cd "$(dirname "$0")"
clang -std=c11 -arch x86_64 -O2 -dynamiclib no_relay.c -o NoRelay.dylib
shasum -a 256 NoRelay.dylib | cut -d ' ' -f 1 > NoRelay.sha256
clang++ -std=c++17 -arch arm64 -O2 -fobjc-arc -framework Foundation -Wl,-rpath,@executable_path/../Frameworks bridge.mm -o ChannelOneA
