## Rithmatics

A game, written in Rust, bringing to life the Rithmatics magic system
and dueling format from Brandon Sanderson's novel *The Rithmatist*.

### Architecture and Philosophy

Let's experiment with using:

* The [Godot game engine](https://godotengine.org/) via its [rust bindings](https://godot-rust.github.io/)
* A custom Event Store built atop [Sled](https://crates.io/crates/sled) for event storage
* [CloudEvents](https://cloudevents.io/) via its [rust-sdk](https://crates.io/crates/cloudevents) as our event format
* An ECS system for storing Read Models, either [Legion](https://github.com/amethyst/legion) or [Specs](https://github.com/amethyst/specs)
* A re-frame-like CQRS+ES architecture, with view rendering and event
  origination at the edge in Godot, and everything else in Rust

### Usage

This project uses a Makefile for building, testing, etc.

To install all dependencies (only tested on Mac OS!):

``` bash
make bootstrap
```

To test, build, etc. the Rust library that comprises the heart of the game:

``` bash
make clean
make test
make bench
make dev # debug build
make lib # release build
```

The project also uses the Godot game engine as its runtime environment.  To interact with Godot:

``` bash
make editor # runs the Godot editor for this project
make debug  # runs the game in debug mode
make run    # runs the game
make build  # or just `make`, the default, builds the game and exports it in the given FORMAT (defaults to Linux/X11)
```

#### Configuring Godot

You'll need to download and install the Godot Export Templates.
