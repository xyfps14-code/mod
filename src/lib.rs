name: Build plugin

on:
  push:
  workflow_dispatch:

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      # Attempt 1: prebuilt toolchain image (tag taken from a real 2023 Skyline workflow)
      - name: Build in prebuilt image
        id: docker_build
        continue-on-error: true
        run: |
          docker run --rm \
            -v "$PWD":/work -w /work \
            -e HOME=/root \
            jugeeya/cargo-skyline:2.1.0 \
            /root/.cargo/bin/cargo skyline build --release

      # Attempt 2: install the toolchain on the runner (retries for GitHub rate limits)
      - name: Build natively
        if: steps.docker_build.outcome != 'success'
        run: |
          rustup toolchain install nightly
          rustup default nightly
          cargo install cargo-skyline
          for i in 1 2 3 4 5; do
            cargo skyline update-std && break
            echo "update-std failed (attempt $i), retrying in 30s"
            sleep 30
          done
          cargo skyline build --release

      - name: Upload .nro
        uses: actions/upload-artifact@v4
        with:
          name: plugin
          path: target/aarch64-skyline-switch/release/*.nro
          if-no-files-found: error
