use std::path::PathBuf;

mod compiler;
mod encoder;
mod error;
mod renderer;

pub use crate::{
    compiler::Compiler,
    encoder::Encoder,
    error::{Error, Warning},
    renderer::Renderer,
};

// TODO maybe do more than tune the encoder with this info (dev could be watch, and release standalone call, this makes it simpler to use (less options same functionality))
#[derive(Debug, Clone, Copy)]
pub enum Profile {
    Dev,
    Release,
}
#[derive(Debug, Clone)]
pub struct Config {
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub output: PathBuf,
    pub input: PathBuf,
    pub bitrate: u32,
    pub profile: Profile,
    pub inputs: Vec<(String, String)>,
    pub frame: u32,
}

pub struct Tool;

pub struct Stats {
    pub frames: u32,
    pub warnings: Vec<Warning>,
}

impl Tool {
    pub fn generate_video(config: impl Into<Config>) -> Result<Stats, Error> {
        let config = &config.into();
        let mut compiler: Compiler = config.try_into()?;
        let renderer: Renderer = config.try_into()?;
        let mut encoder: Encoder = config.try_into()?;

        for compiled in compiler.generate_frames() {
            compiled
                .and_then(|f| renderer.render(f))
                .and_then(|f| encoder.encode(f))?
        }

        encoder.finish()?;

        Ok(Stats {
            frames: compiler.config.frame,
            warnings: compiler.warnings,
        })
    }

    pub fn validate_video(config: impl Into<Config>) -> Result<Stats, Error> {
        let config = &config.into();
        let mut compiler: Compiler = config.try_into()?;
        let renderer: Renderer = config.try_into()?;

        for compiled in compiler.generate_frames() {
            compiled
                .and_then(|f| renderer.render(f))
                .and_then(|f| renderer.validate(&f))?
        }

        Ok(Stats {
            frames: compiler.config.frame,
            warnings: compiler.warnings,
        })
    }
}
