//! Shared lossless race sheets, written by compact-art.js.
use std::io::Read;

type Sheet = (Vec<u8>, u32, u32);

fn decode(data: &[u8]) -> Result<Sheet, String> {
    if data.len() < 16 || &data[..4] != b"VRA1" {
        return Err("Invalid sheet header".into());
    }
    let field = |i| u32::from_le_bytes(data[i..i + 4].try_into().unwrap());
    let (w, h, colors) = (field(4), field(8), field(12) as usize);
    if !(1..=4096).contains(&w) || !(1..=16384).contains(&h) || colors > 65536 {
        return Err("Invalid sheet dimensions".into());
    }
    let n = (w * h) as usize;
    let size = if colors == 0 {
        4 * n
    } else {
        4 * colors + 2 * n
    };
    let mut bytes = Vec::with_capacity(size + 1);
    flate2::read::ZlibDecoder::new(&data[16..])
        .take((size + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() != size {
        return Err("Invalid sheet length".into());
    }
    if colors == 0 {
        return Ok((bytes, w, h));
    }
    let (palette, indices) = bytes.split_at(colors * 4);
    let (lo, hi) = indices.split_at(n);
    let mut pixels = Vec::with_capacity(4 * n);
    for (&a, &b) in lo.iter().zip(hi) {
        let start = 4 * u16::from_le_bytes([a, b]) as usize;
        pixels.extend_from_slice(
            palette
                .get(start..start + 4)
                .ok_or("Invalid palette index")?,
        );
    }
    Ok((pixels, w, h))
}

#[cfg(not(target_arch = "wasm32"))]
fn source_png(stem: &str) -> std::path::PathBuf {
    let dir = if stem.starts_with("route") {
        "sprites"
    } else {
        "sprites/drive"
    };
    crate::art().join(dir).join(format!("{stem}.png"))
}

pub fn load(stem: &str) -> Sheet {
    #[cfg(target_arch = "wasm32")]
    let bytes = crate::web::race_bytes(stem);
    #[cfg(not(target_arch = "wasm32"))]
    let bytes = {
        // Artists can override a single shipped sheet by baking its PNG.
        let png = source_png(stem);
        if png.is_file() {
            return snowdrop::assets::read_png(&png).unwrap();
        }
        let name = format!("{stem}.vra");
        let bundled = crate::art().join("race").join(&name);
        let file = if bundled.is_file() {
            bundled
        } else {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("examples/aegean_rally/race")
                .join(name)
        };
        std::fs::read(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    decode(&bytes).unwrap_or_else(|e| panic!("{stem}: {e}"))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
#[ignore = "run after building the web distribution"]
fn packaged_pixels_match_source() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/viraj-web/race");
    for stem in (0..crate::physics::CARS.len())
        .map(|i| format!("car{i:02}"))
        .chain(
            (0..crate::track::STAGES.len())
                .map(|i| format!("route{}", crate::track::Road::stage(i).route)),
        )
    {
        let data = std::fs::read(root.join(format!("{stem}.vra"))).unwrap();
        let sheet = decode(&data).unwrap();
        assert!(sheet == load(&stem), "{stem} pixels changed");
    }
}
