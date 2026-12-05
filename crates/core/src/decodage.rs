//! Décodage de la sortie des outils Windows (UTF-8, UTF-16 ou page de code OEM cp850).

/// Table de decodage cp850 (page de code OEM du francais) pour les octets 0x80 a 0xFF.
pub const CP850: [char; 128] = [
    '\u{00C7}', '\u{00FC}', '\u{00E9}', '\u{00E2}', '\u{00E4}', '\u{00E0}', '\u{00E5}', '\u{00E7}',
    '\u{00EA}', '\u{00EB}', '\u{00E8}', '\u{00EF}', '\u{00EE}', '\u{00EC}', '\u{00C4}', '\u{00C5}',
    '\u{00C9}', '\u{00E6}', '\u{00C6}', '\u{00F4}', '\u{00F6}', '\u{00F2}', '\u{00FB}', '\u{00F9}',
    '\u{00FF}', '\u{00D6}', '\u{00DC}', '\u{00F8}', '\u{00A3}', '\u{00D8}', '\u{00D7}', '\u{0192}',
    '\u{00E1}', '\u{00ED}', '\u{00F3}', '\u{00FA}', '\u{00F1}', '\u{00D1}', '\u{00AA}', '\u{00BA}',
    '\u{00BF}', '\u{00AE}', '\u{00AC}', '\u{00BD}', '\u{00BC}', '\u{00A1}', '\u{00AB}', '\u{00BB}',
    '\u{2591}', '\u{2592}', '\u{2593}', '\u{2502}', '\u{2524}', '\u{00C1}', '\u{00C2}', '\u{00C0}',
    '\u{00A9}', '\u{2563}', '\u{2551}', '\u{2557}', '\u{255D}', '\u{00A2}', '\u{00A5}', '\u{2510}',
    '\u{2514}', '\u{2534}', '\u{252C}', '\u{251C}', '\u{2500}', '\u{253C}', '\u{00E3}', '\u{00C3}',
    '\u{255A}', '\u{2554}', '\u{2569}', '\u{2566}', '\u{2560}', '\u{2550}', '\u{256C}', '\u{00A4}',
    '\u{00F0}', '\u{00D0}', '\u{00CA}', '\u{00CB}', '\u{00C8}', '\u{0131}', '\u{00CD}', '\u{00CE}',
    '\u{00CF}', '\u{2518}', '\u{250C}', '\u{2588}', '\u{2584}', '\u{00A6}', '\u{00CC}', '\u{2580}',
    '\u{00D3}', '\u{00DF}', '\u{00D4}', '\u{00D2}', '\u{00F5}', '\u{00D5}', '\u{00B5}', '\u{00FE}',
    '\u{00DE}', '\u{00DA}', '\u{00DB}', '\u{00D9}', '\u{00FD}', '\u{00DD}', '\u{00AF}', '\u{00B4}',
    '\u{00AD}', '\u{00B1}', '\u{2017}', '\u{00BE}', '\u{00B6}', '\u{00A7}', '\u{00F7}', '\u{00B8}',
    '\u{00B0}', '\u{00A8}', '\u{00B7}', '\u{00B9}', '\u{00B3}', '\u{00B2}', '\u{25A0}', '\u{00A0}',
];

/// Décode une ligne brute : UTF-8 si valide, sinon cp850. Les octets nuls (sortie UTF-16 de `sfc`, `dism`) sont retirés.
pub fn decoder_ligne(octets: &[u8]) -> String {
    let propres: Vec<u8> = octets.iter().copied().filter(|b| *b != 0).collect();
    match std::str::from_utf8(&propres) {
        Ok(s) => s.to_string(),
        Err(_) if ressemble_a_cp1252(&propres) => propres.iter().map(|&b| cp1252(b)).collect(),
        Err(_) => propres.iter().map(|&b| if b < 0x80 { b as char } else { CP850[(b - 0x80) as usize] }).collect(),
    }
}

/// Certains outils (`chkdsk`) écrivent en page ANSI cp1252 et non en cp850. En cp850, les lettres accentuées
/// courantes du français (é à è ê ç ô û ù...) sont toutes dans 0x80..=0x9F ; en cp1252 cette plage ne sert
/// presque jamais. Aucun octet 0x80..=0x9F (hors apostrophe 0x92) et au moins un octet >= 0xA0 : cp1252.
fn ressemble_a_cp1252(octets: &[u8]) -> bool {
    !octets.iter().any(|&b| (0x80..=0x9F).contains(&b) && b != 0x92) && octets.iter().any(|&b| b >= 0xA0)
}

fn cp1252(b: u8) -> char {
    match b {
        0x92 => '\u{2019}',
        0x80..=0x9F => '?',
        _ => b as char,
    }
}

/// Découpe un flux en lignes, sur `\n` comme sur `\r` (la progression de `sfc` ne finit ses lignes que par `\r`).
pub fn decouper_lignes(tampon: &mut Vec<u8>, fin_de_flux: bool) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut debut = 0;
    for i in 0..tampon.len() {
        if tampon[i] == b'\n' || tampon[i] == b'\r' {
            let l = decoder_ligne(&tampon[debut..i]);
            if !l.trim().is_empty() {
                lignes.push(l.trim_end().to_string());
            }
            debut = i + 1;
        }
    }
    tampon.drain(..debut);
    if fin_de_flux && !tampon.is_empty() {
        let l = decoder_ligne(tampon);
        if !l.trim().is_empty() {
            lignes.push(l.trim_end().to_string());
        }
        tampon.clear();
    }
    lignes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_valide_est_conserve() {
        assert_eq!(decoder_ligne("Réparation terminée".as_bytes()), "Réparation terminée");
    }

    #[test]
    fn cp850_est_decode() {
        // 0x82 = é, 0x85 = à en cp850
        assert_eq!(decoder_ligne(&[b'a', 0x82, b' ', 0x85]), "aé à");
    }

    #[test]
    fn cp1252_de_chkdsk_est_reconnu() {
        // « Vérification » en cp1252 : é = 0xE9 (en cp850 ce serait Ù).
        assert_eq!(decoder_ligne(&[b'V', 0xE9, b'r', b'i', b'f']), "Vérif");
        assert_eq!(decoder_ligne(&[b'n', 0x92, b'e', b's', b't', b' ', 0xE0]), "n\u{2019}est à");
    }

    #[test]
    fn octets_nuls_utf16_sont_retires() {
        let utf16: Vec<u8> = "sfc".encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        assert_eq!(decoder_ligne(&utf16), "sfc");
    }

    #[test]
    fn decoupage_sur_retour_chariot_et_saut_de_ligne() {
        let mut t = b"Verification 10%\rVerification 20%\r\nfin".to_vec();
        let l = decouper_lignes(&mut t, false);
        assert_eq!(l, vec!["Verification 10%", "Verification 20%"]);
        assert_eq!(t, b"fin");
        assert_eq!(decouper_lignes(&mut t, true), vec!["fin"]);
    }
}
