//! Optional post-processing only. No FFmpeg dependency for native capture.
use std::{error::Error, fs, path::{Path, PathBuf}, process::{Command, Stdio}, time::{SystemTime, UNIX_EPOCH}};
type Res<T> = Result<T, Box<dyn Error + Send + Sync>>;
struct Scratch(PathBuf);
impl Drop for Scratch { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

/// Copy compressed video and optional audio streams into a new container.
/// Never delete the source, never overwrite output. A failed operation leaves
/// source intact. Requires an explicitly requested FFmpeg installation in PATH
/// (or SCREEN_STUDIO_FFMPEG pointing at a trusted executable).
pub fn remux(source: &Path, destination: &Path) -> Res<()> {
    if !source.is_file() { return Err("Source is not a regular file".into()); }
    if destination.exists() { return Err("Destination already exists".into()); }
    let ext = destination.extension().and_then(|s|s.to_str()).unwrap_or("").to_ascii_lowercase();
    if !matches!(ext.as_str(), "mp4" | "mkv" | "mov") { return Err("Destination must use mp4, mkv or mov extension".into()); }
    let parent = destination.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let parent = fs::canonicalize(parent)?;
    let source = fs::canonicalize(source)?;
    let dir = parent.join(format!(".screen-studio-remux-{}-{}",std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()));
    fs::create_dir(&dir)?;
    let scratch = Scratch(dir);
    let output = scratch.0.join(format!("output.{ext}"));
    let program = std::env::var_os("SCREEN_STUDIO_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
    let status = Command::new(program).args(["-hide_banner","-loglevel","error","-nostdin","-n","-i"]).arg(&source)
        .args(["-map","0:v:0","-map","0:a?","-c","copy"]).arg(&output).stdin(Stdio::null()).status()?;
    if !status.success() { return Err(format!("FFmpeg stream-copy failed: {status}").into()); }
    if fs::metadata(&output)?.len() == 0 { return Err("Remux produced an empty file".into()); }
    fs::OpenOptions::new().write(true).open(&output)?.sync_all()?;
    fs::hard_link(&output,destination)?;
    Ok(())
}
