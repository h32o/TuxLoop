//! ui/theme.rs — Palette de couleurs de l'éditeur (clair / sombre).

use eframe::egui::Color32;

/// Toutes les couleurs de l'interface, centralisées ici.
pub struct Palette {
    /// Le fond de la feuille de dessin
    pub fond_feuille: Color32,
    /// Le remplissage des entités (corps)
    pub fond_objet: Color32,
    /// Le remplissage de l'en-tête des entités
    pub fond_entete: Color32,
    /// Le remplissage des associations (cyan Looping en clair)
    pub fond_assoc: Color32,
    /// Les contours des objets
    pub bord: Color32,
    /// Le texte des objets
    pub texte: Color32,
    /// Texte secondaire (rubriques, libellés atténués)
    pub texte_secondaire: Color32,
    /// Le contour de l'objet sélectionné
    pub selection: Color32,
    /// Le fond du ruban
    pub ruban_fond: Color32,
    /// Le texte du ruban
    pub ruban_texte: Color32,
    /// Les points de la grille
    pub grille: Color32,
    /// Les titres des panneaux du ruban
    pub titre_panneau: Color32,
}

/// La palette selon le mode choisi.
pub fn palette(sombre: bool) -> Palette {
    if sombre {
        Palette {
            fond_feuille: Color32::from_rgb(0x25, 0x26, 0x2b),
            grille: Color32::from_rgb(0x47, 0x48, 0x4d),
            fond_objet: Color32::from_rgb(0x3a, 0x39, 0x24),
            fond_entete: Color32::from_rgb(0x4a, 0x42, 0x28),
            fond_assoc: Color32::from_rgb(0x1e, 0x3d, 0x3d),
            bord: Color32::from_rgb(0xcc, 0xcc, 0xcc),
            texte: Color32::from_rgb(0xe0, 0xe0, 0xe0),
            texte_secondaire: Color32::from_rgb(0xa8, 0xa8, 0xa8),
            selection: Color32::from_rgb(0x4d, 0x8f, 0xd6),
            ruban_fond: Color32::from_rgb(0x2b, 0x2b, 0x2b),
            ruban_texte: Color32::from_rgb(0xe0, 0xe0, 0xe0),
            titre_panneau: Color32::from_rgb(0x99, 0x99, 0x99),
        }
    } else {
        Palette {
            fond_feuille: Color32::from_rgb(0xf0, 0xf0, 0xf0),
            grille: Color32::from_rgb(0xc8, 0xc8, 0xc8),
            fond_objet: Color32::from_rgb(0xff, 0xff, 0x80),
            fond_entete: Color32::from_rgb(0xff, 0xdf, 0x80),
            fond_assoc: Color32::from_rgb(0x00, 0xff, 0xff),
            bord: Color32::BLACK,
            texte: Color32::BLACK,
            texte_secondaire: Color32::from_rgb(0x60, 0x60, 0x60),
            selection: Color32::from_rgb(0x00, 0x66, 0xCC),
            ruban_fond: Color32::from_rgb(0xf3, 0xf3, 0xf3),
            ruban_texte: Color32::BLACK,
            titre_panneau: Color32::from_rgb(0x66, 0x66, 0x66),
        }
    }
}
