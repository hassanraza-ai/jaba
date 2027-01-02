//! Offline mono PCM. Device discovery does not start a stream.
use super::*;
use crate::standard::{Answer, BAD, RANGE, list, string};
use Data::{Array, Int, Text};
use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use jaba_catalog::Operation::{self, *};
const MAX: usize = 1_000_000;
fn sample(x: &Data) -> Result<i16, String> {
    match x {
        Int(v) => i16::try_from(*v).map_err(|_| RANGE.into()),
        _ => Err(BAD.into()),
    }
}
fn wav(e: hound::Error) -> String {
    format!("WAV — {e}")
}
pub(super) fn execute(op: Operation, args: &[Data]) -> Answer {
    match (op, args) {
        (Silence, [Int(n)]) if (0..=MAX as i64).contains(n) => {
            Ok(Array(Rc::new(vec![Int(0); *n as usize])))
        }
        (Mix, [Array(xs), Array(ys)]) if xs.len() == ys.len() && xs.len() <= MAX => {
            let mut out = Vec::with_capacity(xs.len());
            for (x, y) in xs.iter().zip(ys.iter()) {
                out.push(Int(sample(x)?.saturating_add(sample(y)?) as i64))
            }
            Ok(Array(Rc::new(out)))
        }
        (WavWrite, [Text(path), Array(xs), Int(rate @ 8000..=192000)]) if xs.len() <= MAX => {
            let values = xs.iter().map(sample).collect::<Result<Vec<_>, _>>()?;
            let spec = WavSpec {
                channels: 1,
                sample_rate: *rate as u32,
                bits_per_sample: 16,
                sample_format: SampleFormat::Int,
            };
            let mut writer = WavWriter::create(path.as_ref(), spec).map_err(wav)?;
            for v in values {
                writer.write_sample(v).map_err(wav)?
            }
            writer.finalize().map_err(wav)?;
            Ok(Int(xs.len() as i64))
        }
        (WavRead, [Text(path)]) => {
            let reader = WavReader::open(path.as_ref()).map_err(wav)?;
            let spec = reader.spec();
            if spec.channels != 1
                || spec.bits_per_sample != 16
                || spec.sample_format != SampleFormat::Int
                || reader.len() as usize > MAX
            {
                return Err("WAV — mono PCM 16".into());
            }
            let values = reader
                .into_samples::<i16>()
                .map(|v| v.map(|n| Int(n as i64)).map_err(wav))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Array(Rc::new(values)))
        }
        (Device, []) => devices(std::path::Path::new("/dev/snd")),
        _ => Err(RANGE.into()),
    }
}

fn devices(directory: &std::path::Path) -> Answer {
    let mut devices = Vec::new();
    if let Ok(entries) = std::fs::read_dir(directory) {
        for item in entries.flatten() {
            let name = item.file_name().to_string_lossy().to_string();
            if name.starts_with("pcm") {
                devices.push(name)
            }
        }
    }
    if devices.is_empty() {
        return Err("د غږ وسيله نشته".into());
    }
    devices.sort();
    Ok(list(devices.into_iter().map(string)))
}

#[test]
fn discovery_needs_no_audio_stream() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(devices(dir.path()).unwrap_err(), "د غږ وسيله نشته");
    for name in ["pcmC1D0p", "controlC0", "pcmC0D0c"] {
        std::fs::write(dir.path().join(name), []).unwrap();
    }
    assert_eq!(
        devices(dir.path()).unwrap(),
        list(["pcmC0D0c", "pcmC1D0p"].map(string))
    );
}
