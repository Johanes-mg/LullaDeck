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

    let v: Visuals = if mode_sombre {
        let mut d = Visuals::dark();
        d.panel_fill = Color32::from_rgb(17, 20, 36);
        d.window_fill = Color32::from_rgb(22, 26, 46);
        d.extreme_bg_color = Color32::from_rgb(12, 14, 26);
        d.faint_bg_color = Color32::from_rgb(26, 30, 52);
        d.widgets.noninteractive.bg_fill = Color32::from_rgb(24, 28, 48);
        d.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(44, 52, 84));
        d.widgets.noninteractive.rounding = cr_ctrl;
        d.widgets.inactive.bg_fill = Color32::from_rgb(31, 36, 62);
        d.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(56, 65, 102));
        d.widgets.inactive.rounding = cr_ctrl;
        d.widgets.hovered.bg_fill = Color32::from_rgb(42, 49, 82);
        d.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent);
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
        l.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(208, 215, 228));
        l.widgets.noninteractive.rounding = cr_ctrl;
        l.widgets.inactive.bg_fill = Color32::from_rgb(235, 239, 247);
        l.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(194, 203, 219));
        l.widgets.inactive.rounding = cr_ctrl;
        l.widgets.hovered.bg_fill = Color32::from_rgb(222, 230, 244);
        l.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, accent);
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