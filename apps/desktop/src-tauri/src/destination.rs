use std::{
    ffi::OsString,
    io,
    os::unix::ffi::OsStringExt,
    path::PathBuf,
    process::{Command, Output},
};

#[derive(Debug, PartialEq)]
pub enum PngDestination {
    New(PathBuf),
    Replace(PathBuf),
}

pub fn choose_png(
    mut run: impl FnMut(&mut Command) -> io::Result<Output>,
) -> Result<Option<PngDestination>, &'static str> {
    let output = run(Command::new("/usr/bin/zenity").args([
        "--file-selection",
        "--save",
        "--title=Save Weedout PNG",
        "--filename=cutout.png",
        "--file-filter=PNG | *.png",
    ]))
    .map_err(|_| "Install Zenity to choose a PNG destination.")?;
    if output.status.code() == Some(1) && output.stdout.is_empty() {
        return Ok(None);
    }
    if !output.status.success() {
        return Err("Couldn’t open Save. Check Zenity and your desktop session.");
    }
    let mut bytes = output.stdout;
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    let path = PathBuf::from(OsString::from_vec(bytes));
    if !path.is_absolute()
        || !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
    {
        return Err("Choose a filename ending in .png.");
    }
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(Some(PngDestination::New(path)));
        }
        Ok(meta) if meta.is_file() => {}
        _ => return Err("Choose a regular PNG file or a new filename."),
    }
    let name = path
        .to_str()
        .filter(|s| !s.contains(char::is_control))
        .ok_or("Choose a new PNG filename without special characters.")?;
    const FAILED: &str = "Couldn’t confirm replacement. Choose a new PNG filename.";
    let answer = run(Command::new("/usr/bin/zenity").args([
        "--question",
        "--title=Replace PNG?",
        "--default-cancel",
        "--no-markup",
        "--ok-label=Replace",
        "--cancel-label=Cancel",
        &format!("--text=Replace the existing file?\n{name}"),
    ]))
    .map_err(|_| FAILED)?;
    match answer.status.code() {
        Some(0) => Ok(Some(PngDestination::Replace(path))),
        Some(1) => Ok(None),
        _ => Err(FAILED),
    }
}
