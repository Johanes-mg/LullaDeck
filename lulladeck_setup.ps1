# ==============================================================================
# LullaDeck v3.5.2 - Script PowerShell complet (egui 0.28.1, sysinfo 0.31.4, closed-source)
# Execution : depuis D:\Creation\Rust\LullaDeck ->
#   powershell -NoProfile -ExecutionPolicy Bypass -File .\lulladeck_setup.ps1
# ==============================================================================

$ErrorActionPreference = "Stop"
$ProjectRoot = "D:\Creation\Rust\LullaDeck"

if (-not (Test-Path $ProjectRoot)) {
    New-Item -ItemType Directory -Path $ProjectRoot -Force | Out-Null
}
Set-Location $ProjectRoot

foreach ($dir in @("src", "images", "Installeur", ".cargo")) {
    $fullDir = Join-Path $ProjectRoot $dir
    if (-not (Test-Path $fullDir)) {
        New-Item -ItemType Directory -Path $fullDir -Force | Out-Null
    }
}

$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)

function Write-FileUtf8([string]$RelPath, [string]$Content) {
    $target = Join-Path $ProjectRoot $RelPath
    $parent = Split-Path -Parent $target
    if ($parent -and -not (Test-Path $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    $normalized = $Content -replace "`r`n", "`n" -replace "`n", "`r`n"
    [System.IO.File]::WriteAllText($target, $normalized, $Utf8NoBom)
    Write-Host "[OK] Ecrit : $RelPath" -ForegroundColor Cyan
}

# 1. .gitignore strict : ignore tout sauf .gitignore, README.md et images/logo.png
Write-FileUtf8 ".gitignore" @'
*
!.gitignore
!README.md
!images/
!images/logo.png
'@

# 2. Cargo.toml
Write-FileUtf8 "Cargo.toml" @'
[package]
name = "lulladeck"
version = "3.5.2"
edition = "2021"
description = "Utilitaire Windows de maintenance, réparation, optimisation et sécurité"

[dependencies]
eframe = "0.28.1"
egui = "0.28.1"
image = "0.25.10"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
sysinfo = "0.31.4"
windows-sys = { version = "0.59", features = [
    "Win32_Foundation",
    "Win32_Security",
    "Win32_System_Threading",
    "Win32_UI_Shell",
    "Win32_UI_WindowsAndMessaging",
] }

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
'@

# 3. README.md
Write-FileUtf8 "README.md" @'
# LullaDeck

**LullaDeck** est un utilitaire Windows moderne conçu pour simplifier l'entretien quotidien, la réparation système, l'optimisation des performances et la protection de la confidentialité.

## Points forts

* **Maintenance rapide** : nettoyez les fichiers temporaires, la corbeille et les caches en quelques clics.
* **Réparation système** : vérifiez l'intégrité de Windows et relancez les composants essentiels sans complication.
* **Optimisation & confort** : ajustez l'affichage, les services et les paramètres système selon vos besoins.
* **Sécurité & confidentialité** : gérez les points de restauration, la télémétrie et les options de protection.
* **Interface multilingue** : disponible en français, anglais, espagnol et malgache.

## Éditions

* **Édition Gratuite** : accès aux outils essentiels de nettoyage, vérification, réseau et sécurité de base.
* **Édition PRO** : débloque les optimisations avancées, l'automatisation et les réglages système complets.
'@

# 4. src/admin.rs
Write-FileUtf8 "src/admin.rs" @'
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::ptr;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{
    GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn est_administrateur() -> bool {
    unsafe {
        let mut token: HANDLE = ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut taille = std::mem::size_of::<TOKEN_ELEVATION>() as u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut _ as *mut _,
            taille,
            &mut taille,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

pub fn relancer_en_administrateur() -> bool {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return false,
    };
    let verb: Vec<u16> = OsStr::new("runas").encode_wide().chain(Some(0)).collect();
    let file: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
    let res = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    (res as isize) > 32
}

pub fn ouvrir_lien_externe(url: &str) {
    let verb: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
    let target: Vec<u16> = OsStr::new(url).encode_wide().chain(Some(0)).collect();
    unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn detecter_theme_sombre_windows() -> bool {
    let out = Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "/v",
            "AppsUseLightTheme",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    if let Ok(res) = out {
        let s = String::from_utf8_lossy(&res.stdout);
        if s.contains("0x1") {
            return false;
        }
        if s.contains("0x0") {
            return true;
        }
    }
    true
}

pub fn configurer_lancement_windows(activer: bool) -> String {
    let exe = match std::env::current_exe() {
        Ok(p) => p.to_string_lossy().to_string(),
        Err(_) => return "Chemin exécutable introuvable.".to_string(),
    };
    let res = if activer {
        Command::new("reg")
            .args([
                "add",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "LullaDeck",
                "/t",
                "REG_SZ",
                "/d",
                &format!("\"{}\"", exe),
                "/f",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
    } else {
        Command::new("reg")
            .args([
                "delete",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "LullaDeck",
                "/f",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
    };
    match res {
        Ok(_) => {
            if activer {
                "LullaDeck s'ouvrira automatiquement au démarrage de Windows.".to_string()
            } else {
                "Lancement automatique au démarrage de Windows désactivé.".to_string()
            }
        }
        Err(e) => format!("Erreur registre démarrage : {}", e),
    }
}
'@

# 5. src/theme.rs (compatible egui 0.28.1 : Rounding, rounding / window_rounding, qualite d'image native)
Write-FileUtf8 "src/theme.rs" @'
use crate::admin::detecter_theme_sombre_windows;
use egui::{
    Color32, ColorImage, Context, FontData, FontDefinitions, FontFamily, FontId, Rounding,
    Stroke, TextStyle, TextureHandle, TextureOptions, Visuals,
};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModeTheme {
    AutoSysteme,
    AutoHoraire,
    Sombre,
    Clair,
}

impl ModeTheme {
    pub fn depuis_code(code: &str) -> Self {
        match code {
            "horaire" => ModeTheme::AutoHoraire,
            "sombre" => ModeTheme::Sombre,
            "clair" => ModeTheme::Clair,
            _ => ModeTheme::AutoSysteme,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            ModeTheme::AutoSysteme => "systeme",
            ModeTheme::AutoHoraire => "horaire",
            ModeTheme::Sombre => "sombre",
            ModeTheme::Clair => "clair",
        }
    }

    pub fn est_sombre_effectif(&self) -> bool {
        match self {
            ModeTheme::Sombre => true,
            ModeTheme::Clair => false,
            ModeTheme::AutoSysteme => detecter_theme_sombre_windows(),
            ModeTheme::AutoHoraire => {
                let secs = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let heure_utc = (secs / 3600) % 24;
                !(6..18).contains(&heure_utc)
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StylePolice {
    ModerneSans,
    TechniqueMono,
    EditorialSerif,
}

impl StylePolice {
    pub fn depuis_code(code: &str) -> Self {
        match code {
            "mono" => StylePolice::TechniqueMono,
            "serif" => StylePolice::EditorialSerif,
            _ => StylePolice::ModerneSans,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            StylePolice::ModerneSans => "sans",
            StylePolice::TechniqueMono => "mono",
            StylePolice::EditorialSerif => "serif",
        }
    }
}

pub struct GestionnaireTextures {
    textures: HashMap<String, TextureHandle>,
    dossier_images: PathBuf,
}

impl GestionnaireTextures {
    pub fn nouveau() -> Self {
        Self {
            textures: HashMap::new(),
            dossier_images: trouver_dossier_images(),
        }
    }

    pub fn obtenir(&mut self, ctx: &Context, nom_fichier: &str) -> Option<&TextureHandle> {
        if !self.textures.contains_key(nom_fichier) {
            let chemin = self.dossier_images.join(nom_fichier);
            if let Ok(octets) = std::fs::read(&chemin) {
                if let Ok(img) = image::load_from_memory(&octets) {
                    let rgba = img.into_rgba8();
                    let taille = [rgba.width() as usize, rgba.height() as usize];
                    let color_img = ColorImage::from_rgba_unmultiplied(taille, rgba.as_raw());
                    let hash = fnv1a_hash(&octets);
                    let cle = format!("{}_{:x}", nom_fichier, hash);
                    let handle = ctx.load_texture(cle, color_img, TextureOptions::LINEAR);
                    self.textures.insert(nom_fichier.to_string(), handle);
                }
            }
        }
        self.textures.get(nom_fichier)
    }

    pub fn liberer_tout(&mut self) {
        self.textures.clear();
    }
}

pub fn charger_icone_fenetre() -> Option<egui::IconData> {
    let dossier = trouver_dossier_images();
    let chemin_512 = dossier.join("logo_512.png");
    let chemin = if chemin_512.exists() {
        chemin_512
    } else {
        dossier.join("logo.png")
    };
    let octets = std::fs::read(chemin).ok()?;
    let rgba = image::load_from_memory(&octets).ok()?.into_rgba8();
    let (width, height) = rgba.dimensions();
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    })
}

fn trouver_dossier_images() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let candidat = parent.join("images");
            if candidat.exists() {
                return candidat;
            }
        }
    }
    PathBuf::from("images")
}

fn fnv1a_hash(donnees: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in donnees {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn installer_polices_pro(ctx: &Context, style_police: StylePolice) {
    let mut fonts = FontDefinitions::default();

    let candidats_sans = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\calibri.ttf",
        r"C:\Windows\Fonts\arial.ttf",
    ];
    let candidats_mono = [
        r"C:\Windows\Fonts\cascadiamono.ttf",
        r"C:\Windows\Fonts\consola.ttf",
    ];
    let candidats_serif = [
        r"C:\Windows\Fonts\georgia.ttf",
        r"C:\Windows\Fonts\times.ttf",
    ];

    let chemin_choisi = match style_police {
        StylePolice::ModerneSans => candidats_sans.iter().find(|p| PathBuf::from(p).exists()),
        StylePolice::TechniqueMono => candidats_mono.iter().find(|p| PathBuf::from(p).exists()),
        StylePolice::EditorialSerif => candidats_serif.iter().find(|p| PathBuf::from(p).exists()),
    };

    if let Some(chemin) = chemin_choisi {
        if let Ok(bytes) = std::fs::read(chemin) {
            fonts
                .font_data
                .insert("pro_primary".to_owned(), FontData::from_owned(bytes));
            if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
                fam.insert(0, "pro_primary".to_owned());
            }
        }
    }

    if let Some(chemin_m) = candidats_mono.iter().find(|p| PathBuf::from(p).exists()) {
        if let Ok(bytes) = std::fs::read(chemin_m) {
            fonts
                .font_data
                .insert("pro_mono".to_owned(), FontData::from_owned(bytes));
            if let Some(fam) = fonts.families.get_mut(&FontFamily::Monospace) {
                fam.insert(0, "pro_mono".to_owned());
            }
        }
    }

    ctx.set_fonts(fonts);
}

pub fn couleur_accent_depuis_code(code: &str) -> Color32 {
    match code {
        "cyan" => Color32::from_rgb(0, 180, 216),
        "indigo" => Color32::from_rgb(94, 96, 206),
        "ambre" => Color32::from_rgb(212, 175, 55),
        "sauge" => Color32::from_rgb(42, 157, 143),
        _ => Color32::from_rgb(0, 120, 212),
    }
}

pub fn appliquer_style_complet(
    ctx: &Context,
    mode_sombre: bool,
    accent_code: &str,
    echelle_police: f32,
    compact: bool,
) {
    let accent = couleur_accent_depuis_code(accent_code);
    let mut style = (*ctx.style()).clone();

    let echelle = echelle_police.clamp(0.85, 1.30);
    style.text_styles = [
        (TextStyle::Small, FontId::new(11.5 * echelle, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(14.0 * echelle, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(13.5 * echelle, FontFamily::Proportional)),
        (TextStyle::Heading, FontId::new(19.0 * echelle, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(13.0 * echelle, FontFamily::Monospace)),
    ]
    .into();

    let cr_ctrl = Rounding::same(6.0);
    let cr_win = Rounding::same(8.0);

    if compact {
        style.spacing.item_spacing = egui::vec2(6.0, 5.0);
        style.spacing.button_padding = egui::vec2(8.0, 4.0);
    } else {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(11.0, 6.0);
    }

    let mut v: Visuals = if mode_sombre {
        let mut d = Visuals::dark();
        d.panel_fill = Color32::from_rgb(17, 20, 36);
        d.window_fill = Color32::from_rgb(22, 26, 46);
        d.extreme_bg_color = Color32::from_rgb(12, 14, 26);
        d.faint_bg_color = Color32::from_rgb(26, 30, 52);
        d.widgets.noninteractive.bg_fill = Color32::from_rgb(24, 28, 48);
        d.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(44, 52, 84));
        d.widgets.noninteractive.rounding = cr_ctrl;
        d.widgets.inactive.bg_fill = Color32::from_rgb(31, 36, 62);
        d.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(56, 65, 102));
        d.widgets.inactive.rounding = cr_ctrl;
        d.widgets.hovered.bg_fill = Color32::from_rgb(42, 49, 82);
        d.widgets.hovered.bg_stroke = Stroke::new(1.0, accent);
        d.widgets.hovered.rounding = cr_ctrl;
        d.widgets.active.bg_fill = accent;
        d.widgets.active.rounding = cr_ctrl;
        d.selection.bg_fill = accent.linear_multiply(0.85);
        d.window_rounding = cr_win;
        d
    } else {
        let mut l = Visuals::light();
        l.panel_fill = Color32::from_rgb(244, 246, 250);
        l.window_fill = Color32::from_rgb(255, 255, 255);
        l.extreme_bg_color = Color32::from_rgb(236, 240, 247);
        l.faint_bg_color = Color32::from_rgb(248, 250, 253);
        l.widgets.noninteractive.bg_fill = Color32::from_rgb(255, 255, 255);
        l.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(208, 215, 228));
        l.widgets.noninteractive.rounding = cr_ctrl;
        l.widgets.inactive.bg_fill = Color32::from_rgb(235, 239, 247);
        l.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(194, 203, 219));
        l.widgets.inactive.rounding = cr_ctrl;
        l.widgets.hovered.bg_fill = Color32::from_rgb(222, 230, 244);
        l.widgets.hovered.bg_stroke = Stroke::new(1.0, accent);
        l.widgets.hovered.rounding = cr_ctrl;
        l.widgets.active.bg_fill = accent;
        l.widgets.active.rounding = cr_ctrl;
        l.selection.bg_fill = accent.linear_multiply(0.85);
        l.window_rounding = cr_win;
        l
    };
    style.visuals = v;
    ctx.set_style(style);
}
'@

# 6. src/session.rs
Write-FileUtf8 "src/session.rs" @'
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
            r"HKLM\SOFTWARE\Microsoft\Cryptography",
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
            Ok(_) => format!("Configuration exportée vers : {}", cible.display()),
            Err(e) => format!("Erreur export configuration : {}", e),
        },
        Err(e) => format!("Erreur sérialisation : {}", e),
    }
}
'@

# 7. src/services.rs
Write-FileUtf8 "src/services.rs" @'
use serde::Deserialize;
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Clone, Debug)]
pub struct InfoService {
    pub nom: String,
    pub nom_affiche: String,
    pub etat: String,
    pub demarrage: String,
}

#[derive(Clone, Debug)]
pub struct ProgrammeDemarrage {
    pub nom: String,
    pub commande: String,
    pub emplacement: String,
}

#[derive(Deserialize)]
struct ServiceJson {
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "DisplayName")]
    display_name: Option<String>,
    #[serde(rename = "State")]
    state: Option<String>,
    #[serde(rename = "StartMode")]
    start_mode: Option<String>,
}

#[derive(Deserialize)]
struct StartupJson {
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "Command")]
    command: Option<String>,
    #[serde(rename = "Location")]
    location: Option<String>,
}

pub fn lister_services() -> Vec<InfoService> {
    let script = "Get-CimInstance Win32_Service | Select-Object Name,DisplayName,State,StartMode | ConvertTo-Json -Compress";
    let sortie = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out) = sortie else {
        return Vec::new();
    };
    let brut = String::from_utf8_lossy(&out.stdout);
    let Ok(liste) = serde_json::from_str::<Vec<ServiceJson>>(&brut) else {
        return Vec::new();
    };

    let mut resultat: Vec<InfoService> = liste
        .into_iter()
        .map(|s| InfoService {
            nom: s.name.unwrap_or_default(),
            nom_affiche: s.display_name.unwrap_or_default(),
            etat: s.state.unwrap_or_else(|| "Inconnu".to_string()),
            demarrage: s.start_mode.unwrap_or_else(|| "Manual".to_string()),
        })
        .collect();

    resultat.sort_by(|a, b| a.nom_affiche.to_lowercase().cmp(&b.nom_affiche.to_lowercase()));
    resultat
}

pub fn lister_programmes_demarrage() -> Vec<ProgrammeDemarrage> {
    let script = "Get-CimInstance Win32_StartupCommand | Select-Object Name,Command,Location | ConvertTo-Json -Compress";
    let sortie = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out) = sortie else {
        return Vec::new();
    };
    let brut = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if brut.is_empty() {
        return Vec::new();
    }
    let items: Vec<StartupJson> = if brut.starts_with('[') {
        serde_json::from_str(&brut).unwrap_or_default()
    } else if let Ok(un) = serde_json::from_str::<StartupJson>(&brut) {
        vec![un]
    } else {
        Vec::new()
    };

    items
        .into_iter()
        .map(|p| ProgrammeDemarrage {
            nom: p.name.unwrap_or_default(),
            commande: p.command.unwrap_or_default(),
            emplacement: p.location.unwrap_or_default(),
        })
        .collect()
}

pub fn basculer_programme_demarrage(nom: &str, emplacement: &str, activer: bool) -> String {
    let reg_path = if emplacement.contains("HKLM") {
        r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
    } else {
        r"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
    };
    let script = if activer {
        format!(
            "$val = (Get-ItemProperty -Path '{0}_Disabled' -Name '{1}' -ErrorAction SilentlyContinue).'{1}'; if ($val) {{ Set-ItemProperty -Path '{0}' -Name '{1}' -Value $val; Remove-ItemProperty -Path '{0}_Disabled' -Name '{1}' -ErrorAction SilentlyContinue; Write-Output 'Programme {1} réactivé au démarrage.' }} else {{ Write-Output 'Entrée déjà active ou gérée par le dossier Démarrage.' }}",
            reg_path, nom
        )
    } else {
        format!(
            "$val = (Get-ItemProperty -Path '{0}' -Name '{1}' -ErrorAction SilentlyContinue).'{1}'; if ($val) {{ New-Item -Path '{0}_Disabled' -Force | Out-Null; Set-ItemProperty -Path '{0}_Disabled' -Name '{1}' -Value $val; Remove-ItemProperty -Path '{0}' -Name '{1}' -ErrorAction SilentlyContinue; Write-Output 'Programme {1} désactivé au démarrage.' }} else {{ Write-Output 'Entrée registre non modifiable directement.' }}",
            reg_path, nom
        )
    };
    match Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        Err(e) => format!("Erreur : {}", e),
    }
}

pub fn changer_etat_service(nom: &str, demarrer: bool) -> String {
    let verbe = if demarrer { "start" } else { "stop" };
    match Command::new("sc.exe")
        .args([verbe, nom])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => {
            let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if msg.is_empty() {
                format!("Service {} : action {} exécutée.", nom, verbe)
            } else {
                msg
            }
        }
        Err(e) => format!("Erreur sc.exe sur {} : {}", nom, e),
    }
}

pub fn changer_mode_demarrage(nom: &str, mode: &str) -> String {
    let arg_start = match mode {
        "Auto" => "start= auto",
        "Manual" => "start= demand",
        "Disabled" => "start= disabled",
        _ => return "Mode invalide.".to_string(),
    };
    let cmd_str = format!("sc.exe config \"{}\" {}", nom, arg_start);
    match Command::new("cmd.exe")
        .args(["/C", &cmd_str])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => {
            let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if msg.is_empty() {
                format!("Mode de démarrage de {} modifié vers {}.", nom, mode)
            } else {
                msg
            }
        }
        Err(e) => format!("Erreur configuration {} : {}", nom, e),
    }
}

pub fn appliquer_profil_services(mode_gaming: bool) -> String {
    let services_cibles = [
        "Spooler",
        "WSearch",
        "DiagTrack",
        "SysMain",
        "MapsBroker",
        "RetailDemo",
    ];
    let mut actions = 0usize;
    for srv in services_cibles {
        let verbe = if mode_gaming { "stop" } else { "start" };
        if Command::new("sc.exe")
            .args([verbe, srv])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .is_ok()
        {
            actions += 1;
        }
    }
    if mode_gaming {
        format!(
            "Profil Mode Gaming activé : {} services secondaires mis en pause pour libérer CPU et RAM.",
            actions
        )
    } else {
        format!(
            "Profil Mode Travail activé : {} services bureautiques et indexation restaurés.",
            actions
        )
    }
}
'@

# 8. src/systeme.rs (sysinfo 0.31.4 : System::cpu_arch() retourne String)
Write-FileUtf8 "src/systeme.rs" @'
use sysinfo::{Disks, System};

pub struct InfosSysteme {
    pub os_nom: String,
    pub hote: String,
    pub architecture: String,
    pub cpu_modele: String,
    pub cpu_coeurs: usize,
    pub cpu_charge_pct: f32,
    pub ram_utilisee_go: f64,
    pub ram_totale_go: f64,
    pub ram_pct: f32,
    pub disques: Vec<InfoDisque>,
}

pub struct InfoDisque {
    pub point_montage: String,
    pub nom: String,
    pub libre_go: f64,
    pub total_go: f64,
    pub utilise_pct: f32,
}

pub fn collecter_infos_systeme() -> InfosSysteme {
    let mut sys = System::new_all();
    sys.refresh_all();
    std::thread::sleep(std::time::Duration::from_millis(120));
    sys.refresh_cpu_all();

    let os_nom = System::long_os_version()
        .or_else(System::os_version)
        .unwrap_or_else(|| "Windows".to_string());
    let hote = System::host_name().unwrap_or_else(|| "PC-Local".to_string());
    let architecture = System::cpu_arch();

    let cpu_modele = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Processeur x64".to_string());
    let cpu_coeurs = sys.cpus().len();
    let cpu_charge_pct = sys.global_cpu_usage();

    let ram_totale_go = sys.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0);
    let ram_utilisee_go = sys.used_memory() as f64 / (1024.0 * 1024.0 * 1024.0);
    let ram_pct = if ram_totale_go > 0.0 {
        ((ram_utilisee_go / ram_totale_go) * 100.0) as f32
    } else {
        0.0
    };

    let disks = Disks::new_with_refreshed_list();
    let mut disques = Vec::new();
    for d in &disks {
        let total_go = d.total_space() as f64 / (1024.0 * 1024.0 * 1024.0);
        let libre_go = d.available_space() as f64 / (1024.0 * 1024.0 * 1024.0);
        let utilise_go = (total_go - libre_go).max(0.0);
        let utilise_pct = if total_go > 0.0 {
            ((utilise_go / total_go) * 100.0) as f32
        } else {
            0.0
        };
        disques.push(InfoDisque {
            point_montage: d.mount_point().to_string_lossy().to_string(),
            nom: d.name().to_string_lossy().to_string(),
            libre_go,
            total_go,
            utilise_pct,
        });
    }

    InfosSysteme {
        os_nom,
        hote,
        architecture,
        cpu_modele,
        cpu_coeurs,
        cpu_charge_pct,
        ram_utilisee_go,
        ram_totale_go,
        ram_pct,
        disques,
    }
}
'@

# 9. src/actions.rs
Write-FileUtf8 "src/actions.rs" @'
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CategorieAction {
    Nettoyage,
    Reparation,
    Optimisation,
    Securite,
    Reseau,
}

#[derive(Clone)]
pub struct CarteAction {
    pub id: &'static str,
    pub id_annulation: Option<&'static str>,
    pub libelle_annulation: &'static str,
    pub titre: &'static str,
    pub description: &'static str,
    pub categorie: CategorieAction,
    pub est_pro: bool,
    pub icone: &'static str,
    pub demande_redemarrage: bool,
}

#[derive(Clone)]
pub struct AppBloatware {
    pub nom_affiche: &'static str,
    pub motif_package: &'static str,
    pub description: &'static str,
}

pub fn liste_bloatwares() -> Vec<AppBloatware> {
    vec![
        AppBloatware {
            nom_affiche: "Xbox & Game Bar",
            motif_package: "*Xbox*",
            description: "Xbox App, Xbox Gaming Overlay, Xbox Identity Provider",
        },
        AppBloatware {
            nom_affiche: "Microsoft Solitaire Collection",
            motif_package: "*MicrosoftSolitaireCollection*",
            description: "Jeux Solitaire préinstallés",
        },
        AppBloatware {
            nom_affiche: "Astuces Windows (GetStarted)",
            motif_package: "*Getstarted*",
            description: "Application Astuces et tutoriels Windows",
        },
        AppBloatware {
            nom_affiche: "Courrier et Calendrier",
            motif_package: "*windowscommunicationsapps*",
            description: "Client Courrier et Calendrier Windows",
        },
        AppBloatware {
            nom_affiche: "Cortana",
            motif_package: "*549981C3F5F10*",
            description: "Assistant vocal Cortana",
        },
        AppBloatware {
            nom_affiche: "Bing Météo, Actualités & Finance",
            motif_package: "*Bing*",
            description: "Widgets et applications MSN Bing",
        },
        AppBloatware {
            nom_affiche: "Votre Téléphone (Phone Link)",
            motif_package: "*YourPhone*",
            description: "Synchronisation téléphone en arrière-plan",
        },
        AppBloatware {
            nom_affiche: "Hub de commentaires",
            motif_package: "*WindowsFeedbackHub*",
            description: "Outil de télémétrie et rapports Windows",
        },
        AppBloatware {
            nom_affiche: "Réalité mixte & Visionneuse 3D",
            motif_package: "*3DViewer*",
            description: "Visionneuse 3D et Mixed Reality",
        },
        AppBloatware {
            nom_affiche: "Clipchamp",
            motif_package: "*Clipchamp*",
            description: "Éditeur vidéo préinstallé Windows 11",
        },
    ]
}

pub fn catalogue_actions() -> Vec<CarteAction> {
    vec![
        CarteAction {
            id: "vider_corbeille",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Vider la corbeille",
            description: "Supprime définitivement tous les fichiers de la corbeille Windows sur tous les disques.",
            categorie: CategorieAction::Nettoyage,
            est_pro: false,
            icone: "cat_nettoyage.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "nettoyer_temp",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Nettoyer Temp, %TEMP% et Prefetch",
            description: "Purge les fichiers temporaires utilisateur, système et le cache Prefetch en une passe.",
            categorie: CategorieAction::Nettoyage,
            est_pro: false,
            icone: "action_clean.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "vider_dns",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Vider le cache DNS",
            description: "Exécute ipconfig /flushdns pour purger les entrées DNS obsolètes.",
            categorie: CategorieAction::Nettoyage,
            est_pro: false,
            icone: "action_clean.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "nettoyer_wu_cache",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Nettoyage approfondi Windows Update",
            description: r"Arrête wuauserv et purge SoftwareDistribution\Download via ligne de commande.",
            categorie: CategorieAction::Nettoyage,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "nettoyer_windows_old",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Supprimer Windows.old",
            description: r"Prend possession et supprime le dossier C:\Windows.old issu d'anciennes mises à jour.",
            categorie: CategorieAction::Nettoyage,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "nettoyer_navigateurs_miniatures",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Caches Navigateurs & Miniatures",
            description: "Vérifie si Chrome, Edge, Brave, Firefox, LibreWolf ou Opera sont ouverts avant de nettoyer.",
            categorie: CategorieAction::Nettoyage,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "planifier_nettoyage_hebdo",
            id_annulation: Some("annuler_nettoyage_hebdo"),
            libelle_annulation: "Supprimer tâche planifiée",
            titre: "Nettoyage automatique hebdomadaire",
            description: r"Programme une tâche planifiée chaque dimanche pour purger %TEMP% et Windows\Temp.",
            categorie: CategorieAction::Nettoyage,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "dism_check",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Vérification rapide d'intégrité",
            description: "Analyse en lecture seule (DISM /CheckHealth) sans modifier les fichiers système.",
            categorie: CategorieAction::Reparation,
            est_pro: false,
            icone: "action_repair.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "redemarrer_explorer",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Redémarrer l'Explorateur Windows",
            description: "Relance immédiatement explorer.exe pour débloquer la barre des tâches et le bureau.",
            categorie: CategorieAction::Reparation,
            est_pro: false,
            icone: "cat_reparation.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "sfc_scannow",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Réparation complète (sfc /scannow)",
            description: "Analyse et répare automatiquement tous les fichiers système Windows protégés.",
            categorie: CategorieAction::Reparation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: true,
        },
        CarteAction {
            id: "dism_restore",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Réparation image système (DISM)",
            description: "Exécute DISM /Online /Cleanup-Image /RestoreHealth pour restaurer l'image Windows.",
            categorie: CategorieAction::Reparation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: true,
        },
        CarteAction {
            id: "reset_reseau_complet",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Réparation du réseau complet",
            description: "Réinitialise le catalogue Winsock et la pile TCP/IP (redémarrage conseillé ensuite).",
            categorie: CategorieAction::Reparation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: true,
        },
        CarteAction {
            id: "reparer_store_icones",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Réparation Windows Store & Icônes",
            description: "Ré-enregistre Windows Store et reconstruit le cache d'icônes système.",
            categorie: CategorieAction::Reparation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "reparer_wmi_registre",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Vérification dépôt WMI & sauvegarde registre",
            description: "Vérifie la cohérence WMI et exporte une sauvegarde HKCU.reg sur le Bureau.",
            categorie: CategorieAction::Reparation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "theme_windows_sombre",
            id_annulation: Some("theme_windows_clair"),
            libelle_annulation: "Remettre Mode Clair",
            titre: "Activer Mode Sombre Windows",
            description: "Applique le thème sombre sur le système et les applications Windows 10/11.",
            categorie: CategorieAction::Optimisation,
            est_pro: false,
            icone: "cat_optimisation.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "afficher_extensions_cachees",
            id_annulation: Some("masquer_extensions_cachees"),
            libelle_annulation: "Masquer les extensions",
            titre: "Afficher extensions de fichiers",
            description: "Rend visibles les extensions (.exe, .bat, .dll) dans l'Explorateur de fichiers.",
            categorie: CategorieAction::Optimisation,
            est_pro: false,
            icone: "cat_optimisation.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "desactiver_telemetrie",
            id_annulation: Some("reactiver_telemetrie"),
            libelle_annulation: "Réactiver la télémétrie",
            titre: "Désactiver télémétrie et pistage",
            description: "Coupe le service DiagTrack et bloque l'envoi de télémétrie via stratégie registre.",
            categorie: CategorieAction::Optimisation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: true,
        },
        CarteAction {
            id: "desactiver_apps_arriere_plan",
            id_annulation: Some("reactiver_apps_arriere_plan"),
            libelle_annulation: "Réactiver apps fond",
            titre: "Couper apps en arrière-plan",
            description: "Désactive l'exécution globale en arrière-plan des applications UWP inutiles.",
            categorie: CategorieAction::Optimisation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "plan_ultime",
            id_annulation: Some("plan_equilibre"),
            libelle_annulation: "Remettre Mode Équilibré",
            titre: "Mode Performances Optimales",
            description: "Débloque et active le plan d'alimentation caché Performances maximales via powercfg.",
            categorie: CategorieAction::Optimisation,
            est_pro: true,
            icone: "action_boost.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "clic_droit_rapide",
            id_annulation: Some("clic_droit_win11"),
            libelle_annulation: "Restaurer menu Win11",
            titre: "Clic droit classique rapide (Win11)",
            description: "Restaure le menu contextuel complet instantané sans sous-menu « Afficher plus d'options ».",
            categorie: CategorieAction::Optimisation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "retirer_meteo_cortana",
            id_annulation: Some("restaurer_meteo_cortana"),
            libelle_annulation: "Restaurer Météo & Cortana",
            titre: "Retirer Météo barre des tâches & Cortana",
            description: "Masque le widget Météo/Actualités de la barre des tâches et bloque Cortana.",
            categorie: CategorieAction::Optimisation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "defender_desactiver_cloud",
            id_annulation: Some("defender_reactiver_cloud"),
            libelle_annulation: "Réactiver Cloud Defender",
            titre: "Désactiver envoi Cloud Defender",
            description: "Coupe MAPS reporting et l'envoi automatique d'échantillons vers le cloud Microsoft.",
            categorie: CategorieAction::Securite,
            est_pro: false,
            icone: "cat_securite.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "defender_desactiver_temps_reel",
            id_annulation: Some("defender_reactiver_temps_reel"),
            libelle_annulation: "Réactiver protection Defender",
            titre: "Désactiver protection temps réel Defender",
            description: "Désactive la surveillance temps réel et comportementale de Windows Defender (Gratuit).",
            categorie: CategorieAction::Securite,
            est_pro: false,
            icone: "cat_securite.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "point_restauration",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Créer un point de restauration",
            description: "Enregistre un point de restauration système avant toute modification.",
            categorie: CategorieAction::Securite,
            est_pro: false,
            icone: "cat_securite.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "bloquer_historique_activites",
            id_annulation: Some("reactiver_historique_activites"),
            libelle_annulation: "Réactiver historique",
            titre: "Bloquer historique activités & pub ID",
            description: "Désactive l'identifiant publicitaire utilisateur et le suivi d'activités inter-appareils.",
            categorie: CategorieAction::Securite,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "durcir_uac_autorun",
            id_annulation: Some("restaurer_autorun"),
            libelle_annulation: "Restaurer AutoRun défaut",
            titre: "Bloquer AutoRun USB & durcir UAC",
            description: "Désactive l'exécution automatique sur supports amovibles et renforce le contrôle UAC.",
            categorie: CategorieAction::Securite,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: true,
        },
        CarteAction {
            id: "tester_ping_latence",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Tester le Ping & Latence Internet",
            description: "Mesure le temps de réponse vers Cloudflare (1.1.1.1) et Google (8.8.8.8).",
            categorie: CategorieAction::Reseau,
            est_pro: false,
            icone: "cat_reseau.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "afficher_mdp_wifi",
            id_annulation: None,
            libelle_annulation: "",
            titre: "Afficher le mot de passe Wi-Fi actuel",
            description: "Récupère le SSID connecté et affiche sa clé de sécurité Wi-Fi en clair.",
            categorie: CategorieAction::Reseau,
            est_pro: false,
            icone: "cat_reseau.png",
            demande_redemarrage: false,
        },
    ]
}

pub fn detecter_navigateurs_ouverts() -> Vec<String> {
    let processus_cibles = [
        "chrome.exe",
        "msedge.exe",
        "brave.exe",
        "librewolf.exe",
        "firefox.exe",
        "opera.exe",
        "vivaldi.exe",
    ];
    let out = Command::new("tasklist")
        .args(["/FO", "CSV", "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let Ok(res) = out else {
        return Vec::new();
    };
    let texte = String::from_utf8_lossy(&res.stdout).to_lowercase();
    let mut trouves = Vec::new();
    for p in processus_cibles {
        if texte.contains(p) {
            trouves.push(p.to_string());
        }
    }
    trouves
}

pub fn fermer_navigateurs_et_nettoyer() -> String {
    let processus = [
        "chrome.exe",
        "msedge.exe",
        "brave.exe",
        "librewolf.exe",
        "firefox.exe",
        "opera.exe",
        "vivaldi.exe",
    ];
    for p in processus {
        let _ = Command::new("taskkill")
            .args(["/F", "/IM", p])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    }
    std::thread::sleep(std::time::Duration::from_millis(400));
    nettoyer_caches_navigateurs_direct()
}

pub fn nettoyer_caches_navigateurs_direct() -> String {
    executer_powershell(
        r#"Remove-Item "$env:LOCALAPPDATA\Microsoft\Windows\Explorer\thumbcache_*.db" -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\Google\Chrome\User Data\Default\Cache\*" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\Microsoft\Edge\User Data\Default\Cache\*" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\BraveSoftware\Brave-Browser\User Data\Default\Cache\*" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\Mozilla\Firefox\Profiles\*\cache2\*" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\LibreWolf\Profiles\*\cache2\*" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\Opera Software\Opera Stable\Cache\*" -Recurse -Force -ErrorAction SilentlyContinue; Write-Output 'Caches navigateurs (Chrome, Edge, Brave, Firefox, LibreWolf, Opera) et miniatures nettoyés.'"#,
    )
}

pub fn desinstaller_bloatware(motif: &str, nom: &str) -> String {
    let script = format!(
        "$pkgs = Get-AppxPackage -AllUsers '{0}'; if ($pkgs) {{ $pkgs | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; Get-AppxProvisionedPackage -Online | Where-Object DisplayName -like '{0}' | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Out-Null; Write-Output 'Application {1} désinstallée avec succès.' }} else {{ Write-Output 'Application {1} déjà absente du système.' }}",
        motif, nom
    );
    executer_powershell(&script)
}

pub fn appliquer_dns_reseau(primaire: &str, secondaire: &str) -> String {
    let p = primaire.trim();
    let s = secondaire.trim();
    if p.is_empty() {
        return "Veuillez saisir une adresse DNS primaire valide.".to_string();
    }
    let script = if s.is_empty() {
        format!(
            "$ifaces = Get-NetAdapter | Where-Object {{ $_.Status -eq 'Up' }}; foreach ($i in $ifaces) {{ Set-DnsClientServerAddress -InterfaceIndex $i.ifIndex -ServerAddresses ('{0}') }}; ipconfig /flushdns | Out-Null; Write-Output 'DNS primaire {0} appliqué sur toutes les interfaces actives.'",
            p
        )
    } else {
        format!(
            "$ifaces = Get-NetAdapter | Where-Object {{ $_.Status -eq 'Up' }}; foreach ($i in $ifaces) {{ Set-DnsClientServerAddress -InterfaceIndex $i.ifIndex -ServerAddresses ('{0}','{1}') }}; ipconfig /flushdns | Out-Null; Write-Output 'DNS appliqué : Primaire {0} | Secondaire {1} (cache DNS vidé).'",
            p, s
        )
    };
    executer_powershell(&script)
}

pub fn reinitialiser_dns_dhcp() -> String {
    executer_powershell(
        "$ifaces = Get-NetAdapter | Where-Object { $_.Status -eq 'Up' }; foreach ($i in $ifaces) { Set-DnsClientServerAddress -InterfaceIndex $i.ifIndex -ResetServerAddresses }; ipconfig /flushdns | Out-Null; Write-Output 'DNS automatique (DHCP) restauré sur les interfaces actives.'",
    )
}

pub fn redemarrer_windows_maintenant() {
    let _ = Command::new("shutdown")
        .args(["/r", "/t", "3"])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

pub fn executer_action(id: &str) -> String {
    match id {
        "vider_corbeille" => executer_powershell(
            "Clear-RecycleBin -Force -ErrorAction SilentlyContinue; Write-Output 'Corbeille vidée avec succès.'",
        ),
        "nettoyer_temp" => {
            let mut supprimes = 0usize;
            if let Ok(temp_user) = std::env::var("TEMP") {
                supprimes += vider_dossier(PathBuf::from(temp_user));
            }
            supprimes += vider_dossier(PathBuf::from(r"C:\Windows\Temp"));
            supprimes += vider_dossier(PathBuf::from(r"C:\Windows\Prefetch"));
            format!("Nettoyage Temp, %TEMP% et Prefetch terminé : {} éléments supprimés.", supprimes)
        }
        "vider_dns" => executer_cmd("ipconfig", &["/flushdns"]),
        "nettoyer_wu_cache" => executer_powershell(
            r"Stop-Service -Name wuauserv -Force -ErrorAction SilentlyContinue; Remove-Item 'C:\Windows\SoftwareDistribution\Download\*' -Recurse -Force -ErrorAction SilentlyContinue; Start-Service -Name wuauserv -ErrorAction SilentlyContinue; Write-Output 'Cache Windows Update purgé.'",
        ),
        "nettoyer_windows_old" => executer_powershell(
            r"if (Test-Path 'C:\Windows.old') { takeown /F 'C:\Windows.old' /R /D Y | Out-Null; icacls 'C:\Windows.old' /grant Administrators:F /T /Q | Out-Null; Remove-Item 'C:\Windows.old' -Recurse -Force -ErrorAction SilentlyContinue; Write-Output 'Dossier Windows.old supprimé.' } else { Write-Output 'Aucun dossier Windows.old trouvé.' }",
        ),
        "nettoyer_navigateurs_miniatures" => nettoyer_caches_navigateurs_direct(),
        "planifier_nettoyage_hebdo" => executer_powershell(
            r"$action = New-ScheduledTaskAction -Execute 'cmd.exe' -Argument '/c del /q /f /s %TEMP%\* & del /q /f /s C:\Windows\Temp\*'; $trigger = New-ScheduledTaskTrigger -Weekly -DaysOfSunday -At 10am; Register-ScheduledTask -TaskName 'LullaDeck_NettoyageHebdo' -Action $action -Trigger $trigger -RunLevel Highest -Force | Out-Null; Write-Output 'Tâche hebdomadaire LullaDeck_NettoyageHebdo programmée (Dimanche 10h00).'",
        ),
        "annuler_nettoyage_hebdo" => executer_powershell(
            "Unregister-ScheduledTask -TaskName 'LullaDeck_NettoyageHebdo' -Confirm:$false -ErrorAction SilentlyContinue; Write-Output 'Tâche hebdomadaire LullaDeck_NettoyageHebdo supprimée.'",
        ),
        "dism_check" => executer_cmd("dism", &["/Online", "/Cleanup-Image", "/CheckHealth"]),
        "redemarrer_explorer" => executer_powershell(
            "Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Start-Process explorer.exe; Write-Output 'Explorateur Windows redémarré.'",
        ),
        "sfc_scannow" => executer_cmd("sfc", &["/scannow"]),
        "dism_restore" => executer_cmd("dism", &["/Online", "/Cleanup-Image", "/RestoreHealth"]),
        "reset_reseau_complet" => {
            let a = executer_cmd("netsh", &["winsock", "reset"]);
            let b = executer_cmd("netsh", &["int", "ip", "reset"]);
            format!("{}\n{}", a, b)
        }
        "reparer_store_icones" => executer_powershell(
            r#"Get-AppXPackage -AllUsers *WindowsStore* | Foreach {Add-AppxPackage -DisableDevelopmentMode -Register "$($_.InstallLocation)\AppXManifest.xml" -ErrorAction SilentlyContinue}; Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\IconCache.db" -Force -ErrorAction SilentlyContinue; Start-Process explorer.exe; Write-Output 'Windows Store ré-enregistré et cache icônes reconstruit.'"#,
        ),
        "reparer_wmi_registre" => executer_powershell(
            r#"$v = winmgmt /verifyrepository; $dir = "$env:USERPROFILE\Desktop\LullaDeck_Registry_Backup"; New-Item -Path $dir -ItemType Directory -Force | Out-Null; reg export HKCU "$dir\HKCU.reg" /y | Out-Null; Write-Output ($v -join ' '); Write-Output "Sauvegarde registre exportée vers $dir""#,
        ),
        "theme_windows_sombre" => executer_powershell(
            r"$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'; Set-ItemProperty -Path $p -Name AppsUseLightTheme -Value 0; Set-ItemProperty -Path $p -Name SystemUsesLightTheme -Value 0; Write-Output 'Mode Sombre Windows activé.'",
        ),
        "theme_windows_clair" => executer_powershell(
            r"$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'; Set-ItemProperty -Path $p -Name AppsUseLightTheme -Value 1; Set-ItemProperty -Path $p -Name SystemUsesLightTheme -Value 1; Write-Output 'Mode Clair Windows restauré.'",
        ),
        "afficher_extensions_cachees" => executer_powershell(
            r"$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'; Set-ItemProperty -Path $p -Name HideFileExt -Value 0; Write-Output 'Extensions de fichiers désormais visibles.'",
        ),
        "masquer_extensions_cachees" => executer_powershell(
            r"$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'; Set-ItemProperty -Path $p -Name HideFileExt -Value 1; Write-Output 'Extensions de fichiers masquées (marche arrière).'",
        ),
        "desactiver_telemetrie" => executer_powershell(
            r"Stop-Service -Name DiagTrack -Force -ErrorAction SilentlyContinue; Set-Service -Name DiagTrack -StartupType Disabled -ErrorAction SilentlyContinue; New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' -Force | Out-Null; Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' -Name AllowTelemetry -Value 0; Write-Output 'Télémétrie et service DiagTrack désactivés.'",
        ),
        "reactiver_telemetrie" => executer_powershell(
            r"Set-Service -Name DiagTrack -StartupType Automatic -ErrorAction SilentlyContinue; Start-Service -Name DiagTrack -ErrorAction SilentlyContinue; Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' -Name AllowTelemetry -ErrorAction SilentlyContinue; Write-Output 'Télémétrie et service DiagTrack réactivés (marche arrière).'",
        ),
        "desactiver_apps_arriere_plan" => executer_powershell(
            r"New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications' -Force | Out-Null; Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications' -Name GlobalUserDisabled -Value 1; Write-Output 'Applications en arrière-plan désactivées.'",
        ),
        "reactiver_apps_arriere_plan" => executer_powershell(
            r"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications' -Name GlobalUserDisabled -Value 0 -ErrorAction SilentlyContinue; Write-Output 'Applications en arrière-plan réactivées (marche arrière).'",
        ),
        "plan_ultime" => executer_powershell(
            "$out = powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61; powercfg /setactive e9a42b02-d5df-448d-aa00-03f14749eb61; Write-Output 'Plan Performances Optimales activé.'",
        ),
        "plan_equilibre" => executer_cmd("powercfg", &["/setactive", "381b4222-f694-41f0-9685-ff5bb260df2e"]),
        "clic_droit_rapide" => executer_powershell(
            r"$p = 'HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32'; New-Item -Path $p -Force | Out-Null; Set-ItemProperty -Path $p -Name '(Default)' -Value ''; Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Start-Process explorer.exe; Write-Output 'Menu clic droit classique rapide activé.'",
        ),
        "clic_droit_win11" => executer_powershell(
            r"Remove-Item -Path 'HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}' -Recurse -Force -ErrorAction SilentlyContinue; Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Start-Process explorer.exe; Write-Output 'Menu clic droit Windows 11 moderne restauré (marche arrière).'",
        ),
        "retirer_meteo_cortana" => executer_powershell(
            r"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Feeds' -Name ShellFeedsTaskbarViewMode -Value 2 -ErrorAction SilentlyContinue; New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' -Force | Out-Null; Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' -Name AllowCortana -Value 0; Write-Output 'Widget Météo masqué et Cortana désactivé.'",
        ),
        "restaurer_meteo_cortana" => executer_powershell(
            r"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Feeds' -Name ShellFeedsTaskbarViewMode -Value 0 -ErrorAction SilentlyContinue; Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' -Name AllowCortana -ErrorAction SilentlyContinue; Write-Output 'Widget Météo et Cortana restaurés (marche arrière).'",
        ),
        "defender_desactiver_cloud" => executer_powershell(
            "Set-MpPreference -MAPSReporting Disabled -SubmitSamplesConsent NeverSend -ErrorAction Stop; Write-Output 'Envoi Cloud et échantillons Windows Defender désactivés.'",
        ),
        "defender_reactiver_cloud" => executer_powershell(
            "Set-MpPreference -MAPSReporting Advanced -SubmitSamplesConsent SendSafeSamples -ErrorAction Stop; Write-Output 'Envoi Cloud Windows Defender réactivé (marche arrière).'",
        ),
        "defender_desactiver_temps_reel" => executer_powershell(
            "Set-MpPreference -DisableRealtimeMonitoring $true -DisableBehaviorMonitoring $true -ErrorAction Stop; Write-Output 'Protection temps réel et comportementale Defender désactivée.'",
        ),
        "defender_reactiver_temps_reel" => executer_powershell(
            "Set-MpPreference -DisableRealtimeMonitoring $false -DisableBehaviorMonitoring $false -ErrorAction Stop; Write-Output 'Protection temps réel et comportementale Defender réactivée (marche arrière).'",
        ),
        "point_restauration" => executer_powershell(
            "Checkpoint-Computer -Description 'LullaDeck_Securite' -RestorePointType 'MODIFY_SETTINGS' -ErrorAction Stop; Write-Output 'Point de restauration système créé.'",
        ),
        "bloquer_historique_activites" => executer_powershell(
            r"New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo' -Force | Out-Null; Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo' -Name Enabled -Value 0; New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' -Force | Out-Null; Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' -Name EnableActivityFeed -Value 0; Write-Output 'Identifiant publicitaire et historique d'activités bloqués.'",
        ),
        "reactiver_historique_activites" => executer_powershell(
            r"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo' -Name Enabled -Value 1 -ErrorAction SilentlyContinue; Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' -Name EnableActivityFeed -ErrorAction SilentlyContinue; Write-Output 'Historique d'activités et pub ID réactivés (marche arrière).'",
        ),
        "durcir_uac_autorun" => executer_powershell(
            r"New-Item -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer' -Force | Out-Null; Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer' -Name NoDriveTypeAutoRun -Value 255; Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' -Name EnableLUA -Value 1; Write-Output 'AutoRun USB bloqué (255) et UAC actif vérifié.'",
        ),
        "restaurer_autorun" => executer_powershell(
            r"Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer' -Name NoDriveTypeAutoRun -ErrorAction SilentlyContinue; Write-Output 'AutoRun Windows restauré par défaut (marche arrière).'",
        ),
        "tester_ping_latence" => executer_powershell(
            r#"$p1 = Test-Connection -ComputerName 1.1.1.1 -Count 2 -ErrorAction SilentlyContinue | Measure-Object ResponseTime -Average; $p2 = Test-Connection -ComputerName 8.8.8.8 -Count 2 -ErrorAction SilentlyContinue | Measure-Object ResponseTime -Average; Write-Output ("Ping Cloudflare (1.1.1.1) : " + [math]::Round($p1.Average, 1) + " ms | Ping Google (8.8.8.8) : " + [math]::Round($p2.Average, 1) + " ms")"#,
        ),
        "afficher_mdp_wifi" => executer_powershell(
            r#"$ssid = (netsh wlan show interfaces | Select-String 'SSID' | Where-Object { $_ -notmatch 'BSSID' } | Select-Object -First 1) -replace '.*:\s*', ''; if ([string]::IsNullOrWhiteSpace($ssid)) { Write-Output 'Aucune connexion Wi-Fi active détectée.' } else { $pwd = (netsh wlan show profile name="$ssid" key=clear | Select-String 'Contenu de la cl|Key Content') -replace '.*:\s*', ''; Write-Output "Réseau Wi-Fi : $ssid | Mot de passe : $pwd" }"#,
        ),
        _ => "Action inconnue.".to_string(),
    }
}

fn vider_dossier(chemin: PathBuf) -> usize {
    let mut compteur = 0usize;
    if let Ok(entrees) = std::fs::read_dir(chemin) {
        for entree in entrees.flatten() {
            let p = entree.path();
            let ok = if p.is_dir() {
                std::fs::remove_dir_all(&p).is_ok()
            } else {
                std::fs::remove_file(&p).is_ok()
            };
            if ok {
                compteur += 1;
            }
        }
    }
    compteur
}

fn executer_cmd(programme: &str, args: &[&str]) -> String {
    match Command::new(programme)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).replace('\0', "");
            let stderr = String::from_utf8_lossy(&out.stderr).replace('\0', "");
            let texte = format!("{}\n{}", stdout.trim(), stderr.trim());
            let propre = texte.trim().to_string();
            if propre.is_empty() {
                format!("Commande {} terminée (code {:?}).", programme, out.status.code())
            } else {
                propre
            }
        }
        Err(e) => format!("Erreur exécution {} : {}", programme, e),
    }
}

fn executer_powershell(script: &str) -> String {
    executer_cmd(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script],
    )
}
'@

# 10. src/i18n.rs
Write-FileUtf8 "src/i18n.rs" @'
pub struct TextesUi {
    pub app_titre: &'static str,
    pub nav_accueil: &'static str,
    pub nav_nettoyage: &'static str,
    pub nav_reparation: &'static str,
    pub nav_services: &'static str,
    pub nav_systeme: &'static str,
    pub nav_optimisation: &'static str,
    pub nav_securite: &'static str,
    pub nav_reseau: &'static str,
    pub nav_parametres: &'static str,
    pub statut_admin: &'static str,
    pub statut_standard: &'static str,
    pub bouton_admin: &'static str,
    pub badge_gratuit: &'static str,
    pub badge_pro: &'static str,
    pub bouton_debloquer_pro: &'static str,
    pub titre_console: &'static str,
    pub bouton_effacer_console: &'static str,
    pub titre_express: &'static str,
    pub bouton_lancer_express: &'static str,
    pub titre_bloatware: &'static str,
    pub bouton_desinstaller: &'static str,
    pub titre_dns: &'static str,
    pub bouton_appliquer_dns: &'static str,
    pub bouton_dhcp_dns: &'static str,
}

pub fn textes_pour_langue(code: &str) -> TextesUi {
    match code {
        "en" => TextesUi {
            app_titre: "LullaDeck",
            nav_accueil: "Overview",
            nav_nettoyage: "Cleanup",
            nav_reparation: "Repair",
            nav_services: "Services",
            nav_systeme: "System Info",
            nav_optimisation: "Optimization",
            nav_securite: "Security",
            nav_reseau: "Network",
            nav_parametres: "Settings",
            statut_admin: "Administrator",
            statut_standard: "Standard User",
            bouton_admin: "Run as Administrator",
            badge_gratuit: "FREE",
            badge_pro: "PRO",
            bouton_debloquer_pro: "Unlock PRO",
            titre_console: "Execution Log",
            bouton_effacer_console: "Clear Log",
            titre_express: "Express Maintenance",
            bouton_lancer_express: "Run Selected",
            titre_bloatware: "Preinstalled Apps",
            bouton_desinstaller: "Remove",
            titre_dns: "DNS Configuration",
            bouton_appliquer_dns: "Apply DNS",
            bouton_dhcp_dns: "Reset to DHCP",
        },
        "es" => TextesUi {
            app_titre: "LullaDeck",
            nav_accueil: "Inicio",
            nav_nettoyage: "Limpieza",
            nav_reparation: "Reparación",
            nav_services: "Servicios",
            nav_systeme: "Sistema",
            nav_optimisation: "Optimización",
            nav_securite: "Seguridad",
            nav_reseau: "Red",
            nav_parametres: "Ajustes",
            statut_admin: "Administrador",
            statut_standard: "Usuario Estándar",
            bouton_admin: "Ejecutar como Administrador",
            badge_gratuit: "GRATIS",
            badge_pro: "PRO",
            bouton_debloquer_pro: "Activar PRO",
            titre_console: "Registro de Ejecución",
            bouton_effacer_console: "Limpiar",
            titre_express: "Mantenimiento Exprés",
            bouton_lancer_express: "Ejecutar Selección",
            titre_bloatware: "Aplicaciones Preinstaladas",
            bouton_desinstaller: "Desinstalar",
            titre_dns: "Configuración DNS",
            bouton_appliquer_dns: "Aplicar DNS",
            bouton_dhcp_dns: "Restaurar DHCP",
        },
        "mg" => TextesUi {
            app_titre: "LullaDeck",
            nav_accueil: "Fandraisana",
            nav_nettoyage: "Fanadiovana",
            nav_reparation: "Fanamboarana",
            nav_services: "Serivisy",
            nav_systeme: "Momba ny PC",
            nav_optimisation: "Fanatsarana",
            nav_securite: "Fiarovana",
            nav_reseau: "Tambajotra",
            nav_parametres: "Fikirana",
            statut_admin: "Administrateur",
            statut_standard: "Mpampiasa Tsotra",
            bouton_admin: "Alefaso Administrateur",
            badge_gratuit: "MAIMAIMPOANA",
            badge_pro: "PRO",
            bouton_debloquer_pro: "Sokafy PRO",
            titre_console: "Tati-panatanterahana",
            bouton_effacer_console: "Fafao",
            titre_express: "Fikojakojana Haingana",
            bouton_lancer_express: "Alefaso ny Voafidy",
            titre_bloatware: "Rindran'asa Efa Nisy",
            bouton_desinstaller: "Esory",
            titre_dns: "Fikirana DNS",
            bouton_appliquer_dns: "Ampiharo DNS",
            bouton_dhcp_dns: "Avereno DHCP",
        },
        _ => TextesUi {
            app_titre: "LullaDeck",
            nav_accueil: "Accueil",
            nav_nettoyage: "Nettoyage",
            nav_reparation: "Réparation",
            nav_services: "Services",
            nav_systeme: "Système",
            nav_optimisation: "Optimisation",
            nav_securite: "Sécurité",
            nav_reseau: "Réseau",
            nav_parametres: "Paramètres",
            statut_admin: "Administrateur",
            statut_standard: "Utilisateur standard",
            bouton_admin: "Passer en Administrateur",
            badge_gratuit: "GRATUIT",
            badge_pro: "PRO",
            bouton_debloquer_pro: "Activer PRO",
            titre_console: "Journal d'exécution",
            bouton_effacer_console: "Effacer",
            titre_express: "Maintenance Express",
            bouton_lancer_express: "Lancer la sélection",
            titre_bloatware: "Applications préinstallées",
            bouton_desinstaller: "Désinstaller",
            titre_dns: "Configuration DNS",
            bouton_appliquer_dns: "Appliquer le DNS",
            bouton_dhcp_dns: "Repasser en DHCP",
        },
    }
}
'@

# 11. src/main.rs (compatible egui 0.28.1 : Frame::none(), Margin f32, Rounding, fit_to_exact_size, sans conflit d'emprunt)
Write-FileUtf8 "src/main.rs" @'
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod admin;
mod i18n;
mod services;
mod session;
mod systeme;
mod theme;

use actions::{
    appliquer_dns_reseau, catalogue_actions, desinstaller_bloatware, detecter_navigateurs_ouverts,
    executer_action, fermer_navigateurs_et_nettoyer, liste_bloatwares,
    redemarrer_windows_maintenant, reinitialiser_dns_dhcp, CategorieAction, CarteAction,
};
use admin::{
    configurer_lancement_windows, est_administrateur, ouvrir_lien_externe,
    relancer_en_administrateur,
};
use eframe::egui::{self, Color32, Frame, RichText, Rounding, ScrollArea, Stroke, Vec2};
use i18n::textes_pour_langue;
use services::{
    appliquer_profil_services, basculer_programme_demarrage, changer_etat_service,
    changer_mode_demarrage, lister_programmes_demarrage, lister_services, InfoService,
    ProgrammeDemarrage,
};
use session::{
    activer_licence_pour_machine, charger_session, exporter_configuration_bureau,
    obtenir_empreinte_machine, reinitialiser_session, sauvegarder_session, verifier_cle_pro,
    DonneesSession,
};
use systeme::{collecter_infos_systeme, InfosSysteme};
use theme::{
    appliquer_style_complet, charger_icone_fenetre, couleur_accent_depuis_code,
    installer_polices_pro, GestionnaireTextures, ModeTheme, StylePolice,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum OngletActif {
    Accueil,
    Nettoyage,
    Reparation,
    Services,
    Systeme,
    Optimisation,
    Securite,
    Reseau,
    Parametres,
}

struct LullaDeckApp {
    onglet: OngletActif,
    session: DonneesSession,
    est_admin: bool,
    empreinte_pc: String,
    textures: GestionnaireTextures,
    journal: Vec<String>,
    cle_saisie: String,
    message_licence: String,
    afficher_modale_pro: bool,
    afficher_modale_merci: bool,
    confirmation_action: Option<CarteAction>,
    confirmation_navigateurs_ouverte: bool,
    navigateurs_detectes: Vec<String>,
    confirmation_redemarrage: Option<String>,
    infos_systeme: Option<InfosSysteme>,
    services_liste: Vec<InfoService>,
    filtre_service: String,
    programmes_demarrage: Vec<ProgrammeDemarrage>,
    dns_primaire: String,
    dns_secondaire: String,
    style_police_courant: StylePolice,
    theme_sombre_courant: bool,
}

impl LullaDeckApp {
    fn nouveau(cc: &eframe::CreationContext<'_>) -> Self {
        let session = charger_session();
        let est_admin = est_administrateur();
        let empreinte_pc = obtenir_empreinte_machine();
        let style_police_courant = StylePolice::depuis_code(&session.style_police);
        let theme_sombre_courant = ModeTheme::depuis_code(&session.mode_theme).est_sombre_effectif();

        installer_polices_pro(&cc.egui_ctx, style_police_courant);
        appliquer_style_complet(
            &cc.egui_ctx,
            theme_sombre_courant,
            &session.couleur_accent,
            session.echelle_police,
            session.mode_compact,
        );

        let mut app = Self {
            onglet: OngletActif::Accueil,
            session,
            est_admin,
            empreinte_pc,
            textures: GestionnaireTextures::nouveau(),
            journal: vec![
                "LullaDeck v3.5.2 initialisé. Prêt pour la maintenance système.".to_string(),
            ],
            cle_saisie: String::new(),
            message_licence: String::new(),
            afficher_modale_pro: false,
            afficher_modale_merci: false,
            confirmation_action: None,
            confirmation_navigateurs_ouverte: false,
            navigateurs_detectes: Vec::new(),
            confirmation_redemarrage: None,
            infos_systeme: None,
            services_liste: Vec::new(),
            filtre_service: String::new(),
            programmes_demarrage: Vec::new(),
            dns_primaire: "1.1.1.1".to_string(),
            dns_secondaire: "1.0.0.1".to_string(),
            style_police_courant,
            theme_sombre_courant,
        };
        app.rafraichir_infos_systeme();
        app
    }

    fn log(&mut self, ligne: impl Into<String>) {
        self.journal.push(ligne.into());
        if self.journal.len() > 250 {
            let surplus = self.journal.len() - 250;
            self.journal.drain(0..surplus);
        }
    }

    fn rafraichir_infos_systeme(&mut self) {
        self.infos_systeme = Some(collecter_infos_systeme());
    }

    fn charger_services_et_demarrage(&mut self) {
        self.services_liste = lister_services();
        self.programmes_demarrage = lister_programmes_demarrage();
    }

    fn synchroniser_apparence(&mut self, ctx: &egui::Context) {
        let police_cible = StylePolice::depuis_code(&self.session.style_police);
        if police_cible != self.style_police_courant {
            installer_polices_pro(ctx, police_cible);
            self.textures.liberer_tout();
            self.style_police_courant = police_cible;
        }
        let sombre = ModeTheme::depuis_code(&self.session.mode_theme).est_sombre_effectif();
        self.theme_sombre_courant = sombre;
        appliquer_style_complet(
            ctx,
            sombre,
            &self.session.couleur_accent,
            self.session.echelle_police,
            self.session.mode_compact,
        );
        sauvegarder_session(&self.session);
    }

    fn demander_execution_action(&mut self, carte: CarteAction) {
        if carte.est_pro && !self.session.est_pro {
            self.afficher_modale_pro = true;
            return;
        }
        if carte.id == "nettoyer_navigateurs_miniatures" {
            let ouverts = detecter_navigateurs_ouverts();
            if !ouverts.is_empty() {
                self.navigateurs_detectes = ouverts;
                self.confirmation_navigateurs_ouverte = true;
                return;
            }
        }
        self.confirmation_action = Some(carte);
    }

    fn executer_carte_confirmee(&mut self, carte: &CarteAction) {
        if self.session.point_restauration_auto && carte.id != "point_restauration" {
            let _ = executer_action("point_restauration");
            self.log("Point de restauration automatique créé avant action.");
        }
        let resultat = executer_action(carte.id);
        self.log(format!("[{}] {}", carte.titre, resultat));
        if carte.demande_redemarrage {
            self.confirmation_redemarrage = Some(carte.titre.to_string());
        }
    }

    fn cadre_panneau(&self, _accent: Color32) -> Frame {
        let fond = if self.theme_sombre_courant {
            Color32::from_rgb(22, 26, 46)
        } else {
            Color32::from_rgb(255, 255, 255)
        };
        let bord = if self.theme_sombre_courant {
            Color32::from_rgb(45, 53, 86)
        } else {
            Color32::from_rgb(212, 220, 234)
        };
        Frame::none()
            .fill(fond)
            .stroke(Stroke::new(1.0, bord))
            .rounding(Rounding::same(6.0))
            .inner_margin(egui::Margin::same(12.0))
    }

    fn afficher_image_nette(
        &mut self,
        ui: &mut egui::Ui,
        nom_fichier: &str,
        taille_max: Vec2,
    ) {
        if let Some(handle) = self.textures.obtenir(ui.ctx(), nom_fichier) {
            let nat = handle.size_vec2();
            let ratio = if nat.x > 0.0 && nat.y > 0.0 {
                (taille_max.x / nat.x).min(taille_max.y / nat.y).min(1.0)
            } else {
                1.0
            };
            let dims = if nat.x > 0.0 && nat.y > 0.0 {
                vec2_clamp(Vec2::new(nat.x * ratio, nat.y * ratio), taille_max)
            } else {
                taille_max
            };
            ui.add(egui::Image::new(handle).fit_to_exact_size(dims));
        }
    }

    fn afficher_barre_laterale(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let txt = textes_pour_langue(&self.session.langue);
        let violet_nuit = Color32::from_rgb(24, 22, 48);
        let texte_clair = Color32::from_rgb(236, 240, 250);
        let texte_attenue = Color32::from_rgb(166, 175, 204);

        Frame::none()
            .fill(violet_nuit)
            .inner_margin(egui::Margin::symmetric(10.0, 12.0))
            .show(ui, |ui| {
                ui.set_min_width(196.0);
                ui.set_max_width(210.0);

                ui.horizontal(|ui| {
                    self.afficher_image_nette(ui, "logo.png", Vec2::splat(34.0));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(txt.app_titre).strong().size(16.0).color(texte_clair));
                        let tier_txt = if self.session.est_pro {
                            txt.badge_pro
                        } else {
                            txt.badge_gratuit
                        };
                        let tier_col = if self.session.est_pro {
                            Color32::from_rgb(212, 175, 55)
                        } else {
                            Color32::from_rgb(0, 180, 216)
                        };
                        ui.label(RichText::new(format!("v3.5.2 · {}", tier_txt)).size(11.5).color(tier_col));
                    });
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);

                let entrees: &[(OngletActif, &str, &str)] = &[
                    (OngletActif::Accueil, txt.nav_accueil, "cat_accueil.png"),
                    (OngletActif::Nettoyage, txt.nav_nettoyage, "cat_nettoyage.png"),
                    (OngletActif::Reparation, txt.nav_reparation, "cat_reparation.png"),
                    (OngletActif::Services, txt.nav_services, "cat_services.png"),
                    (OngletActif::Systeme, txt.nav_systeme, "cat_systeme.png"),
                    (OngletActif::Optimisation, txt.nav_optimisation, "cat_optimisation.png"),
                    (OngletActif::Securite, txt.nav_securite, "cat_securite.png"),
                    (OngletActif::Reseau, txt.nav_reseau, "cat_reseau.png"),
                    (OngletActif::Parametres, txt.nav_parametres, "cat_parametres.png"),
                ];

                for &(cible, libelle, icone) in entrees {
                    let actif = self.onglet == cible;
                    let bg = if actif {
                        accent
                    } else {
                        Color32::TRANSPARENT
                    };
                    let fg = if actif {
                        Color32::WHITE
                    } else {
                        texte_clair
                    };

                    let resp = Frame::none()
                        .fill(bg)
                        .rounding(Rounding::same(5.0))
                        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                        .show(ui, |ui| {
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                self.afficher_image_nette(ui, icone, Vec2::splat(20.0));
                                ui.add_space(8.0);
                                ui.label(RichText::new(libelle).size(13.5).strong().color(fg));
                            });
                        })
                        .response
                        .interact(egui::Sense::click());

                    if resp.hovered() && !actif {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        self.onglet = cible;
                        match cible {
                            OngletActif::Systeme => self.rafraichir_infos_systeme(),
                            OngletActif::Services => {
                                if self.services_liste.is_empty() {
                                    self.charger_services_et_demarrage();
                                }
                            }
                            _ => {}
                        }
                    }
                    ui.add_space(2.0);
                }

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                let admin_label = if self.est_admin {
                    txt.statut_admin
                } else {
                    txt.statut_standard
                };
                let admin_col = if self.est_admin {
                    Color32::from_rgb(74, 222, 128)
                } else {
                    texte_attenue
                };
                ui.label(RichText::new(admin_label).size(11.5).color(admin_col));

                if !self.est_admin {
                    ui.add_space(4.0);
                    if ui.button(txt.bouton_admin).clicked() {
                        if relancer_en_administrateur() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        } else {
                            self.log("Impossible d'élever les privilèges administrateur.");
                        }
                    }
                }

                if !self.session.est_pro {
                    ui.add_space(6.0);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(txt.bouton_debloquer_pro)
                                    .strong()
                                    .color(Color32::from_rgb(24, 22, 48)),
                            )
                            .fill(Color32::from_rgb(212, 175, 55)),
                        )
                        .clicked()
                    {
                        self.afficher_modale_pro = true;
                    }
                }
            });
    }

    fn afficher_carte_action(&mut self, ui: &mut egui::Ui, carte: &CarteAction, accent: Color32) {
        let verrouille = carte.est_pro && !self.session.est_pro;
        self.cadre_panneau(accent).show(ui, |ui| {
            ui.horizontal(|ui| {
                self.afficher_image_nette(ui, carte.icone, Vec2::splat(30.0));
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(carte.titre).strong().size(14.5));
                        if carte.est_pro {
                            ui.label(
                                RichText::new("PRO")
                                    .small()
                                    .strong()
                                    .color(Color32::from_rgb(212, 175, 55)),
                            );
                        }
                        if carte.demande_redemarrage {
                            ui.label(
                                RichText::new("Redémarrage")
                                    .small()
                                    .color(Color32::from_rgb(245, 158, 11)),
                            );
                        }
                    });
                    ui.label(RichText::new(carte.description).size(12.5).weak());
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let btn_texte = if verrouille {
                            "Débloquer PRO"
                        } else {
                            "Exécuter"
                        };
                        if ui
                            .add(egui::Button::new(btn_texte).fill(accent))
                            .clicked()
                        {
                            self.demander_execution_action(carte.clone());
                        }
                        if let Some(id_annul) = carte.id_annulation {
                            if !carte.libelle_annulation.is_empty()
                                && ui.button(carte.libelle_annulation).clicked()
                            {
                                if carte.est_pro && !self.session.est_pro {
                                    self.afficher_modale_pro = true;
                                } else {
                                    let res = executer_action(id_annul);
                                    self.log(format!("[Annulation] {}", res));
                                }
                            }
                        }
                    });
                });
            });
        });
        ui.add_space(6.0);
    }

    fn afficher_categorie(&mut self, ui: &mut egui::Ui, cat: CategorieAction, titre: &str, accent: Color32) {
        ui.label(RichText::new(titre).heading().size(18.0));
        ui.add_space(8.0);
        let actions: Vec<CarteAction> = catalogue_actions()
            .into_iter()
            .filter(|a| a.categorie == cat)
            .collect();
        for carte in actions {
            self.afficher_carte_action(ui, &carte, accent);
        }
    }

    fn afficher_accueil(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let txt = textes_pour_langue(&self.session.langue);

        ui.horizontal(|ui| {
            self.afficher_image_nette(ui, "logo_512.png", Vec2::splat(64.0));
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("LullaDeck · Tableau de maintenance").heading().size(20.0));
                ui.label(
                    RichText::new("Outil Windows fermé, clair et direct pour l'entretien, la réparation et la sécurité.")
                        .weak(),
                );
            });
        });

        ui.add_space(12.0);

        ui.columns(4, |cols| {
            let raccourcis: &[(usize, &str, &str, CategorieAction)] = &[
                (0, "Nettoyer", "action_clean.png", CategorieAction::Nettoyage),
                (1, "Réparer", "action_repair.png", CategorieAction::Reparation),
                (2, "Booster", "action_boost.png", CategorieAction::Optimisation),
                (3, "Diagnostic", "action_diag.png", CategorieAction::Reseau),
            ];
            for &(idx, label, img, cat) in raccourcis {
                cols[idx].vertical_centered(|ui| {
                    self.cadre_panneau(accent).show(ui, |ui| {
                        self.afficher_image_nette(ui, img, Vec2::splat(44.0));
                        ui.add_space(6.0);
                        if ui.button(label).clicked() {
                            self.onglet = match cat {
                                CategorieAction::Nettoyage => OngletActif::Nettoyage,
                                CategorieAction::Reparation => OngletActif::Reparation,
                                CategorieAction::Optimisation => OngletActif::Optimisation,
                                _ => OngletActif::Reseau,
                            };
                        }
                    });
                });
            }
        });

        ui.add_space(12.0);

        self.cadre_panneau(accent).show(ui, |ui| {
            ui.label(RichText::new(txt.titre_express).strong().size(15.0));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if ui.checkbox(&mut self.session.express_corbeille, "Corbeille").changed() {
                    sauvegarder_session(&self.session);
                }
                if ui.checkbox(&mut self.session.express_temp, "Fichiers temporaires").changed() {
                    sauvegarder_session(&self.session);
                }
                if ui.checkbox(&mut self.session.express_dns, "Cache DNS").changed() {
                    sauvegarder_session(&self.session);
                }
                if ui
                    .checkbox(&mut self.session.express_navigateurs, "Caches navigateurs (PRO)")
                    .changed()
                {
                    sauvegarder_session(&self.session);
                }
            });
            ui.add_space(8.0);
            if ui.add(egui::Button::new(txt.bouton_lancer_express).fill(accent)).clicked() {
                if self.session.express_corbeille {
                    let r = executer_action("vider_corbeille");
                    self.log(format!("[Express · Corbeille] {}", r));
                }
                if self.session.express_temp {
                    let r = executer_action("nettoyer_temp");
                    self.log(format!("[Express · Temp] {}", r));
                }
                if self.session.express_dns {
                    let r = executer_action("vider_dns");
                    self.log(format!("[Express · DNS] {}", r));
                }
                if self.session.express_navigateurs {
                    if self.session.est_pro {
                        let r = executer_action("nettoyer_navigateurs_miniatures");
                        self.log(format!("[Express · Navigateurs] {}", r));
                    } else {
                        self.afficher_modale_pro = true;
                    }
                }
            }
        });

        ui.add_space(10.0);

        let resume_sys = self.infos_systeme.as_ref().map(|info| {
            format!(
                "CPU : {:.1}% ({} cœurs) · RAM : {:.1} / {:.1} Go ({:.0}%)",
                info.cpu_charge_pct,
                info.cpu_coeurs,
                info.ram_utilisee_go,
                info.ram_totale_go,
                info.ram_pct
            )
        });
        if let Some(resume) = resume_sys {
            let mut actualiser = false;
            self.cadre_panneau(accent).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("État système").strong().size(15.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Actualiser").clicked() {
                            actualiser = true;
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(resume);
            });
            if actualiser {
                self.rafraichir_infos_systeme();
            }
        }
    }

    fn afficher_nettoyage(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let txt = textes_pour_langue(&self.session.langue);
        self.afficher_categorie(ui, CategorieAction::Nettoyage, txt.nav_nettoyage, accent);

        ui.add_space(8.0);
        self.cadre_panneau(accent).show(ui, |ui| {
            ui.label(RichText::new(txt.titre_bloatware).strong().size(15.0));
            ui.add_space(6.0);
            for app_item in liste_bloatwares() {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(app_item.nom_affiche).strong());
                        ui.label(RichText::new(app_item.description).small().weak());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(txt.bouton_desinstaller).clicked() {
                            if !self.session.est_pro {
                                self.afficher_modale_pro = true;
                            } else {
                                let res =
                                    desinstaller_bloatware(app_item.motif_package, app_item.nom_affiche);
                                self.log(res);
                            }
                        }
                    });
                });
                ui.separator();
            }
        });
    }

    fn afficher_services(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let txt = textes_pour_langue(&self.session.langue);
        ui.label(RichText::new(txt.nav_services).heading().size(18.0));
        ui.add_space(8.0);

        self.cadre_panneau(accent).show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Charger / Actualiser").clicked() {
                    self.charger_services_et_demarrage();
                }
                if ui.button("Profil Gaming").clicked() {
                    let r = appliquer_profil_services(true);
                    self.log(r);
                    self.charger_services_et_demarrage();
                }
                if ui.button("Profil Travail").clicked() {
                    let r = appliquer_profil_services(false);
                    self.log(r);
                    self.charger_services_et_demarrage();
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Filtrer :");
                ui.text_edit_singleline(&mut self.filtre_service);
            });
        });

        ui.add_space(8.0);

        if !self.programmes_demarrage.is_empty() {
            self.cadre_panneau(accent).show(ui, |ui| {
                ui.label(RichText::new("Programmes au démarrage").strong().size(15.0));
                ui.add_space(4.0);
                for p in self.programmes_demarrage.clone() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&p.nom).strong());
                        ui.label(RichText::new(&p.emplacement).small().weak());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Désactiver").clicked() {
                                let r = basculer_programme_demarrage(&p.nom, &p.emplacement, false);
                                self.log(r);
                            }
                            if ui.small_button("Activer").clicked() {
                                let r = basculer_programme_demarrage(&p.nom, &p.emplacement, true);
                                self.log(r);
                            }
                        });
                    });
                    ui.separator();
                }
            });
            ui.add_space(8.0);
        }

        let filtre = self.filtre_service.trim().to_lowercase();
        let services_filtres: Vec<InfoService> = self
            .services_liste
            .iter()
            .filter(|s| {
                filtre.is_empty()
                    || s.nom.to_lowercase().contains(&filtre)
                    || s.nom_affiche.to_lowercase().contains(&filtre)
            })
            .cloned()
            .collect();

        self.cadre_panneau(accent).show(ui, |ui| {
            ui.label(
                RichText::new(format!("Services Windows ({})", services_filtres.len()))
                    .strong()
                    .size(15.0),
            );
            ui.add_space(6.0);
            for srv in services_filtres.into_iter().take(80) {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&srv.nom_affiche).strong());
                        ui.label(
                            RichText::new(format!("{} · {} · {}", srv.nom, srv.etat, srv.demarrage))
                                .small()
                                .weak(),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Désactiver").clicked() {
                            let r = changer_mode_demarrage(&srv.nom, "Disabled");
                            self.log(r);
                        }
                        if ui.small_button("Manuel").clicked() {
                            let r = changer_mode_demarrage(&srv.nom, "Manual");
                            self.log(r);
                        }
                        if ui.small_button("Auto").clicked() {
                            let r = changer_mode_demarrage(&srv.nom, "Auto");
                            self.log(r);
                        }
                        if ui.small_button("Arrêter").clicked() {
                            let r = changer_etat_service(&srv.nom, false);
                            self.log(r);
                        }
                        if ui.small_button("Démarrer").clicked() {
                            let r = changer_etat_service(&srv.nom, true);
                            self.log(r);
                        }
                    });
                });
                ui.separator();
            }
        });
    }

    fn afficher_systeme(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let txt = textes_pour_langue(&self.session.langue);
        ui.horizontal(|ui| {
            ui.label(RichText::new(txt.nav_systeme).heading().size(18.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Actualiser").clicked() {
                    self.rafraichir_infos_systeme();
                }
            });
        });
        ui.add_space(8.0);

        let instantane = self.infos_systeme.as_ref().map(|info| {
            let lignes = vec![
                format!("Système : {} ({})", info.os_nom, info.architecture),
                format!("Nom d'hôte : {}", info.hote),
                format!(
                    "Processeur : {} ({} cœurs · {:.1}%)",
                    info.cpu_modele, info.cpu_coeurs, info.cpu_charge_pct
                ),
                format!(
                    "Mémoire vive : {:.2} Go / {:.2} Go ({:.1}%)",
                    info.ram_utilisee_go, info.ram_totale_go, info.ram_pct
                ),
            ];
            let disques: Vec<(String, f32)> = info
                .disques
                .iter()
                .map(|d| {
                    (
                        format!(
                            "{} ({}) — {:.1} Go libres sur {:.1} Go ({:.0}% utilisé)",
                            d.point_montage, d.nom, d.libre_go, d.total_go, d.utilise_pct
                        ),
                        (d.utilise_pct / 100.0).clamp(0.0, 1.0),
                    )
                })
                .collect();
            (lignes, disques)
        });

        if let Some((lignes, disques)) = instantane {
            self.cadre_panneau(accent).show(ui, |ui| {
                for l in lignes {
                    ui.label(l);
                }
            });

            ui.add_space(8.0);
            self.cadre_panneau(accent).show(ui, |ui| {
                ui.label(RichText::new("Stockage").strong().size(15.0));
                ui.add_space(4.0);
                for (texte_disque, prog) in disques {
                    ui.label(texte_disque);
                    ui.add(egui::ProgressBar::new(prog));
                    ui.add_space(4.0);
                }
            });
        }
    }

    fn afficher_reseau(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let txt = textes_pour_langue(&self.session.langue);
        self.afficher_categorie(ui, CategorieAction::Reseau, txt.nav_reseau, accent);

        ui.add_space(6.0);
        self.cadre_panneau(accent).show(ui, |ui| {
            ui.label(RichText::new(txt.titre_dns).strong().size(15.0));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("DNS primaire :");
                ui.text_edit_singleline(&mut self.dns_primaire);
                ui.label("DNS secondaire :");
                ui.text_edit_singleline(&mut self.dns_secondaire);
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.small_button("Cloudflare (1.1.1.1)").clicked() {
                    self.dns_primaire = "1.1.1.1".to_string();
                    self.dns_secondaire = "1.0.0.1".to_string();
                }
                if ui.small_button("Google (8.8.8.8)").clicked() {
                    self.dns_primaire = "8.8.8.8".to_string();
                    self.dns_secondaire = "8.8.4.4".to_string();
                }
                if ui.small_button("Quad9 (9.9.9.9)").clicked() {
                    self.dns_primaire = "9.9.9.9".to_string();
                    self.dns_secondaire = "149.112.112.112".to_string();
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(txt.bouton_appliquer_dns).fill(accent)).clicked() {
                    let r = appliquer_dns_reseau(&self.dns_primaire, &self.dns_secondaire);
                    self.log(r);
                }
                if ui.button(txt.bouton_dhcp_dns).clicked() {
                    let r = reinitialiser_dns_dhcp();
                    self.log(r);
                }
            });
        });
    }

    fn afficher_parametres(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let txt = textes_pour_langue(&self.session.langue);
        ui.label(RichText::new(txt.nav_parametres).heading().size(18.0));
        ui.add_space(8.0);

        self.cadre_panneau(accent).show(ui, |ui| {
            ui.label(RichText::new("Langue / Language").strong().size(15.0));
            ui.add_space(6.0);
            let langues: &[(&str, &str, &str)] = &[
                ("fr", "Français", "flag_fr.png"),
                ("en", "English", "flag_en.png"),
                ("es", "Español", "flag_es.png"),
                ("mg", "Malagasy", "flag_mg.png"),
            ];
            ui.horizontal(|ui| {
                for &(code, nom, drapeau) in langues {
                    let selectionne = self.session.langue == code;
                    let resp = Frame::none()
                        .fill(if selectionne { accent } else { Color32::TRANSPARENT })
                        .stroke(Stroke::new(1.0, accent))
                        .rounding(Rounding::same(5.0))
                        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                self.afficher_image_nette(ui, drapeau, Vec2::new(24.0, 16.0));
                                ui.label(
                                    RichText::new(nom)
                                        .color(if selectionne { Color32::WHITE } else { ui.visuals().text_color() }),
                                );
                            });
                        })
                        .response
                        .interact(egui::Sense::click());
                    if resp.clicked() {
                        self.session.langue = code.to_string();
                        sauvegarder_session(&self.session);
                    }
                }
            });
        });

        ui.add_space(8.0);

        self.cadre_panneau(accent).show(ui, |ui| {
            ui.label(RichText::new("Apparence et typographie").strong().size(15.0));
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.label("Thème :");
                for &(code, lib) in &[
                    ("systeme", "Auto Windows"),
                    ("horaire", "Auto Horaire"),
                    ("sombre", "Sombre"),
                    ("clair", "Clair"),
                ] {
                    if ui
                        .selectable_label(self.session.mode_theme == code, lib)
                        .clicked()
                    {
                        self.session.mode_theme = code.to_string();
                        self.synchroniser_apparence(ui.ctx());
                    }
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Accent :");
                for &(code, lib) in &[
                    ("win11", "Bleu Windows 11"),
                    ("cyan", "Cyan Profond"),
                    ("indigo", "Indigo"),
                    ("ambre", "Or Ambré"),
                    ("sauge", "Vert Sauge"),
                ] {
                    if ui
                        .selectable_label(self.session.couleur_accent == code, lib)
                        .clicked()
                    {
                        self.session.couleur_accent = code.to_string();
                        self.synchroniser_apparence(ui.ctx());
                    }
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Police :");
                for &(code, lib) in &[
                    ("sans", "Moderne Sans"),
                    ("mono", "Technique Mono"),
                    ("serif", "Éditorial Serif"),
                ] {
                    if ui
                        .selectable_label(self.session.style_police == code, lib)
                        .clicked()
                    {
                        self.session.style_police = code.to_string();
                        self.synchroniser_apparence(ui.ctx());
                    }
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Taille texte :");
                if ui
                    .add(egui::Slider::new(&mut self.session.echelle_police, 0.85..=1.30).step_by(0.05))
                    .changed()
                {
                    self.synchroniser_apparence(ui.ctx());
                }
            });

            ui.add_space(4.0);
            if ui
                .checkbox(&mut self.session.mode_compact, "Espacement compact")
                .changed()
            {
                self.synchroniser_apparence(ui.ctx());
            }
            if ui
                .checkbox(&mut self.session.afficher_console, "Afficher le journal d'exécution")
                .changed()
            {
                sauvegarder_session(&self.session);
            }
            if ui
                .checkbox(
                    &mut self.session.point_restauration_auto,
                    "Créer un point de restauration avant chaque action",
                )
                .changed()
            {
                sauvegarder_session(&self.session);
            }
            let prev_boot = self.session.lancer_avec_windows;
            if ui
                .checkbox(&mut self.session.lancer_avec_windows, "Lancer avec Windows")
                .changed()
            {
                let msg = configurer_lancement_windows(self.session.lancer_avec_windows);
                self.log(msg);
                if prev_boot != self.session.lancer_avec_windows {
                    sauvegarder_session(&self.session);
                }
            }
        });

        ui.add_space(8.0);

        self.cadre_panneau(accent).show(ui, |ui| {
            ui.label(RichText::new("Licence PRO (validation locale)").strong().size(15.0));
            ui.label(
                RichText::new(format!("Identifiant poste : {}", self.empreinte_pc))
                    .small()
                    .weak(),
            );
            ui.add_space(4.0);
            if self.session.est_pro {
                ui.label(
                    RichText::new("Licence PRO active sur ce poste.")
                        .strong()
                        .color(Color32::from_rgb(212, 175, 55)),
                );
            } else {
                ui.horizontal(|ui| {
                    ui.label("Clé :");
                    ui.text_edit_singleline(&mut self.cle_saisie);
                    if ui.add(egui::Button::new("Activer").fill(accent)).clicked() {
                        if let Some((sig, pc_id)) = activer_licence_pour_machine(&self.cle_saisie) {
                            self.session.est_pro = true;
                            self.session.signature_licence = sig;
                            self.session.empreinte_machine = pc_id;
                            sauvegarder_session(&self.session);
                            self.message_licence = "Licence PRO activée.".to_string();
                            self.afficher_modale_merci = true;
                        } else if verifier_cle_pro(&self.cle_saisie) {
                            self.message_licence = "Erreur de liaison machine.".to_string();
                        } else {
                            self.message_licence = "Clé invalide (format attendu : LDK-XXXX-XXXX-XXXX).".to_string();
                        }
                    }
                });
                if !self.message_licence.is_empty() {
                    ui.label(RichText::new(&self.message_licence).small());
                }
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Exporter configuration").clicked() {
                    let res = exporter_configuration_bureau(&self.session);
                    self.log(res);
                }
                if ui.button("Réinitialiser paramètres").clicked() {
                    self.session = reinitialiser_session();
                    self.synchroniser_apparence(ui.ctx());
                    self.log("Paramètres réinitialisés par défaut.");
                }
            });
        });
    }

    fn afficher_journal_bas(&mut self, ui: &mut egui::Ui, accent: Color32) {
        if !self.session.afficher_console {
            return;
        }
        let txt = textes_pour_langue(&self.session.langue);
        ui.add_space(6.0);
        self.cadre_panneau(accent).show(ui, |ui| {
            ui.set_min_height(105.0);
            ui.set_max_height(135.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(txt.titre_console).strong().size(13.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(txt.bouton_effacer_console).clicked() {
                        self.journal.clear();
                    }
                });
            });
            ui.separator();
            ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for ligne in &self.journal {
                    ui.label(RichText::new(ligne).monospace().size(12.0));
                }
            });
        });
    }

    fn afficher_modales(&mut self, ctx: &egui::Context, accent: Color32) {
        if self.afficher_modale_pro {
            let mut fermer = false;
            egui::Window::new("Édition PRO · LullaDeck")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(340.0);
                    ui.label("Cette fonctionnalité appartient à l'édition PRO de LullaDeck.");
                    ui.label("Activation locale liée à ce poste uniquement.");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Clé PRO :");
                        ui.text_edit_singleline(&mut self.cle_saisie);
                        if ui.add(egui::Button::new("Valider").fill(accent)).clicked() {
                            if let Some((sig, pc_id)) = activer_licence_pour_machine(&self.cle_saisie)
                            {
                                self.session.est_pro = true;
                                self.session.signature_licence = sig;
                                self.session.empreinte_machine = pc_id;
                                sauvegarder_session(&self.session);
                                self.message_licence = "Licence PRO activée.".to_string();
                                self.afficher_modale_pro = false;
                                self.afficher_modale_merci = true;
                            } else {
                                self.message_licence = "Clé PRO invalide.".to_string();
                            }
                        }
                    });
                    if !self.message_licence.is_empty() {
                        ui.label(RichText::new(&self.message_licence).small());
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.small_button("Portfolio").clicked() {
                            ouvrir_lien_externe("https://johanes-mg.github.io/");
                        }
                        if ui.button("Fermer").clicked() {
                            fermer = true;
                        }
                    });
                });
            if fermer {
                self.afficher_modale_pro = false;
            }
        }

        if self.afficher_modale_merci {
            let mut fermer = false;
            egui::Window::new("Merci pour votre soutien")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        self.afficher_image_nette(ui, "realthanks.png", Vec2::splat(96.0));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Merci !").strong().size(17.0));
                        ui.label("Votre édition PRO est active sur cet ordinateur.");
                        ui.add_space(8.0);
                        if ui.button("Continuer").clicked() {
                            fermer = true;
                        }
                    });
                });
            if fermer {
                self.afficher_modale_merci = false;
            }
        }

        if let Some(carte) = self.confirmation_action.clone() {
            egui::Window::new("Confirmation d'exécution")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(320.0);
                    ui.label(RichText::new(carte.titre).strong());
                    ui.label(carte.description);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new("Confirmer").fill(accent)).clicked() {
                            self.confirmation_action = None;
                            self.executer_carte_confirmee(&carte);
                        }
                        if ui.button("Annuler").clicked() {
                            self.confirmation_action = None;
                        }
                    });
                });
        }

        if self.confirmation_navigateurs_ouverte {
            egui::Window::new("Navigateurs actifs détectés")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(330.0);
                    ui.label("Fermez les navigateurs pour éviter les fichiers verrouillés :");
                    ui.label(self.navigateurs_detectes.join(", "));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new("Fermer et nettoyer").fill(accent)).clicked() {
                            self.confirmation_navigateurs_ouverte = false;
                            let res = fermer_navigateurs_et_nettoyer();
                            self.log(res);
                        }
                        if ui.button("Annuler").clicked() {
                            self.confirmation_navigateurs_ouverte = false;
                        }
                    });
                });
        }

        if let Some(titre_action) = self.confirmation_redemarrage.clone() {
            egui::Window::new("Redémarrage recommandé")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(320.0);
                    ui.label(format!("L'action « {} » recommande un redémarrage.", titre_action));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new("Redémarrer maintenant").fill(accent)).clicked() {
                            self.confirmation_redemarrage = None;
                            redemarrer_windows_maintenant();
                        }
                        if ui.button("Plus tard").clicked() {
                            self.confirmation_redemarrage = None;
                        }
                    });
                });
        }
    }
}

fn vec2_clamp(v: Vec2, max_v: Vec2) -> Vec2 {
    Vec2::new(v.x.min(max_v.x).max(1.0), v.y.min(max_v.y).max(1.0))
}

impl eframe::App for LullaDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let accent = couleur_accent_depuis_code(&self.session.couleur_accent);
        let txt = textes_pour_langue(&self.session.langue);

        egui::SidePanel::left("barre_laterale_lulladeck")
            .resizable(false)
            .show(ctx, |ui| {
                self.afficher_barre_laterale(ui, accent);
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let dispo_h = ui.available_height();
            let zone_principale_h = if self.session.afficher_console {
                (dispo_h - 155.0).max(160.0)
            } else {
                dispo_h
            };

            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), zone_principale_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ScrollArea::vertical().show(ui, |ui| match self.onglet {
                        OngletActif::Accueil => self.afficher_accueil(ui, accent),
                        OngletActif::Nettoyage => self.afficher_nettoyage(ui, accent),
                        OngletActif::Reparation => {
                            self.afficher_categorie(ui, CategorieAction::Reparation, txt.nav_reparation, accent)
                        }
                        OngletActif::Services => self.afficher_services(ui, accent),
                        OngletActif::Systeme => self.afficher_systeme(ui, accent),
                        OngletActif::Optimisation => self.afficher_categorie(
                            ui,
                            CategorieAction::Optimisation,
                            txt.nav_optimisation,
                            accent,
                        ),
                        OngletActif::Securite => {
                            self.afficher_categorie(ui, CategorieAction::Securite, txt.nav_securite, accent)
                        }
                        OngletActif::Reseau => self.afficher_reseau(ui, accent),
                        OngletActif::Parametres => self.afficher_parametres(ui, accent),
                    });
                },
            );

            self.afficher_journal_bas(ui, accent);
        });

        self.afficher_modales(ctx, accent);
    }
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("LullaDeck v3.5.2")
        .with_inner_size([1020.0, 680.0])
        .with_min_inner_size([780.0, 520.0]);

    if let Some(icon) = charger_icone_fenetre() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "LullaDeck",
        options,
        Box::new(|cc| Ok(Box::new(LullaDeckApp::nouveau(cc)))),
    )
}
'@

Write-Host "`n=== Build Release & Installeur ===" -ForegroundColor Green
cargo build --release

$ExePath = "D:\ForWindows\Dependances\RustCache\target\x86_64-pc-windows-gnullvm\release\lulladeck.exe"
if (-not (Test-Path $ExePath)) {
    $AltExe = Get-ChildItem -Path "D:\ForWindows\Dependances\RustCache" -Filter "lulladeck.exe" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($AltExe) { $ExePath = $AltExe.FullName }
}

if (Test-Path $ExePath) {
    if (Get-Command rcedit -ErrorAction SilentlyContinue) {
        rcedit $ExePath `
            --set-icon (Join-Path $ProjectRoot "images\logo.ico") `
            --set-file-version "3.5.2" `
            --set-product-version "3.5.2" `
            --set-version-string "ProductName" "LullaDeck" `
            --set-version-string "FileDescription" "Utilitaire Windows de maintenance, réparation et sécurité" `
            --set-version-string "CompanyName" "Johanes-mg" `
            --set-version-string "LegalCopyright" "Johanes-mg" `
            --set-version-string "OriginalFilename" "lulladeck.exe"
    }
    $Iscc = "C:\Program Files (x86)\Inno Setup 6\ISCC.exe"
    $Iss = Join-Path $ProjectRoot "installer.iss"
    if ((Test-Path $Iscc) -and (Test-Path $Iss)) {
        & $Iscc $Iss
    }
}

Write-Host "`n=== Etat Git (closed-source : seuls .gitignore, README.md et images/logo.png sont suivis) ===" -ForegroundColor Yellow
if (Test-Path (Join-Path $ProjectRoot ".git")) {
    Remove-Item -Recurse -Force (Join-Path $ProjectRoot ".git")
}
git init --object-format=sha1
git add .
git status
