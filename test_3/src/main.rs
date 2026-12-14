

fn main() {
    use image::{Rgb, RgbImage};

    let img = image::open("rust_test2.png").expect("could not open image").to_rgb8();
    let (w, h) = img.dimensions();
    println!("dimensions {}, {}", w, h);

    let mut out = RgbImage::new(w, h);

    
    for y in 0..h {
        for x in 0..w {
            

            if x == 0 || x == w-1 || y == 0 || y == h-1 {
                let [r, g, b] = img.get_pixel(x, y).0;
                out.put_pixel(x, y, Rgb([r, g, b]));
                
                if x == 0 || x == w-1 {
                    // println!("x, y is {}, {}", x, y);
                }

                if y == 0 || y == w-1 {
                    // println!("x, y is {}, {}", x, y);
                }

                continue;
            }
            // println!("test");

            let [r, g, b] = img.get_pixel(x, y).0;
            let [rx1, gx1, bx1] = img.get_pixel(x-1, y).0;
            let [rx3, gx3, bx3] = img.get_pixel(x+1, y).0;
            let [ry1, gy1, by1] = img.get_pixel(x, y-1).0;
            let [ry3, gy3, by3] = img.get_pixel(x, y+1).0;

            let a1 = (r as i32 - rx1 as i32).max(r as i32 - rx3 as i32).max(r as i32 - ry1 as i32).max(r as i32 - ry3 as i32);
            let b1 = (g as i32 - gx1 as i32).max(g as i32 - gx3 as i32).max(g as i32 - gy1 as i32).max(g as i32 - gy3 as i32);
            let c1 = (b as i32 - bx1 as i32).max(b as i32 - bx3 as i32).max(b as i32 - by1 as i32).max(b as i32 - by3 as i32);

            out.put_pixel(x, y, Rgb([
                a1.clamp(0, 255) as u8,
                b1.clamp(0, 255) as u8,
                c1.clamp(0, 255) as u8,
            ]));
        }
    }

    out.save("out.png").expect("could not save image");
    println!("done");

}