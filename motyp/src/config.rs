use std::{collections::HashMap, path::PathBuf};

use typst::foundations::Value;

use crate::{Compiler, Error, compiler};

#[derive(Debug, Clone, Copy, Default)]
pub enum Profile {
    #[default]
    Dev,
    Release,
}
#[derive(Debug, Clone)]
pub struct Config {
    pub width: u16,
    pub height: u16,
    pub fps: u8,
    pub output: PathBuf,
    pub bitrate: u32,
    pub profile: Profile,

    pub inputs: Vec<(String, String)>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps: 60,
            output: PathBuf::from("./out.mp4"),
            bitrate: 2_000_000,
            profile: Profile::Dev,
            inputs: Vec::new(),
        }
    }
}
impl Config {
    pub fn update(self, other: PartialConfig) -> Self {
        Self {
            width: other.width.unwrap_or(self.width),
            height: other.height.unwrap_or(self.height),
            fps: other.fps.unwrap_or(self.fps),
            output: other.output.unwrap_or(self.output),
            bitrate: other.bitrate.unwrap_or(self.bitrate),
            profile: other.profile.unwrap_or(self.profile),
            inputs: {
                let mut map: HashMap<_, _> = self.inputs.into_iter().collect();
                map.extend(other.inputs);
                map.into_iter().collect()
            },
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PartialConfig {
    pub width: Option<u16>,
    pub height: Option<u16>,
    pub fps: Option<u8>,
    pub output: Option<PathBuf>,
    pub bitrate: Option<u32>,
    pub profile: Option<Profile>,
    pub inputs: Vec<(String, String)>,
}

impl PartialConfig {
    pub fn update(self, other: Self) -> Self {
        Self {
            width: other.width.or(self.width),
            height: other.height.or(self.height),
            fps: other.fps.or(self.fps),
            output: other.output.or(self.output),
            bitrate: other.bitrate.or(self.bitrate),
            profile: other.profile.or(self.profile),
            inputs: {
                let mut map: HashMap<_, _> = self.inputs.into_iter().collect();
                map.extend(other.inputs);
                map.into_iter().collect()
            },
        }
    }
    pub fn complete(self) -> Config {
        let default = Config::default();
        Config {
            width: self.width.unwrap_or(default.width),
            height: self.height.unwrap_or(default.height),
            fps: self.fps.unwrap_or(default.fps),
            output: self.output.unwrap_or(default.output),
            bitrate: self.bitrate.unwrap_or(default.bitrate),
            profile: self.profile.unwrap_or(default.profile),
            inputs: self.inputs,
        }
    }
}

// MAYBE: Emit a warning if we hit the None branch (if the user writes it is to use them)
macro_rules! get_meta {
    ($name:literal in $frame: ident as number) => {
        Compiler::get_meta(&$frame, $name).and_then(|v| match v {
            Value::Float(f) => Some(f as _),
            Value::Int(i) => Some(i as _),
            _ => None,
        })
    };

    ($name:literal in $frame: ident as string) => {
        Compiler::get_meta(&$frame, $name).and_then(|v| match v {
            Value::Str(s) => Some(s.as_str().into()),
            _ => None,
        })
    };
}
impl TryFrom<PathBuf> for PartialConfig {
    type Error = Error;

    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        // Create a default compiler with file as input
        let mut config = compiler::Config::default();
        config.input = value;

        let mut compiler = Compiler::new(config)?;
        // Compile the file
        let frame = compiler.compile(0)?;
        // Go meta by meta
        let width = get_meta!("motyp-width" in frame as number);
        let height = get_meta!("motyp-height" in frame as number);
        let fps = get_meta!("motyp-fps" in frame as number);
        let bitrate = get_meta!("motyp-bitrate" in frame as number);

        let output = get_meta!("motyp-output" in frame as string);

        Ok(Self {
            width,
            height,
            fps,
            output,
            bitrate,
            profile: None,
            inputs: Vec::new(),
        })
    }
}
