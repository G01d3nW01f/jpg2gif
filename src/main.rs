use clap::Parser;
use gif::{Encoder, Frame, Repeat};
use glob::glob;
use image::{imageops::FilterType, GenericImageView};
use std::fs::File;
use std::path::Path;
use chrono::Local;

/// JPG directory → GIF converter
#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    /// Input directory (default: current directory)
    #[arg(long, default_value = ".")]
    input: String,

    /// Output gif filename (default: YYYYMMDD.gif)
    #[arg(long)]
    output: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let output_name = args.output.unwrap_or_else(|| {
        format!("{}.gif", Local::now().format("%Y%m%d"))
    });

    let pattern = format!("{}/{}", args.input, "*.jpg");
    let mut images = Vec::new();

    println!("📂 input dir  : {}", args.input);
    println!("🎞 output gif: {}", output_name);

    // JPG 読み込み
    for entry in glob(&pattern)? {
        match entry {
            Ok(path) => match image::open(&path) {
                Ok(img) => images.push(img.to_rgba8()),
                Err(e) => eprintln!("⚠️ skipped broken jpg: {:?} ({})", path, e),
            },
            Err(e) => eprintln!("glob error: {}", e),
        }
    }

    if images.is_empty() {
        eprintln!("❌ No valid JPG files found");
        return Ok(());
    }

    // Size
    let (width, height) = images[0].dimensions();
    let resized: Vec<_> = images.into_iter()
        .map(|img| {
            if img.dimensions() != (width, height) {
                image::imageops::resize(&img, width, height, FilterType::Triangle)
            } else {
                img
            }
        })
        .collect();

    // GIF writing
    let mut file = File::create(&output_name)?;
    let mut encoder = Encoder::new(&mut file, width as u16, height as u16, &[])?;
    encoder.set_repeat(Repeat::Infinite)?;

    for mut img in resized {
        let mut frame = Frame::from_rgba_speed(
            width as u16,
            height as u16,
            &mut img,
            10, // balance for speed and compress
        );
        frame.delay = 10; // 100ms
        encoder.write_frame(&frame)?;
    }

    println!("✅ GIF created successfully");
    Ok(())
}

