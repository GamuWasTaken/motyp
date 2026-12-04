use std::path::PathBuf;

mod compiler;
mod config;
mod encoder;
mod error;
mod renderer;

pub use crate::{
    compiler::Compiler,
    config::{Config, PartialConfig, Profile},
    encoder::Encoder,
    error::{Error, Warning},
    renderer::Renderer,
};

#[derive(Debug, Clone, Default)]
pub struct Tool {
    pub input: PathBuf,
    pub frame: u32,

    pub config: Config,
}

pub struct Stats {
    pub frames: u32,
    pub warnings: Vec<Warning>,
}

impl Tool {
    pub fn generate_video(&self) -> Result<Stats, Error> {
        let mut compiler: Compiler = self.try_into()?;
        let renderer: Renderer = self.try_into()?;
        let mut encoder: Encoder = self.try_into()?;

        for compiled in compiler.frames() {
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

    pub fn validate_video(&self) -> Result<Stats, Error> {
        let mut compiler: Compiler = self.try_into()?;
        let renderer: Renderer = self.try_into()?;

        for compiled in compiler.frames() {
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
