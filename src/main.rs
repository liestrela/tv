use clap::{Parser, ValueEnum};
use image::{ImageReader, imageops::FilterType};
use std::fmt::Write;
use strum_macros::Display;

/* ansi 256-color look up table */
const LU256: &[u8; 256 * 3] = include_bytes!("../res/rgb256.dat");

/* scale filters */
#[derive(Clone, Debug, Display, ValueEnum)]
#[strum(serialize_all = "kebab-case")]
enum Filter {
    Nearest,
    Linear,
    Cubic,
    Gaussian,
    Lanczos3,
}

impl Filter {
    fn into_filter_type(self) -> FilterType {
        match self {
            Filter::Nearest => FilterType::Nearest,
            Filter::Linear => FilterType::Triangle,
            Filter::Cubic => FilterType::CatmullRom,
            Filter::Gaussian => FilterType::Gaussian,
            Filter::Lanczos3 => FilterType::Lanczos3,
        }
    }
}

#[derive(Parser)]
struct Args {
    #[arg(name = "image", required = true)]
    filename: String,

    #[arg(name = "width", short, default_value_t = 30)]
    width: u32,

    #[arg(name = "filter", short, hide_possible_values=false, default_value_t = Filter::Linear)]
    filter: Filter,
}

/* fetch rgb value from look up table */
fn lu256_rgb(i: usize) -> (u8, u8, u8) {
    let j = i * 3;
    (LU256[j], LU256[j + 1], LU256[j + 2])
}

/* color difference (srgb euclidean distance) */
fn rgb_distance(lu_idx: usize, r: u8, g: u8, b: u8) -> i32 {
    let dr = r as i32 - lu256_rgb(lu_idx).0 as i32;
    let dg = g as i32 - lu256_rgb(lu_idx).1 as i32;
    let db = b as i32 - lu256_rgb(lu_idx).2 as i32;

    dr * dr + dg * dg + db * db
}

/* find look up table index for given rgb color */
fn get_lu_idx(r: u8, g: u8, b: u8) -> usize {
    let mut idx = 0;
    let mut best = rgb_distance(0, r, g, b);

    for i in 0..256 {
        let d = rgb_distance(i, r, g, b);
        if d < best {
            best = d;
            idx = i;
        }
    }

    idx
}

fn main() {
    /* panic handling */
    std::panic::set_hook(Box::new(|panic_info| {
        if let Some(payload) = panic_info.payload_as_str() {
            eprintln!("error: {}", payload);
        } else {
            eprintln!("error: exiting");
        }
        std::process::exit(1);
    }));

    let args = Args::parse();

    let mut img = ImageReader::open(args.filename)
        .expect("couldn't open image file")
        .decode()
        .expect("invalid image format");

    img = img.resize(
        args.width,
        args.width * img.height() / img.width(),
        args.filter.into_filter_type(),
    );

    let img_rgb = img.into_rgb8();

    /* output buffer */
    let mut out_buf = String::with_capacity(
        img_rgb.width() as usize * img_rgb.height() as usize * 10,
    );

    for row in img_rgb.rows() {
        for pixel in row {
            let idx =
                get_lu_idx(pixel[0].into(), pixel[1].into(), pixel[2].into());

            /* draw colored character */
            write!(out_buf, "\x1b[48;5;{}m  ", idx)
                .expect("Couldn't write image to buffer");
        }
        out_buf.push_str("\x1b[0m\n");
    }
    out_buf.push_str("\x1b[0m");

    print!("{}", out_buf);
}
