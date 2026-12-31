// use clap::Parser;
//
// #[derive(Parser, Debug)]
// #[command(version, about, long_about = None)]
// struct Args {
//     #[arg(short, long)]
//     canvas_dir: String,
//     #[arg(short, long)]
//     asset_dir: String,
//     #[arg(short, long)]
//     small_asset_dir: String,
// }

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use carrousel::app::*;
    use leptos::logging::log;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};

    let conf = get_configuration(None).unwrap();
    let addr = conf.leptos_options.site_addr;
    let leptos_options = conf.leptos_options;
    // Generate the list of routes in your Leptos App
    let routes = generate_route_list(App);

    let app = Router::new()
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options);

    // run our app with hyper
    // `axum::Server` is a re-export of `hyper::Server`
    log!("listening on http://{}", &addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

#[cfg(all(not(feature = "ssr"), not(feature = "resize")))]
fn main() {}

#[cfg(feature = "resize")]
fn main() {
    resize_canvas_images();
}

#[cfg(feature = "resize")]
use image::{ImageFormat, ImageReader};
#[cfg(feature = "resize")]
use std::path::{Path, PathBuf};

#[cfg(feature = "resize")]
const ASSET_DIR: &str = "public/canvas/Canvas/assets";
#[cfg(feature = "resize")]
const SMALL_ASSET_DIR: &str = "public/canvas/Canvas/small_assets";
#[cfg(feature = "resize")]
const MAX_IMAGE_SIZE: u32 = 239;

#[cfg(feature = "resize")]
fn resize_canvas_images() {
    let output_dir = Path::new(SMALL_ASSET_DIR);

    if let Err(e) = std::fs::create_dir_all(output_dir) {
        eprintln!("Failed to create output directory: {e}");
        return;
    }

    let pattern = format!("{ASSET_DIR}/*");

    let entries = match glob::glob(&pattern) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Invalid glob pattern: {e}");
            return;
        }
    };

    let mut processed = 0;
    let mut skipped = 0;
    let mut failed = 0;

    for entry in entries {
        let path = match entry {
            Ok(path) => path,
            Err(e) => {
                eprintln!("Failed to read directory entry: {e}");
                failed += 1;
                continue;
            }
        };

        if !path.is_file() || !is_supported_image(&path) {
            continue;
        }

        let output = resized_path(&path);

        if output.exists() {
            skipped += 1;
            continue;
        }

        match resize_image(&path, &output) {
            Ok(()) => {
                println!("Created {}", output.display());
                processed += 1;
            }
            Err(e) => {
                eprintln!("Failed to process {}: {e}", path.display());
                failed += 1;
            }
        }
    }

    println!("\nFinished: {processed} created, {skipped} skipped, {failed} failed.");
}

#[cfg(feature = "resize")]
fn is_supported_image(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("jpg" | "jpeg" | "png" | "webp" | "gif")
    )
}

#[cfg(feature = "resize")]
fn resized_path(path: &Path) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default();

    Path::new(SMALL_ASSET_DIR).join(stem).with_extension("avif")
}

#[cfg(feature = "resize")]
fn resize_image(path: &Path, output: &Path) -> Result<(), String> {
    let reader = ImageReader::open(path)
        .map_err(|e| format!("Failed to open image: {e}"))?
        .with_guessed_format()
        .map_err(|e| format!("Failed to detect image format: {e}"))?;

    let image = reader
        .decode()
        .map_err(|e| format!("Failed to decode image: {e}"))?;

    let max_side = image.width().max(image.height());

    let resized = if max_side > MAX_IMAGE_SIZE {
        let scale = MAX_IMAGE_SIZE as f32 / max_side as f32;

        let width = (image.width() as f32 * scale).round() as u32;
        let height = (image.height() as f32 * scale).round() as u32;

        image.resize(
            width.max(1),
            height.max(1),
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        image
    };

    resized
        .save_with_format(output, ImageFormat::Avif)
        .map_err(|e| format!("Failed to save AVIF: {e}"))
}
