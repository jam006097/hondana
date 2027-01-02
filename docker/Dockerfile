FROM rust:1-bookworm AS trunk
RUN cargo install --locked --root /out trunk@0.22.3

FROM rust:1-bookworm AS audit
RUN cargo install --locked --root /out cargo-audit

FROM rust:1-bookworm AS deny
RUN cargo install --locked --root /out cargo-deny@0.22.3

FROM rust:1-bookworm AS about
RUN cargo install --locked --root /out cargo-about@0.8.4

FROM rust:1-bookworm AS mutants
RUN cargo install --locked --root /out cargo-mutants

FROM rust:1-bookworm AS coverage
RUN cargo install --locked --root /out cargo-llvm-cov

FROM node:22-bookworm-slim AS node

FROM ubuntu:24.04
RUN apt-get update \
  && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    build-essential ca-certificates curl file git pkg-config python3-venv shellcheck xauth xvfb \
    libayatana-appindicator3-dev librsvg2-dev libssl-dev libwebkit2gtk-4.1-dev libxdo-dev \
  && rm -rf /var/lib/apt/lists/*
COPY --from=trunk /usr/local/cargo/bin /usr/local/cargo/bin
COPY --from=trunk /out/bin/trunk /usr/local/bin/trunk
COPY --from=audit /out/bin/cargo-audit /usr/local/bin/cargo-audit
COPY --from=about /out/bin/cargo-about /usr/local/bin/cargo-about
COPY --from=deny /out/bin/cargo-deny /usr/local/bin/cargo-deny
COPY --from=mutants /out/bin/cargo-mutants /usr/local/bin/cargo-mutants
COPY --from=coverage /out/bin/cargo-llvm-cov /usr/local/bin/cargo-llvm-cov
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/root/.cargo PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
  && rustup toolchain install stable --profile minimal --no-self-update \
    --component clippy --component rustfmt --component llvm-tools --target wasm32-unknown-unknown \
  && git config --system --add safe.directory /work/hondana
RUN python3 -m venv /opt/lizard \
  && /opt/lizard/bin/pip install --no-cache-dir lizard==1.26.3 \
  && ln -s /opt/lizard/bin/lizard /usr/local/bin/lizard
WORKDIR /work/hondana
CMD ["bash"]
