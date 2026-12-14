// use image::{Rgb, RgbImage};

fn main() {
    use image::{Rgb, RgbImage};

    let img = image::open("Screenshot 2025-10-18 015605.png").expect("could not open image").to_rgb8();
    let (w, h) = img.dimensions();
    println!("dimensions {}, {}", w, h);

    let mut outx = RgbImage::new(w, h);
    let mut outy = RgbImage::new(w, h);
    let mut outxy = RgbImage::new(w, h);

    
    for y in 0..h {
        for x in 0..w {
            

            if x == 0 || x == w-1 {
                // let [r, g, b] = img.get_pixel(x, y).0;
                outx.put_pixel(x, y, Rgb([0, 0, 0]));
                continue;
            }

            let [r1, g1, b1] = img.get_pixel(x-1, y).0;
            let [r2, g2, b2] = img.get_pixel(x, y).0;
            let [r3, g3, b3] = img.get_pixel(x+1, y).0;

            let a = (r2 as i32 - r1 as i32).max(r2 as i32 - r3 as i32);
            let b = (g2 as i32 - g1 as i32).max(g2 as i32 - g3 as i32);
            let c = (b2 as i32 - b1 as i32).max(b2 as i32 - b3 as i32);

            outx.put_pixel(x, y, Rgb([
                a.clamp(0, 255) as u8,
                b.clamp(0, 255) as u8,
                c.clamp(0, 255) as u8,
            ]));
        }
    }

    outx.save("outx.png").expect("could not save image");


    for y in 0..h {
        for x in 0..w {
            

            if y == 0 || y == h-1 {
                // let [r, g, b] = img.get_pixel(x, y).0;
                outy.put_pixel(x, y, Rgb([0, 0, 0]));
                continue;
            }

            let [r1, g1, b1] = img.get_pixel(x, y-1).0;
            let [r2, g2, b2] = img.get_pixel(x, y).0;
            let [r3, g3, b3] = img.get_pixel(x, y+1).0;

            let a = (r2 as i32 - r1 as i32).max(r2 as i32 - r3 as i32);
            let b = (g2 as i32 - g1 as i32).max(g2 as i32 - g3 as i32);
            let c = (b2 as i32 - b1 as i32).max(b2 as i32 - b3 as i32);

            outy.put_pixel(x, y, Rgb([
                a.clamp(0, 255) as u8,
                b.clamp(0, 255) as u8,
                c.clamp(0, 255) as u8,
            ]));
        }
    }

    outy.save("outy.png").expect("could not save image");


    for y in 0..h {
        for x in 0..w {

            let [r1, g1, b1] = outx.get_pixel(x, y).0;
            let [r2, g2, b2] = outy.get_pixel(x, y).0;


            outxy.put_pixel(x, y, Rgb([
                r1.max(r2),
                g1.max(g2),
                b1.max(b2),
            ]));
        }
    }

    outxy.save("outxy.png").expect("could not save image");


    println!("finished");
}
