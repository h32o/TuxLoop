//! Curseur de lecture little-endian et primitives MFC (BOM, CStringList).

pub(crate) struct Reader<'a> {
    pub(crate) b: &'a [u8],
    pub(crate) pos: usize,
    /// Version du format .loo (lue depuis le blob @0x18).conditionne la taille
    /// de la base CDrawObj et les champs optionnels de chaque classe.
    pub(crate) version: i32,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(b: &'a [u8]) -> Self { Self { b, pos: 0, version: 51 } }
    pub(crate) fn u16(&mut self) -> Option<u16> {
        let v = self.b.get(self.pos..self.pos + 2)?;
        self.pos += 2;
        Some(u16::from_le_bytes([v[0], v[1]]))
    }
    pub(crate) fn i32(&mut self) -> Option<i32> {
        let v = self.b.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(i32::from_le_bytes([v[0], v[1], v[2], v[3]]))
    }
    pub(crate) fn u32(&mut self) -> Option<u32> {
        let v = self.b.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        Some(u32::from_le_bytes([v[0], v[1], v[2], v[3]]))
    }
    pub(crate) fn raw(&mut self, n: usize) -> Option<&'a [u8]> {
        let v = self.b.get(self.pos..self.pos + n)?;
        self.pos += n;
        Some(v)
    }
    /// Chaîne BOM : [FF][FE FF][compteur MFC][UTF-16LE] (None si pas une chaîne)
    pub(crate) fn bom(&mut self) -> Option<String> {
        let n = self.bom_compteur()?;
        let data = self.raw(n * 2)?;
        let s: Vec<u16> = data.chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Some(String::from_utf16_lossy(&s))
    }
    /// Le compteur d'une chaîne : [FF][FE FF][n] sans les données.
    pub(crate) fn bom_compteur(&mut self) -> Option<usize> {
        if self.b.get(self.pos) != Some(&0xFF) { return None; }
        let save = self.pos;
        self.pos += 1;
        if self.u16()? != 0xFFFE { self.pos = save; return None; }
        let n = match self.b.get(self.pos) {
            Some(&x) if x < 0xFF => { self.pos += 1; x as usize }
            Some(&0xFF) => {
                self.pos += 1;
                let w = self.u16()? as usize;
                if w == 0xFFFF { self.u32()? as usize } else { w }
            }
            _ => { self.pos = save; return None; }
        };
        Some(n)
    }
    /// CStringList MFC : WriteCount + n chaînes BOM.
    pub(crate) fn csl(&mut self) -> Option<Vec<String>> {
        let n = self.write_count()?;
        let mut v = Vec::with_capacity(n.min(64));
        for _ in 0..n { v.push(self.bom()?); }
        Some(v)
    }
    /// WriteCount MFC : u16 si n < 0xFFFF, sinon 0xFFFF + u32.
    pub(crate) fn write_count(&mut self) -> Option<usize> {
        let w = self.u16()? as usize;
        if w == 0xFFFF { Some(self.u32()? as usize) } else { Some(w) }
    }
}
