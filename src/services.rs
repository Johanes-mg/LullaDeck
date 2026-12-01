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
            "$val = (Get-ItemProperty -Path '{0}_Disabled' -Name '{1}' -ErrorAction SilentlyContinue).'{1}'; if ($val) {{ Set-ItemProperty -Path '{0}' -Name '{1}' -Value $val; Remove-ItemProperty -Path '{0}_Disabled' -Name '{1}' -ErrorAction SilentlyContinue; Write-Output 'Programme {1} rÃ©activÃ© au dÃ©marrage.' }} else {{ Write-Output 'EntrÃ©e dÃ©jÃ  active ou gÃ©rÃ©e par le dossier DÃ©marrage.' }}",
            reg_path, nom
        )
    } else {
        format!(
            "$val = (Get-ItemProperty -Path '{0}' -Name '{1}' -ErrorAction SilentlyContinue).'{1}'; if ($val) {{ New-Item -Path '{0}_Disabled' -Force | Out-Null; Set-ItemProperty -Path '{0}_Disabled' -Name '{1}' -Value $val; Remove-ItemProperty -Path '{0}' -Name '{1}' -ErrorAction SilentlyContinue; Write-Output 'Programme {1} dÃ©sactivÃ© au dÃ©marrage.' }} else {{ Write-Output 'EntrÃ©e registre non modifiable directement.' }}",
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
                format!("Service {} : action {} exÃ©cutÃ©e.", nom, verbe)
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
                format!("Mode de dÃ©marrage de {} modifiÃ© vers {}.", nom, mode)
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
            "Profil Mode Gaming activÃ© : {} services secondaires mis en pause pour libÃ©rer CPU et RAM.",
            actions
        )
    } else {
        format!(
            "Profil Mode Travail activÃ© : {} services bureautiques et indexation restaurÃ©s.",
            actions
        )
    }
}