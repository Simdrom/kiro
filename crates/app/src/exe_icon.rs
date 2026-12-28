//! Pure-safe Windows PE executable icon extractor and texture cache.
//!
//! Reads the highest-resolution `RT_GROUP_ICON` / `RT_ICON` entry directly from a PE32/PE32+
//! binary (supporting both embedded 256×256 PNGs and classic DIB/BMP icons), decoded via the
//! `image` crate with zero `unsafe` code.

use std::collections::HashMap;
use std::path::Path;

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use image::ImageFormat;

/// Extracts the highest-resolution icon from a Windows `.exe` file as an RGBA `ColorImage`.
pub fn extract_best_icon(path: &Path) -> Option<ColorImage> {
    let data = std::fs::read(path).ok()?;
    let bytes = extract_best_icon_bytes(&data)?;
    let img = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        image::load_from_memory_with_format(&bytes, ImageFormat::Png).ok()?
    } else {
        image::load_from_memory_with_format(&bytes, ImageFormat::Ico).ok()?
    };
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

/// Caches extracted executable icons as egui textures.
#[derive(Default)]
pub struct IconCache {
    entries: HashMap<String, Option<TextureHandle>>,
}

impl IconCache {
    /// Returns the cached texture for `exe_path`, extracting it once on first request.
    pub fn get(&mut self, ctx: &egui::Context, exe_path: &str) -> Option<&TextureHandle> {
        if exe_path.is_empty() {
            return None;
        }
        if !self.entries.contains_key(exe_path) {
            let tex = extract_best_icon(Path::new(exe_path))
                .map(|img| ctx.load_texture(format!("exe-icon:{exe_path}"), img, TextureOptions::LINEAR));
            self.entries.insert(exe_path.to_owned(), tex);
        }
        self.entries.get(exe_path).and_then(Option::as_ref)
    }
}

fn read_u16(b: &[u8], off: usize) -> Option<u16> {
    let s = b.get(off..off + 2)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

fn read_u32(b: &[u8], off: usize) -> Option<u32> {
    let s = b.get(off..off + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

struct Section {
    virt_addr: u32,
    virt_size: u32,
    raw_ptr: u32,
    raw_size: u32,
}

impl Section {
    fn rva_to_off(&self, rva: u32) -> Option<usize> {
        let span = self.virt_size.max(self.raw_size);
        if rva >= self.virt_addr && rva < self.virt_addr.saturating_add(span) {
            let delta = rva - self.virt_addr;
            if delta < self.raw_size {
                return Some(self.raw_ptr.saturating_add(delta) as usize);
            }
        }
        None
    }
}

fn rva_to_off(sections: &[Section], rva: u32) -> Option<usize> {
    sections.iter().find_map(|s| s.rva_to_off(rva))
}

struct RsrcEntry {
    id: u32,
    is_dir: bool,
    offset: usize,
}

fn read_rsrc_dir(data: &[u8], base: usize, rel: usize) -> Option<Vec<RsrcEntry>> {
    let dir_off = base.checked_add(rel)?;
    let named = usize::from(read_u16(data, dir_off + 12)?);
    let id_count = usize::from(read_u16(data, dir_off + 14)?);
    let total = named.saturating_add(id_count).min(512);
    let mut out = Vec::with_capacity(total);
    for i in 0..total {
        let e_off = dir_off + 16 + i * 8;
        let name_or_id = read_u32(data, e_off)?;
        let data_or_sub = read_u32(data, e_off + 4)?;
        let is_dir = (data_or_sub & 0x8000_0000) != 0;
        let offset = (data_or_sub & 0x7FFF_FFFF) as usize;
        out.push(RsrcEntry { id: name_or_id, is_dir, offset });
    }
    Some(out)
}

fn read_rsrc_data(data: &[u8], sections: &[Section], base: usize, rel: usize) -> Option<Vec<u8>> {
    let entry_off = base.checked_add(rel)?;
    let rva = read_u32(data, entry_off)?;
    let size = read_u32(data, entry_off + 4)? as usize;
    let file_off = rva_to_off(sections, rva)?;
    Some(data.get(file_off..file_off.checked_add(size)?)?.to_vec())
}

fn extract_best_icon_bytes(data: &[u8]) -> Option<Vec<u8>> {
    // DOS header: "MZ" and e_lfanew.
    if data.get(0..2) != Some(b"MZ") {
        return None;
    }
    let pe_off = read_u32(data, 0x3C)? as usize;
    if data.get(pe_off..pe_off + 4) != Some(b"PE\0\0") {
        return None;
    }
    let num_sections = usize::from(read_u16(data, pe_off + 6)?);
    let opt_size = usize::from(read_u16(data, pe_off + 20)?);
    let opt_off = pe_off + 24;
    let magic = read_u16(data, opt_off)?;
    let dd_off = match magic {
        0x10B => opt_off + 96,  // PE32
        0x20B => opt_off + 112, // PE32+
        _ => return None,
    };
    // Resource directory is data directory index 2 (each is 8 bytes).
    let rsrc_rva = read_u32(data, dd_off + 16)?;
    if rsrc_rva == 0 {
        return None;
    }

    let sec_off = opt_off + opt_size;
    let mut sections = Vec::with_capacity(num_sections.min(96));
    for i in 0..num_sections.min(96) {
        let s = sec_off + i * 40;
        sections.push(Section {
            virt_size: read_u32(data, s + 8)?,
            virt_addr: read_u32(data, s + 12)?,
            raw_size: read_u32(data, s + 16)?,
            raw_ptr: read_u32(data, s + 20)?,
        });
    }

    let rsrc_base = rva_to_off(&sections, rsrc_rva)?;
    let root = read_rsrc_dir(data, rsrc_base, 0)?;

    const RT_ICON: u32 = 3;
    const RT_GROUP_ICON: u32 = 14;

    // Collect all RT_ICON blobs by their resource ID.
    let mut icons: HashMap<u32, Vec<u8>> = HashMap::new();
    if let Some(icon_type) = root.iter().find(|e| e.is_dir && e.id == RT_ICON)
        && let Some(icon_ids) = read_rsrc_dir(data, rsrc_base, icon_type.offset)
    {
        for id_entry in icon_ids.into_iter().filter(|e| e.is_dir) {
            if let Some(langs) = read_rsrc_dir(data, rsrc_base, id_entry.offset)
                && let Some(first_lang) = langs.into_iter().find(|e| !e.is_dir)
                && let Some(blob) = read_rsrc_data(data, &sections, rsrc_base, first_lang.offset)
            {
                icons.insert(id_entry.id, blob);
            }
        }
    }

    struct BestIcon {
        score: u32,
        w_byte: u8,
        h_byte: u8,
        planes: u16,
        bpp: u16,
        blob: Vec<u8>,
    }

    // Find the best icon entry across all RT_GROUP_ICON groups.
    let mut best: Option<BestIcon> = None;
    if let Some(group_type) = root.iter().find(|e| e.is_dir && e.id == RT_GROUP_ICON)
        && let Some(groups) = read_rsrc_dir(data, rsrc_base, group_type.offset)
    {
        for grp in groups.into_iter().filter(|e| e.is_dir) {
            let Some(langs) = read_rsrc_dir(data, rsrc_base, grp.offset) else {
                continue;
            };
            let Some(first_lang) = langs.into_iter().find(|e| !e.is_dir) else {
                continue;
            };
            let Some(grp_data) = read_rsrc_data(data, &sections, rsrc_base, first_lang.offset) else {
                continue;
            };
            let count = usize::from(read_u16(&grp_data, 4).unwrap_or(0));
            for i in 0..count {
                let eo = 6 + i * 14;
                let Some(entry) = grp_data.get(eo..eo + 14) else {
                    break;
                };
                let w_byte = entry[0];
                let h_byte = entry[1];
                let w = if w_byte == 0 { 256u32 } else { u32::from(w_byte) };
                let h = if h_byte == 0 { 256u32 } else { u32::from(h_byte) };
                let planes = u16::from_le_bytes([entry[4], entry[5]]);
                let bpp = u16::from_le_bytes([entry[6], entry[7]]);
                let n_id = u32::from(u16::from_le_bytes([entry[12], entry[13]]));
                let Some(blob) = icons.get(&n_id) else {
                    continue;
                };
                let is_png = u32::from(blob.starts_with(b"\x89PNG\r\n\x1a\n"));
                let score = w.saturating_mul(h).saturating_mul(100) + u32::from(bpp) * 2 + is_png;
                if best.as_ref().is_none_or(|b| score > b.score) {
                    best = Some(BestIcon { score, w_byte, h_byte, planes, bpp, blob: blob.clone() });
                }
            }
        }
    }

    if let Some(b) = best {
        if b.blob.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Some(b.blob);
        }
        return Some(wrap_dib_as_ico(b.w_byte, b.h_byte, b.planes, b.bpp, &b.blob));
    }

    // Fallback: pick the largest raw RT_ICON blob if RT_GROUP_ICON was absent.
    let (_, blob) = icons.into_iter().max_by_key(|(_, b)| b.len())?;
    if blob.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(blob)
    } else {
        Some(wrap_dib_as_ico(0, 0, 1, 32, &blob))
    }
}

/// Wraps a raw PE `RT_ICON` DIB payload in a minimal single-image `.ico` container.
fn wrap_dib_as_ico(w: u8, h: u8, planes: u16, bpp: u16, dib: &[u8]) -> Vec<u8> {
    let mut ico = Vec::with_capacity(22 + dib.len());
    // ICONDIR header (6 bytes)
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = icon
    ico.extend_from_slice(&1u16.to_le_bytes()); // count = 1
    // ICONDIRENTRY (16 bytes)
    ico.push(w);
    ico.push(h);
    ico.push(0); // color count
    ico.push(0); // reserved
    ico.extend_from_slice(&planes.to_le_bytes());
    ico.extend_from_slice(&bpp.to_le_bytes());
    ico.extend_from_slice(&(dib.len() as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes()); // offset to DIB
    ico.extend_from_slice(dib);
    ico
}
