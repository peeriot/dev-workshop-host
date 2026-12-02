# The arena: the router Cell on a Myrmic runtime, with the jezza/gateway CLI.
# The same steps as the tested dry run (DRY-RUN.md, round B), in a container,
# so the gateway CLI never has to be installed on the laptop.
FROM ubuntu:24.04

# Compilers and tools (Setup Guide, step 1)
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl git gcc clang build-essential pkg-config libssl-dev \
 && rm -rf /var/lib/apt/lists/*

# Rust (Setup Guide, step 2). The toolchain version comes from each repo's rust-toolchain.toml.
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
ENV PATH=/root/.cargo/bin:$PATH

# The Myrmic CLI from the jezza/gateway branch, pinned to the commit we tested.
# The arena needs its gateway changes; attendees don't.
ARG MYRMIC_REV=9557a79
RUN git clone https://github.com/peeriot/myrmic /opt/myrmic \
 && cd /opt/myrmic && git checkout "$MYRMIC_REV" \
 && cargo install --locked --path swarm/myrmic-cli \
 && rm -rf /opt/myrmic

# The arena code, built once now so starting the container is quick
COPY arena /arena
WORKDIR /arena
RUN myrmic build router

COPY docker/start-arena.sh /usr/local/bin/start-arena
RUN chmod +x /usr/local/bin/start-arena
CMD ["start-arena"]
