use anyhow::Context;
use std::path::Path;

slint::include_modules!();

fn main() -> anyhow::Result<()> {
    let window = MainWindow::new()?;

    let image = slint::Image::load_from_path(Path::new("com.obsproject.Studio.svg"))?;
    let rgba = image.to_rgba8().context("to_rgba8")?;
    let image = slint::Image::from_rgba8(rgba);

    window.set_img(image);

    window.run()?;

    Ok(())
}
