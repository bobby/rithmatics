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

This project uses Cargo and Make for building, testing, etc. the Rust library code.

``` bash
cargo test
```

The project also uses the Godot game engine as its runtime environment.
