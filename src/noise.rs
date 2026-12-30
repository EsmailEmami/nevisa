// RNNoise consumes mono 10 ms frames at 48 kHz in signed PCM scale.
// Keep processing off the capture callback. Blend in delayed dry audio
// to preserve consonants and flush one lookahead frame on release.
pub struct Cleaner {
    state: Box<nnnoiseless::DenoiseState<'static>>,
    buf: Vec<f32>,
    dry: [f32; 480],
    valid: usize,
    envelope: f32,
    broadband: f32,
}
impl Cleaner {
    pub fn new() -> Self {
        Self {
            state: nnnoiseless::DenoiseState::new(),
            buf: Vec::new(),
            dry: [0.; 480],
            valid: 0,
            envelope: 0.,
            broadband: 0.,
        }
    }
    fn frame(&mut self, input: &[f32], out: &mut Vec<f32>) {
        let mut pcm = [0.; 480];
        let mut wet = [0.; 480];
        for (p, x) in pcm.iter_mut().zip(input) {
            *p = x.clamp(-1., 1.) * 32768.;
        }
        let vad = self.state.process_frame(&mut wet, &pcm);
        self.envelope = (self.envelope * 0.967).max((vad * 1.7).min(1.));
        // A sustained high zero-crossing rate can fool the speech detector.
        // Only attenuate after 150 ms; release immediately on voiced speech.
        let crossings = pcm
            .windows(2)
            .filter(|p| p[0].is_sign_positive() != p[1].is_sign_positive())
            .count();
        self.broadband = if crossings > 185 {
            (self.broadband + 0.025).min(1.)
        } else {
            0.
        };
        let gain =
            (0.25 + 0.75 * self.envelope) * (1. - 0.7 * ((self.broadband - 0.375) / 0.625).max(0.));
        for i in (0..self.valid).step_by(3) {
            let mut v = 0.;
            for j in i..i + 3 {
                v += 0.82 * wet[j] + 0.18 * self.dry[j]
            }
            out.push((gain * v / 98304.).clamp(-1., 1.));
        }
        self.dry = pcm;
        self.valid = input.len();
    }
    pub fn push(&mut self, x: &[f32]) -> Vec<f32> {
        self.buf.extend_from_slice(x);
        let mut out = Vec::new();
        let n = self.buf.len() / 480 * 480;
        if n > 0 {
            let frames = std::mem::take(&mut self.buf);
            for f in frames[..n].chunks_exact(480) {
                self.frame(f, &mut out)
            }
            self.buf.extend_from_slice(&frames[n..]);
        }
        out
    }
    pub fn finish(&mut self) -> Vec<f32> {
        let mut out = vec![];
        let tail = std::mem::take(&mut self.buf);
        if !tail.is_empty() {
            self.frame(&tail, &mut out)
        }
        self.frame(&[], &mut out);
        out
    }
}
#[test]
fn noise_floor() {
    let mut c = Cleaner::new();
    let mut seed = 32u32;
    let data: Vec<_> = (0..48073)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as f32 / u32::MAX as f32 - 0.5) * 0.12
        })
        .collect();
    let mut out = vec![];
    for chunk in data.chunks(701) {
        out.extend(c.push(chunk))
    }
    out.extend(c.finish());
    assert_eq!(out.len(), data.len().div_ceil(3));
    let power = |y: &[f32]| y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32;
    let raw: Vec<_> = data
        .chunks_exact(3)
        .map(|x| x.iter().sum::<f32>() / 3.)
        .collect();
    let db = 10. * (power(&out[8000..]) / power(&raw[8000..])).log10();
    println!("noise change: {db} dB");
    assert!(db < -3.);
}
#[test]
#[ignore]
fn speech_with_noise() {
    let mut c = Cleaner::new();
    let mut seed = 32u32;
    let mut samples = vec![0.; 24000];
    for b in std::fs::read("target/sample.pcm").unwrap().chunks_exact(2) {
        let v = i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.;
        samples.extend([v; 3]);
    }
    samples.extend([0.; 24000]);
    for v in &mut samples {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        *v += (seed as f32 / u32::MAX as f32 - 0.5) * 0.006;
    }
    let t = std::time::Instant::now();
    let mut clean = c.push(&samples);
    clean.extend(c.finish());
    println!(
        "filter elapsed {:?} for {} ms",
        t.elapsed(),
        samples.len() / 48
    );
    let models = tinyasr::Models::load(tinyasr::Files {
        asr: include_bytes!("../models/en-fa.tzf"),
        vad: include_bytes!("../models/silero_vad.onnx"),
    })
    .unwrap();
    let mut tr = tinyasr::Transcription::new(&models, "en", 4).unwrap();
    tr.push(&clean);
    tr.finish();
    let words = tr
        .flatten()
        .map(|w| w.text)
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    println!("after filter: {words}");
    assert!(words.contains("front") && words.contains("center"));
}
