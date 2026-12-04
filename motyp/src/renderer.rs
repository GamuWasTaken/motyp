use crate::compiler::CompiledFrame;

use super::Error;

use tiny_skia::Pixmap;
use typst::utils::Scalar;

pub struct Config {
    pub height: u16,
    pub width: u16,
}
impl From<&super::Tool> for Config {
    fn from(value: &super::Tool) -> Self {
        Self {
            width: value.config.width,
            height: value.config.height,
        }
    }
}

pub struct RenderedFrame {
    pub data: Pixmap,
    pub id: u32,
}

pub struct Renderer {
    config: Config,
}
impl TryFrom<&super::Tool> for Renderer {
    type Error = Error;

    fn try_from(value: &super::Tool) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}
impl Renderer {
    pub fn new(config: impl Into<Config>) -> Result<Self, Error> {
        let config = config.into();
        Ok(Self { config })
    }

    pub fn render(&self, compiled: CompiledFrame) -> Result<RenderedFrame, Error> {
        let page = compiled
            .document
            .pages()
            .first()
            .ok_or(Error::Typst("document has no pages".into()))?;

        let pixmap = typst_render::render(
            &page,
            &typst_render::RenderOptions {
                pixel_per_pt: Scalar::new(
                    f64::from(self.config.width) / page.frame.size().x.to_pt(),
                ),
                render_bleed: false,
            },
        );

        Ok(RenderedFrame {
            id: compiled.id,
            data: pixmap,
        })
    }

    pub fn validate(&self, frame: &RenderedFrame) -> Result<(), Error> {
        let (width, height) = (frame.data.width(), frame.data.height());

        if width != self.config.width as u32 || height != self.config.height as u32 {
            return Err(Error::Config(format!(
                "frame is {}x{}, expected {}x{}",
                width, height, self.config.width, self.config.height
            )));
        }

        Ok(())
    }
}
