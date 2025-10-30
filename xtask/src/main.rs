use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const PLUGIN_NAME: &str = "frostmint";
const PLUGIN_CRATE: &str = "frostmint";

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        print_help();
        return Ok(());
    }

    match args[1].as_str() {
        "bundle" => {
            let profile = if args.contains(&"--release".to_string()) {
                "release"
            } else {
                "debug"
            };
            
            let target = args.iter()
                .position(|arg| arg == "--target")
                .and_then(|i| args.get(i + 1))
                .map(|s| s.as_str());
            
            bundle(profile, target)?;
        }
        "bundle-all" => {
            bundle_all()?;
        }
        "clean" => {
            clean()?;
        }
        "--help" | "-h" => {
            print_help();
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            print_help();
            std::process::exit(1);
        }
    }

    Ok(())
}

fn print_help() {
    println!("xtask - NIH-plug Bundle Tool");
    println!();
    println!("USAGE:");
    println!("    cargo xtask <COMMAND> [OPTIONS]");
    println!();
    println!("COMMANDS:");
    println!("    bundle        Build and bundle the plugin");
    println!("    bundle-all    Build and bundle for all supported platforms");
    println!("    clean         Clean bundled artifacts");
    println!("    help          Print this help message");
    println!();
    println!("OPTIONS:");
    println!("    --release     Build in release mode");
    println!("    --target <T>  Target triple (e.g., x86_64-apple-darwin)");
}

fn bundle(profile: &str, target: Option<&str>) -> Result<()> {
    println!("🔨 Building plugin in {} mode...", profile);
    
    let mut build_cmd = Command::new("cargo");
    build_cmd.arg("build");
    build_cmd.arg("-p").arg(PLUGIN_CRATE);
    
    if profile == "release" {
        build_cmd.arg("--release");
    }
    
    if let Some(t) = target {
        build_cmd.arg("--target").arg(t);
    }
    
    let status = build_cmd.status()?;
    if !status.success() {
        return Err("Build failed".into());
    }
    
    println!("📦 Creating plugin bundles...");
    
    let workspace_root = project_root();
    let target_dir = workspace_root.join("target");
    
    let lib_path = if let Some(t) = target {
        target_dir.join(t).join(profile)
    } else {
        target_dir.join(profile)
    };
    
    // Determine library extension based on platform
    let (lib_prefix, lib_ext) = get_library_info();
    let lib_name = format!("{}{}.{}", lib_prefix, PLUGIN_CRATE, lib_ext);
    let lib_file = lib_path.join(&lib_name);
    
    if !lib_file.exists() {
        return Err(format!("Plugin library not found at {:?}", lib_file).into());
    }
    
    let bundled_dir = workspace_root.join("bundled");
    
    // Create VST3 bundle
    create_vst3_bundle(&lib_file, &bundled_dir, target)?;
    
    // Create CLAP bundle
    create_clap_bundle(&lib_file, &bundled_dir, target)?;
    
    println!("✅ Bundles created in ./bundled/");
    
    Ok(())
}

fn bundle_all() -> Result<()> {
    println!("🚀 Building for all supported platforms...");
    
    let targets = get_supported_targets();
    
    for target in targets {
        println!("\n📍 Building for {}...", target);
        match bundle("release", Some(target)) {
            Ok(_) => println!("✅ {} complete", target),
            Err(e) => eprintln!("❌ {} failed: {}", target, e),
        }
    }
    
    Ok(())
}

fn get_supported_targets() -> Vec<&'static str> {
    if cfg!(target_os = "macos") {
        vec![
            "x86_64-apple-darwin",
            "aarch64-apple-darwin",
        ]
    } else if cfg!(target_os = "windows") {
        vec![
            "x86_64-pc-windows-msvc",
        ]
    } else {
        vec![
            "x86_64-unknown-linux-gnu",
        ]
    }
}

fn create_vst3_bundle(lib_file: &Path, bundled_dir: &Path, target: Option<&str>) -> Result<()> {
    let vst3_name = format!("{}.vst3", PLUGIN_NAME);
    let vst3_bundle = bundled_dir.join(&vst3_name);
    
    // Determine architecture folder
    let arch_folder = if let Some(t) = target {
        if t.contains("x86_64") {
            "x86_64"
        } else if t.contains("aarch64") || t.contains("arm64") {
            "arm64"
        } else {
            "x86_64"
        }
    } else {
        if cfg!(target_arch = "x86_64") {
            "x86_64"
        } else if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x86_64"
        }
    };
    
    let contents_dir = if cfg!(target_os = "macos") {
        vst3_bundle.join("Contents").join("MacOS")
    } else if cfg!(target_os = "windows") {
        vst3_bundle.join("Contents").join(format!("{}-win", arch_folder))
    } else {
        vst3_bundle.join("Contents").join(format!("{}-linux", arch_folder))
    };
    
    fs::create_dir_all(&contents_dir)?;
    
    let dest_name = format!("{}.vst3", PLUGIN_NAME);
    let dest_file = contents_dir.join(&dest_name);
    
    fs::copy(lib_file, &dest_file)?;
    
    println!("  ✓ VST3: {}", vst3_bundle.display());
    
    Ok(())
}

fn create_clap_bundle(lib_file: &Path, bundled_dir: &Path, _target: Option<&str>) -> Result<()> {
    let clap_name = format!("{}.clap", PLUGIN_NAME);
    let clap_bundle = bundled_dir.join(&clap_name);
    
    if cfg!(target_os = "macos") {
        // macOS CLAP bundle structure
        let contents_dir = clap_bundle.join("Contents").join("MacOS");
        fs::create_dir_all(&contents_dir)?;
        
        let dest_file = contents_dir.join(&clap_name);
        fs::copy(lib_file, &dest_file)?;
    } else {
        // Windows/Linux: CLAP is just the library file
        fs::create_dir_all(bundled_dir)?;
        fs::copy(lib_file, &clap_bundle)?;
    }
    
    println!("  ✓ CLAP: {}", clap_bundle.display());
    
    Ok(())
}

fn get_library_info() -> (&'static str, &'static str) {
    if cfg!(target_os = "windows") {
        ("", "dll")
    } else if cfg!(target_os = "macos") {
        ("lib", "dylib")
    } else {
        ("lib", "so")
    }
}

fn clean() -> Result<()> {
    let workspace_root = project_root();
    let bundled_dir = workspace_root.join("bundled");
    
    if bundled_dir.exists() {
        println!("🧹 Cleaning bundled artifacts...");
        fs::remove_dir_all(&bundled_dir)?;
        println!("✅ Clean complete");
    } else {
        println!("Nothing to clean");
    }
    
    Ok(())
}

fn project_root() -> PathBuf {
    Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(1)
        .unwrap()
        .to_path_buf()
}