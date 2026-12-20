#!/bin/sh
# Copyright 2026 The rand_core-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
#
# Makes each call that must panic, in a process of its own, and counts those that did. Run it from the root of the
# repository, after `bazel build //tests/vector_test`.
bin=bazel-bin/tests/vector_test/vector_test
passed=0
failed=0
for call in 1 2 3 4 5 6 7; do
    "$bin" panics "$call" > /dev/null 2>&1
    status=$?
    if [ "$status" -eq 0 ] || [ "$status" -eq 2 ]; then
        failed=$((failed + 1))
        echo "wrong: call $call ended with status $status"
    else
        passed=$((passed + 1))
    fi
done
echo "panics: $passed passed, $failed failed"
[ "$failed" -eq 0 ]
