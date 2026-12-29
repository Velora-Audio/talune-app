//! O fundo giratório do now-playing, pré-renderizado fora da UI.
//!
//! O GPUI não tem filtro de imagem nem rotação de `img`: a capa de 256 px
//! baixa (ou sai do disco), desfoca (raio 28), satura (1.3) e vira uma
//! TIRA de 120 quadros de 128 px, um a cada 3°, com zoom de cobertura. O
//! render escolhe o quadro pelo ângulo (360°/min tocando, costa de 30° na
//! pausa) e pinta o quadrado de 160 vmax com a escala (1.18→1.26); a troca
//! de faixa faz crossfade de 0,65 s sobre a tira anterior. A CPU pesada
//! roda em `spawn_blocking`, nunca na thread da UI.
//!
//! A desfocada de 128 px sai em jpeg no `np-backdrop/` do cache: a próxima
//! vez monta a tira do disco sem rede nem blur. A tinta (para a futura
//! opção COLOR) sai dos bytes originais, não do jpeg.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use gpui_kit::RenderImage;
use image::{Rgba, RgbaImage};

/// O lado da capa usado para o fundo.
pub const COVER_SIZE: u32 = 256;
/// O raio do `blur(28px)` da referência, na capa de 256 px.
pub const BLUR_RADIUS: f32 = 28.0;
/// A saturação do `saturate(1.3)` da referência.
pub const SATURATION: f32 = 1.3;
/// O lado de cada quadro da tira (a desfocada não tem detalhe fino).
pub const FRAME_SIZE: u32 = 128;
/// O passo angular entre quadros da tira.
pub const FRAME_STEP_DEGREES: f32 = 3.0;
/// Quantos quadros fecham a volta (360° / 3°).
pub const FRAME_COUNT: usize = (360.0 / FRAME_STEP_DEGREES) as usize;
/// O teto do `np-backdrop/` em disco (jpegs de 128 px, ~10 KB cada).
const DISK_BUDGET: u64 = 20 * 1024 * 1024;

/// O fundo pronto: a tira de rotação e a tinta vibrante da capa. Os
/// quadros são `RenderImage`s independentes (a shell solta a tira velha
/// do atlas quando troca).
pub struct Strip {
    frames: Vec<Arc<RenderImage>>,
    /// A cor vibrante da capa, `0xRRGGBB` (a futura opção COLOR; o Blur
    /// da referência não a pinta).
    #[allow(dead_code)]
    pub tint: u32,
}

impl Strip {
    /// O quadro mais próximo do ângulo (graus; qualquer sinal).
    pub fn frame(&self, angle: f32) -> &Arc<RenderImage> {
        let index =
            ((angle.rem_euclid(360.0) / FRAME_STEP_DEGREES).round() as usize) % self.frames.len();
        &self.frames[index]
    }

    /// Os quadros, para soltar as texturas do atlas quando a tira sai.
    pub fn frames(&self) -> &[Arc<RenderImage>] {
        &self.frames
    }
}

/// Vira RGBA em `RenderImage`: o GPUI lê os dados como BGRA, então a
/// troca R↔B acontece aqui, antes de guardar (igual ao loop da capa).
pub fn rgba_to_render_image(mut img: RgbaImage) -> Arc<RenderImage> {
    for pixel in img.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(img)]))
}

/// O miolo do desfoque: decodifica, reduz para a capa, desfoca no raio
/// da referência, satura e reduz para o quadro. Bytes inválidos dão `None`.
fn blurred_small(bytes: &[u8]) -> Option<RgbaImage> {
    let decoded = image::load_from_memory(bytes).ok()?.to_rgba8();
    let cover = image::imageops::resize(
        &decoded,
        COVER_SIZE,
        COVER_SIZE,
        image::imageops::FilterType::Triangle,
    );
    let blurred = image::imageops::blur(&cover, BLUR_RADIUS);
    let saturated = saturate(&blurred, SATURATION);
    Some(image::imageops::resize(
        &saturated,
        FRAME_SIZE,
        FRAME_SIZE,
        image::imageops::FilterType::Triangle,
    ))
}

/// Decodifica, desfoca, satura e monta a tira. Roda em `spawn_blocking`;
/// bytes inválidos devolvem `None`.
pub fn prepare(bytes: &[u8]) -> Option<Strip> {
    let tint = accent_tint(bytes).unwrap_or(0x2A2A2E);
    blurred_small(bytes).map(|pequena| assemble(pequena, tint))
}

/// Monta a tira a partir da desfocada de 128 px — fresca ou lida do
/// disco. A tinta vem dos bytes originais (ver [`accent_tint`]).
pub fn assemble(pequena: RgbaImage, tint: u32) -> Strip {
    let frames = (0..FRAME_COUNT)
        .map(|index| {
            let rotated = rotate_cover(&pequena, index as f32 * FRAME_STEP_DEGREES);
            rgba_to_render_image(rotated)
        })
        .collect();
    Strip { frames, tint }
}

/// O jpeg da desfocada de 128 px (o que o disco guarda). Roda em
/// `spawn_blocking`; bytes inválidos devolvem `None`.
pub fn desfocada_jpeg(bytes: &[u8]) -> Option<Vec<u8>> {
    let pequena = blurred_small(bytes)?;
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .encode_image(&image::DynamicImage::ImageRgba8(pequena))
        .ok()?;
    Some(jpeg)
}

/// Lê a desfocada guardada para `url` (a chave canônica da capa, um
/// arquivo por capa). `None` em qualquer falha — quem chama baixa.
pub fn cached_blurred(url: &str, cache_dir: &Path) -> Option<RgbaImage> {
    let caminho = cache_dir.join(crate::still_cover_cache::chave(url));
    let jpeg = fs::read(&caminho).ok()?;
    image::load_from_memory(&jpeg).ok().map(|img| {
        image::imageops::resize(
            &img.to_rgba8(),
            FRAME_SIZE,
            FRAME_SIZE,
            image::imageops::FilterType::Triangle,
        )
    })
}

/// Guarda a desfocada de `url` (temporário + rename, nunca meio arquivo)
/// e evicta o excedente do teto. Erro de disco não derruba quem chama.
pub fn store_blurred(url: &str, cache_dir: &Path, jpeg: &[u8]) {
    let caminho = cache_dir.join(crate::still_cover_cache::chave(url));
    if let Some(pai) = caminho.parent()
        && fs::create_dir_all(pai).is_err()
    {
        return;
    }
    let tmp = caminho.with_extension("tmp");
    if fs::write(&tmp, jpeg).is_err() || fs::rename(&tmp, &caminho).is_err() {
        return;
    }
    crate::still_cover_cache::evictar(cache_dir, DISK_BUDGET, Some(&caminho));
}

/// A saturação do TIDAL: mistura cada canal com a luminância; alfa fica.
fn saturate(image: &RgbaImage, factor: f32) -> RgbaImage {
    let mut out = image.clone();
    for pixel in out.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        let luma = 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
        let channel = |value: u8| {
            (luma + (f32::from(value) - luma) * factor)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        *pixel = Rgba([channel(r), channel(g), channel(b), a]);
    }
    out
}

/// O acento da capa: média ponderada que privilegia matizes saturados de
/// meio-tom (bordas pretas e texto branco perdem), com o canal mais vivo
/// em 190. Bytes inválidos ou capa preta devolvem `None`.
pub fn accent_tint(bytes: &[u8]) -> Option<u32> {
    use std::collections::HashMap;
    let decoded = image::load_from_memory(bytes).ok()?;
    let small = decoded.thumbnail(48, 48).to_rgb8();
    let mut buckets: HashMap<(u8, u8, u8), (u64, [u64; 3])> = HashMap::new();
    for pixel in small.pixels() {
        let [r, g, b] = pixel.0;
        let (max, min) = (r.max(g).max(b) as f32, r.min(g).min(b) as f32);
        let saturation = if max == 0.0 { 0.0 } else { (max - min) / max };
        let lightness = (max + min) / 510.0;
        let weight = (1.0 + saturation * 6.0) * (1.0 - (lightness - 0.5).abs() * 1.4).max(0.05);
        let weight = (weight * 100.0) as u64;
        let key = (r >> 4, g >> 4, b >> 4);
        let bucket = buckets.entry(key).or_insert((0, [0, 0, 0]));
        bucket.0 += weight;
        bucket.1[0] += u64::from(r) * weight;
        bucket.1[1] += u64::from(g) * weight;
        bucket.1[2] += u64::from(b) * weight;
    }
    let (_, (weight, sum)) = buckets.into_iter().max_by_key(|(_, (weight, _))| *weight)?;
    if weight == 0 {
        return None;
    }
    let (r, g, b) = (
        (sum[0] / weight) as u8,
        (sum[1] / weight) as u8,
        (sum[2] / weight) as u8,
    );
    let max = r.max(g).max(b);
    if max == 0 {
        return None;
    }
    let scale = 190.0 / f32::from(max);
    let channel = |value: u8| (f32::from(value) * scale).round().min(255.0) as u32;
    Some((channel(r) << 16) | (channel(g) << 8) | channel(b))
}

/// Gira a capa com zoom de cobertura (1/√2) e amostragem bilinear: o
/// quadro inteiro continua preenchido em qualquer ângulo.
fn rotate_cover(source: &RgbaImage, degrees: f32) -> RgbaImage {
    let side = source.width();
    let center = (side as f32 - 1.0) / 2.0;
    let radians = degrees.to_radians();
    let (sin, cos) = radians.sin_cos();
    let inv_zoom = std::f32::consts::FRAC_1_SQRT_2;
    let mut out = RgbaImage::new(side, side);
    for y in 0..side {
        for x in 0..side {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let sx = center + (cos * dx + sin * dy) * inv_zoom;
            let sy = center + (-sin * dx + cos * dy) * inv_zoom;
            out.put_pixel(x, y, sample(source, sx, sy));
        }
    }
    out
}

/// Amostra bilinear; fora da imagem vira transparente (o zoom de
/// cobertura evita a borda).
fn sample(source: &RgbaImage, x: f32, y: f32) -> Rgba<u8> {
    let max_x = source.width() as f32 - 1.0;
    let max_y = source.height() as f32 - 1.0;
    if x < 0.0 || y < 0.0 || x > max_x || y > max_y {
        return Rgba([0, 0, 0, 0]);
    }
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(source.width() - 1);
    let y1 = (y0 + 1).min(source.height() - 1);
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let p00 = source.get_pixel(x0, y0).0;
    let p10 = source.get_pixel(x1, y0).0;
    let p01 = source.get_pixel(x0, y1).0;
    let p11 = source.get_pixel(x1, y1).0;
    let mut out = [0u8; 4];
    for channel in 0..4 {
        let top = f32::from(p00[channel]) * (1.0 - fx) + f32::from(p10[channel]) * fx;
        let bottom = f32::from(p01[channel]) * (1.0 - fx) + f32::from(p11[channel]) * fx;
        out[channel] = (top * (1.0 - fy) + bottom * fy).round() as u8;
    }
    Rgba(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uma capa sintética: metade vermelha, metade azul, com um gradiente
    /// (o suficiente para o blur/tinta não serem um valor só).
    fn cover_bytes() -> Vec<u8> {
        let mut image = RgbaImage::from_pixel(64, 64, Rgba([255, 0, 0, 255]));
        for y in 0..64 {
            for x in 0..64 {
                if x > 32 {
                    image.put_pixel(x, y, Rgba([0, 0, 255, 255]));
                } else if y > 32 {
                    image.put_pixel(x, y, Rgba([255, 120, 0, 255]));
                }
            }
        }
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image)
            .write_to(&mut png, image::ImageFormat::Png)
            .expect("png");
        png.into_inner()
    }

    #[test]
    fn prepare_monta_a_volta_inteira_com_tinta_viva() {
        let strip = prepare(&cover_bytes()).expect("tira");
        assert_eq!(strip.frames.len(), FRAME_COUNT);
        assert_eq!(strip.frames[0].frame_count(), 1);
        assert_eq!(strip.frames[0].size(0).width.0, FRAME_SIZE as i32);
        // Qualquer ângulo acha um quadro; voltas repetem a tira.
        assert_eq!(strip.frame(0.0).id, strip.frame(360.0).id);
        // O azul domina em área: a tinta é o azul vivido (canal no 190).
        assert_eq!(strip.tint & 0xff, 190, "tinta: {:#06x}", strip.tint);
        assert!((strip.tint >> 16) & 0xff < 40);
    }

    /// Canto azul sobre fundo branco: o matiz saturado ganha do branco.
    fn blue_corner_bytes() -> Vec<u8> {
        let mut image = image::RgbImage::from_pixel(48, 48, image::Rgb([255, 255, 255]));
        for y in 0..36 {
            for x in 0..36 {
                image.put_pixel(x, y, image::Rgb([20, 120, 200]));
            }
        }
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image)
            .write_to(&mut png, image::ImageFormat::Png)
            .expect("png");
        png.into_inner()
    }

    #[test]
    fn tinta_prefere_matiz_saturado_ao_branco() {
        let tint = accent_tint(&blue_corner_bytes()).expect("tinta");
        let (red, green, blue) = ((tint >> 16) & 0xff, (tint >> 8) & 0xff, tint & 0xff);
        assert_eq!(blue, 190, "o canal mais vivo vai a 190: {tint:#06x}");
        assert!(red < blue && green < blue, "azul domina: {tint:#06x}");
    }

    #[test]
    fn capa_preta_nao_tem_acento() {
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(48, 48, image::Rgb([0, 0, 0])))
            .write_to(&mut png, image::ImageFormat::Png)
            .expect("png");
        assert!(accent_tint(&png.into_inner()).is_none());
    }

    #[test]
    fn bytes_invalidos_nao_viram_tira() {
        assert!(prepare(b"not an image").is_none());
    }

    #[test]
    fn giro_mantem_o_quadro_preenchido() {
        let source = RgbaImage::from_pixel(FRAME_SIZE, FRAME_SIZE, Rgba([10, 20, 30, 255]));
        for angle in [0.0, 45.0, 90.0, 225.0, 359.0] {
            let rotated = rotate_cover(&source, angle);
            assert_eq!(rotated.dimensions(), source.dimensions());
            assert!(rotated.pixels().all(|pixel| pixel.0[3] == 255));
        }
    }
}
