IMAGE ?= ghcr.io/kobbler-media/instakob
TAG ?= dev
KOBLIBS_DIR ?= ../koblibs

.PHONY: all check test web image

all: check test web image

check:
	cd server && cargo fmt --check && cargo clippy --all-targets -- -D warnings
	cd web && npm run check
	shellcheck install.sh

test:
	cd server && cargo test
	cd web && npm test

web:
	cd web && npm run build

image:
	docker build --build-context koblibs=$(KOBLIBS_DIR) -t $(IMAGE):$(TAG) .
