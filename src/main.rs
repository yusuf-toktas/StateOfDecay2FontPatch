//! SoD2 Font Patch: adds Turkish and the rest of Latin Extended-A to State of Decay 2's fonts.
//! Builds the patch from the player's own game files and puts it in the game's Saved/Paks.
//!
//! sod2-font-patch [--game <game folder>] [--saved <Saved folder>] [--remove]

mod font;
mod fontpatch;
mod pak;

use std::path::{Path, PathBuf};

const PAK: &str = "zzz-SoD2-Font-Patch_P.pak"; // _P and a late name: loads over the game's paks

/// Steam library folders: the default install plus those listed in libraryfolders.vdf.
fn steam_libraries() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if cfg!(windows) {
        let pf = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into());
        roots.push(Path::new(&pf).join("Steam"));
    } else if let Some(h) = std::env::var_os("HOME").map(PathBuf::from) {
        roots.extend([h.join(".steam/steam"), h.join(".local/share/Steam"), h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam")]);
    }
    let mut libs = Vec::new();
    for root in roots {
        if let Ok(text) = std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
            // `"path"  "D:\\SteamLibrary"` lines
            libs.extend(text.lines().filter_map(|l| {
                let v = l.trim().strip_prefix("\"path\"")?.trim();
                Some(PathBuf::from(v.strip_prefix('"')?.strip_suffix('"')?.replace("\\\\", "\\")))
            }));
        }
        libs.push(root);
    }
    libs
}

fn find_game() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = steam_libraries().iter().map(|l| l.join("steamapps/common/StateOfDecay2")).collect();
    candidates.push(PathBuf::from(r"C:\Program Files\Epic Games\StateOfDecay2"));
    candidates.into_iter().find(|g| g.join("StateOfDecay2/Content/Paks").is_dir())
}

fn find_saved() -> Option<PathBuf> {
    let candidates: Vec<PathBuf> = if cfg!(windows) {
        let la = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
        vec![la.join(r"StateOfDecay2\Saved")]
    } else {
        // Proton keeps the game's AppData inside the library's compatdata prefix
        steam_libraries()
            .iter()
            .map(|l| l.join("steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved"))
            .collect()
    };
    candidates.into_iter().find(|p| p.is_dir())
}

fn run(args: &[String]) -> Result<String, String> {
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).map(PathBuf::from);
    let saved = value("--saved")
        .or_else(find_saved)
        .ok_or("the game's Saved folder wasn't found: start the game once, or pass --saved <folder>")?;
    let out = saved.join("Paks").join(PAK);
    if args.iter().any(|a| a == "--remove") {
        return match std::fs::remove_file(&out) {
            Ok(()) => Ok(format!("Removed {}", out.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok("The font patch isn't installed.".into()),
            Err(e) => Err(e.to_string()),
        };
    }
    let game = value("--game").or_else(find_game).ok_or("the game wasn't found: pass --game <game folder>")?;
    std::fs::create_dir_all(out.parent().unwrap_or(&saved)).map_err(|e| e.to_string())?;
    let r = fontpatch::build(&game.join("StateOfDecay2").join("Content").join("Paks"), &out)?;
    let fonts = r["fonts"].as_array().map_or(0, |f| f.len());
    Ok(format!("Font patch installed: {}\n{fonts} fonts, letters added: {}", out.display(), r["letters"].as_str().unwrap_or("")))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match run(&args) {
        Ok(msg) => {
            println!("{msg}");
            0
        }
        Err(e) => {
            eprintln!("Error: {e}");
            1
        }
    };
    if args.is_empty() && cfg!(windows) {
        // started by double-click: keep the window open
        println!("\nPress Enter to close.");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
    std::process::exit(code);
}
