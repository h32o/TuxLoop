//! Paramètres d'impression et buts de capture par tuiles.
//! Extrait de app.rs le 2026-12-27 (refactoring SOLID).

/// But d'une capture par tuiles : détermine l'action après assemblage.
#[derive(Clone)]
pub(crate) enum CapturePurpose {
    Preview,
    ExportImage(std::path::PathBuf),
    PrintPdf,
    Clipboard,
}

/// Format de page pour l'impression.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PrintPageSize {
    A4,
    A3,
    Letter,
    Legal,
}

impl PrintPageSize {
    /// Dimensions en points PDF (1/72 pouce).
    pub(crate) fn dimensions_pt(&self) -> (f64, f64) {
        match self {
            Self::A4 => (595.0, 842.0),
            Self::A3 => (842.0, 1191.0),
            Self::Letter => (612.0, 792.0),
            Self::Legal => (612.0, 1008.0),
        }
    }
    pub(crate) fn nom(&self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::A3 => "A3",
            Self::Letter => "Letter",
            Self::Legal => "Legal",
        }
    }
    pub(crate) const TOUS: &'static [PrintPageSize] = &[Self::A4, Self::A3, Self::Letter, Self::Legal];
}

/// Orientation de page pour l'impression.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PrintOrientation {
    Portrait,
    Paysage,
}

impl PrintOrientation {
    pub(crate) fn nom(&self) -> &'static str {
        match self {
            Self::Portrait => "Portrait",
            Self::Paysage => "Paysage",
        }
    }
    pub(crate) const TOUS: &'static [PrintOrientation] = &[Self::Portrait, Self::Paysage];
}
