#!/usr/bin/env bash
# Runs a script in a container that has everything to build Mesh, with Podman
# or Docker:
#
#   packaging/container.sh linux   packaging/build-linux.sh     → dist/deb/*.deb
#   packaging/container.sh linux   packaging/test-cue.sh
#   packaging/container.sh windows packaging/build-windows.sh   → dist/windows/*.zip
#   packaging/container.sh linux   --name                       (only prints the image's name)
#
# The image comes from GitHub if it is there and you may read it, otherwise it
# is built here, which takes about 15 minutes, once.
set -euo pipefail

SYSTEM=$1; shift
cd "$(dirname "$0")/.."

# The name has a checksum of everything that goes into the image, so a change
# there makes a new one and nothing else does
INPUTS=("packaging/images/$SYSTEM.Dockerfile" packaging/stems-cpp/* rust-toolchain.toml)
[[ $SYSTEM == windows ]] && INPUTS+=(packaging/images/windows/*)
VERSION=$(sha256sum "${INPUTS[@]}" | sha256sum | cut -c1-16)
IMAGE="ghcr.io/${MESH_IMAGE_OWNER:-datao1}/mesh-build-$SYSTEM:$VERSION"
if [[ "${1:-}" == --name ]]; then
  echo "$IMAGE"
  exit
fi

if command -v docker > /dev/null; then CTR=docker
elif command -v podman > /dev/null; then CTR=podman
else
  echo "Needs Docker or Podman. On NixOS: virtualisation.podman.enable = true" >&2
  exit 1
fi

if ! $CTR image inspect "$IMAGE" > /dev/null 2>&1 && ! $CTR pull -q "$IMAGE"; then
  echo "==> Building the image $IMAGE"
  $CTR build -f "packaging/images/$SYSTEM.Dockerfile" -t "$IMAGE" .
fi

mkdir -p "target/$SYSTEM-build" dist
# Docker leaves files that belong to root, Podman does not
OWNER=
[[ $CTR == docker ]] && OWNER="$(id -u):$(id -g)"
exec $CTR run --rm \
  -v "$PWD:/project:ro" \
  -v "$PWD/target/$SYSTEM-build:/build" \
  -v "$PWD/dist:/dist" \
  -e OWNER="$OWNER" -e DEBUG_CONSOLE="${DEBUG_CONSOLE:-}" \
  -w /project "$IMAGE" \
  bash -c 'trap "[ -z \"$OWNER\" ] || chown -R \"$OWNER\" /build /dist" EXIT; bash "$@"' bash "$@"
