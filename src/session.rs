use serde::{Deserialize, Serialize};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const SEL_INTERNE: u64 = 0x9E3779B97F4A7C15;

#[derive(Serialize, Deserialize, Clone)]
pub struct DonneesSession {
    pub langue: String,
    pub mode_theme: String,
    pub couleur_accent: String,
    pub style_police: String,
    pub echelle_police: f32,
    pub mode_compact: bool,
    pub afficher_console: bool,
    pub point_restauration_auto: bool,
    pub lancer_avec_windows: bool,
    pub est_pro: bool,
    pub signature_licence: String,
    pub empreinte_machine: String,
    pub express_corbeille: bool,
    pub express_temp: bool,
    pub express_dns: bool,
    pub express_navigateurs: bool,
    pub pro_telemetrie: bool,
    pub pro_apps_fond: bool,
    pub pro_plan_ultime: bool,
    pub pro_clic_droit: bool,
}

impl Default for DonneesSession {
    fn default() -> Self {
        Self {
            langue: "fr".to_string(),
            mode_theme: "systeme".to_string(),
            couleur_accent: "win11".to_string(),
            style_police: "sans".to_string(),
            echelle_police: 1.0,
            mode_compact: false,
            afficher_console: true,
            point_restauration_auto: false,
            lancer_avec_windows: false,
            est_pro: false,
            signature_licence: String::new(),
            empreinte_machine: String::new(),
            express_corbeille: true,
            express_temp: true,
            express_dns: true,
            express_navigateurs: false,
            pro_telemetrie: true,
            pro_apps_fond: true,
            pro_plan_ultime: true,
            pro_clic_droit: true,
        }
    }
}

fn chemin_session() -> PathBuf {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let dossier = base.join("LullaDeck");
    let _ = std::fs::create_dir_all(&dossier);
    dossier.join("session.json")
}

fn fnv1a_64(donnees: &[u8], graine: u64) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325 ^ graine;
    for &b in donnees {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn obtenir_empreinte_machine() -> String {
    let hote = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".to_string());
    let mut guid = String::new();
    if let Ok(out) = Command::new("reg")
        .args([
            "query",
            "HKLM\\SOFTWARE\\Microsoft\\Cryptography",
            "/v",
            "MachineGuid",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        let texte = String::from_utf8_lossy(&out.stdout);
        for ligne in texte.lines() {
            if ligne.contains("MachineGuid") {
                if let Some(dernier) = ligne.split_whitespace().last() {
                    guid = dernier.trim().to_string();
                }
            }
        }
    }
    let source = format!("{}|{}|{}", hote.trim().to_uppercase(), guid.to_uppercase(), SEL_INTERNE);
    format!("{:016x}", fnv1a_64(source.as_bytes(), SEL_INTERNE))
}

pub fn calculer_signature_liee(cle: &str, empreinte_pc: &str) -> String {
    let propre = cle.trim().to_uppercase();
    let charge = format!("{}::{}::{}", propre, empreinte_pc.trim(), SEL_INTERNE);
    format!("{:016x}", fnv1a_64(charge.as_bytes(), SEL_INTERNE.rotate_left(13)))
}

pub fn verifier_cle_pro(cle: &str) -> bool {
    let propre = cle.trim().to_uppercase();
    let segments: Vec<&str> = propre.split('-').collect();
    if segments.len() != 4 || segments[0] != "LDK" {
        return false;
    }
    if segments[1].len() != 4 || segments[2].len() != 4 || segments[3].len() != 4 {
        return false;
    }
    let corps = format!("{}{}", segments[1], segments[2]);
    if !corps.chars().all(|c| c.is_ascii_alphanumeric()) {
        return false;
    }
    let somme: u32 = corps.bytes().map(|b| b as u32).sum();
    let attendu = format!("{:04X}", (somme.wrapping_mul(73) ^ 0x4C44) & 0xFFFF);
    segments[3] == attendu
}

pub fn activer_licence_pour_machine(cle: &str) -> Option<(String, String)> {
    if !verifier_cle_pro(cle) {
        return None;
    }
    let pc_id = obtenir_empreinte_machine();
    let sig = calculer_signature_liee(cle, &pc_id);
    Some((sig, pc_id))
}

pub fn charger_session() -> DonneesSession {
    let chemin = chemin_session();
    if let Ok(contenu) = std::fs::read_to_string(chemin) {
        if let Ok(mut session) = serde_json::from_str::<DonneesSession>(&contenu) {
            if session.est_pro {
                let pc_actuel = obtenir_empreinte_machine();
                let valide = !session.signature_licence.is_empty()
                    && !session.empreinte_machine.is_empty()
                    && session.empreinte_machine == pc_actuel;
                if !valide {
                    session.est_pro = false;
                    session.signature_licence.clear();
                    session.empreinte_machine.clear();
                }
            }
            return session;
        }
    }
    DonneesSession::default()
}

pub fn sauvegarder_session(session: &DonneesSession) {
    let chemin = chemin_session();
    if let Ok(json) = serde_json::to_string_pretty(session) {
        let _ = std::fs::write(chemin, json);
    }
}

pub fn reinitialiser_session() -> DonneesSession {
    let def = DonneesSession::default();
    sauvegarder_session(&def);
    def
}

pub fn exporter_configuration_bureau(session: &DonneesSession) -> String {
    let bureau = std::env::var("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Desktop"))
        .unwrap_or_else(|_| std::env::temp_dir());
    let cible = bureau.join("LullaDeck_Profil_Config.json");
    let copie_propre = DonneesSession {
        signature_licence: String::new(),
        empreinte_machine: String::new(),
        ..session.clone()
    };
    match serde_json::to_string_pretty(&copie_propre) {
        Ok(json) => match std::fs::write(&cible, json) {
            Ok(_) => format!("Configuration exportee vers : {}", cible.display()),
            Err(e) => format!("Erreur export configuration : {}", e),
        },
        Err(e) => format!("Erreur serialisation : {}", e),
    }
}
