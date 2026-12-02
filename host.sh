#!/usr/bin/env bash
# The arena (router Cell) in a container. The laptop only needs Docker.
#
#   ./host.sh start    build the image if needed, start the arena, wait until it's ready
#   ./host.sh stop     stop and remove the arena container
#   ./host.sh logs     follow the runtime's log
#   ./host.sh status   myrmic network + myrmic cells, from inside the container
#   ./host.sh shell    a shell inside the container
#   ./host.sh build    rebuild the image (after changing arena/ or docker/)
set -euo pipefail
cd "$(dirname "$0")"

IMAGE=myrmic-arena
NAME=myrmic-arena

build() {
    docker build -t "$IMAGE" -f docker/Dockerfile .
}

start() {
    docker image inspect "$IMAGE" >/dev/null 2>&1 || build
    docker rm -f "$NAME" >/dev/null 2>&1 || true
    # host network: the boards find the runtime, and localhost:8080 works
    docker run -d --name "$NAME" --network host "$IMAGE" >/dev/null
    echo "Starting the arena..."
    for _ in $(seq 1 90); do
        logs=$(docker logs "$NAME" 2>&1 || true)
        if grep -q "ARENA READY" <<<"$logs"; then
            ip=$(hostname -I | awk '{print $1}')
            echo "Ready."
            echo "  On this laptop:  http://localhost:8080/arena/"
            echo "  For attendees:   http://$ip:8080/arena/"
            return 0
        fi
        if grep -q "ARENA FAILED" <<<"$logs"; then
            echo "Failed. Log:"; docker logs --tail 40 "$NAME"; return 1
        fi
        sleep 2
    done
    echo "Not ready after 3 minutes. Log:"; docker logs --tail 40 "$NAME"; return 1
}

case "${1:-}" in
    start)  start ;;
    stop)   docker rm -f "$NAME" >/dev/null && echo "Arena stopped." ;;
    logs)   docker logs -f "$NAME" ;;
    status) docker exec "$NAME" myrmic network --once; docker exec "$NAME" myrmic cells --once ;;
    shell)  docker exec -it "$NAME" bash ;;
    build)  build ;;
    *)      sed -n '2,10p' "$0"; exit 1 ;;
esac
