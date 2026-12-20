//! PSMD-port: `ZAKURO_DUMP_TEXTURES=<folder> cargo run -p zakuro-gpu --example dump_raw -- <file> <format> <width> <height>`
//! saves every texture of a file that holds them one after another, all the same size and format,
//! named the way a run would name them

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [file, format, width, height] = args.as_slice() else {
        eprintln!("usage: dump_raw <file> <format> <width> <height>");
        std::process::exit(2);
    };
    let (format, width, height): (u32, u32, u32) = (format.parse().unwrap(), width.parse().unwrap(), height.parse().unwrap());
    let bytes = std::fs::read(file).unwrap();
    let size = (width * height * zakuro_gpu::texture::TextureFormat::from_raw(format).bits_per_pixel() / 8) as usize;
    for texture in bytes.chunks_exact(size) {
        zakuro_gpu::pack::dump_raw(texture, format, width, height);
    }
    println!("{} textures", bytes.len() / size);
}
