//! Chargement et cache des textures egui (Prof et images utilisateur).
//! Extrait de ui/canvas.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;

/// Texture du « Prof » extraite de Looping.exe (ressource PNG 100x100 RGBA).
/// Deux variantes : rsrc 327 (prof.png, style1=0) et rsrc 328 (prof2.png, style1=1).
/// Décodée une seule fois puis mise en cache dans la mémoire egui.
/// REA 2026-12-27 : scratchpad/rea-prof-findings.md.
pub(crate) fn texture_prof(ctx: &egui::Context, style1: i32) -> egui::TextureHandle {
    let id = egui::Id::new(("texture_prof", style1));
    // Vérifie le cache sans garder le verrou pendant load_texture (deadlock sinon).
    let cached = ctx.data_mut(|d| d.get_temp::<egui::TextureHandle>(id));
    if let Some(tex) = cached {
        return tex;
    }
    let bytes: &[u8] = if style1 == 0 {
        include_bytes!("../../../assets/prof.png")
    } else {
        include_bytes!("../../../assets/prof2.png")
    };
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().expect("PNG prof invalide");
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("PNG prof illisible");
    let pixels = &buf[..info.buffer_size()];
    let img = egui::ColorImage::from_rgba_unmultiplied(
        [info.width as usize, info.height as usize],
        pixels,
    );
    let tex = ctx.load_texture("prof", img, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

/// Charge une image depuis son chemin disque et la met en cache comme texture
/// egui. Renvoie None si le fichier est absent ou illisible (le placeholder
/// est alors dessiné). Le cache est indexé par le chemin.
pub(crate) fn texture_image(ctx: &egui::Context, chemin: &str) -> Option<egui::TextureHandle> {
    if chemin.is_empty() {
        return None;
    }
    let id = egui::Id::new(("texture_image", chemin));
    // Vérifie le cache sans garder le verrou pendant load_texture (deadlock sinon).
    let cached = ctx.data_mut(|d| d.get_temp::<Option<egui::TextureHandle>>(id));
    if let Some(tex) = cached {
        return tex;
    }
    // Charge et décode l'image (PNG, JPEG, BMP, GIF).
    let result = std::fs::read(chemin)
        .ok()
        .and_then(|bytes| image::load_from_memory(&bytes).ok())
        .map(|img| {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let color_img = egui::ColorImage::from_rgba_unmultiplied(
                [w as usize, h as usize],
                rgba.as_raw(),
            );
            ctx.load_texture(chemin, color_img, egui::TextureOptions::LINEAR)
        });
    ctx.data_mut(|d| d.insert_temp(id, result.clone()));
    result
}
