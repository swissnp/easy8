#!/bin/sh
set -eu
tmp=$(mktemp -d)
trap 'rm -f "$tmp/mock"; rmdir "$tmp"' EXIT
c++ -Iinclude -std=c++17 -Dsleep=mock_sleep p2p.cpp p2p_mock.cpp -o "$tmp/mock"
check() {
    expected=$1
    shift
    rc=0
    printf 'dummy\nviewer\ntest\n' | env "$@" "$tmp/mock" 192.0.2.1 6400 || rc=$?
    test "$rc" = "$expected"
}
check 0
check 5 OFFLINE=1
check 7 DENIED=1
check 9 EMPTY=1
echo 'Four mock tests passed'
printf 'dummy\n' | env DENIED=1 "$tmp/mock" 192.0.2.1 6400 --registration-only
echo 'Registration-only test passed without credentials'

check 8 REJECT=1
