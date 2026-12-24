use std::fs::File;
use std::io;
use std::io::{Read, Seek, SeekFrom};
use tauri::{AppHandle, Manager};
use zip::read::ZipArchive;

use crate::utils::fs::extract_zip_dir;

pub fn is_portable() -> Result<bool, io::Error> {
  let exe_path = std::env::current_exe()?;
  let mut file = File::open(&exe_path)?;
  file.seek(SeekFrom::End(-12))?;
  let mut footer = [0u8; 4];
  file.read_exact(&mut footer)?;
  if &footer == b"PORT" {
    Ok(true)
  } else {
    Ok(false)
  }
}

pub fn extract_assets(app: &AppHandle) -> Result<(), io::Error> {
  let exe_path = std::env::current_exe()?;
  let mut file = File::open(&exe_path)?;
  file.seek(SeekFrom::End(-8))?;
  let mut footer = [0u8; 8];
  file.read_exact(&mut footer)?;

  let offset = u32::from_le_bytes([footer[0], footer[1], footer[2], footer[3]]) as u64;
  let zip_size = u32::from_le_bytes([footer[4], footer[5], footer[6], footer[7]]) as usize;

  file.seek(SeekFrom::Start(offset))?;
  let mut zip_data = vec![0u8; zip_size];
  file.read_exact(&mut zip_data)?;

  let cursor = std::io::Cursor::new(zip_data);
  let mut zip = ZipArchive::new(cursor)?;
  let dest = app.path().app_data_dir().map_err(io::Error::other)?;
  extract_zip_dir(&mut zip, None, &dest)?;
  Ok(())
}
