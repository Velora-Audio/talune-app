use talune_audio_interface::{OutputFactory, OutputMode, PcmFormat};
use talune_audio_linux::LinuxFactory;

#[test]
#[ignore = "precisa de PipeWire/ALSA e de um dispositivo de saída"]
fn opens_the_pipewire_default_and_plays_silence() {
    let format = PcmFormat {
        sample_rate: 48_000,
        channels: 2,
        bits: 16,
        valid_bits: 16,
    };
    let mut factory = LinuxFactory;
    let mut output = factory
        .open(format, None, OutputMode::Shared)
        .expect("abrir o default do PipeWire");
    let silence = vec![0u8; 1024 * 2 * 2];
    let frames = output.write(&silence).expect("escrever silêncio");
    assert!(frames > 0);
    output.flush().expect("iniciar o stream");
    output.drain();
}
