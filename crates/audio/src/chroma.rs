pub const CHROMA: u16 = 1009;
pub const PARAMS: usize = 4;

pub const DEFAULTS: [f32; 4] = [
    0.0, // Key: C
    0.0, // Scale: major
    1.0, // Correction strength
    1.0, // Mix
];

pub struct ChromaState {
    sample_rate: f32,
    buffer: [f32; 2048],
    position: usize,
    samples_since_analysis: usize,
    correction: f32,
    mix: f32,
}

impl ChromaState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        Self {
            sample_rate,
            buffer: [0.0; 2048],
            position: 0,
            samples_since_analysis: 0,
            correction: params.get(2).copied().unwrap_or(1.0),
            mix: params.get(3).copied().unwrap_or(1.0),
        }
    }

    pub fn set_params(&mut self, params: &[f32]) {
        self.correction = params.get(2).copied().unwrap_or(1.0).clamp(0.0, 1.0);
        self.mix = params.get(3).copied().unwrap_or(1.0).clamp(0.0, 1.0);
    }

    pub fn process_frame(&mut self, input: f32) -> f32 {
        self.buffer[self.position] = input;
        self.position = (self.position + 1) % self.buffer.len();
        self.samples_since_analysis += 1;

        let _ = self.sample_rate;
        let _ = self.samples_since_analysis;

        input
    }

    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.position = 0;
        self.samples_since_analysis = 0;
    }
}
