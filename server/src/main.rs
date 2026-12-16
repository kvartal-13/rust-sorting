mod envi;
mod sdk;
use envi::EnviHeader;
const HDR_PATH: &str = "test_data/pvc-2.0.hdr";
fn main() {
    println!("Hello, world!");
    let hdr = EnviHeader::from_file(HDR_PATH).expect("ошибка чтения hdr");
    println!("{:#?}", hdr);
}
