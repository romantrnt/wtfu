use anyhow::Result;
use rodio::{OutputStream, Sink, Source, buffer::SamplesBuffer};

pub fn samples(ten: bool) -> Vec<i16> {
    let mut data = Vec::new();
    if ten {
        data.extend(include_bytes!("../assets/ten.pcm"))
    }
    data.extend(include_bytes!("../assets/alarm.pcm"));
    data.as_chunks::<2>()
        .0
        .iter()
        .map(|p| i16::from_le_bytes([p[0], p[1]]))
        .collect()
}
pub fn start(ten: bool) -> Result<(Sink, OutputStream)> {
    use rodio::cpal::{default_host, traits::HostTrait};
    let device = default_host()
        .default_output_device()
        .ok_or_else(|| anyhow::anyhow!("no default audio output"))?;
    let (stream, handle) = OutputStream::try_from_device(&device)?;
    let sink = Sink::try_new(&handle)?;
    sink.append(SamplesBuffer::new(1, 22050, samples(ten)).repeat_infinite());
    Ok((sink, stream))
}
#[test]
fn bounded_and_audible() {
    for ten in [false, true] {
        let pcm = samples(ten);
        assert_eq!(pcm.len(), 22050 * if ten { 45 } else { 36 });
        for second in pcm.chunks(22050) {
            let peak = second.iter().map(|x| x.unsigned_abs()).max().unwrap();
            assert!((500..=28200).contains(&peak));
        }
    }
}
