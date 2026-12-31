//! Export d'images, presse-papiers image et génération PDF.
//! Extrait de app/application.rs le 2026-12-27 (refactoring SOLID).

use eframe::egui;
use super::TuxloopApp;
use super::super::impression::PrintOrientation;

impl TuxloopApp {
    /// Écrit la capture d'écran recadrée sur la feuille dans un fichier image
    /// (commande « Modèle graphique au format image… » de l'original).
    /// Format détecté par extension : .png → PNG (RGBA), .jpg/.jpeg → JPEG (RGB).
    pub(crate) fn ecrire_export_image(
        &self,
        ctx: &egui::Context,
        chemin: &std::path::Path,
        image: &egui::ColorImage,
    ) {
        let ppp = ctx.pixels_per_point();
        let Some(canvas) = self.dernier_canvas else {
            return;
        };
        // rectangle feuille en pixels physique, borné à l'image
        let x0 = ((canvas.min.x * ppp) as i64).max(0) as usize;
        let y0 = ((canvas.min.y * ppp) as i64).max(0) as usize;
        let x1 = ((canvas.max.x * ppp).ceil() as i64).max(0) as usize;
        let y1 = ((canvas.max.y * ppp).ceil() as i64).max(0) as usize;
        let w = image.width();
        let h = image.height();
        let x1 = x1.min(w);
        let y1 = y1.min(h);
        if x0 >= x1 || y0 >= y1 {
            eprintln!("export image : rectangle feuille hors capture");
            return;
        }
        let lw = x1 - x0;
        let lh = y1 - y0;
        let mut rgba = Vec::with_capacity(lw * lh * 4);
        for y in y0..y1 {
            for x in x0..x1 {
                let [r, g, b, a] = image.pixels[y * w + x].to_array();
                rgba.extend_from_slice(&[r, g, b, a]);
            }
        }
        let est_jpeg = chemin
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .map(|e| e == "jpg" || e == "jpeg")
            .unwrap_or(false);
        if est_jpeg {
            // JPEG : pas de canal alpha, conversion RGBA → RGB sur fond blanc
            let mut rgb = Vec::with_capacity(lw * lh * 3);
            for chunk in rgba.chunks_exact(4) {
                let a = chunk[3] as u16;
                // composition sur fond blanc : c = (c*a + 255*(255-a)) / 255
                let r = ((chunk[0] as u16 * a + 255 * (255 - a)) / 255) as u8;
                let g = ((chunk[1] as u16 * a + 255 * (255 - a)) / 255) as u8;
                let b = ((chunk[2] as u16 * a + 255 * (255 - a)) / 255) as u8;
                rgb.extend_from_slice(&[r, g, b]);
            }
            let img = match image::RgbImage::from_raw(lw as u32, lh as u32, rgb) {
                Some(img) => img,
                None => {
                    eprintln!("export image : dimensions JPEG invalides");
                    return;
                }
            };
            if let Err(e) = img.save(chemin) {
                eprintln!("erreur d'écriture JPEG : {e}");
            }
        } else {
            let mut octets = Vec::new();
            let res = (|| -> Result<(), png::EncodingError> {
                let mut encoder = png::Encoder::new(&mut octets, lw as u32, lh as u32);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                let mut writer = encoder.write_header()?;
                writer.write_image_data(&rgba)?;
                Ok(())
            })();
            match res {
                Ok(()) => {
                    if let Err(e) = std::fs::write(chemin, &octets) {
                        eprintln!("erreur d'écriture de l'image : {e}");
                    }
                }
                Err(e) => eprintln!("erreur d'encodage PNG : {e}"),
            }
        }
    }

    /// Copie la capture d'écran recadrée sur la feuille dans le presse-papiers
    /// système (via arboard). Le rectangle feuille est le même que pour
    /// l'export fichier.
    pub(crate) fn copier_image_vers_presse_papiers(&self, ctx: &egui::Context, image: &egui::ColorImage) {
        let ppp = ctx.pixels_per_point();
        let Some(canvas) = self.dernier_canvas else {
            return;
        };
        let x0 = ((canvas.min.x * ppp) as i64).max(0) as usize;
        let y0 = ((canvas.min.y * ppp) as i64).max(0) as usize;
        let x1 = ((canvas.max.x * ppp).ceil() as i64).max(0) as usize;
        let y1 = ((canvas.max.y * ppp).ceil() as i64).max(0) as usize;
        let w = image.width();
        let h = image.height();
        let x1 = x1.min(w);
        let y1 = y1.min(h);
        if x0 >= x1 || y0 >= y1 {
            eprintln!("copie image : rectangle feuille hors capture");
            return;
        }
        let lw = x1 - x0;
        let lh = y1 - y0;
        let mut rgba = Vec::with_capacity(lw * lh * 4);
        for y in y0..y1 {
            for x in x0..x1 {
                let [r, g, b, a] = image.pixels[y * w + x].to_array();
                rgba.extend_from_slice(&[r, g, b, a]);
            }
        }
        let img_data = arboard::ImageData {
            width: lw,
            height: lh,
            bytes: std::borrow::Cow::Owned(rgba),
        };
        match arboard::Clipboard::new() {
            Ok(mut cb) => {
                if let Err(e) = cb.set_image(img_data) {
                    eprintln!("erreur copie image presse-papiers : {e}");
                }
            }
            Err(e) => eprintln!("erreur connexion presse-papiers : {e}"),
        }
    }

    /// Génère un PDF A4 avec le diagramme (capture recadrée sur la feuille,
    /// convertie en JPEG puis embarquée dans un PDF minimal), l'enregistre
    /// dans /tmp et l'ouvre avec le visualiseur PDF système (xdg-open).
    pub(crate) fn generer_pdf_et_ouvrir(&self, ctx: &egui::Context, image: &egui::ColorImage) {
        let ppp = ctx.pixels_per_point();
        let Some(canvas) = self.dernier_canvas else {
            return;
        };
        // Recadrage sur la feuille (même rectangle que l'export image)
        let x0 = ((canvas.min.x * ppp) as i64).max(0) as usize;
        let y0 = ((canvas.min.y * ppp) as i64).max(0) as usize;
        let x1 = ((canvas.max.x * ppp).ceil() as i64).max(0) as usize;
        let y1 = ((canvas.max.y * ppp).ceil() as i64).max(0) as usize;
        let w = image.width();
        let h = image.height();
        let x1 = x1.min(w);
        let y1 = y1.min(h);
        if x0 >= x1 || y0 >= y1 {
            eprintln!("impression : rectangle feuille hors capture");
            return;
        }
        let lw = (x1 - x0) as u32;
        let lh = (y1 - y0) as u32;

        // RGBA → RGB (composition sur fond blanc) puis encodage JPEG
        let mut rgb = Vec::with_capacity((lw * lh * 3) as usize);
        for y in y0..y1 {
            for x in x0..x1 {
                let [r, g, b, a] = image.pixels[y * w + x].to_array();
                let av = a as u16;
                rgb.push(((r as u16 * av + 255 * (255 - av)) / 255) as u8);
                rgb.push(((g as u16 * av + 255 * (255 - av)) / 255) as u8);
                rgb.push(((b as u16 * av + 255 * (255 - av)) / 255) as u8);
            }
        }
        let img = match image::RgbImage::from_raw(lw, lh, rgb) {
            Some(img) => img,
            None => {
                eprintln!("impression : dimensions invalides");
                return;
            }
        };
        let mut jpeg = Vec::new();
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 90);
        if let Err(e) = encoder.encode_image(&img) {
            eprintln!("impression : erreur encodage JPEG : {e}");
            return;
        }

        // --- PDF minimal : page selon configuration (format, orientation, marge, échelle) ---
        let (page_w, page_h) = self.print_page_size.dimensions_pt();
        let (PAGE_W, PAGE_H) = match self.print_orientation {
            PrintOrientation::Portrait => (page_w, page_h),
            PrintOrientation::Paysage => (page_h, page_w),
        };
        // Marge : mm → points (1 mm = 72/25.4 pt ≈ 2.835 pt)
        let MARGE: f64 = self.print_margin_mm as f64 * 72.0 / 25.4;
        // Échelle utilisateur (100% = ajuster à la page, >100% = agrandir)
        let user_scale = self.print_scale_percent as f64 / 100.0;
        let dispo_w = PAGE_W - 2.0 * MARGE;
        let dispo_h = PAGE_H - 2.0 * MARGE;
        let scale = (dispo_w / lw as f64).min(dispo_h / lh as f64).min(1.0) * user_scale;
        let img_w = lw as f64 * scale;
        let img_h = lh as f64 * scale;
        // Centrage horizontal, en haut de page
        let img_x = (PAGE_W - img_w) / 2.0;
        let img_y = PAGE_H - MARGE - img_h;

        let content = format!(
            "q\n{:.2} 0 0 {:.2} {:.2} {:.2} cm\n/Im0 Do\nQ\n",
            img_w, img_h, img_x, img_y
        );

        let mut pdf = Vec::new();
        let mut offsets = Vec::new();
        let mut push_obj =
            |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, num: usize, body: &[u8]| {
                offsets.push(pdf.len());
                pdf.extend_from_slice(format!("{} 0 obj\n", num).as_bytes());
                pdf.extend_from_slice(body);
                pdf.extend_from_slice(b"\nendobj\n");
            };

        pdf.extend_from_slice(b"%PDF-1.4\n");
        // 1: Catalog
        push_obj(
            &mut pdf,
            &mut offsets,
            1,
            b"<< /Type /Catalog /Pages 2 0 R >>",
        );
        // 2: Pages
        push_obj(
            &mut pdf,
            &mut offsets,
            2,
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        );
        // 3: Page
        let page = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.0} {:.0}] \
             /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>",
            PAGE_W, PAGE_H
        );
        push_obj(&mut pdf, &mut offsets, 3, page.as_bytes());
        // 4: Image XObject (JPEG embarqué, DCTDecode)
        offsets.push(pdf.len());
        pdf.extend_from_slice(b"4 0 obj\n");
        pdf.extend_from_slice(
            format!(
                "<< /Type /XObject /Subtype /Image /Width {} /Height {} \
             /ColorSpace /DeviceRGB /BitsPerComponent 8 \
             /Filter /DCTDecode /Length {} >>\nstream\n",
                lw,
                lh,
                jpeg.len()
            )
            .as_bytes(),
        );
        pdf.extend_from_slice(&jpeg);
        pdf.extend_from_slice(b"\nendstream\nendobj\n");
        // 5: Content stream
        push_obj(
            &mut pdf,
            &mut offsets,
            5,
            format!(
                "<< /Length {} >>\nstream\n{}endstream",
                content.len(),
                content
            )
            .as_bytes(),
        );

        // Table xref
        let xref_pos = pdf.len();
        pdf.extend_from_slice(format!("xref\n0 {}\n", offsets.len() + 1).as_bytes());
        pdf.extend_from_slice(b"0000000000 65535 f \n");
        for off in &offsets {
            pdf.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
        }
        pdf.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
                offsets.len() + 1,
                xref_pos
            )
            .as_bytes(),
        );

        let chemin = std::path::Path::new("/tmp/tuxloop_print.pdf");
        if let Err(e) = std::fs::write(chemin, &pdf) {
            eprintln!("impression : erreur écriture PDF : {e}");
            return;
        }
        eprintln!(
            "impression : PDF écrit dans /tmp/tuxloop_print.pdf ({} octets)",
            pdf.len()
        );
        // Ouvrir avec le visualiseur PDF système
        let _ = std::process::Command::new("xdg-open")
            .arg("/tmp/tuxloop_print.pdf")
            .spawn();
    }

    /// Sauvegarde une image déjà recadrée (issue du tuilage) en PNG ou JPEG.
    /// Contrairement à `ecrire_export_image`, ne fait pas de recadrage :
    /// l'image fournie est déjà aux bounds du document.
    pub(crate) fn sauver_image_recadree(&self, chemin: &std::path::Path, image: &egui::ColorImage) {
        let lw = image.width();
        let lh = image.height();
        let mut rgba = Vec::with_capacity(lw * lh * 4);
        for px in &image.pixels {
            let [r, g, b, a] = px.to_array();
            rgba.extend_from_slice(&[r, g, b, a]);
        }
        let est_jpeg = chemin
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .map(|e| e == "jpg" || e == "jpeg")
            .unwrap_or(false);
        if est_jpeg {
            let mut rgb = Vec::with_capacity(lw * lh * 3);
            for chunk in rgba.chunks_exact(4) {
                let a = chunk[3] as u16;
                let r = ((chunk[0] as u16 * a + 255 * (255 - a)) / 255) as u8;
                let g = ((chunk[1] as u16 * a + 255 * (255 - a)) / 255) as u8;
                let b = ((chunk[2] as u16 * a + 255 * (255 - a)) / 255) as u8;
                rgb.extend_from_slice(&[r, g, b]);
            }
            if let Some(img) = image::RgbImage::from_raw(lw as u32, lh as u32, rgb) {
                if let Err(e) = img.save(chemin) {
                    eprintln!("erreur d'écriture JPEG : {e}");
                } else {
                    eprintln!("export : {} écrit ({}×{} px)", chemin.display(), lw, lh);
                }
            }
        } else {
            let mut octets = Vec::new();
            let res = (|| -> Result<(), png::EncodingError> {
                let mut encoder = png::Encoder::new(&mut octets, lw as u32, lh as u32);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                let mut writer = encoder.write_header()?;
                writer.write_image_data(&rgba)?;
                Ok(())
            })();
            match res {
                Ok(()) => {
                    if let Err(e) = std::fs::write(chemin, &octets) {
                        eprintln!("erreur d'écriture de l'image : {e}");
                    } else {
                        eprintln!("export : {} écrit ({}×{} px)", chemin.display(), lw, lh);
                    }
                }
                Err(e) => eprintln!("erreur d'encodage PNG : {e}"),
            }
        }
    }

    /// Copie une image déjà recadrée (issue du tuilage) dans le presse-papiers.
    pub(crate) fn copier_image_recadree_presse_papiers(&self, image: &egui::ColorImage) {
        let lw = image.width();
        let lh = image.height();
        let mut rgba = Vec::with_capacity(lw * lh * 4);
        for px in &image.pixels {
            let [r, g, b, a] = px.to_array();
            rgba.extend_from_slice(&[r, g, b, a]);
        }
        let img_data = arboard::ImageData {
            width: lw,
            height: lh,
            bytes: std::borrow::Cow::Owned(rgba),
        };
        if let Ok(mut clipboard) = arboard::Clipboard::new() {
            if let Err(e) = clipboard.set_image(img_data) {
                eprintln!("erreur copie presse-papiers : {e}");
            } else {
                eprintln!("presse-papiers : image {}×{} px copiée", lw, lh);
            }
        }
    }

    /// Génère un PDF à partir d'une image déjà recadrée (issue du tuilage).
    /// Utilise la configuration d'impression courante (format, orientation,
    /// marge, échelle).
    pub(crate) fn generer_pdf_depuis_image(&self, image: &egui::ColorImage) {
        let lw = image.width() as u32;
        let lh = image.height() as u32;
        // RGBA → RGB (composition sur fond blanc) puis encodage JPEG
        let mut rgb = Vec::with_capacity((lw * lh * 3) as usize);
        for px in &image.pixels {
            let [r, g, b, a] = px.to_array();
            let av = a as u16;
            rgb.push(((r as u16 * av + 255 * (255 - av)) / 255) as u8);
            rgb.push(((g as u16 * av + 255 * (255 - av)) / 255) as u8);
            rgb.push(((b as u16 * av + 255 * (255 - av)) / 255) as u8);
        }
        let img = match image::RgbImage::from_raw(lw, lh, rgb) {
            Some(img) => img,
            None => {
                eprintln!("impression : dimensions invalides");
                return;
            }
        };
        let mut jpeg = Vec::new();
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 90);
        if let Err(e) = encoder.encode_image(&img) {
            eprintln!("impression : erreur encodage JPEG : {e}");
            return;
        }

        // --- PDF : page selon configuration ---
        let (page_w, page_h) = self.print_page_size.dimensions_pt();
        let (PAGE_W, PAGE_H) = match self.print_orientation {
            PrintOrientation::Portrait => (page_w, page_h),
            PrintOrientation::Paysage => (page_h, page_w),
        };
        let MARGE: f64 = self.print_margin_mm as f64 * 72.0 / 25.4;
        let user_scale = self.print_scale_percent as f64 / 100.0;
        let dispo_w = PAGE_W - 2.0 * MARGE;
        let dispo_h = PAGE_H - 2.0 * MARGE;
        let scale = (dispo_w / lw as f64).min(dispo_h / lh as f64).min(1.0) * user_scale;
        let img_w = lw as f64 * scale;
        let img_h = lh as f64 * scale;
        let img_x = (PAGE_W - img_w) / 2.0;
        let img_y = PAGE_H - MARGE - img_h;

        let content = format!(
            "q\n{:.2} 0 0 {:.2} {:.2} {:.2} cm\n/Im0 Do\nQ\n",
            img_w, img_h, img_x, img_y
        );

        let mut pdf = Vec::new();
        let mut offsets = Vec::new();
        let mut push_obj =
            |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, num: usize, body: &[u8]| {
                offsets.push(pdf.len());
                pdf.extend_from_slice(format!("{} 0 obj\n", num).as_bytes());
                pdf.extend_from_slice(body);
                pdf.extend_from_slice(b"\nendobj\n");
            };

        pdf.extend_from_slice(b"%PDF-1.4\n");
        push_obj(
            &mut pdf,
            &mut offsets,
            1,
            b"<< /Type /Catalog /Pages 2 0 R >>",
        );
        push_obj(
            &mut pdf,
            &mut offsets,
            2,
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        );
        let page = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.0} {:.0}] \
             /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>",
            PAGE_W, PAGE_H
        );
        push_obj(&mut pdf, &mut offsets, 3, page.as_bytes());
        offsets.push(pdf.len());
        pdf.extend_from_slice(b"4 0 obj\n");
        pdf.extend_from_slice(
            format!(
                "<< /Type /XObject /Subtype /Image /Width {} /Height {} \
             /ColorSpace /DeviceRGB /BitsPerComponent 8 \
             /Filter /DCTDecode /Length {} >>\nstream\n",
                lw,
                lh,
                jpeg.len()
            )
            .as_bytes(),
        );
        pdf.extend_from_slice(&jpeg);
        pdf.extend_from_slice(b"\nendstream\nendobj\n");
        push_obj(
            &mut pdf,
            &mut offsets,
            5,
            format!(
                "<< /Length {} >>\nstream\n{}endstream",
                content.len(),
                content
            )
            .as_bytes(),
        );

        let xref_pos = pdf.len();
        pdf.extend_from_slice(format!("xref\n0 {}\n", offsets.len() + 1).as_bytes());
        pdf.extend_from_slice(b"0000000000 65535 f \n");
        for off in &offsets {
            pdf.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
        }
        pdf.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
                offsets.len() + 1,
                xref_pos
            )
            .as_bytes(),
        );

        let chemin = std::path::Path::new("/tmp/tuxloop_print.pdf");
        if let Err(e) = std::fs::write(chemin, &pdf) {
            eprintln!("impression : erreur écriture PDF : {e}");
            return;
        }
        eprintln!(
            "impression : PDF écrit ({} octets, image {}×{} px)",
            pdf.len(),
            lw,
            lh
        );
        let _ = std::process::Command::new("xdg-open")
            .arg("/tmp/tuxloop_print.pdf")
            .spawn();
    }
}
