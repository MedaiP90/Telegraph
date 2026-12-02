# syntax=docker/dockerfile:1
# SPDX-License-Identifier: GPL-3.0-or-later
# Builder image of one package format (D-033): the dependencies, the Rust toolchain,
# and for the AppImage the compiled GTK stack. It holds no source and no secrets.
#
# docker build -f build-aux/builder.Dockerfile --build-arg BASE=fedora:44 \
#     --build-arg FORMAT=fedora .

ARG BASE
FROM ${BASE}
ARG FORMAT
# The bind mount keeps the repository out of the image layers.
RUN --mount=type=bind,target=/src \
    /src/scripts/package/install-git.sh \
    && TELEGRAPH_PREPARE_ONLY=1 /src/scripts/package/${FORMAT}.sh 0.0.0 \
    && rm -rf /tmp/telegraph-package
ENV TELEGRAPH_BUILDER_IMAGE=1
