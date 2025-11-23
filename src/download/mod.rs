use anyhow::Result;
use sha2::{Sha256, Digest};
use std::fs::File;
use std::io::{self, Write};
use std::path::PathBuf;
use tar::Archive;
use flate2::read::GzDecoder;
use futures_util::StreamExt;

pub type ProgressCallback = Box<dyn Fn(u64, Option<u64>) + Send + Sync>;

pub async fn download_file_with_progress(
    url: &str,
    dest: &PathBuf,
    progress_cb: Option<ProgressCallback>,
) -> Result<()> {
    let response = reqwest::get(url).await?;
    let total_size = response.content_length();
    let mut file = File::create(dest)?;
    let mut stream = response.bytes_stream();
    let mut downloaded: u64 = 0;

    while let Some(chunk_result) = stream.next().await {
        let chunk = chunk_result?;
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;

        if let Some(ref cb) = progress_cb {
            cb(downloaded, total_size);
        }
    }

    Ok(())
}

pub fn verify_sha256(file_path: &PathBuf, expected: &str) -> Result<bool> {
    let expected_lower = expected.to_lowercase().trim().to_string();
    
    if is_placeholder_checksum(&expected_lower) {
        eprintln!("Warning: Placeholder checksum detected, skipping verification");
        return Ok(true);
    }
    
    let mut file = File::open(file_path)?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher)?;
    let hash = hasher.finalize();
    let hex_hash = format!("{:x}", hash);
    
    if hex_hash != expected_lower {
        eprintln!("Expected: {}", expected_lower);
        eprintln!("Actual:   {}", hex_hash);
        return Ok(false);
    }
    
    Ok(true)
}

fn is_placeholder_checksum(checksum: &str) -> bool {
    if checksum.len() != 64 {
        return false;
    }
    
    let chars: Vec<char> = checksum.chars().collect();
    if chars.iter().all(|&c| c == chars[0]) {
        return true;
    }
    
    let pattern = &checksum[0..2];
    if checksum.chars().collect::<Vec<_>>().chunks(2).all(|chunk| {
        chunk.iter().collect::<String>() == pattern
    }) && checksum.len() >= 4 {
        return true;
    }
    
    false
}

pub fn extract_tar_gz(archive_path: &PathBuf, dest_dir: &PathBuf) -> Result<()> {
    std::fs::create_dir_all(dest_dir)?;
    let file = File::open(archive_path)?;
    let decoder = GzDecoder::new(file);
    let mut archive = Archive::new(decoder);
    archive.unpack(dest_dir)?;
    Ok(())
}

