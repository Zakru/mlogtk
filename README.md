# mlogtk - Mindustry Logic toolkit

A program and Rust library for simulating [*mlog* (Mindustry Logic)](#what-is-mlog) and a high-level language targeting it

## Status

Currently the `sim` crate can be used to parse and execute *mlog* programs composed of any arithmetic or control flow instructions, along with memory reads and writes. `lang` has infrastructure set up for parsing the high-level language and emitting assembly.

## Project goals

The main goal of this project is to create a high-level language compiler targeting *mlog* so that I can run stupid stuff that nobody was meant to run on the in-game computers.

## Project structure

The `sim` crate (pending refactor) contains the assembly language definition, parser and simulator. TODO: Separate into three crates (or four if a CLI should be separate from the runtime lib) based on these responsibilities.

The `lang` crate (name TBD, maybe just MTL for **m**log **t**oolkit **l**anguage) is the high-level language compiler implementation.

## What is *mlog*?

Mindustry Logic (*mlog*) is the assembly-like scripting language used in the factory automation RTS game Mindustry to program small and very limited computers, enabling more advanced automation. The in-game editor is not very practical for large and/or complex programs, but the game allows importing and exporting code in a textual assembly-like format, allowing users to use a text editor for programming or even generate code programmatically.

[Mindustry home page](https://mindustrygame.github.io/)
[More about *mlog*](https://mindustrygame.github.io/wiki/logic/0-introduction/)
