# mlogtk - Mindustry Logic toolkit

A program and Rust library for simulating [*mlog* (Mindustry Logic)](#what-is-mlog)

## Status

Currently the library can be used to parse and execute *mlog* programs composed of any arithmetic or control flow instructions, along with memory reads and writes.

## Project goals

The main goal of this project is to create a high-level language compiler targeting *mlog* so that I can run stupid stuff that nobody was meant to run on the in-game computers.

## What is *mlog*?

Mindustry Logic (*mlog*) is the assembly-like scripting language used in the factory automation RTS game Mindustry to program small and very limited computers, enabling more advanced automation. The in-game editor is not very practical for large and/or complex programs, but the game allows importing and exporting code in a textual assembly-like format, allowing users to use a text editor for programming or even generate code programmatically.

[Mindustry home page](https://mindustrygame.github.io/)  
[More about *mlog*](https://mindustrygame.github.io/wiki/logic/0-introduction/)
