#!/usr/bin/env bash
# Runs inside the container: the steps of DRY-RUN round B.
#   1. start the runtime (named arena, tagged control)
#   2. replicate the Cells' data to it
#   3. deploy the router
set -euo pipefail
cd /arena

# 2 and 3 run in the background, as soon as the runtime answers
(
    for _ in $(seq 1 60); do
        if myrmic replicate -t control scope:CELLS >/dev/null 2>&1; then
            break
        fi
        sleep 2
    done
    if myrmic deploy router; then
        echo "ARENA READY: http://localhost:8080/arena/"
    else
        echo "ARENA FAILED: the router could not be deployed"
    fi
) &

# 1: the runtime in the foreground, so `docker logs` shows it
exec myrmic runtime start --tmp -t control -n arena ./runtime.yml
