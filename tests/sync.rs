use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    path::Path,
    process::Command,
};

const DARK: &str = "mode\tdark\nbackground\t#101020\nforeground\t#ffffff\naccent\t#7AA2F7\ndark_background\t#090915\n";
const LIGHT: &str = "mode\tlight\nbackground\t#ffffff\nforeground\t#000000\naccent\t#123456\n";

fn sync(home: &Path, palette: &str) -> bool {
    let omarchy = home.join("omarchy");
    fs::write(
        &omarchy,
        r#"#!/bin/sh
[ "$*" = "theme color --all" ] || exit 1
printf '%s' "$PALETTE"
"#,
    )
    .unwrap();
    fs::set_permissions(omarchy, fs::Permissions::from_mode(0o755)).unwrap();
    Command::new(env!("CARGO_BIN_EXE_sunbird-omarchy-sync"))
        .env_clear()
        .env("PATH", home)
        .env("PHOENIX_HOME", home)
        .env("PALETTE", palette)
        .output()
        .unwrap()
        .status
        .success()
}

#[test]
fn switches_mode_and_only_replaces_changed_themes() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let file = home.join("themes/omarchy.theme.css");
    assert!(sync(home, DARK));
    let dark = fs::read_to_string(&file).unwrap();
    assert!(dark.contains("@mode dark"));
    assert!(dark.contains("--accent-color: #7aa2f7;"));
    assert!(dark.contains("--bg-secondary: #090915;"));

    let original = fs::File::open(&file).unwrap();
    let inode = original.metadata().unwrap().ino();
    assert!(sync(home, DARK));
    assert_eq!(fs::metadata(&file).unwrap().ino(), inode);
    assert!(sync(home, LIGHT));
    assert_ne!(fs::metadata(&file).unwrap().ino(), inode);
    let light = fs::read_to_string(&file).unwrap();
    assert!(light.contains("@mode light"));
    assert!(light.contains("--bg-primary: #ffffff;"));
    assert!(light.contains("--text-muted: #383838;"));
    assert!(light.contains("--ui-border-color: #cccccc;"));
}

#[test]
fn invalid_input_preserves_the_last_palette() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let file = home.join("themes/omarchy.theme.css");
    assert!(sync(home, DARK));
    let original = fs::read(&file).unwrap();
    for invalid in [
        "",
        &LIGHT.replace("light", "other"),
        &LIGHT.replace("#123456", "#abc; }"),
    ] {
        assert!(!sync(home, invalid));
        assert_eq!(fs::read(&file).unwrap(), original);
    }
}

#[test]
fn preserves_unmanaged_files_and_symlinks() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let file = home.join("themes/omarchy.theme.css");
    fs::create_dir(home.join("themes")).unwrap();
    fs::write(&file, "user theme").unwrap();
    assert!(!sync(home, DARK));
    assert_eq!(fs::read_to_string(&file).unwrap(), "user theme");
    fs::remove_file(&file).unwrap();
    symlink("missing", &file).unwrap();
    assert!(!sync(home, LIGHT));
    assert!(file.is_symlink());
}
