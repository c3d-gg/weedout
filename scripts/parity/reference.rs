// Run only as an example in the extracted historical processing crate.
use bgremv_processing::{Device, Edge, Model, Sessions, Weights};
use image::{DynamicImage, Rgba, RgbaImage};
use std::{env, fs, path::PathBuf, time::Instant};

fn fixture(name: &str) -> RgbaImage {
    RgbaImage::from_fn(901, 1281, |x, y| {
        let (x, y) = (x as i64, y as i64);
        let inside = |cx: i64, cy: i64, a: i64, b: i64| {
            ((x - cx) * b).pow(2) + ((y - cy) * a).pow(2) < (a * b).pow(2)
        };
        let mut rgba = if inside(450, 1300, 465, 360) {
            [45, 82, 119, 255]
        } else if inside(352, 490, 22, 17) || inside(548, 490, 22, 17) {
            [35, 32, 30, 255]
        } else if inside(450, 652, 65, 12) {
            [156, 62, 58, 255]
        } else if inside(360, 279, 160, 84) || inside(578, 278, 115, 135) {
            [40, 29, 22, 255]
        } else if inside(450, 505, 214, 297) || inside(450, 831, 113, 200) {
            [223, 161, 123, 255]
        } else if inside(450, 483, 262, 362) {
            [40, 29, 22, 255]
        } else {
            [175, 155 + (y / 15) as u8, 206, 255]
        };
        if name == "fine" && (470..546).contains(&y) {
            let strand = (x - 450).abs() - 243 - (y - 470) / 2;
            if (0..36).contains(&strand) && strand % 12 < 2 {
                rgba = [40, 29, 22, 255];
            }
        }
        if name == "translucent" && (550..920).contains(&y) {
            let opacity = (x - 180).clamp(0, 540);
            for c in &mut rgba[..3] {
                *c = ((*c as i64 * 3 + 230) / 4) as u8;
            }
            rgba[3] = (opacity * 255 / 540) as u8;
        }
        Rgba(rgba)
    })
}

fn main() {
    let path = |key| PathBuf::from(env::var_os(key).unwrap());
    let root = path("WEEDOUT_REFERENCE");
    fs::create_dir(&root).unwrap();
    let cpu = env::var("WEEDOUT_DEVICE").unwrap() == "cpu";
    let device = if cpu { Device::CpuOnly } else { Device::Cuda };
    let mut sessions = Sessions::default();
    for model in [Model::Portrait, Model::Lite, Model::General] {
        let weights = Weights::in_dir(&path("WEEDOUT_MODEL_DIR"), model);
        for name in ["headshot", "fine", "translucent"] {
            let photo = fixture(name);
            if model == Model::Portrait {
                photo.save(root.join(format!("{name}.png"))).unwrap();
            }
            let rgb = DynamicImage::ImageRgba8(photo.clone()).into_rgb8();
            let start = Instant::now();
            let base = sessions
                .process(rgb, &weights, Edge::Standard, cpu, |_| {})
                .unwrap();
            assert_eq!(base.cutout.device, device);
            println!("reference {model:?} {name} segment {:?}", start.elapsed());
            for edge in [
                Edge::Standard,
                Edge::Decontaminate,
                Edge::AlphaMatting,
                Edge::VitMatte,
            ] {
                let start = Instant::now();
                let result = sessions
                    .reprocess(&base, &weights, edge, cpu, |_| {})
                    .unwrap();
                if edge == Edge::VitMatte {
                    assert_eq!(result.matting, Some(device));
                }
                let mut pixels = result.cutout.rgba();
                // The old decoder discarded input alpha. Apply Weedout's source ceiling.
                for (p, src) in pixels.pixels_mut().zip(photo.pixels()) {
                    if src[3] == 0 {
                        *p = *src;
                    }
                    p[3] = p[3].min(src[3]);
                }
                let export = Instant::now();
                pixels
                    .save(root.join(format!("{name}-{model:?}-{edge:?}.png")))
                    .unwrap();
                println!(
                    "reference {model:?} {name} {edge:?} refine {:?} encode {:?}",
                    export - start,
                    export.elapsed()
                );
            }
        }
    }
}
