#!/bin/sh
# Follows main on a preview server (okf/ops/preview.md): when main has a new
# commit and its preview image ghcr.io/<repo>:sha-<commit> exists, the
# checkout moves to that commit and the demo instance restarts on that image.
# Compose file and image always come from the same commit. Run by
# ulb-preview.timer; safe to run by hand and any number of times.
set -eu

# One function, so the shell has read all of it before the checkout below
# replaces this file.
main() {
    DIR=${ULB_PREVIEW_DIR:-/opt/ulb-preview}
    IMAGE=${ULB_PREVIEW_IMAGE:-ghcr.io/ulb-better-erp/ulb-better-erp}
    # Host settings (APP_URL, ULB_PORT, ...); optional.
    SETTINGS=${ULB_PREVIEW_SETTINGS:-/etc/ulb-preview.env}

    cd "$DIR"
    git fetch --quiet origin main
    sha=$(git rev-parse FETCH_HEAD)
    current=$(cat .preview-sha 2>/dev/null || true)
    if [ "$sha" = "$current" ]; then
        return 0
    fi
    # CI and the image build take a while after a merge; try again on the next tick.
    if ! docker manifest inspect "$IMAGE:sha-$sha" > /dev/null 2>&1; then
        echo "ulb-preview: no image for $sha yet"
        return 0
    fi
    git checkout --quiet --detach "$sha"
    set -- --env-file demo.env
    if [ -f "$SETTINGS" ]; then
        set -- "$@" --env-file "$SETTINGS"
    fi
    ULB_IMAGE="$IMAGE:sha-$sha" docker compose "$@" up -d --no-build --pull always --remove-orphans
    echo "$sha" > .preview-sha
    echo "ulb-preview: now at $sha"
}

main "$@"
