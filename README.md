# dev-workshop-host

What the host needs to run the Myrmic workshop. Not for attendees.

To test everything on real boards before the event: [`TESTING.md`](TESTING.md).

The slides: [`slides/`](slides/) (`.pptx` with the click build-ups, `.pdf` static).

## The arena

The arena is the **router**, a WASM Cell, running on a Myrmic runtime inside a Docker container. The router:

- receives the `tank` Commands the attendees' boards send;
- serves the arena page at `http://<laptop-ip>:8080/arena/`;
- moves the tanks on that page.

The router needs the Myrmic CLI from the `jezza/gateway` branch (it adds the gateway changes the arena uses). That CLI lives **only in the container**, so the laptop keeps its normal 0.7.1 CLI.

## Use

Needs only Docker.

```sh
./host.sh start     # build the image the first time (long), start the arena, wait until ready
./host.sh status    # myrmic network + myrmic cells, from inside the container
./host.sh logs      # follow the runtime's log
./host.sh stop      # stop the arena
./host.sh shell     # a shell inside the container
./host.sh build     # rebuild the image after changing arena/ or docker/
```

`start` prints the address for the projector and the one attendees can open.

**Before starting at the venue**

- Firewall off: `sudo ufw disable` (on again afterwards: `sudo ufw enable`). The boards find the runtime by multicast on port 7446, then connect on a port that changes at every start.
- IPv6 on: `cat /proc/sys/net/ipv6/conf/all/disable_ipv6` prints `0`.
- Port 8080 free: only one runtime with a gateway at a time (stop the failover demo's runtime first).

## What the container does

The same steps as the tested dry run (DRY-RUN round B):

| Step | Where |
|---|---|
| Install the tools and Rust | `docker/Dockerfile` |
| Build the Myrmic CLI from `jezza/gateway` @ `9557a79` | `docker/Dockerfile` |
| Build the router once, so starting is quick | `docker/Dockerfile` |
| `myrmic runtime start --tmp -t control -n arena ./runtime.yml` | `docker/start-arena.sh` |
| `myrmic replicate -t control scope:CELLS` | `docker/start-arena.sh` |
| `myrmic deploy router` | `docker/start-arena.sh` |

The container uses the laptop's network (`--network host`), so the boards find it and `localhost:8080` works.

## Where the code comes from

| Path | From |
|---|---|
| `arena/router/` | `peeriot/myrmic-demo`, `battle-arena/router` @ `5288bec` (Jeremy), unchanged. `assets/` is the built arena page |
| `arena/runtime.yml` | `battle-arena/runtime.yml` @ `5288bec`, unchanged |
| `arena/commons/` | `battle-arena/commons` @ `5288bec`, trimmed to `tank.rs` (the router doesn't use the LED drivers) |

`arena/commons/src/tank.rs` is the same code as the attendees' `tank.rs` (exercise 6). Keep them identical: it's the format the boards and the router agree on.

The arena page's sources (`battle-arena/web`) stay in `myrmic-demo`; only the built page is here.
