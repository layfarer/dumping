#!/usr/bin/env bash
# Benchmark services running on the remote machine.

HOST=${HOST:-100.89.125.30}
LABEL=remote
source "$(dirname "$0")/benchmark_common.sh"
