use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::f32::consts::TAU;
use std::time::Duration;

// --------------------------------------------------------
// 1. THE OSCILLATOR LOGIC (Hardware Independent)
// --------------------------------------------------------
pub struct SineOscillator {
    phase: f32,
    phase_increment: f32,
}

impl SineOscillator {
    pub fn new() -> Self {
        Self {
            phase: 0.0,
            phase_increment: 0.0,
        }
    }

    pub fn set_frequency(&mut self, frequency: f32, sample_rate: f32) {
        self.phase_increment = TAU * frequency / sample_rate;
    }

    pub fn render_audio(&mut self, buffer: &mut [f32], num_channels: usize, amplitude: f32) {
        for frame in buffer.chunks_mut(num_channels) {
            let sample_value = self.phase.sin() * amplitude;

            self.phase += self.phase_increment;
            if self.phase >= TAU {
                self.phase -= TAU;
            }

            for channel_sample in frame.iter_mut() {
                *channel_sample = sample_value;
            }
        }
    }
}

// --------------------------------------------------------
// 2. THE AUDIO SYSTEM WIRING (CPAL)
// --------------------------------------------------------
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Setup the audio host and default output device
    let host = cpal::default_host();
    let device = host.default_output_device()
        .expect("No output device found. Are your speakers plugged in?");

    // 2. Get the device's default configuration (sample rate, channels, etc.)
    let config = device.default_output_config()?;
    let sample_rate = config.sample_rate().0 as f32;
    let channels = config.channels() as usize;

    println!("Playing audio via: {}", device.name()?);
    println!("Sample Rate: {} Hz, Channels: {}", sample_rate, channels);

    // 3. Initialize our oscillator with a 440 Hz 'A' note
    let mut oscillator = SineOscillator::new();
    oscillator.set_frequency(440.0, sample_rate);

    // 4. Define the error callback for the stream
    let err_fn = |err| eprintln!("An error occurred on the audio stream: {}", err);

    // 5. Build the stream
    // We match on the sample format because different OS/hardware combos expect
    // different data types. f32 (floating point) is the most common for modern audio.
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => {
            device.build_output_stream(
                &config.into(),
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    // We pass an amplitude of 0.2 (20% volume) so it's not deafening!
                    oscillator.render_audio(data, channels, 0.2);
                },
                err_fn,
                None
            )?
        },
        _ => return Err("Unsupported sample format. This basic example requires an f32 audio device.".into()),
    };

    // 6. Start the stream
    stream.play()?;
    println!("Playing a 440Hz tone for 5 seconds...");

    // 7. Keep the main thread alive!
    // stream.play() runs on a background thread. If main() exits immediately,
    // the app closes and the audio stops instantly.
    std::thread::sleep(Duration::from_secs(5));

    Ok(())
}