//! Regenerate the documented presets in a chosen directory.
fn main() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "presets".into());
    std::fs::create_dir_all(&directory)?;
    for preset in ["default", "systems", "gpuopen", "compact", "preserve"]
    {
        std::fs::write(
            directory.join(format!("{preset}.toml")),
            formatter_config::Config::preset(preset)?.to_toml()?,
        )?;
    }
    Ok(())
}
