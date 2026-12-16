#[derive(Debug)]
pub struct EnviHeader {
    pub samples: usize,
    pub lines: usize,
    pub bands: usize,
    pub header_offset: u64,
    pub data_type: u32,
    pub interleave: String,
    pub byte_order: u32,
    pub wavelengths: Vec<f32>,
    pub default_bands: Option<[usize; 3]>,
}

impl EnviHeader {
    pub fn from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let file = std::fs::read_to_string(path)?;
        let mut samples: Option<usize> = None;
        let mut lines: Option<usize> = None;
        let mut bands: Option<usize> = None;
        let mut header_offset = 0u64;
        let mut data_type: Option<u32> = None;
        let mut interleave: Option<String> = None;
        let mut byte_order = 0u32;
        let mut wavelengths: Vec<f32> = Vec::new();
        let mut default_bands: Option<[usize; 3]> = None;

        let mut iter = file.lines();
        while let Some(raw_line) = iter.next() {
            let line = raw_line.trim();

            if line.is_empty() || !line.contains('=') {
                continue;
            }
            let (key, value) = line.split_once('=').unwrap();
            let key = key.trim().to_ascii_lowercase();
            let mut val = value.trim().to_string();

            if val.starts_with('{') && !val.contains('}') {
                for next_line in iter.by_ref() {
                    val.push_str(next_line.trim());
                    if next_line.contains('}') {
                        break;
                    }
                }
            }
            let val_clean = val.trim_matches(|v| v == '{' || v == '}').trim();
            match key.as_str() {
                "samples" => samples = val_clean.parse().ok(),
                "lines" => lines = val_clean.parse().ok(),
                "bands" => bands = val_clean.parse().ok(),
                "header offset" => header_offset = val_clean.parse().unwrap_or(0),
                "data type" => data_type = val_clean.parse().ok(),
                "interleave" => interleave = Some(val_clean.to_ascii_lowercase()),
                "byte order" => byte_order = val_clean.parse().unwrap_or(0),
                "wavelength" => {
                    wavelengths = val_clean
                        .split(',')
                        .filter_map(|s| s.trim().parse::<f32>().ok())
                        .collect();
                }
                "default bands" => {
                    let nums: Vec<usize> = val_clean
                        .split(',')
                        .filter_map(|s| s.trim().parse::<usize>().ok())
                        .collect();
                    if nums.len() == 3 {
                        // ENVI использует 1-based индексы -> переводим в 0-based для SDK
                        default_bands = Some([
                            nums[0].saturating_sub(1),
                            nums[1].saturating_sub(1),
                            nums[2].saturating_sub(1),
                        ]);
                    }
                }
                _ => {}
            }
        }
        Ok(Self {
            samples: samples.ok_or("missing 'samples' in .hdr")?,
            lines: lines.ok_or("missing 'lines' in .hdr")?,
            bands: bands.ok_or("missing 'bands' in .hdr")?,
            header_offset,
            data_type: data_type.ok_or("missing 'data type' in .hdr")?,
            interleave: interleave.ok_or("missing 'interleave' in .hdr")?,
            byte_order,
            wavelengths,
            default_bands,
        })
    }
}
