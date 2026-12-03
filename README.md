# barnsley: Iterated Function Systems in Rust
[![Crates.io](https://img.shields.io/crates/v/barnsley.svg)](https://crates.io/crates/barnsley)
[![Crates.io](https://img.shields.io/crates/d/barnsley.svg)](https://crates.io/crates/barnsley)
[![CI](https://github.com/jmbhughes/barnsley/actions/workflows/ci.yml/badge.svg)](https://github.com/jmbhughes/barnsley/actions/workflows/ci.yml)

Make your own images like this! Look at at all the variety in the [examples](examples/).

![example image](https://github.com/jmbhughes/barnsley/blob/main/examples/example4.png?raw=true)

## Make your own!
You can use [this website](https://jmbhughes.com/barnsley_gui/) to generate your own IFS and animations right in the browser. 

This website is built in the [barnsley_gui repo](https://github.com/jmbhughes/barnsley_gui). 

## How to run crate
### Install
Rust is required to run this code. [Installation of Rust is easy though](https://www.rust-lang.org/tools/install). 
Once you have rust, install Barnsley with `cargo install barnsley`. 

Then, you can run from a template or a config.

### From a template
A template toml file specifies the image properties, the evaluation properties, and which transforms to run. 
Since you have not specified the parameters of the transforms, they're generated randomly. 
[This is an example template.](example_template.toml)
You can use the `construct` command in the program to generate a specific instance of parameters and then evaluate it
to create an image. 

1. Install with `cargo install barnsley`
2. Using Rust, run `barnsley construct example_template.toml > test.json`
3. Look at your picture in the test.png file and the configuration in test.json

### From a config
A config json file specifies the image properties, the evaluation properties, and the specific parameters of transforms. 
It can be used to recreate an image at a later date. 

1. Install with `cargo install barnsley`. 
2. Using Rust, run `barnsley evaluate examples/example7.json`
3. Look at the example7.png file to see the result. Note how it matches the one in the examples directory!

### Make a movie
You can morph one config into another and save the result as an animated GIF.
Both configs need the same number and types of transforms, in the same order.
The image and evaluation settings come from the start config.

1. Install with `cargo install barnsley`.
2. Make two configs, for example by copying `examples/example7.json` and changing some numbers in the copy.
3. Run `barnsley animate start.json end.json --frames 60 --fps 20 --output movie.gif`.

In Rust, `AnimationSequence::ifs_at_step` gives the in-between IFS for any frame, and `animation::encode_gif` turns frames into GIF bytes.

## Implemented transforms
- LinearTransform
- AffineTransform
- MoebiusTransform
- InverseJuliaTransform

Try different combinations of them to generate new images. 

## Origins
This code is based on [pyifs](https://github.com/jtauber/pyifs) written by [James Tauber](https://github.com/jtauber) for Python. 

The crate name is in honor of Michael Barnsley, a leading researcher of iterated function systems.
