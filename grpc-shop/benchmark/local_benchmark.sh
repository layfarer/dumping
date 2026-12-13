#!/usr/bin/env bash
# Benchmark services running on this machine.

HOST=${HOST:-127.0.0.1}
LABEL=local
source "$(dirname "$0")/benchmark_common.sh"
