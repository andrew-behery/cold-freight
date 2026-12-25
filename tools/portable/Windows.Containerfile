# Keep the Windows cross compiler independent of the Linux glibc baseline.
FROM docker.io/library/debian@sha256:110eb7328fd5fe79e6ffe98b9049db1d444f645f6978f5b3575aefdf998d4dea
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    build-essential cmake ninja-build pkg-config python3 xz-utils \
    g++-mingw-w64-x86-64-posix binutils-mingw-w64-x86-64 \
    webp librsvg2-bin imagemagick && rm -rf /var/lib/apt/lists/*
