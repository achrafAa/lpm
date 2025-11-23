use anyhow::Result;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use crate::config::{get_lpm_dir, ensure_lpm_dirs};
use crate::database::Database;
use crate::download::{download_file_with_progress, verify_sha256, extract_tar_gz, ProgressCallback};
use crate::recipe::{load_recipe, BinarySource};
use crate::tui::{TuiContext, InstallProgress, InstallStep, should_use_tui};

pub async fn install_package(name: &str, force: bool, quiet: bool) -> Result<()> {
    ensure_lpm_dirs()?;

    let recipe = load_recipe(name)?;
    let version = &recipe.package_info.version;

    let db = Database::new()?;
    let packages = db.list_packages()?;
    let is_installed = packages.iter().any(|(pkg_name, pkg_version, _)| {
        pkg_name == name && pkg_version == version
    });

    if is_installed && !force {
        anyhow::bail!("Package {} {} is already installed. Use 'lpm reinstall {}' to reinstall.", name, version, name);
    }

    if is_installed && force {
        println!("Removing existing installation...");
        remove_package_internal(name, Some(version)).await?;
    }

    let binary_source = get_binary_source(&recipe)?;

    let lpm_dir = get_lpm_dir()?;
    let cache_dir = lpm_dir.join("cache");
    let package_dir = lpm_dir.join("packages").join(name).join(version);
    
    if package_dir.exists() {
        fs::remove_dir_all(&package_dir)?;
    }
    fs::create_dir_all(&package_dir)?;

    let is_archive = binary_source.url.ends_with(".tar.gz") || binary_source.url.ends_with(".zip");
    let download_path = if is_archive {
        let archive_name = format!("{}-{}.tar.gz", name, version);
        cache_dir.join(&archive_name)
    } else {
        cache_dir.join(format!("{}-{}", name, version))
    };

    let use_tui = should_use_tui(quiet);
    let tui_ctx = if use_tui {
        Some(Arc::new(Mutex::new(TuiContext::new(true)?)))
    } else {
        None
    };

    let progress = if use_tui {
        Some(Arc::new(Mutex::new(InstallProgress::new(name.to_string()))))
    } else {
        None
    };

    if use_tui {
        if let (Some(ref ctx), Some(ref prog)) = (tui_ctx.as_ref(), progress.as_ref()) {
            let mut ctx_guard = ctx.lock().unwrap();
            let prog_guard = prog.lock().unwrap();
            ctx_guard.render(|f| prog_guard.render(f))?;
        }
    } else {
        println!("Downloading {}...", name);
    }

    let progress_cb: Option<ProgressCallback> = if use_tui {
        let prog = progress.as_ref().unwrap().clone();
        let ctx = tui_ctx.as_ref().unwrap().clone();
        Some(Box::new(move |downloaded, total| {
            {
                let mut prog_guard = prog.lock().unwrap();
                prog_guard.update_download(downloaded, total);
            }
            let mut ctx_guard = ctx.lock().unwrap();
            let prog_guard = prog.lock().unwrap();
            let _ = ctx_guard.render(|f| prog_guard.render(f));
        }))
    } else {
        None
    };

    download_file_with_progress(&binary_source.url, &download_path, progress_cb).await?;

    if use_tui {
        if let (Some(ref ctx), Some(ref prog)) = (tui_ctx.as_ref(), progress.as_ref()) {
            {
                let mut prog_guard = prog.lock().unwrap();
                prog_guard.set_step(InstallStep::Verifying);
            }
            let mut ctx_guard = ctx.lock().unwrap();
            let prog_guard = prog.lock().unwrap();
            ctx_guard.render(|f| prog_guard.render(f))?;
        }
    } else {
        println!("Verifying checksum...");
    }

    if !verify_sha256(&download_path, &binary_source.sha256)? {
        anyhow::bail!("Checksum verification failed. The downloaded file does not match the expected checksum.");
    }

    if is_archive {
        if use_tui {
            if let (Some(ref ctx), Some(ref prog)) = (tui_ctx.as_ref(), progress.as_ref()) {
                {
                    let mut prog_guard = prog.lock().unwrap();
                    prog_guard.set_step(InstallStep::Extracting);
                }
                let mut ctx_guard = ctx.lock().unwrap();
                let prog_guard = prog.lock().unwrap();
                ctx_guard.render(|f| prog_guard.render(f))?;
            }
        } else {
            println!("Extracting archive...");
        }
        extract_tar_gz(&download_path, &package_dir)?;
    } else {
        if !use_tui {
            println!("Installing binary...");
        }
        let bin_dir = package_dir.join("bin");
        fs::create_dir_all(&bin_dir)?;
        
        let target_binary = bin_dir.join(name);
        fs::copy(&download_path, &target_binary)?;
        
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&target_binary)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&target_binary, perms)?;
    }

    if use_tui {
        if let (Some(ref ctx), Some(ref prog)) = (tui_ctx.as_ref(), progress.as_ref()) {
            {
                let mut prog_guard = prog.lock().unwrap();
                prog_guard.set_step(InstallStep::CreatingSymlinks);
            }
            let mut ctx_guard = ctx.lock().unwrap();
            let prog_guard = prog.lock().unwrap();
            ctx_guard.render(|f| prog_guard.render(f))?;
        }
    } else {
        println!("Creating symlinks...");
    }

    let bin_dir = lpm_dir.join("bin");
    create_symlinks(&package_dir, &bin_dir, &recipe.symlinks)?;

    if use_tui {
        if let (Some(ref ctx), Some(ref prog)) = (tui_ctx.as_ref(), progress.as_ref()) {
            {
                let mut prog_guard = prog.lock().unwrap();
                prog_guard.set_step(InstallStep::Recording);
            }
            let mut ctx_guard = ctx.lock().unwrap();
            let prog_guard = prog.lock().unwrap();
            ctx_guard.render(|f| prog_guard.render(f))?;
        }
    } else {
        println!("Recording installation...");
    }

    let db = Database::new()?;
    db.add_package(name, version, &package_dir)?;

    if use_tui {
        if let (Some(ref ctx), Some(ref prog)) = (tui_ctx.as_ref(), progress.as_ref()) {
            {
                let mut prog_guard = prog.lock().unwrap();
                prog_guard.set_step(InstallStep::Complete);
            }
            let mut ctx_guard = ctx.lock().unwrap();
            let prog_guard = prog.lock().unwrap();
            ctx_guard.render(|f| prog_guard.render(f))?;
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    } else {
        println!("Successfully installed {} {}", name, version);
    }
    
    let bin_path_str = bin_dir.to_string_lossy().to_string();
    if !std::env::var("PATH").unwrap_or_default().contains(&bin_path_str) {
        if !use_tui {
            println!("\n⚠️  Warning: {} is not in your PATH", bin_path_str);
            println!("   Add this line to your ~/.zshrc (or ~/.bashrc):");
            println!("   export PATH=\"$PATH:{}\"", bin_path_str);
            println!("   Then run: source ~/.zshrc");
        }
    }
    
    Ok(())
}

pub async fn remove_package(name: &str) -> Result<()> {
    ensure_lpm_dirs()?;
    
    let db = Database::new()?;
    let packages = db.list_packages()?;
    let matching: Vec<_> = packages.iter()
        .filter(|(pkg_name, _, _)| pkg_name == name)
        .collect();
    
    if matching.is_empty() {
        anyhow::bail!("Package {} is not installed", name);
    }
    
    for (pkg_name, pkg_version, _install_path) in matching {
        println!("Removing {} {}...", pkg_name, pkg_version);
        remove_package_internal(pkg_name, Some(pkg_version)).await?;
        println!("Successfully removed {} {}", pkg_name, pkg_version);
    }
    
    Ok(())
}

async fn remove_package_internal(name: &str, version: Option<&str>) -> Result<()> {
    let lpm_dir = get_lpm_dir()?;
    let db = Database::new()?;
    
    let packages = db.list_packages()?;
    let matching: Vec<_> = packages.iter()
        .filter(|(pkg_name, pkg_version, _)| {
            pkg_name == name && version.map_or(true, |v| pkg_version == v)
        })
        .collect();
    
    for (pkg_name, pkg_version, install_path) in matching {
        let package_dir = std::path::PathBuf::from(install_path);
        
        if package_dir.exists() {
            fs::remove_dir_all(&package_dir)?;
        }
        
        let bin_dir = lpm_dir.join("bin");
        if bin_dir.exists() {
            for entry in fs::read_dir(&bin_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_symlink() {
                    if let Ok(target) = std::fs::read_link(&path) {
                        if target.starts_with(&package_dir) {
                            fs::remove_file(&path)?;
                            println!("  Removed symlink: {}", path.display());
                        }
                    }
                }
            }
        }
        
        db.remove_package(pkg_name, Some(pkg_version))?;
    }
    
    Ok(())
}

fn get_binary_source(recipe: &crate::recipe::Recipe) -> Result<&BinarySource> {
    #[cfg(target_arch = "aarch64")]
    {
        recipe.binary.macos_arm64.as_ref()
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "No ARM64 binary available for {}. Available: {}",
                    recipe.package_info.name,
                    if recipe.binary.macos_x86_64.is_some() { "x86_64 only" } else { "none" }
                )
            })
    }
    #[cfg(target_arch = "x86_64")]
    {
        recipe.binary.macos_x86_64.as_ref()
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "No x86_64 binary available for {}. Available: {}",
                    recipe.package_info.name,
                    if recipe.binary.macos_arm64.is_some() { "ARM64 only" } else { "none" }
                )
            })
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        anyhow::bail!("Unsupported architecture")
    }
}

fn create_symlinks(
    package_dir: &PathBuf,
    bin_dir: &PathBuf,
    symlinks_config: &std::collections::HashMap<String, String>,
) -> Result<()> {
    fs::create_dir_all(bin_dir)?;

    if symlinks_config.is_empty() {
        return Ok(());
    }

    fn find_binary(package_dir: &PathBuf, filename: &str) -> Option<PathBuf> {
        fn search_recursive(dir: &PathBuf, filename: &str) -> Option<PathBuf> {
            if !dir.exists() {
                return None;
            }
            
            for entry in fs::read_dir(dir).ok()? {
                let entry = entry.ok()?;
                let path = entry.path();
                
                if path.is_file() {
                    if path.file_name()?.to_str()? == filename {
                        use std::os::unix::fs::PermissionsExt;
                        if let Ok(metadata) = fs::metadata(&path) {
                            let perms = metadata.permissions();
                            if perms.mode() & 0o111 != 0 {
                                return Some(path);
                            }
                        }
                    }
                } else if path.is_dir() {
                    if let Some(found) = search_recursive(&path, filename) {
                        return Some(found);
                    }
                }
            }
            None
        }
        
        search_recursive(package_dir, filename)
    }

    for (symlink_name, binary_path_str) in symlinks_config {
        let binary_filename = std::path::Path::new(binary_path_str)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(binary_path_str);
        
        let binary_path = match find_binary(package_dir, binary_filename) {
            Some(path) => path,
            None => {
                let direct_path = package_dir.join(binary_path_str);
                if direct_path.exists() {
                    direct_path
                } else {
                    eprintln!("Warning: Binary not found: {} (skipping symlink {})", binary_path_str, symlink_name);
                    continue;
                }
            }
        };

        let target = bin_dir.join(symlink_name);
        
        if target.exists() {
            fs::remove_file(&target)?;
        }

        symlink(&binary_path, &target)?;
        println!("  Created symlink: {} -> {}", symlink_name, binary_path.display());
    }

    Ok(())
}

