//! Which Claude does the work, by exact version, so it never changes by itself.

/// (what the command line takes, what you see)
pub const MODELS: &[(&str, &str)] = &[
    ("claude-opus-5-6", "Opus 5.6"),
    ("claude-sonnet-5-6", "Sonnet 5.6"),
    ("claude-haiku-5-5", "Haiku 5.5"),
    ("claude-fable-5-2", "Fable 5.2"),
];

pub const EFFORTS: &[(&str, &str)] =
    &[("low", "Low"), ("medium", "Medium"), ("high", "High"), ("xhigh", "Extra high"), ("max", "Max")];

pub const DEFAULT_MODEL: &str = "claude-opus-5-6";
pub const DEFAULT_EFFORT: &str = "medium";
