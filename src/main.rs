use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};

mod palette;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// Match the Linux Sunbird loader's search order.
fn sunbird_home() -> Result<PathBuf> {
    let path = |key| {
        env::var_os(key)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(home) = path("PHOENIX_HOME") {
        return Ok(home);
    }
    if let Some(data) = path("LIBDISCORD_DATA_DIR") {
        return Ok(data.join("sunbird"));
    }
    let data = path("XDG_DATA_HOME")
        .or_else(|| path("HOME").map(|home| home.join(".local/share")))
        .ok_or("Cannot find the Sunbird data directory")?;
    Ok(data.join("discord-phoenix/sunbird"))
}

fn publish(dir: &Path, css: &str) -> Result<()> {
    let file = dir.join("omarchy.theme.css");
    if file.is_symlink() {
        return Err(format!("Refusing to replace symlink {}", file.display()).into());
    }
    match fs::read_to_string(&file) {
        Ok(previous) if previous == css => return Ok(()),
        Ok(previous) if !previous.starts_with(palette::MARKER) => {
            return Err(format!("Refusing to replace unmanaged theme {}", file.display()).into());
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }

    // One rename on the same filesystem, so Sunbird never reads a partial theme.
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(css.as_bytes())?;
    tmp.persist(file)?;
    Ok(())
}

fn main() -> Result<()> {
    let home = sunbird_home()?;
    if env::args().nth(1).as_deref() == Some("--sunbird-home") {
        println!("{}", home.display());
        return Ok(());
    }

    let dir = home.join("themes");
    fs::create_dir_all(&dir)?;
    // Serialize overlapping switches before querying the current palette.
    let lock = fs::File::open(&dir)?;
    lock.lock()?;
    let output = Command::new("omarchy")
        .args(["theme", "color", "--all"])
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "omarchy theme color failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let css = palette::render(std::str::from_utf8(&output.stdout)?)?;
    publish(&dir, &css)
}
