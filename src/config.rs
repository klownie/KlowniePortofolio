use std::path::PathBuf;

#[derive(Clone)]
pub struct CarrouselConfig {
    pub canvas_dir: PathBuf,
    pub asset_dir: PathBuf,
    pub small_asset_dir: PathBuf,
}

impl CarrouselConfig {
    pub fn from_env() -> Self {
        Self {
            canvas_dir: std::env::var("CARROUSEL_CANVAS_DIR")
                .unwrap_or_else(|_| "public/canvas/Canvas".into())
                .into(),

            asset_dir: std::env::var("CARROUSEL_ASSETS_DIR")
                .unwrap_or_else(|_| "public/canvas/Canvas/assets".into())
                .into(),

            small_asset_dir: std::env::var("CARROUSEL_SMALL_ASSETS_DIR")
                .unwrap_or_else(|_| "public/canvas/Canvas/assets_small".into())
                .into(),
        }
    }
}
