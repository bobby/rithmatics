SHELL := bash
.ONESHELL:
.SHELLFLAGS := -eu -o pipefail -c
.DELETE_ON_ERROR:
MAKEFLAGS += --warn-undefined-variables
MAKEFLAGS += --no-builtin-rules

.PHONY: default
default: build

TARGETS = x86_64-apple-darwin aarch64-apple-ios x86_64-apple-ios aarch64-linux-android x86_64-linux-android

RELATIVE_TARGET_PATH:=../target

# Dev Util

.PHONY: bootstrap
bootstrap:
	-brew install godot rustup-init llvm tokei
	-rustup-init -y
	-rustup update
	-rustup target add $(TARGETS)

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

# TODO: DRY this up a bit, perhaps via $(TARGETS)?

.PHONY: x86_64-apple-darwin-debug
x86_64-apple-darwin-debug:
	cargo build --target=x86_64-apple-darwin
	ln -sf $(RELATIVE_TARGET_PATH)/x86_64-apple-darwin/debug/librithmatics.dylib godot/librithmatics.dylib

.PHONY: x86_64-apple-darwin
x86_64-apple-darwin:
	cargo build --release --target=x86_64-apple-darwin
	ln -sf $(RELATIVE_TARGET_PATH)/x86_64-apple-darwin/debug/librithmatics.dylib godot/librithmatics.dylib

.PHONY: aarch64-apple-ios-debug
aarch64-apple-ios-debug:
#	cargo build --target=aarch64-apple-ios
#	ln -sf $(RELATIVE_TARGET_PATH)/debug/librithmatics.dylib godot/librithmatics.dylib

.PHONY: aarch64-apple-ios
aarch64-apple-ios:
#	cargo build --release --target=aarch64-apple-ios
#	ln -sf $(RELATIVE_TARGET_PATH)/release/librithmatics.dylib godot/librithmatics.dylib

.PHONY: x86_64-apple-ios-debug
x86_64-apple-ios-debug:
#	cargo build --target=x86_64-apple-ios
#	ln -sf $(RELATIVE_TARGET_PATH)/debug/librithmatics.dylib godot/librithmatics.dylib

.PHONY: x86_64-apple-ios
x86_64-apple-ios:
#	cargo build --release --target=x86_64-apple-ios
#	ln -sf $(RELATIVE_TARGET_PATH)/release/librithmatics.dylib godot/librithmatics.dylib

.PHONY: aarch64-linux-android-debug
aarch64-linux-android-debug:
#	cargo build --target=aarch64-linux-android
#	ln -sf $(RELATIVE_TARGET_PATH)/debug/librithmatics.dylib godot/librithmatics.dylib

.PHONY: aarch64-linux-android
aarch64-linux-android:
#	cargo build --release --target=aarch64-linux-android
#	ln -sf $(RELATIVE_TARGET_PATH)/release/librithmatics.dylib godot/librithmatics.dylib

.PHONY: x86_64-linux-android-debug
x86_64-linux-android-debug:
#	cargo build --target=x86_64-linux-android
#	ln -sf $(RELATIVE_TARGET_PATH)/debug/librithmatics.dylib godot/librithmatics.dylib

.PHONY: x86_64-linux-android
x86_64-linux-android:
#	cargo build --release --target=x86_64-linux-android
#	ln -sf $(RELATIVE_TARGET_PATH)/release/librithmatics.dylib godot/librithmatics.dylib

# Game Dev Workflow

GODOT:=/Applications/Godot.app/Contents/MacOS/Godot --path ./godot

.PHONY: editor
editor:
	$(GODOT) -e

SCENE:=

.PHONY: debug
debug: $(addsuffix -debug, $(TARGETS))
	$(GODOT) -d $(SCENE)

.PHONY: run
run: $(TARGETS)
	$(GODOT) $(SCENE)

VERSION:=$(shell git rev-parse --short=10 HEAD)

FORMAT:="Mac OSX"

.PHONY: build
build: $(TARGETS)
	$(GODOT) --export $(FORMAT) $(RELATIVE_TARGET_PATH)/rithmatics.zip
