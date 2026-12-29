//! Lecture des sauvegardes SII binaires « BSII » (versions 1 à 3).
//!
//! En-tête : « BSII » + u32 version. Puis des blocs, chacun précédé de son type (u32) :
//!   - type 0 : définition de structure ; u8 validité (0 = fin du fichier), u32 id, nom,
//!     puis (u32 type, nom, table si type 0x37) jusqu'à un type 0 ;
//!   - autre : une unité de cette structure ; son id, puis un champ par valeur définie.
//! Chaîne = u32 longueur + octets UTF-8. Tous les nombres sont en petit-boutiste.
//!
//! `to_text` convertit le fichier binaire en texte SiiNunit (CRLF). L'application
//! enregistre ensuite game.sii en texte : le jeu relit le texte SiiNunit à la place
//! de son fichier binaire ou chiffré.

use std::collections::HashMap;
use std::io::Write as _;

/// Table des caractères des jetons encodés (index 1 à 37 ; 0 ne doit pas apparaître).
const CHARS: &[u8; 37] = b"0123456789abcdefghijklmnopqrstuvwxyz_";

struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Reader<'a> {
    fn remaining(&self) -> usize {
        self.b.len() - self.p
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self
            .p
            .checked_add(n)
            .filter(|&e| e <= self.b.len())
            .ok_or_else(|| "Truncated binary file.".to_string())?;
        let s = &self.b[self.p..end];
        self.p = end;
        Ok(s)
    }

    /// Lit N octets en petit-boutiste.
    fn le<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let mut a = [0u8; N];
        a.copy_from_slice(self.take(N)?);
        Ok(a)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.le::<1>()?[0])
    }

    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.le()?))
    }

    fn i16(&mut self) -> Result<i16, String> {
        Ok(i16::from_le_bytes(self.le()?))
    }

    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.le()?))
    }

    fn i32(&mut self) -> Result<i32, String> {
        Ok(i32::from_le_bytes(self.le()?))
    }

    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.le()?))
    }

    fn i64(&mut self) -> Result<i64, String> {
        Ok(i64::from_le_bytes(self.le()?))
    }

    fn f32(&mut self) -> Result<f32, String> {
        Ok(f32::from_le_bytes(self.le()?))
    }

    fn bytes_string(&mut self) -> Result<&'a [u8], String> {
        let n = self.u32()? as usize;
        self.take(n)
    }
}

struct FieldDef {
    ty: u32,
    name: Vec<u8>,
    /// Pour le type 0x37 : index → texte.
    table: HashMap<u32, Vec<u8>>,
}

struct StructDef {
    name: Vec<u8>,
    fields: Vec<FieldDef>,
}

/// Convertit un fichier BSII en texte SiiNunit (fins de ligne CRLF).
pub fn to_text(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut r = Reader { b: bytes, p: 0 };
    if r.take(4)? != b"BSII" {
        return Err("Invalid BSII header.".into());
    }
    let version = r.u32()?;
    if !(1..=3).contains(&version) {
        return Err(format!("Version BSII {} non prise en charge.", version));
    }
    let mut structs: Vec<StructDef> = Vec::new();
    let mut by_id: HashMap<u32, usize> = HashMap::new();
    // 1) Structures (toujours avant les données dans les sauvegardes du jeu).
    loop {
        if r.remaining() < 4 {
            return Err("Fin de fichier BSII inattendue.".into());
        }
        let pos = r.p;
        let btype = r.u32()?;
        if btype != 0 {
            r.p = pos;
            break;
        }
        if r.u8()? == 0 {
            return Err("No data in the BSII file.".into());
        }
        let id = r.u32()?;
        if id == 0 {
            return Err("Invalid BSII structure.".into());
        }
        let name = r.bytes_string()?.to_vec();
        let mut fields = Vec::new();
        loop {
            let ty = r.u32()?;
            if ty == 0 {
                break;
            }
            let fname = r.bytes_string()?.to_vec();
            let mut table = HashMap::new();
            if ty == 0x37 {
                let n = r.u32()? as usize;
                if n > r.remaining() / 8 {
                    return Err("Invalid BSII string table.".into());
                }
                for _ in 0..n {
                    let idx = r.u32()?;
                    let s = r.bytes_string()?.to_vec();
                    table.insert(idx, s);
                }
            }
            fields.push(FieldDef {
                ty,
                name: fname,
                table,
            });
        }
        by_id.insert(id, structs.len());
        structs.push(StructDef { name, fields });
    }
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len() * 3);
    out.extend_from_slice(b"SiiNunit\n{\n");
    // 2) Unités (blocs de données), jusqu'au bloc de fin.
    loop {
        if r.remaining() < 4 {
            return Err("Fin de fichier BSII inattendue.".into());
        }
        let btype = r.u32()?;
        if btype == 0 {
            if r.u8()? != 0 {
                return Err(
                    "BSII structure placed after data: not supported.".into(),
                );
            }
            break;
        }
        let s_idx = *by_id
            .get(&btype)
            .ok_or_else(|| format!("BSII structure {} not found.", btype))?;
        let sd = &structs[s_idx];
        out.extend_from_slice(&sd.name);
        out.extend_from_slice(b" : ");
        let id = read_id(&mut r)?;
        out.extend_from_slice(id.as_bytes());
        out.extend_from_slice(b" {\n");
        for f in &sd.fields {
            write_field(&mut out, &mut r, f, version)?;
        }
        out.extend_from_slice(b"}\n\n");
    }
    out.extend_from_slice(b"}\n");
    // Fins de ligne CRLF, comme les sauvegardes texte du jeu.
    let mut crlf = Vec::with_capacity(out.len() + out.len() / 16);
    for &b in &out {
        if b == b'\n' {
            crlf.push(b'\r');
        }
        crlf.push(b);
    }
    Ok(crlf)
}

/// Type simple contenu dans un type tableau, s'il s'agit d'un tableau.
fn array_base(ty: u32) -> Option<u32> {
    match ty {
        0x02 => Some(0x01),
        0x04 => Some(0x03),
        0x06 => Some(0x05),
        0x08 => Some(0x07),
        0x0A => Some(0x09),
        0x12 => Some(0x11),
        0x18 => Some(0x17),
        0x1A => Some(0x19),
        0x26 => Some(0x25),
        0x28 => Some(0x27),
        0x2A => Some(0x29),
        0x2C => Some(0x2B),
        0x32 => Some(0x31),
        0x34 => Some(0x33),
        0x36 => Some(0x35),
        0x3A => Some(0x39),
        0x3C => Some(0x3B),
        0x3E => Some(0x3D),
        _ => None,
    }
}

fn write_field(
    out: &mut Vec<u8>,
    r: &mut Reader,
    f: &FieldDef,
    version: u32,
) -> Result<(), String> {
    out.push(b' ');
    out.extend_from_slice(&f.name);
    if let Some(base) = array_base(f.ty) {
        let count = r.u32()? as usize;
        if count > r.remaining() {
            return Err("Invalid BSII array.".into());
        }
        let _ = write!(out, ": {}\n", count);
        for i in 0..count {
            out.push(b' ');
            out.extend_from_slice(&f.name);
            let _ = write!(out, "[{}]: ", i);
            write_single(out, r, base, version)?;
            out.push(b'\n');
        }
        return Ok(());
    }
    out.extend_from_slice(b": ");
    if f.ty == 0x37 {
        let idx = r.u32()?;
        let s = f.table.get(&idx).map(|v| v.as_slice()).unwrap_or(b"");
        if is_plain_token(s) {
            out.extend_from_slice(s);
        } else {
            write_quoted(out, s);
        }
    } else {
        write_single(out, r, f.ty, version)?;
    }
    out.push(b'\n');
    Ok(())
}

fn write_single(out: &mut Vec<u8>, r: &mut Reader, ty: u32, version: u32) -> Result<(), String> {
    match ty {
        0x01 => write_quoted(out, r.bytes_string()?),
        0x03 => {
            let t = enc_token(r.u64()?);
            if t.is_empty() {
                out.extend_from_slice(b"\"\"");
            } else {
                out.extend_from_slice(t.as_bytes());
            }
        }
        0x05 => write_f32(out, r.f32()?),
        0x07 => {
            let v = [r.f32()?, r.f32()?];
            write_floats(out, &v, false);
        }
        0x09 => {
            let v = [r.f32()?, r.f32()?, r.f32()?];
            write_floats(out, &v, false);
        }
        0x11 => {
            let _ = write!(out, "({}, {}, {})", r.i32()?, r.i32()?, r.i32()?);
        }
        // Rotation : le jeu écrit (w; x, y, z), avec un point-virgule après w.
        0x17 => {
            let v = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
            write_floats(out, &v, true);
        }
        // Position + rotation. Version 1 : 7 flottants. Version 2+ : 8 flottants, le 4e
        // contient deux décalages entiers (12 bits chacun) ajoutés à x et z.
        0x19 => {
            let mut pos = [r.f32()?, r.f32()?, r.f32()?];
            if version >= 2 {
                let bias = r.f32()? as i32;
                pos[0] += (((bias & 0xFFF) - 2048) << 9) as f32;
                pos[2] += ((((bias >> 12) & 0xFFF) - 2048) << 9) as f32;
            }
            let rot = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
            write_floats(out, &pos, false);
            out.push(b' ');
            write_floats(out, &rot, true);
        }
        0x25 => {
            let _ = write!(out, "{}", r.i32()?);
        }
        0x27 | 0x2F => {
            let _ = write!(out, "{}", r.u32()?);
        }
        0x29 => {
            let _ = write!(out, "{}", r.i16()?);
        }
        0x2B => {
            let _ = write!(out, "{}", r.u16()?);
        }
        0x31 => {
            let _ = write!(out, "{}", r.i64()?);
        }
        0x33 => {
            let _ = write!(out, "{}", r.u64()?);
        }
        0x35 => {
            out.extend_from_slice(if r.u8()? != 0 { b"true" } else { b"false" });
        }
        0x39 | 0x3B | 0x3D => {
            let id = read_id(r)?;
            out.extend_from_slice(id.as_bytes());
        }
        _ => {
            return Err(format!(
                "Type de valeur BSII 0x{:x} non pris en charge.",
                ty
            ))
        }
    }
    Ok(())
}

/// Décode un jeton encodé (nom court en base 38, chiffre de poids faible en premier).
fn enc_token(mut v: u64) -> String {
    let mut out = Vec::new();
    while v > 0 {
        let i = (v % 38) as usize;
        v /= 38;
        out.push(match i.checked_sub(1) {
            Some(k) => CHARS[k],
            None => b'?',
        });
    }
    String::from_utf8(out).unwrap_or_default()
}

fn read_id(r: &mut Reader) -> Result<String, String> {
    let n = r.u8()?;
    match n {
        0 => Ok("null".to_string()),
        0xFF => {
            let v = r.u64()?;
            let groups = [
                (v >> 48) & 0xFFFF,
                (v >> 32) & 0xFFFF,
                (v >> 16) & 0xFFFF,
                v & 0xFFFF,
            ];
            let first = groups.iter().position(|&g| g != 0).unwrap_or(3);
            let mut s = String::from("_nameless");
            for g in &groups[first..] {
                s.push_str(&format!(".{:x}", g));
            }
            Ok(s)
        }
        _ => {
            let mut s = String::new();
            for i in 0..n {
                if i > 0 {
                    s.push('.');
                }
                s.push_str(&enc_token(r.u64()?));
            }
            Ok(s)
        }
    }
}

/// Écrit un tuple de flottants `(a, b, …)` ; `semi` met « ; » après le premier (rotation).
fn write_floats(out: &mut Vec<u8>, vals: &[f32], semi: bool) {
    out.push(b'(');
    for (i, &v) in vals.iter().enumerate() {
        if i > 0 {
            out.extend_from_slice(if semi && i == 1 { b"; " } else { b", " });
        }
        write_f32(out, v);
    }
    out.push(b')');
}

/// Flottant tel que le jeu l'écrit : entier simple si c'est un entier, sinon ses bits exacts.
fn write_f32(out: &mut Vec<u8>, v: f32) {
    let whole = v.is_finite()
        && v.fract() == 0.0
        && v.abs() < 1.0e7
        && !(v == 0.0 && v.is_sign_negative());
    if whole {
        let _ = write!(out, "{}", v as i64);
    } else {
        let _ = write!(out, "&{:08x}", v.to_bits());
    }
}

fn is_plain_token(s: &[u8]) -> bool {
    !s.is_empty()
        && s.iter()
            .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn write_quoted(out: &mut Vec<u8>, s: &[u8]) {
    out.push(b'"');
    for &b in s {
        match b {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\t' => out.extend_from_slice(b"\\t"),
            _ => out.push(b),
        }
    }
    out.push(b'"');
}
