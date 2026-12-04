#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
#
# Store one cliphist item, then wipe the database when it reaches LIMIT.
# Use as the wl-paste watch target:
#   wl-paste --type text --watch ~/.config/hypr/scripts/cliphist-rotate.sh
#
# CLIPHIST_MAX_ITEMS overrides the default 450.
# CLIPHIST_DB is for testing against a separate database.
set -eu

limit="${CLIPHIST_MAX_ITEMS:-450}"
args=""
if [ -n "${CLIPHIST_DB:-}" ]; then
    args="-db-path ${CLIPHIST_DB}"
fi

# shellcheck disable=SC2086
cliphist $args -max-items "$limit" store

# shellcheck disable=SC2086
count="$(cliphist $args list | wc -l)"
if [ "$count" -ge "$limit" ]; then
    # shellcheck disable=SC2086
    cliphist $args wipe
fi
