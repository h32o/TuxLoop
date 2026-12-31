//! Capture bornée de la géométrie du propriétaire CDrawHeritage.
//! Le layout standard v51 fait 208 octets : base 170 + u16 + deux RECT + migration.

use crate::domain::model::*;
use super::super::reader::Record;

fn layout_supporte(rec: &Record) -> bool {
    rec.version == 51
        && rec.corps_brut.len() == 208
        && rec.block[..3].iter().all(|&id| id != 0)
        && rec.block[3..].iter().all(|&id| id == 0)
}

pub(crate) fn capture_rect_heritage(
    rec: &Record,
    h: &Heritage,
    doc: &Document,
) -> Option<HeritageRectLoo> {
    // Le bundle slot 1 validé fournit les trois textes et la sémantique centrale
    // fiables. Sans lui, la géométrie seule ne doit pas être rejouée comme fraîche.
    if !layout_supporte(rec) || h.loo_id != Some(rec.id) || h.slot1_loo.is_none() {
        return None;
    }
    let participants = std::iter::once(h.parent_id)
        .chain(h.enfants.iter().copied())
        .map(|id| doc.entite(id).map(HeritageParticipantLoo::depuis_entite))
        .collect::<Option<Vec<_>>>()?;
    Some(HeritageRectLoo::nouveau(
        rec.version,
        HeritageSemanticsLoo::depuis_heritage(h)?,
        rec.rect,
        rec.heritage_r2,
        participants,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> Record {
        let mut rec = Record::new("CDrawHeritage".into(), 41);
        rec.version = 51;
        rec.corps_brut = vec![0; 208];
        rec.block = [42, 43, 44, 0, 0, 0];
        rec
    }

    #[test]
    fn layout_v51_standard_est_strict() {
        let mut rec = record();
        assert!(layout_supporte(&rec));
        rec.corps_brut.pop();
        assert!(!layout_supporte(&rec));
        let mut rec = record();
        rec.version = 50;
        assert!(!layout_supporte(&rec));
        let mut rec = record();
        rec.block[1] = 0;
        assert!(!layout_supporte(&rec));
        let mut rec = record();
        rec.block[5] = 99;
        assert!(!layout_supporte(&rec));
    }
}
