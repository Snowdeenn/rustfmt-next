//! Isolated stdin-only Rustfmt backend: no user files or ambient config are passed.
use crate::Error;
use formatter_config::{Config, Fallback, NewlineStyle};
use std::{
    io::Write,
    process::{Command, Stdio},
};

pub fn run(source: &str, config: &Config) -> Result<String, Error>
{
    match invoke(source, config)
    {
        Ok(output) => Ok(output),
        Err(_) if matches!(config.backend.fallback, Fallback::Preserve) => Ok(source.into()),
        Err(error) => Err(error),
    }
}
fn invoke(source: &str, config: &Config) -> Result<String, Error>
{
    let directory = tempfile::tempdir()?;
    // An explicit empty config prevents discovery of unrelated rustfmt.toml files.
    let path = directory.path().join("rustfmt.toml");
    std::fs::write(&path, "")?;
    let g = &config.general;
    let newline = match g.newline_style
    {
        NewlineStyle::Unix                                => "Unix",
        NewlineStyle::Windows                             => "Windows",
        NewlineStyle::Preserve if source.contains("\r\n") => "Windows",
        NewlineStyle::Preserve                            => "Unix",
    };
    let options = format!(
        "max_width={},tab_spaces={},hard_tabs={},newline_style={},reorder_imports=false,reorder_modules=false,skip_children=true",
        g.max_width, g.tab_spaces, g.hard_tabs, newline
    );
    let mut child = Command::new("rustfmt")
        .arg(format!("+{}", config.backend.toolchain))
        .args(["--edition", &g.edition, "--emit", "stdout", "--config-path"])
        .arg(path)
        .args(["--config", &options])
        .current_dir(directory.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| std::io::Error::other("rustfmt stdin unavailable"))?;
    // Feed concurrently so large sources cannot deadlock the stdout/stderr pipes.
    let (result, write_result) = std::thread::scope(|scope|
        {
            let writer = scope.spawn(move || stdin.write_all(source.as_bytes()));
            let result = child.wait_with_output();
            (result, writer.join())
        });
    let output = result?;
    if !output.status.success()
    {
        return Err(Error::Validation
            {
                pass:    "rustfmt",
                message: String::from_utf8_lossy(&output.stderr).trim().into(),
            });
    }
    write_result.map_err(|_| std::io::Error::other("rustfmt input thread panicked"))??;
    String::from_utf8(output.stdout)
        .map_err(|e| Error::Validation
        {
            pass:    "rustfmt",
            message: e.to_string(),
        })
}
