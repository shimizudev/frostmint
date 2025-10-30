use nih_plug::prelude::*;

#[derive(Params)]
pub struct FrostmintParams {
    /// Dry/wet mix control (0-100%)
    #[id = "mix"]
    pub mix: FloatParam,

    /// Room size control
    #[id = "size"]
    pub size: FloatParam,

    /// High frequency damping
    #[id = "damping"]
    pub damping: FloatParam,

    /// Stereo width
    #[id = "width"]
    pub width: FloatParam,

    /// Reverb tail length
    #[id = "tail"]
    pub tail: FloatParam,
}

impl Default for FrostmintParams {
    fn default() -> Self {
        Self {
            mix: FloatParam::new(
                "Mix",
                0.3,
                FloatRange::Linear {
                    min: 0.0,
                    max: 1.0,
                },
            )
            .with_unit("%")
            .with_value_to_string(formatters::v2s_f32_percentage(0))
            .with_string_to_value(formatters::s2v_f32_percentage()),

            size: FloatParam::new(
                "Size",
                0.5,
                FloatRange::Skewed {
                    min: 0.0,
                    max: 1.0,
                    factor: FloatRange::skew_factor(-1.5),
                },
            )
            .with_unit("%")
            .with_value_to_string(formatters::v2s_f32_percentage(0))
            .with_string_to_value(formatters::s2v_f32_percentage()),

            damping: FloatParam::new(
                "Damping",
                0.5,
                FloatRange::Linear {
                    min: 0.0,
                    max: 1.0,
                },
            )
            .with_unit("%")
            .with_value_to_string(formatters::v2s_f32_percentage(0))
            .with_string_to_value(formatters::s2v_f32_percentage()),

            width: FloatParam::new(
                "Width",
                1.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 1.0,
                },
            )
            .with_unit("%")
            .with_value_to_string(formatters::v2s_f32_percentage(0))
            .with_string_to_value(formatters::s2v_f32_percentage()),

            tail: FloatParam::new(
                "Tail",
                0.7,
                FloatRange::Skewed {
                    min: 0.1,
                    max: 1.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_unit("%")
            .with_value_to_string(formatters::v2s_f32_percentage(0))
            .with_string_to_value(formatters::s2v_f32_percentage()),
        }
    }
}