mod color;
mod ray;
mod vec3;

use color::Color;
use std::{fs::File, io::Write};

fn main() -> std::io::Result<()> {
    // Image

    const IMAGE_WIDTH: i32 = 256;
    const IMAGE_HEIGHT: i32 = 256;

    // Render
    let mut file = File::create("image.ppm")?;

    let head = format!("P3\n{} {}\n255\n", IMAGE_WIDTH, IMAGE_HEIGHT);
    file.write_all(head.as_bytes())?;

    for j in (0..IMAGE_HEIGHT).rev() {
        eprint!("\rScanlines remaining: {} ", j);
        for i in 0..IMAGE_WIDTH {
            let r = i as f64 / (IMAGE_WIDTH - 1) as f64;
            let g = j as f64 / (IMAGE_HEIGHT - 1) as f64;
            let b = 0.25;

            let pixel_color = Color::new(r, g, b);

            color::write_color(&mut file, pixel_color);
        }
    }
    eprint!("\nDone.\n");
    Ok(())
}
