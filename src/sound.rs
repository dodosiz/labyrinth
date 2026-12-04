use macroquad::audio::{load_sound_from_bytes, play_sound_once, Sound};

#[derive(Clone, Copy)]
pub(crate) enum SoundCue {
    Portal,
    Hazard,
    Victory,
    StageStart,
}

pub(crate) struct SoundBank {
    portal: Sound,
    hazard: Sound,
    victory: Sound,
    stage_start: Sound,
}

impl SoundBank {
    pub(crate) async fn new() -> Self {
        async fn load(cue: SoundCue) -> Sound {
            load_sound_from_bytes(&synth_sound(cue))
                .await
                .expect("generated sound effect should load")
        }

        Self {
            portal: load(SoundCue::Portal).await,
            hazard: load(SoundCue::Hazard).await,
            victory: load(SoundCue::Victory).await,
            stage_start: load(SoundCue::StageStart).await,
        }
    }

    pub(crate) fn play(&self, cue: SoundCue) {
        let sound = match cue {
            SoundCue::Portal => &self.portal,
            SoundCue::Hazard => &self.hazard,
            SoundCue::Victory => &self.victory,
            SoundCue::StageStart => &self.stage_start,
        };
        play_sound_once(sound);
    }
}

fn synth_sound(cue: SoundCue) -> Vec<u8> {
    const SAMPLE_RATE: u32 = 22_050;
    let duration = match cue {
        SoundCue::Portal => 0.42,
        SoundCue::Hazard => 0.32,
        SoundCue::Victory => 0.9,
        SoundCue::StageStart => 0.48,
    };
    let sample_count = (SAMPLE_RATE as f32 * duration) as usize;
    let mut samples = Vec::with_capacity(sample_count);
    let mut phase = 0.0_f32;

    for i in 0..sample_count {
        let t = i as f32 / SAMPLE_RATE as f32;
        let progress = t / duration;
        let (frequency, envelope, harmonics) = match cue {
            SoundCue::Portal => {
                let wobble = (t * 35.0).sin() * 45.0;
                (
                    820.0 - 590.0 * progress + wobble,
                    (1.0 - progress).powi(2),
                    0.42,
                )
            }
            SoundCue::Hazard => {
                let attack = (t * 70.0).min(1.0);
                (
                    680.0 - 450.0 * progress,
                    attack * (1.0 - progress).powi(2),
                    0.7,
                )
            }
            SoundCue::Victory => {
                let notes = [523.25, 659.25, 783.99, 1046.5, 1318.51];
                let note = ((progress * notes.len() as f32) as usize).min(notes.len() - 1);
                let note_progress = (progress * notes.len() as f32).fract();
                (
                    notes[note],
                    (1.0 - progress).powf(0.35) * (0.85 + 0.15 * note_progress),
                    0.22,
                )
            }
            SoundCue::StageStart => {
                let notes = [392.0, 587.33, 783.99];
                let note = ((progress * notes.len() as f32) as usize).min(notes.len() - 1);
                (notes[note], (1.0 - progress).powi(2), 0.3)
            }
        };
        phase += std::f32::consts::TAU * frequency / SAMPLE_RATE as f32;
        let fundamental = phase.sin();
        let overtone = (phase * 2.01).sin() * harmonics;
        let sample = ((fundamental + overtone) * envelope * 0.36).clamp(-1.0, 1.0);
        samples.push((sample * i16::MAX as f32) as i16);
    }

    let data_size = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_size as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_size).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());
    for sample in samples {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav
}
