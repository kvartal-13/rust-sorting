mod envi;
mod rpc;
mod sdk;

use envi::EnviSpeReader;

const HDR_PATH: &str = "test_data/pvc-2.0.hdr";
const SPE_PATH: &str = "test_data/pvc-2.0.spe";

fn main() {
    println!("Hello, world!");
    // let hdr = EnviHeader::from_file(HDR_PATH).expect("ошибка чтения hdr");
    // println!("{:#?}", hdr);
    let mut envi_reader = EnviSpeReader::open(HDR_PATH, SPE_PATH).expect("ошибка чтения hdr");
    let mut frame: Vec<f32> = Vec::new();
    envi_reader
        .next_frame(&mut frame)
        .expect("ошибка чтения spe");
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;

    for &v in &frame {
        min = min.min(v);
        max = max.max(v);
    }
    println!("len: {}, min: {}, max: {}", frame.len(), min, max);
}
