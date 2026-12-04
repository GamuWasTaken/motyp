use std::path::PathBuf;

use clap::{ArgAction, Args, Parser, ValueEnum};
use motyp::{Error, Tool};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum Commands {
    Compile,
    Validate,
}
#[derive(Parser)]
#[command(version, about, color=clap::ColorChoice::Always)]
pub struct Cli {
    #[arg(value_enum)]
    pub command: Commands,

    #[command(flatten)]
    pub config: Config,

    pub input: PathBuf,
}
#[derive(Args, Clone)]
pub struct Config {
    #[clap(long)]
    pub width: Option<u16>,

    #[clap(long)]
    pub height: Option<u16>,

    #[clap(long)]
    pub fps: Option<u8>,

    #[clap(short, long)]
    pub output: Option<PathBuf>,

    #[clap(long)]
    pub bitrate: Option<u32>,

    #[clap(short, long)]
    pub profile: Option<Profile>,

    #[clap(
        long,
        value_name = "key=value",
        action = ArgAction::Append,
        value_parser = parse_input_pair
    )]
    pub inputs: Vec<(String, String)>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum Profile {
    Dev,
    Release,
}
impl From<Profile> for motyp::Profile {
    fn from(value: Profile) -> Self {
        match value {
            Profile::Dev => motyp::Profile::Dev,
            Profile::Release => motyp::Profile::Release,
        }
    }
}

fn parse_input_pair(raw: &str) -> Result<(String, String), String> {
    let (key, val) = raw
        .split_once("=")
        .ok_or("input must be a key and a value separated by an equal sign")?;
    let key = key.trim().to_owned();
    if key.is_empty() {
        return Err("the key was missing or empty".into());
    }
    let val = val.trim().to_owned();
    Ok((key, val))
}

impl From<Config> for motyp::PartialConfig {
    fn from(value: Config) -> Self {
        Self {
            width: value.width as _,
            height: value.height as _,
            fps: value.fps as _,
            output: value.output,
            bitrate: value.bitrate,
            profile: value.profile.map(Into::into),
            inputs: value.inputs,
        }
    }
}

impl TryFrom<&Cli> for motyp::Tool {
    type Error = Error;

    fn try_from(value: &Cli) -> Result<Self, Self::Error> {
        let base = motyp::Config::default();
        let file = value.input.clone().try_into()?;
        let args = value.config.clone().into();

        Ok(Tool {
            input: value.input.clone(),
            frame: 0,
            config: base.update(file).update(args),
        })
    }
}
