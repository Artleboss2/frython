//! Module d'images natif : lecture et écriture PPM (P6 binaire / P3 texte),
//! filtres pixel par pixel (niveaux de gris, flou boîte, contours de Sobel).

pub struct ImageV {
    pub width: usize,
    pub height: usize,
    /// Octets RGB, 3 par pixel.
    pub data: Vec<u8>,
}

impl ImageV {
    pub fn new(width: usize, height: usize) -> Self {
        ImageV { width, height, data: vec![0u8; width * height * 3] }
    }
}

fn read_token(data: &[u8], pos: &mut usize) -> Option<String> {
    loop {
        while *pos < data.len() && data[*pos].is_ascii_whitespace() {
            *pos += 1;
        }
        if *pos < data.len() && data[*pos] == b'#' {
            while *pos < data.len() && data[*pos] != b'\n' {
                *pos += 1;
            }
            continue;
        }
        break;
    }
    let start = *pos;
    while *pos < data.len() && !data[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
    if start == *pos {
        None
    } else {
        Some(String::from_utf8_lossy(&data[start..*pos]).to_string())
    }
}

pub fn load_ppm(path: &str) -> Result<ImageV, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("impossible de lire l'image « {} » : {}", path, e))?;
    if bytes.len() < 2 || bytes[0] != b'P' {
        return Err(format!("format d'image non reconnu pour « {} »", path));
    }
    let kind = bytes[1];
    let mut pos = 2usize;
    let w: usize = read_token(&bytes, &mut pos).ok_or("largeur manquante")?.parse().map_err(|_| "largeur invalide")?;
    let h: usize = read_token(&bytes, &mut pos).ok_or("hauteur manquante")?.parse().map_err(|_| "hauteur invalide")?;
    let maxv: usize = read_token(&bytes, &mut pos).ok_or("valeur maximale manquante")?.parse().map_err(|_| "valeur maximale invalide")?;
    if maxv == 0 || maxv > 255 {
        return Err("seules les images 8 bits par canal sont prises en charge".to_string());
    }
    let n = w.checked_mul(h).and_then(|p| p.checked_mul(3)).ok_or("dimensions d'image trop grandes")?;
    let mut img = ImageV { width: w, height: h, data: vec![0u8; n] };
    if kind == b'6' {
        // L'en-tête se termine par un blanc (ou une paire CRLF). On ne saute
        // jamais plusieurs blancs : le premier octet des pixels peut en être un.
        if pos + 1 < bytes.len() && bytes[pos] == b'\r' && bytes[pos + 1] == b'\n' {
            pos += 2;
        } else if pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
            pos += 1;
        }
        if bytes.len() < pos + n {
            return Err("données d'image incomplètes".to_string());
        }
        img.data.copy_from_slice(&bytes[pos..pos + n]);
    } else if kind == b'3' {
        for slot in img.data.iter_mut() {
            let v: usize = read_token(&bytes, &mut pos).ok_or("données d'image incomplètes")?.parse().map_err(|_| "pixel invalide")?;
            *slot = ((v * 255) / maxv).min(255) as u8;
        }
    } else {
        return Err("seul le format PPM (P3/P6) est pris en charge".to_string());
    }
    Ok(img)
}

pub fn save_ppm(img: &ImageV, path: &str) -> Result<(), String> {
    use std::io::Write;
    let mut f = std::fs::File::create(path).map_err(|e| format!("impossible d'écrire « {} » : {}", path, e))?;
    write!(f, "P6\n{} {}\n255\n", img.width, img.height).map_err(|e| e.to_string())?;
    f.write_all(&img.data).map_err(|e| e.to_string())?;
    Ok(())
}

/// Conversion en niveaux de gris (luminance entière).
pub fn grayscale(img: &ImageV) -> ImageV {
    let mut out = ImageV::new(img.width, img.height);
    for (dst, px) in out.data.chunks_exact_mut(3).zip(img.data.chunks_exact(3)) {
        let y = ((299u32 * px[0] as u32 + 587u32 * px[1] as u32 + 114u32 * px[2] as u32) / 1000) as u8;
        dst[0] = y;
        dst[1] = y;
        dst[2] = y;
    }
    out
}

/// Flou boîte 3x3 (moyenne des 9 voisins, bords reproduits).
pub fn blur(img: &ImageV) -> ImageV {
    let w = img.width;
    let h = img.height;
    let mut out = ImageV::new(w, h);
    if w == 0 || h == 0 {
        return out;
    }
    let src = &img.data;
    let idx = |x: usize, y: usize| (y * w + x) * 3;
    for y in 0..h {
        let y0 = y.saturating_sub(1);
        let y1 = (y + 1).min(h - 1);
        for x in 0..w {
            let x0 = x.saturating_sub(1);
            let x1 = (x + 1).min(w - 1);
            let mut acc = [0u32; 3];
            for yy in [y0, y, y1] {
                for xx in [x0, x, x1] {
                    let i = idx(xx, yy);
                    acc[0] += src[i] as u32;
                    acc[1] += src[i + 1] as u32;
                    acc[2] += src[i + 2] as u32;
                }
            }
            let o = idx(x, y);
            out.data[o] = (acc[0] / 9) as u8;
            out.data[o + 1] = (acc[1] / 9) as u8;
            out.data[o + 2] = (acc[2] / 9) as u8;
        }
    }
    out
}

/// Détection de contours (Sobel sur la luminance).
pub fn edges(img: &ImageV) -> ImageV {
    let w = img.width;
    let h = img.height;
    let mut out = ImageV::new(w, h);
    if w < 3 || h < 3 {
        return out;
    }
    let gray: Vec<i32> = img
        .data
        .chunks_exact(3)
        .map(|p| (299 * p[0] as i32 + 587 * p[1] as i32 + 114 * p[2] as i32) / 1000)
        .collect();
    let g = |x: usize, y: usize| gray[y * w + x];
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let gx = -g(x - 1, y - 1) - 2 * g(x - 1, y) - g(x - 1, y + 1) + g(x + 1, y - 1) + 2 * g(x + 1, y) + g(x + 1, y + 1);
            let gy = -g(x - 1, y - 1) - 2 * g(x, y - 1) - g(x + 1, y - 1) + g(x - 1, y + 1) + 2 * g(x, y + 1) + g(x + 1, y + 1);
            let mag = ((gx * gx + gy * gy) as f64).sqrt() as i32;
            let v = mag.min(255) as u8;
            let o = (y * w + x) * 3;
            out.data[o] = v;
            out.data[o + 1] = v;
            out.data[o + 2] = v;
        }
    }
    out
}

pub fn apply_filter(img: &ImageV, filter: &str) -> Result<ImageV, String> {
    match filter {
        "gris" | "grayscale" | "niveaux_gris" => Ok(grayscale(img)),
        "flou" | "blur" => Ok(blur(img)),
        "contours" | "edges" | "sobel" => Ok(edges(img)),
        other => Err(format!("filtre d'image inconnu : « {} »", other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p6_entete_crlf_et_premier_octet_blanc() {
        let path = std::env::temp_dir().join(format!("frython_ppm_crlf_{}.ppm", std::process::id()));
        let mut data = b"P6\r\n2 1\r\n255\r\n".to_vec();
        // Le premier octet des pixels vaut 10 (\n) : il ne doit pas être avalé.
        data.extend_from_slice(&[10, 20, 30, 40, 50, 60]);
        std::fs::write(&path, &data).unwrap();
        let img = load_ppm(path.to_str().unwrap()).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!((img.width, img.height), (2, 1));
        assert_eq!(img.data, vec![10, 20, 30, 40, 50, 60]);
    }
}
