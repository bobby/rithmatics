SHELL := bash
.ONESHELL:
.SHELLFLAGS := -eu -o pipefail -c
.DELETE_ON_ERROR:
MAKEFLAGS += --warn-undefined-variables
MAKEFLAGS += --no-builtin-rules

.PHONY: default
default: build

# Dev Util

.PHONY: bootstrap
bootstrap:
	-brew install godot rustup-init llvm tokei
	-rustup-init -y
	-rustup update

.PHONY: clean
clean:
	cargo clean

.PHONY: loc
loc:
	tokei src/ Makefile Cargo.toml default_env.tres project.godot

# Rust Library Dev Workflow

.PHONY: test
test:
	cargo test

.PHONY: bench
bench:
	cargo bench

.PHONY: dev
dev:
	cargo build
	ln -sf ../target/debug/librithmatics.dylib godot/librithmatics.dylib

.PHONY: lib
lib:
	cargo build --release
	ln -sf ../target/release/librithmatics.dylib godot/librithmatics.dylib

# Game Dev Workflow

GODOT:=/Applications/Godot.app/Contents/MacOS/Godot --path ./godot

.PHONY: editor
editor:
	$(GODOT) -e

SCENE:=

.PHONY: debug
debug: dev
	$(GODOT) -d $(SCENE)

.PHONY: run
run: lib
	$(GODOT) $(SCENE)

VERSION:=$(shell git rev-parse --short=10 HEAD)

FORMAT:="Linux/X11"

.PHONY: build
build: lib
	$(GODOT) --export $(FORMAT) ./target/rithmatics
