use std::env;
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=res/snapdragon.png");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let src = image::open("res/snapdragon.png").expect("failed to open res/snapdragon.png");

    // Pre-downscale with Lanczos3 so the 18x18 titlebar logo renders crisply without GPU mipmaps.
    let titlebar_logo = src.resize_exact(36, 36, image::imageops::FilterType::Lanczos3);
    titlebar_logo
        .save(out_dir.join("logo_titlebar.png"))
        .expect("failed to save logo_titlebar.png");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_windows_resources(&src, &out_dir);
    }
}

fn encode_ico_dib_frame(src: &image::DynamicImage, dim: u32) -> image::codecs::ico::IcoFrame<'static> {
    use image::ExtendedColorType;
    use image::codecs::ico::IcoFrame;
    use image::imageops::FilterType;

    let rgba = src.resize_exact(dim, dim, FilterType::Lanczos3).to_rgba8();
    let and_row_bytes = (dim as usize).div_ceil(32) * 4;
    let mut buf = Vec::with_capacity(40 + (dim as usize * dim as usize * 4) + and_row_bytes * dim as usize);

    // BITMAPINFOHEADER (40 bytes) with doubled height for XOR + AND masks.
    buf.extend_from_slice(&40u32.to_le_bytes());
    buf.extend_from_slice(&(dim as i32).to_le_bytes());
    buf.extend_from_slice(&((dim * 2) as i32).to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&32u16.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    buf.extend_from_slice(&(dim * dim * 4).to_le_bytes());
    buf.extend_from_slice(&0i32.to_le_bytes());
    buf.extend_from_slice(&0i32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    // Bottom-up BGRA XOR bitmap.
    for y in (0..dim).rev() {
        for x in 0..dim {
            let p = rgba.get_pixel(x, y).0;
            buf.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }

    // Bottom-up 1-bpp AND mask padded to 4-byte rows.
    for y in (0..dim).rev() {
        let mut row = vec![0u8; and_row_bytes];
        for x in 0..dim {
            if rgba.get_pixel(x, y).0[3] == 0 {
                row[(x as usize) / 8] |= 1 << (7 - (x % 8));
            }
        }
        buf.extend_from_slice(&row);
    }

    IcoFrame::with_encoded(buf, dim, dim, ExtendedColorType::Rgba8)
        .expect("failed to encode DIB ICO frame")
}

fn embed_windows_resources(src: &image::DynamicImage, out_dir: &Path) {
    use image::ExtendedColorType;
    use image::codecs::ico::{IcoEncoder, IcoFrame};
    use image::imageops::FilterType;

    // Classic Windows shell / Task Manager loaders expect uncompressed 32-bit DIBs for <= 128px,
    // and PNG compression for 256px.
    let mut frames: Vec<IcoFrame<'static>> = [16u32, 24, 32, 48, 64, 128]
        .into_iter()
        .map(|dim| encode_ico_dib_frame(src, dim))
        .collect();

    let rgba256 = src.resize_exact(256, 256, FilterType::Lanczos3).to_rgba8();
    frames.push(
        IcoFrame::as_png(rgba256.as_raw(), 256, 256, ExtendedColorType::Rgba8)
            .expect("failed to encode 256px ICO frame"),
    );

    let ico_path = out_dir.join("app.ico");
    let ico_file = BufWriter::new(File::create(&ico_path).expect("failed to create app.ico"));
    IcoEncoder::new(ico_file)
        .encode_images(&frames)
        .expect("failed to write app.ico");

    let rc_content = r#"1 ICON "app.ico"

1 VERSIONINFO
FILEVERSION 0,1,0,0
PRODUCTVERSION 0,1,0,0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "FileDescription", "flexbox"
            VALUE "FileVersion", "0.1.0"
            VALUE "InternalName", "gpuiflex"
            VALUE "OriginalFilename", "gpuiflex.exe"
            VALUE "ProductName", "gpuiflex"
            VALUE "ProductVersion", "0.1.0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#;

    let rc_path = out_dir.join("app.rc");
    fs::write(&rc_path, rc_content).expect("failed to write app.rc");

    embed_resource::compile(&rc_path, embed_resource::NONE)
        .manifest_optional()
        .expect("failed to embed Windows resources");
}
