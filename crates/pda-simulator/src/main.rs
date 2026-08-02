//! A tiny desktop harness for exercising exactly the storage rules used on-device.

use cardputer_pda_core::DocumentName;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from("sdcard/notes");
    fs::create_dir_all(&root)?;
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command] if command == "list" => list(&root)?,
        [command, name] if command == "read" => {
            println!("{}", fs::read_to_string(path(&root, name)?)?);
        }
        [command, name, text] if command == "write" => atomic_write(&path(&root, name)?, text)?,
        [command, name] if command == "delete" => fs::remove_file(path(&root, name)?)?,
        _ => eprintln!(
            "Usage: cargo run -p cardputer-pda-simulator -- <list|read NAME|write NAME TEXT|delete NAME>"
        ),
    }
    Ok(())
}

fn path(root: &Path, input: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(root.join(DocumentName::parse(input)?.as_str()))
}

fn list(root: &Path) -> io::Result<()> {
    let mut names = fs::read_dir(root)?
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<Vec<_>>();
    names.sort_unstable();
    for name in names {
        println!("{name}");
    }
    Ok(())
}

/// Replace through a sibling temporary file so a power loss is less likely to
/// destroy the last good copy. The same strategy will be used on FAT32.
fn atomic_write(destination: &Path, contents: &str) -> io::Result<()> {
    let temporary = destination.with_extension("md.tmp");
    fs::write(&temporary, contents)?;
    fs::rename(temporary, destination)
}
