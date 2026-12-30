// Standalone offline smoke test with 16 kHz mono PCM.
fn main() {
    let models = tinyasr::Models::load_file("models/en-fa.tzf", "models/silero_vad.onnx").unwrap();
    println!("{:?}", models.langs());
    let pcm = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let samples: Vec<_> = pcm.chunks_exact(2).map(|p|i16::from_le_bytes([p[0],p[1]]) as f32 / 32768.).collect();
    for lang in ["en","fa"] {
        let mut tr = tinyasr::Transcription::new(&models,lang,4).unwrap();
        tr.push(&samples);
        tr.finish();
        for words in tr {println!("{lang} {words:?}")}
    }
}