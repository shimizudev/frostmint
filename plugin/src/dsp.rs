pub struct ReverbProcessor {
    comb_filters: [CombFilter; 8],
    allpass_filters: [AllPassFilter; 4],
    damping_filter: OnePoleFilter,
    sample_rate: f32,
}

impl ReverbProcessor {
    pub fn new() -> Self {
        let comb_delays = [1557, 1617, 1491, 1422, 1277, 1356, 1188, 1116];
        let allpass_delays = [225, 556, 441, 341];

        Self {
            comb_filters: [
                CombFilter::new(comb_delays[0]),
                CombFilter::new(comb_delays[1]),
                CombFilter::new(comb_delays[2]),
                CombFilter::new(comb_delays[3]),
                CombFilter::new(comb_delays[4]),
                CombFilter::new(comb_delays[5]),
                CombFilter::new(comb_delays[6]),
                CombFilter::new(comb_delays[7]),
            ],
            allpass_filters: [
                AllPassFilter::new(allpass_delays[0]),
                AllPassFilter::new(allpass_delays[1]),
                AllPassFilter::new(allpass_delays[2]),
                AllPassFilter::new(allpass_delays[3]),
            ],
            damping_filter: OnePoleFilter::new(),
            sample_rate: 44100.0,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate;
    }

    pub fn process(&mut self, input: f32, size: f32, damping: f32, width: f32, tail: f32) -> f32 {
        self.damping_filter.set_coefficient(damping * 0.4);

        let feedback = 0.7 + tail * 0.28;

        let mut comb_sum = 0.0;
        for (i, comb) in self.comb_filters.iter_mut().enumerate() {
            let delay_scale = 1.0 + size * 0.5;
            comb.set_feedback(feedback);
            
            let width_factor = if i % 2 == 0 { 1.0 - width * 0.1 } else { 1.0 + width * 0.1 };
            
            let comb_out = comb.process(input * width_factor, delay_scale);
            comb_sum += self.damping_filter.process(comb_out);
        }

        comb_sum *= 0.125; 

        let mut output = comb_sum;
        for allpass in self.allpass_filters.iter_mut() {
            output = allpass.process(output);
        }

        output * 0.5
    }
}

struct CombFilter {
    buffer: Vec<f32>,
    index: usize,
    base_delay: usize,
    feedback: f32,
}

impl CombFilter {
    fn new(delay_samples: usize) -> Self {
        Self {
            buffer: vec![0.0; delay_samples * 2],
            index: 0,
            base_delay: delay_samples,
            feedback: 0.84,
        }
    }

    fn set_feedback(&mut self, feedback: f32) {
        self.feedback = feedback.clamp(0.0, 0.99);
    }

    fn process(&mut self, input: f32, size_scale: f32) -> f32 {
        let delay = (self.base_delay as f32 * size_scale) as usize;
        let delay = delay.min(self.buffer.len() - 1);
        
        let read_index = (self.index + self.buffer.len() - delay) % self.buffer.len();
        let delayed = self.buffer[read_index];

        self.buffer[self.index] = input + delayed * self.feedback;
        self.index = (self.index + 1) % self.buffer.len();

        delayed
    }
}

struct AllPassFilter {
    buffer: Vec<f32>,
    index: usize,
}

impl AllPassFilter {
    fn new(delay_samples: usize) -> Self {
        Self {
            buffer: vec![0.0; delay_samples],
            index: 0,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let delayed = self.buffer[self.index];
        
        let output = -input + delayed;
        self.buffer[self.index] = input + delayed * 0.5;
        
        self.index = (self.index + 1) % self.buffer.len();

        output
    }
}

struct OnePoleFilter {
    state: f32,
    coefficient: f32,
}

impl OnePoleFilter {
    fn new() -> Self {
        Self {
            state: 0.0,
            coefficient: 0.5,
        }
    }

    fn set_coefficient(&mut self, coeff: f32) {
        self.coefficient = coeff.clamp(0.0, 0.99);
    }

    fn process(&mut self, input: f32) -> f32 {
        self.state = input * (1.0 - self.coefficient) + self.state * self.coefficient;
        self.state
    }
}