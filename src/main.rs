use image::GenericImageView;
use std::{env, process};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 5 {
        print_uses();
        process::exit(1);
    }

    let input_path = &args[1];
    let output_path = &args[2];
    let x: u32 = args[3].parse().unwrap_or_else(|_| {
        eprintln!("Invalid value for x");
        process::exit(1);
    });
    let y: u32 = args[4].parse().unwrap_or_else(|_| {
        eprintln!("Invalid value for y");
        process::exit(1);
    });

    let mut img = image::open(input_path).unwrap_or_else(|_| {
        eprintln!("Failed to open input image");
        process::exit(1);
    });

    let dim = img.dimensions();

    let cx = dim.0 / x;
    let cy = dim.1 / y;

    for i in 0..x {
        for j in 0..y {
            let image = img.crop(cx * i, cy * j, cx, cy);
            let iname = format!("{}/crop-{}-{}.png", output_path, i, j);
            image
                .save_with_format(iname, image::ImageFormat::Png)
                .unwrap_or_else(|_| {
                    eprintln!("Failed to save cropped image");
                    process::exit(1);
                });
        }
    }
}

fn print_uses() {
    println!("Usage:");
    println!("pro-name <input-path> <output-path> <x> <y>");
}
