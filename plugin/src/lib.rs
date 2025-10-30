use nih_plug::prelude::*;

mod params;
mod dsp;
mod editor;

use params::FrostmintParams;
use dsp::ReverbProcessor;

pub struct Frostmint {
    params: std::sync::Arc<FrostmintParams>,
    reverb_l: ReverbProcessor,
    reverb_r: ReverbProcessor,
}

impl Default for Frostmint {
    fn default() -> Self {
        Self {
            params: std::sync::Arc::new(FrostmintParams::default()),
            reverb_l: ReverbProcessor::new(),
            reverb_r: ReverbProcessor::new(),
        }
    }
}

impl Plugin for Frostmint {
    const NAME: &'static str = "Frostmint";
    const VENDOR: &'static str = "shimizudev";
    const URL: &'static str = "https://github.com/shimizudev/frostmint";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> std::sync::Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.reverb_l.set_sample_rate(buffer_config.sample_rate);
        self.reverb_r.set_sample_rate(buffer_config.sample_rate);
        true
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        for channel_samples in buffer.iter_samples() {
            let mut iter = channel_samples.into_iter();
            
            if let Some(left) = iter.next() {
                let wet = self.reverb_l.process(
                    *left,
                    self.params.size.value(),
                    self.params.damping.value(),
                    self.params.width.value(),
                    self.params.tail.value(),
                );
                let mix = self.params.mix.value();
                *left = *left * (1.0 - mix) + wet * mix;
            }

            if let Some(right) = iter.next() {
                let wet = self.reverb_r.process(
                    *right,
                    self.params.size.value(),
                    self.params.damping.value(),
                    self.params.width.value(),
                    self.params.tail.value(),
                );
                let mix = self.params.mix.value();
                *right = *right * (1.0 - mix) + wet * mix;
            }
        }

        ProcessStatus::Normal
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create(self.params.clone())
    }
}

impl ClapPlugin for Frostmint {
    const CLAP_ID: &'static str = "com.shimizudev.frostmint";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Algorithmic reverb plugin");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Stereo,
        ClapFeature::Reverb,
    ];
}

impl Vst3Plugin for Frostmint {
    const VST3_CLASS_ID: [u8; 16] = *b"FrostmintRevShmz";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Reverb];
}

nih_export_clap!(Frostmint);
nih_export_vst3!(Frostmint);