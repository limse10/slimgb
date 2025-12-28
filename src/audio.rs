use sdl2::audio::{AudioCallback, AudioSpecDesired};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

pub type Sample = (f32, f32);

pub struct AudioOut {
    buffer: Arc<Mutex<VecDeque<Sample>>>,
}

impl AudioCallback for AudioOut {
    type Channel = f32;

    fn callback(&mut self, out: &mut [f32]) {
        let mut buf = self.buffer.lock().unwrap();

        for frame in out.chunks_mut(2) {
            if let Some((l, r)) = buf.pop_front() {
                frame[0] = l;
                frame[1] = r;
            } else {
                frame[0] = 0.0;
                frame[1] = 0.0;
            }
        }
    }
}

pub struct AudioDevice {
    pub buffer: Arc<Mutex<VecDeque<Sample>>>,
    _device: sdl2::audio::AudioDevice<AudioOut>,
}

impl AudioDevice {
    pub fn new(sdl: &sdl2::Sdl) -> Self {
        let audio = sdl.audio().unwrap();

        let buffer = Arc::new(Mutex::new(VecDeque::with_capacity(16384)));

        let desired = AudioSpecDesired {
            freq: Some(44_100),
            channels: Some(2),
            samples: Some(512),
        };

        let device = audio.open_playback(None, &desired, |_spec| AudioOut { buffer: buffer.clone() }).unwrap();

        device.resume();

        Self { buffer, _device: device }
    }

    #[inline]
    pub fn push(&self, l: f32, r: f32) {
        let mut buf = self.buffer.lock().unwrap();

        if buf.len() > 8192 {
            buf.drain(..4096);
        }

        buf.push_back((l, r));
    }
}
