use image::GenericImageView;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let image = image::open("assets/skink.png")?;

    let frame_width = 32;
    let frame_height = 32;
    let columns = image.width() / frame_width;
    let rows = image.height() / frame_height;

    fs::create_dir_all("assets/frames")?;

    let mut index = 0;

    for row in 0..rows {
        for column in 0..columns {
            let frame = image.crop_imm(
                column * frame_width,
                row * frame_height,
                frame_width,
                frame_height,
            );
            let frame = frame.resize_exact(
                128,
                128,
                image::imageops::FilterType::Nearest,
            );

            frame.save(format!("assets/frames/frame_{index:02}.png"))?;
            index += 1;
        }
    }

    println!("Saved {index} frames.");
    Ok(())
}