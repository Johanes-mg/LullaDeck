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
    let architecture = System::cpu_arch().unwrap_or_else(|| "x86_64".to_string());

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