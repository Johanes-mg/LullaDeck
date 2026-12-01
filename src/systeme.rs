use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use sysinfo::{Components, Disks, System};

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Clone, Default)]
pub struct InfoPartition {
    pub point_montage: String,
    pub nom: String,
    pub systeme_fichiers: String,
    pub total_go: f64,
    pub libre_go: f64,
}

#[derive(Clone, Default)]
pub struct CaracteristiquesPc {
    pub nom_pc: String,
    pub utilisateur: String,
    pub os_nom: String,
    pub os_version: String,
    pub cpu_modele: String,
    pub cpu_coeurs: usize,
    pub cpu_frequence_mhz: u64,
    pub cpu_usage: f32,
    pub ram_totale_go: f64,
    pub ram_utilisee_go: f64,
    pub partitions: Vec<InfoPartition>,
    pub temperatures: Vec<(String, f32)>,
    pub sante_disques: String,
    pub pilotes_alertes: String,
}

pub fn collecter_caracteristiques(inclure_pro: bool) -> CaracteristiquesPc {
    let mut sys = System::new_all();
    std::thread::sleep(std::time::Duration::from_millis(180));
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let nom_pc = System::host_name().unwrap_or_else(|| "Inconnu".to_string());
    let utilisateur = std::env::var("USERNAME").unwrap_or_else(|_| "Inconnu".to_string());
    let os_nom = System::name().unwrap_or_else(|| "Windows".to_string());
    let os_version = System::long_os_version().unwrap_or_else(|| "Inconnue".to_string());

    let cpus = sys.cpus();
    let cpu_modele = cpus
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_else(|| "Processeur inconnu".to_string());
    let cpu_coeurs = cpus.len();
    let cpu_frequence_mhz = cpus.first().map(|c| c.frequency()).unwrap_or(0);
    let cpu_usage = sys.global_cpu_usage();

    let octet_vers_go = |o: u64| -> f64 { o as f64 / 1_073_741_824.0 };
    let ram_totale_go = octet_vers_go(sys.total_memory());
    let ram_utilisee_go = octet_vers_go(sys.used_memory());

    let disks = Disks::new_with_refreshed_list();
    let partitions = disks
        .iter()
        .map(|d| InfoPartition {
            point_montage: d.mount_point().to_string_lossy().to_string(),
            nom: d.name().to_string_lossy().to_string(),
            systeme_fichiers: d.file_system().to_string_lossy().to_string(),
            total_go: octet_vers_go(d.total_space()),
            libre_go: octet_vers_go(d.available_space()),
        })
        .collect();

    let (temperatures, sante_disques, pilotes_alertes) = if inclure_pro {
        let components = Components::new_with_refreshed_list();
        let temps = components
            .iter()
            .map(|c| (c.label().to_string(), c.temperature()))
            .collect();
        let smart = executer_ps(
            "Get-PhysicalDisk | Select-Object FriendlyName,MediaType,HealthStatus,OperationalStatus | Format-Table -AutoSize | Out-String",
        );
        let pilotes = executer_ps(
            "$err = Get-CimInstance Win32_PnPEntity | Where-Object { $_.ConfigManagerErrorCode -ne 0 } | Select-Object Name,ConfigManagerErrorCode; if ($err) { $err | Format-Table -AutoSize | Out-String } else { 'Aucun peripherique en erreur ou pilote manquant detecte.' }",
        );
        (temps, smart, pilotes)
    } else {
        (Vec::new(), String::new(), String::new())
    };

    CaracteristiquesPc {
        nom_pc,
        utilisateur,
        os_nom,
        os_version,
        cpu_modele,
        cpu_coeurs,
        cpu_frequence_mhz,
        cpu_usage,
        ram_totale_go,
        ram_utilisee_go,
        partitions,
        temperatures,
        sante_disques,
        pilotes_alertes,
    }
}

pub fn exporter_rapport_pc(info: &CaracteristiquesPc, format_html: bool) -> String {
    let bureau = std::env::var("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Desktop"))
        .unwrap_or_else(|_| std::env::temp_dir());

    if format_html {
        let chemin = bureau.join(format!("Rapport_PC_{}.html", info.nom_pc));
        let mut lignes_part = String::new();
        for p in &info.partitions {
            lignes_part.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{:.2} Go</td><td>{:.2} Go</td></tr>",
                p.point_montage, p.nom, p.systeme_fichiers, p.libre_go, p.total_go
            ));
        }
        let html = format!(
            "<!DOCTYPE html><html lang='fr'><head><meta charset='utf-8'><title>Rapport LullaDeck - {}</title><style>body{{font-family:Segoe UI,sans-serif;background:#101222;color:#f8fafc;padding:32px}}table{{width:100%;border-collapse:collapse;margin-top:12px}}th,td{{border:1px solid #323a64;padding:8px;text-align:left}}th{{background:#1c203e}}</style></head><body><h1>Rapport Diagnostic LullaDeck</h1><p><strong>PC :</strong> {} | <strong>Utilisateur :</strong> {} | <strong>OS :</strong> {} ({})</p><p><strong>CPU :</strong> {} ({} coeurs @ {} MHz) | <strong>RAM :</strong> {:.2} / {:.2} Go</p><h2>Partitions</h2><table><tr><th>Lecteur</th><th>Nom</th><th>Format</th><th>Libre</th><th>Total</th></tr>{}</table><h2>Sante Disques SMART</h2><pre>{}</pre><h2>Audit Pilotes</h2><pre>{}</pre></body></html>",
            info.nom_pc,
            info.nom_pc,
            info.utilisateur,
            info.os_nom,
            info.os_version,
            info.cpu_modele,
            info.cpu_coeurs,
            info.cpu_frequence_mhz,
            info.ram_utilisee_go,
            info.ram_totale_go,
            lignes_part,
            info.sante_disques,
            info.pilotes_alertes
        );
        match std::fs::write(&chemin, html) {
            Ok(_) => format!("Rapport HTML exporte : {}", chemin.display()),
            Err(e) => format!("Erreur export HTML : {}", e),
        }
    } else {
        let chemin = bureau.join(format!("Rapport_PC_{}.txt", info.nom_pc));
        let mut txt = format!(
            "RAPPORT LULLADECK
PC : {}
Utilisateur : {}
OS : {} ({})
CPU : {} ({} coeurs)
RAM : {:.2} / {:.2} Go

PARTITIONS :
",
            info.nom_pc,
            info.utilisateur,
            info.os_nom,
            info.os_version,
            info.cpu_modele,
            info.cpu_coeurs,
            info.ram_utilisee_go,
            info.ram_totale_go
        );
        for p in &info.partitions {
            txt.push_str(&format!(
                "- {} ({}) [{}] : {:.2} Go libres / {:.2} Go
",
                p.point_montage, p.nom, p.systeme_fichiers, p.libre_go, p.total_go
            ));
        }
        txt.push_str(&format!("
SANTE DISQUES :
{}
PILOTES :
{}", info.sante_disques, info.pilotes_alertes));
        match std::fs::write(&chemin, txt) {
            Ok(_) => format!("Rapport TXT exporte : {}", chemin.display()),
            Err(e) => format!("Erreur export TXT : {}", e),
        }
    }
}

fn executer_ps(script: &str) -> String {
    match Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        Err(_) => "Information indisponible.".to_string(),
    }
}
