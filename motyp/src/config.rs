use std::{collections::HashMap, path::PathBuf};

use typst::{
    foundations::{Label, Value},
    introspection::{Introspector, MetadataElem},
    utils::PicoStr,
};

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
    ($searcher: ident for $frame:literal as number) => {
        $searcher
            .query_label(Label::new(PicoStr::intern($frame)).unwrap())
            .ok()
            .and_then(|c| c.to_packed::<MetadataElem>())
            .and_then(|p| match &p.value {
                Value::Float(f) => Some(*f as _),
                Value::Int(i) => Some(*i as _),
                _ => None,
            })
    };

    ($searcher: ident for $frame:literal as string) => {
        $searcher
            .query_label(Label::new(PicoStr::intern($frame)).unwrap())
            .ok()
            .and_then(|c| c.to_packed::<MetadataElem>())
            .and_then(|p| match &p.value {
                Value::Str(s) => Some(s.as_str().into()),
                _ => None,
            })
    };
}

// TODO make a standard for metadata read from the typ file, also a schema for the input data
impl TryFrom<PathBuf> for PartialConfig {
    type Error = Error;

    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        // Create a default compiler with file as input
        let mut config = compiler::Config::default();
        config.input = value;

        let mut compiler = Compiler::new(config)?;
        // Compile the file
        let frame = compiler.compile(0)?;
        let search = frame.document.introspector();

        // Go meta by meta
        let width: Option<u16> = get_meta!(search for "motyp-width" as number);
        let height = get_meta!(search for "motyp-height" as number);
        let fps = get_meta!(search for "motyp-fps" as number);
        let bitrate = get_meta!(search for "motyp-bitrate" as number);
        let output = get_meta!(search for "motyp-output" as string);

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
