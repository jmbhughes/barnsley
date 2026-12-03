#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

use barnsley::animation::{encode_gif, AnimationSequence};
use barnsley::config::*;
use barnsley::ifs::IFS;
use barnsley::image::Image;
use barnsley::template::*;
use clap::{Parser, Subcommand};
use std::fs::File;
use std::io::Read;



#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generates a config from a template
    Generate { template_path: String },
    /// Evaluates a config file
    Evaluate { config_path: String},
    /// Generates a config from a template and evaluates it, combo of generate and evaluate
    Construct { template_path: String},
    /// Makes an animated GIF that morphs from one config to another.
    /// Both configs need the same number and types of transforms.
    /// Image and evaluation settings come from the start config.
    Animate {
        start_config_path: String,
        end_config_path: String,
        /// Number of frames in the movie
        #[arg(long, default_value_t = 60)]
        frames: usize,
        /// Frames per second
        #[arg(long, default_value_t = 20.0)]
        fps: f32,
        /// Where to write the GIF
        #[arg(short, long, default_value = "animation.gif")]
        output: String,
    }
}

fn config_to_ifs(config: &Config) -> IFS {
    let mut ifs = IFS::new();
    for transform in config.transforms.iter() {
        ifs.add_transform(*transform);
    }
    ifs
}

fn load_template(template_path: &String) -> Template{
    let mut file = File::open(template_path).unwrap();
    let mut data = String::new();
    file.read_to_string(&mut data).unwrap();
    toml::from_str(&data).unwrap()
}

fn load_config(config_path: &String) -> Config {
    let mut file = File::open(config_path).unwrap();
    let mut data = String::new();
    file.read_to_string(&mut data).unwrap();
    serde_json::from_str(&data).unwrap()
}


fn main() {
    let cli = Cli::parse();

    // You can check for the existence of subcommands, and if found use their
    // matches just as you would the top level cmd
    match &cli.command {
        Commands::Generate { template_path } => {
            let config = load_template(template_path).generate();
            println!("{}", serde_json::to_string(&config).unwrap());
        },
        Commands::Evaluate { config_path } => {
            let config = load_config(config_path);
            config.run();
        },
        Commands::Construct { template_path } => {
            let config = load_template(template_path).generate();
            println!("{}", serde_json::to_string(&config).unwrap());        
            config.run();
        },
        Commands::Animate { start_config_path, end_config_path, frames, fps, output } => {
            let start = load_config(start_config_path);
            let end = load_config(end_config_path);
            let (start_ifs, end_ifs) = (config_to_ifs(&start), config_to_ifs(&end));
            if !start_ifs.check_transforms_match(&end_ifs) {
                eprintln!("The start and end configs must have the same number and types of transforms.");
                std::process::exit(1);
            }
            let steps = frames.saturating_sub(1).max(1);
            let sequence = AnimationSequence { ifs_vec: vec![start_ifs, end_ifs], step_counts: vec![steps] };
            let width = start.image_settings.width as usize;
            let height = start.image_settings.height as usize;
            let num_points = start.evaluation_settings.num_points as usize;
            let num_iterations = start.evaluation_settings.num_iterations as usize;
            let scale = 1.max((num_points * num_iterations) / (width * height));
            let images: Vec<_> = (0..=steps)
                .map(|step| {
                    eprintln!("Rendering frame {} of {}", step + 1, steps + 1);
                    let mut image = Image::new(width, height);
                    sequence.ifs_at_step(step).evaluate(&mut image, num_points, num_iterations);
                    image.to_rgb_image(scale)
                })
                .collect();
            let bytes = encode_gif(&images, *fps).expect("could not encode GIF");
            std::fs::write(output, bytes).expect("could not write GIF");
            eprintln!("Saved {}", output);
        }
    }
}
