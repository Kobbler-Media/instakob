#!/bin/sh
# Kobbler installer bootstrap. Checks Docker, then runs the instakob setup container, which
# serves the setup wizard in your browser and drives Docker to start Kobbler.
#
#   curl -fsSL https://raw.githubusercontent.com/Kobbler-Media/instakob/main/install.sh | sh
#
# Options:
#   --dir DIR      install folder (default: the existing install, else ~/kobbler)
#   --lan          let other computers open the setup page (for a server with no screen)
#   --port N       setup page port (default 8099)
#   --image IMG    setup image (default ghcr.io/kobbler-media/instakob:latest)
#   --keep         keep the setup page running after you finish
#
# After the first run, <install folder>/instakob runs this same script again.
set -eu

IMAGE=${INSTAKOB_IMAGE:-ghcr.io/kobbler-media/instakob:latest}
PORT=8099
LAN=0
KEEP=0
DIR=""
LABEL=dev.kobbler.instakob.dir

say() { printf '%s\n' "$*"; }
die() { printf '\n  %s\n\n' "$*" >&2; exit 1; }

while [ $# -gt 0 ]; do
	case "$1" in
		--dir) DIR=${2:?--dir needs a folder}; shift 2 ;;
		--lan) LAN=1; shift ;;
		--port) PORT=${2:?--port needs a number}; shift 2 ;;
		--image) IMAGE=${2:?--image needs an image}; shift 2 ;;
		--keep) KEEP=1; shift ;;
		-h|--help) sed -n '2,16p' "$0" 2>/dev/null || true; exit 0 ;;
		*) die "Unknown option: $1" ;;
	esac
done

OS=$(uname -s)

command -v docker >/dev/null 2>&1 || {
	case "$OS" in
		Darwin) die "Docker isn't installed. Install Docker Desktop from https://www.docker.com/products/docker-desktop/, start it, then run this again." ;;
		*) die "Docker isn't installed. Install Docker Engine for your distribution (https://docs.docker.com/engine/install/), then run this again." ;;
	esac
}

if ! err=$(docker info 2>&1 >/dev/null); then
	case "$err" in
		*"permission denied"*)
			die "Your user can't use Docker yet. Run: sudo usermod -aG docker $(id -un)
  then log out and back in (or run: newgrp docker), and run this again." ;;
		*) die "Docker isn't running. Start Docker (Docker Desktop, or: sudo systemctl start docker) and run this again." ;;
	esac
fi

docker compose version >/dev/null 2>&1 || die "Docker Compose v2 is missing. Install the docker-compose-plugin package (https://docs.docker.com/compose/install/linux/) and run this again."

# Find an existing install before falling back to ~/kobbler, so a re-run lands on it.
if [ -z "$DIR" ]; then
	here=$(cd "$(dirname "$0")" 2>/dev/null && pwd || true)
	if [ -n "$here" ] && [ -f "$here/instakob.json" ]; then
		DIR=$here
	elif [ -f "$PWD/instakob.json" ]; then
		DIR=$PWD
	elif [ -f "$HOME/kobbler/instakob.json" ]; then
		DIR=$HOME/kobbler
	else
		DIR=$(docker ps -a --filter "label=$LABEL" --format "{{.Label \"$LABEL\"}}" 2>/dev/null | head -n 1)
		[ -n "$DIR" ] || DIR=$HOME/kobbler
	fi
fi
case "$DIR" in /*) ;; *) DIR=$PWD/$DIR ;; esac
mkdir -p "$DIR" || die "Couldn't create $DIR"
DIR=$(cd "$DIR" && pwd -P)

lan_ip() {
	case "$OS" in
		Darwin) ipconfig getifaddr en0 2>/dev/null || ipconfig getifaddr en1 2>/dev/null || true ;;
		*) ip route get 1.1.1.1 2>/dev/null | sed -n 's/.* src \([0-9.]*\).*/\1/p' | head -n 1 ;;
	esac
}
HOST_IP=$(lan_ip)

host_tz() {
	if [ -n "${TZ:-}" ]; then printf '%s' "$TZ"
	elif [ -f /etc/timezone ]; then cat /etc/timezone
	else readlink /etc/localtime 2>/dev/null | sed 's|.*/zoneinfo/||'
	fi
}

if [ "$LAN" = 1 ]; then
	PUBLISH="$PORT:8099"
	PUBLIC="http://${HOST_IP:-localhost}:$PORT"
else
	PUBLISH="127.0.0.1:$PORT:8099"
	PUBLIC="http://localhost:$PORT"
fi

say ""
say "  Getting Kobbler setup ready (installing into $DIR)…"
case "$IMAGE" in
	*/*) docker pull -q "$IMAGE" >/dev/null || die "Couldn't download $IMAGE. Check your internet connection and try again." ;;
esac

# Leave the re-run shortcut next to the install.
if docker run --rm --entrypoint cat "$IMAGE" /app/install.sh >"$DIR/instakob.tmp"; then
	chmod +x "$DIR/instakob.tmp"
	mv "$DIR/instakob.tmp" "$DIR/instakob"
else
	rm -f "$DIR/instakob.tmp"
fi

docker rm -f instakob-setup >/dev/null 2>&1 || true

# The install folder is mounted at the same path inside, because the host's Docker resolves the
# paths the setup container writes into compose.yml.
exec docker run --rm --name instakob-setup \
	-v /var/run/docker.sock:/var/run/docker.sock \
	-v "$DIR:$DIR" \
	-e INSTAKOB_DIR="$DIR" \
	-e INSTAKOB_HOST_IP="$HOST_IP" \
	-e INSTAKOB_TZ="$(host_tz)" \
	-e INSTAKOB_UID="$(id -u)" \
	-e INSTAKOB_GID="$(id -g)" \
	-e INSTAKOB_PUBLIC_URL="$PUBLIC" \
	-e INSTAKOB_KEEP="$( [ "$KEEP" = 1 ] && echo 1 || true )" \
	-p "$PUBLISH" \
	"$IMAGE"
