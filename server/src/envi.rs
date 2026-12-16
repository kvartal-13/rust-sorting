use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
// #[derive(Debug)]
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

pub struct EnviSpeReader {
    pub header: EnviHeader,
    pub reader: BufReader<File>,
    pub raw_buf: Vec<u8>,
    pub current_line: usize,
}

impl EnviSpeReader {
    pub fn open(hdr_path: &str, spe_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let hdr = EnviHeader::from_file(hdr_path)?;

        if hdr.interleave != "bil" || hdr.data_type != 4 {
            return Err("Header interleave or data_type is incorrect".into());
        }
        let mut file = File::open(spe_path)?;

        if hdr.header_offset > 0 {
            file.seek(SeekFrom::Start(hdr.header_offset))?;
        }
        let size = hdr.samples * hdr.bands * 4;

        return Ok(Self {
            header: hdr,
            reader: BufReader::with_capacity(size * 16, file),
            raw_buf: vec![0u8; size],
            current_line: 0,
        });
    }
    pub fn next_frame(&mut self, out: &mut Vec<f32>) -> std::io::Result<bool> {
        if self.current_line >= self.header.lines {
            return Ok(false);
        };
        match self.reader.read_exact(&mut self.raw_buf) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(false),
            Err(e) => return Err(e),
        }
        out.clear();

        for chunk in self.raw_buf.chunks_exact(4) {
            let chunk = chunk.try_into().unwrap();
            let number: f32;
            if self.header.byte_order == 0 {
                number = f32::from_le_bytes(chunk);
            } else {
                number = f32::from_be_bytes(chunk);
            }
            out.push(number);
        }
        self.current_line += 1;
        Ok(true)
    }
}
