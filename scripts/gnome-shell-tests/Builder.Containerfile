# Where scripts/gnome-shell-tests.sh builds the tests outside Linux: Ubuntu
# 24.04, on which CI builds the workspace and the release builds the .deb, with
# the system libraries and build tools of packaging/linux/install-build-dependencies.sh,
# the one list of them, and the Rust toolchain that rust-toolchain.toml pins,
# without the components that it adds for the QA. Its build context is
# packaging/linux.
FROM docker.io/library/ubuntu:24.04
ARG TOOLCHAIN

ENV DEBIAN_FRONTEND=noninteractive
# What the script itself needs before it installs the rest, and a C toolchain
# for the build scripts of the crates.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl build-essential \
    && rm -rf /var/lib/apt/lists/*
COPY install-build-dependencies.sh /tmp/
RUN /tmp/install-build-dependencies.sh && rm -rf /var/lib/apt/lists/* /tmp/install-build-dependencies.sh
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 --fail --silent --show-error https://sh.rustup.rs \
        | sh -s -- -y --no-modify-path --profile minimal --default-toolchain "$TOOLCHAIN"
