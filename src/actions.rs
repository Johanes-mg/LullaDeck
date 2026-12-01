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
            description: "Jeux Solitaire prÃ©installÃ©s",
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
            nom_affiche: "Bing MÃ©tÃ©o, ActualitÃ©s & Finance",
            motif_package: "*Bing*",
            description: "Widgets et applications MSN Bing",
        },
        AppBloatware {
            nom_affiche: "Votre TÃ©lÃ©phone (Phone Link)",
            motif_package: "*YourPhone*",
            description: "Synchronisation tÃ©lÃ©phone en arriÃ¨re-plan",
        },
        AppBloatware {
            nom_affiche: "Hub de commentaires",
            motif_package: "*WindowsFeedbackHub*",
            description: "Outil de tÃ©lÃ©mÃ©trie et rapports Windows",
        },
        AppBloatware {
            nom_affiche: "RÃ©alitÃ© mixte & Visionneuse 3D",
            motif_package: "*3DViewer*",
            description: "Visionneuse 3D et Mixed Reality",
        },
        AppBloatware {
            nom_affiche: "Clipchamp",
            motif_package: "*Clipchamp*",
            description: "Ã‰diteur vidÃ©o prÃ©installÃ© Windows 11",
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
            description: "Supprime dÃ©finitivement tous les fichiers de la corbeille Windows sur tous les disques.",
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
            description: "Purge les fichiers temporaires utilisateur, systÃ¨me et le cache Prefetch en une passe.",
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
            description: "ExÃ©cute ipconfig /flushdns pour purger les entrÃ©es DNS obsolÃ¨tes.",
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
            description: r"ArrÃªte wuauserv et purge SoftwareDistribution\Download via ligne de commande.",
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
            description: r"Prend possession et supprime le dossier C:\Windows.old issu d'anciennes mises Ã  jour.",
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
            description: "VÃ©rifie si Chrome, Edge, Brave, Firefox, LibreWolf ou Opera sont ouverts avant de nettoyer.",
            categorie: CategorieAction::Nettoyage,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "planifier_nettoyage_hebdo",
            id_annulation: Some("annuler_nettoyage_hebdo"),
            libelle_annulation: "Supprimer tÃ¢che planifiÃ©e",
            titre: "Nettoyage automatique hebdomadaire",
            description: r"Programme une tÃ¢che planifiÃ©e chaque dimanche pour purger %TEMP% et Windows\Temp.",
            categorie: CategorieAction::Nettoyage,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "dism_check",
            id_annulation: None,
            libelle_annulation: "",
            titre: "VÃ©rification rapide d'intÃ©gritÃ©",
            description: "Analyse en lecture seule (DISM /CheckHealth) sans modifier les fichiers systÃ¨me.",
            categorie: CategorieAction::Reparation,
            est_pro: false,
            icone: "action_repair.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "redemarrer_explorer",
            id_annulation: None,
            libelle_annulation: "",
            titre: "RedÃ©marrer l'Explorateur Windows",
            description: "Relance immÃ©diatement explorer.exe pour dÃ©bloquer la barre des tÃ¢ches et le bureau.",
            categorie: CategorieAction::Reparation,
            est_pro: false,
            icone: "cat_reparation.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "sfc_scannow",
            id_annulation: None,
            libelle_annulation: "",
            titre: "RÃ©paration complÃ¨te (sfc /scannow)",
            description: "Analyse et rÃ©pare automatiquement tous les fichiers systÃ¨me Windows protÃ©gÃ©s.",
            categorie: CategorieAction::Reparation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: true,
        },
        CarteAction {
            id: "dism_restore",
            id_annulation: None,
            libelle_annulation: "",
            titre: "RÃ©paration image systÃ¨me (DISM)",
            description: "ExÃ©cute DISM /Online /Cleanup-Image /RestoreHealth pour restaurer l'image Windows.",
            categorie: CategorieAction::Reparation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: true,
        },
        CarteAction {
            id: "reset_reseau_complet",
            id_annulation: None,
            libelle_annulation: "",
            titre: "RÃ©paration du rÃ©seau complet",
            description: "RÃ©initialise le catalogue Winsock et la pile TCP/IP (redÃ©marrage conseillÃ© ensuite).",
            categorie: CategorieAction::Reparation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: true,
        },
        CarteAction {
            id: "reparer_store_icones",
            id_annulation: None,
            libelle_annulation: "",
            titre: "RÃ©paration Windows Store & IcÃ´nes",
            description: "RÃ©-enregistre Windows Store et reconstruit le cache d'icÃ´nes systÃ¨me.",
            categorie: CategorieAction::Reparation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "reparer_wmi_registre",
            id_annulation: None,
            libelle_annulation: "",
            titre: "VÃ©rification dÃ©pÃ´t WMI & sauvegarde registre",
            description: "VÃ©rifie la cohÃ©rence WMI et exporte une sauvegarde HKCU.reg sur le Bureau.",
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
            description: "Applique le thÃ¨me sombre sur le systÃ¨me et les applications Windows 10/11.",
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
            libelle_annulation: "RÃ©activer la tÃ©lÃ©mÃ©trie",
            titre: "DÃ©sactiver tÃ©lÃ©mÃ©trie et pistage",
            description: "Coupe le service DiagTrack et bloque l'envoi de tÃ©lÃ©mÃ©trie via stratÃ©gie registre.",
            categorie: CategorieAction::Optimisation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: true,
        },
        CarteAction {
            id: "desactiver_apps_arriere_plan",
            id_annulation: Some("reactiver_apps_arriere_plan"),
            libelle_annulation: "RÃ©activer apps fond",
            titre: "Couper apps en arriÃ¨re-plan",
            description: "DÃ©sactive l'exÃ©cution globale en arriÃ¨re-plan des applications UWP inutiles.",
            categorie: CategorieAction::Optimisation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "plan_ultime",
            id_annulation: Some("plan_equilibre"),
            libelle_annulation: "Remettre Mode Ã‰quilibrÃ©",
            titre: "Mode Performances Optimales",
            description: "DÃ©bloque et active le plan d'alimentation cachÃ© Performances maximales via powercfg.",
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
            description: "Restaure le menu contextuel complet instantanÃ© sans sous-menu Â« Afficher plus d'options Â».",
            categorie: CategorieAction::Optimisation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "retirer_meteo_cortana",
            id_annulation: Some("restaurer_meteo_cortana"),
            libelle_annulation: "Restaurer MÃ©tÃ©o & Cortana",
            titre: "Retirer MÃ©tÃ©o barre des tÃ¢ches & Cortana",
            description: "Masque le widget MÃ©tÃ©o/ActualitÃ©s de la barre des tÃ¢ches et bloque Cortana.",
            categorie: CategorieAction::Optimisation,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "defender_desactiver_cloud",
            id_annulation: Some("defender_reactiver_cloud"),
            libelle_annulation: "RÃ©activer Cloud Defender",
            titre: "DÃ©sactiver envoi Cloud Defender",
            description: "Coupe MAPS reporting et l'envoi automatique d'Ã©chantillons vers le cloud Microsoft.",
            categorie: CategorieAction::Securite,
            est_pro: false,
            icone: "cat_securite.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "defender_desactiver_temps_reel",
            id_annulation: Some("defender_reactiver_temps_reel"),
            libelle_annulation: "RÃ©activer protection Defender",
            titre: "DÃ©sactiver protection temps rÃ©el Defender",
            description: "DÃ©sactive la surveillance temps rÃ©el et comportementale de Windows Defender (Gratuit).",
            categorie: CategorieAction::Securite,
            est_pro: false,
            icone: "cat_securite.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "point_restauration",
            id_annulation: None,
            libelle_annulation: "",
            titre: "CrÃ©er un point de restauration",
            description: "Enregistre un point de restauration systÃ¨me avant toute modification.",
            categorie: CategorieAction::Securite,
            est_pro: false,
            icone: "cat_securite.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "bloquer_historique_activites",
            id_annulation: Some("reactiver_historique_activites"),
            libelle_annulation: "RÃ©activer historique",
            titre: "Bloquer historique activitÃ©s & pub ID",
            description: "DÃ©sactive l'identifiant publicitaire utilisateur et le suivi d'activitÃ©s inter-appareils.",
            categorie: CategorieAction::Securite,
            est_pro: true,
            icone: "action_pro.png",
            demande_redemarrage: false,
        },
        CarteAction {
            id: "durcir_uac_autorun",
            id_annulation: Some("restaurer_autorun"),
            libelle_annulation: "Restaurer AutoRun dÃ©faut",
            titre: "Bloquer AutoRun USB & durcir UAC",
            description: "DÃ©sactive l'exÃ©cution automatique sur supports amovibles et renforce le contrÃ´le UAC.",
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
            description: "Mesure le temps de rÃ©ponse vers Cloudflare (1.1.1.1) et Google (8.8.8.8).",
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
            description: "RÃ©cupÃ¨re le SSID connectÃ© et affiche sa clÃ© de sÃ©curitÃ© Wi-Fi en clair.",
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
        r#"Remove-Item "$env:LOCALAPPDATA\Microsoft\Windows\Explorer\thumbcache_*.db" -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\Google\Chrome\User Data\Default\Cache\*" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\Microsoft\Edge\User Data\Default\Cache\*" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\BraveSoftware\Brave-Browser\User Data\Default\Cache\*" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\Mozilla\Firefox\Profiles\*\cache2\*" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\LibreWolf\Profiles\*\cache2\*" -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\Opera Software\Opera Stable\Cache\*" -Recurse -Force -ErrorAction SilentlyContinue; Write-Output 'Caches navigateurs (Chrome, Edge, Brave, Firefox, LibreWolf, Opera) et miniatures nettoyÃ©s.'"#,
    )
}

pub fn desinstaller_bloatware(motif: &str, nom: &str) -> String {
    let script = format!(
        "$pkgs = Get-AppxPackage -AllUsers '{0}'; if ($pkgs) {{ $pkgs | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; Get-AppxProvisionedPackage -Online | Where-Object DisplayName -like '{0}' | Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Out-Null; Write-Output 'Application {1} dÃ©sinstallÃ©e avec succÃ¨s.' }} else {{ Write-Output 'Application {1} dÃ©jÃ  absente du systÃ¨me.' }}",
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
            "$ifaces = Get-NetAdapter | Where-Object {{ $_.Status -eq 'Up' }}; foreach ($i in $ifaces) {{ Set-DnsClientServerAddress -InterfaceIndex $i.ifIndex -ServerAddresses ('{0}') }}; ipconfig /flushdns | Out-Null; Write-Output 'DNS primaire {0} appliquÃ© sur toutes les interfaces actives.'",
            p
        )
    } else {
        format!(
            "$ifaces = Get-NetAdapter | Where-Object {{ $_.Status -eq 'Up' }}; foreach ($i in $ifaces) {{ Set-DnsClientServerAddress -InterfaceIndex $i.ifIndex -ServerAddresses ('{0}','{1}') }}; ipconfig /flushdns | Out-Null; Write-Output 'DNS appliquÃ© : Primaire {0} | Secondaire {1} (cache DNS vidÃ©).'",
            p, s
        )
    };
    executer_powershell(&script)
}

pub fn reinitialiser_dns_dhcp() -> String {
    executer_powershell(
        "$ifaces = Get-NetAdapter | Where-Object { $_.Status -eq 'Up' }; foreach ($i in $ifaces) { Set-DnsClientServerAddress -InterfaceIndex $i.ifIndex -ResetServerAddresses }; ipconfig /flushdns | Out-Null; Write-Output 'DNS automatique (DHCP) restaurÃ© sur les interfaces actives.'",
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
            "Clear-RecycleBin -Force -ErrorAction SilentlyContinue; Write-Output 'Corbeille vidÃ©e avec succÃ¨s.'",
        ),
        "nettoyer_temp" => {
            let mut supprimes = 0usize;
            if let Ok(temp_user) = std::env::var("TEMP") {
                supprimes += vider_dossier(PathBuf::from(temp_user));
            }
            supprimes += vider_dossier(PathBuf::from(r"C:\Windows\Temp"));
            supprimes += vider_dossier(PathBuf::from(r"C:\Windows\Prefetch"));
            format!("Nettoyage Temp, %TEMP% et Prefetch terminÃ© : {} Ã©lÃ©ments supprimÃ©s.", supprimes)
        }
        "vider_dns" => executer_cmd("ipconfig", &["/flushdns"]),
        "nettoyer_wu_cache" => executer_powershell(
            r"Stop-Service -Name wuauserv -Force -ErrorAction SilentlyContinue; Remove-Item 'C:\Windows\SoftwareDistribution\Download\*' -Recurse -Force -ErrorAction SilentlyContinue; Start-Service -Name wuauserv -ErrorAction SilentlyContinue; Write-Output 'Cache Windows Update purgÃ©.'",
        ),
        "nettoyer_windows_old" => executer_powershell(
            r"if (Test-Path 'C:\Windows.old') { takeown /F 'C:\Windows.old' /R /D Y | Out-Null; icacls 'C:\Windows.old' /grant Administrators:F /T /Q | Out-Null; Remove-Item 'C:\Windows.old' -Recurse -Force -ErrorAction SilentlyContinue; Write-Output 'Dossier Windows.old supprimÃ©.' } else { Write-Output 'Aucun dossier Windows.old trouvÃ©.' }",
        ),
        "nettoyer_navigateurs_miniatures" => nettoyer_caches_navigateurs_direct(),
        "planifier_nettoyage_hebdo" => executer_powershell(
            r"$action = New-ScheduledTaskAction -Execute 'cmd.exe' -Argument '/c del /q /f /s %TEMP%\* & del /q /f /s C:\Windows\Temp\*'; $trigger = New-ScheduledTaskTrigger -Weekly -DaysOfSunday -At 10am; Register-ScheduledTask -TaskName 'LullaDeck_NettoyageHebdo' -Action $action -Trigger $trigger -RunLevel Highest -Force | Out-Null; Write-Output 'TÃ¢che hebdomadaire LullaDeck_NettoyageHebdo programmÃ©e (Dimanche 10h00).'",
        ),
        "annuler_nettoyage_hebdo" => executer_powershell(
            "Unregister-ScheduledTask -TaskName 'LullaDeck_NettoyageHebdo' -Confirm:$false -ErrorAction SilentlyContinue; Write-Output 'TÃ¢che hebdomadaire LullaDeck_NettoyageHebdo supprimÃ©e.'",
        ),
        "dism_check" => executer_cmd("dism", &["/Online", "/Cleanup-Image", "/CheckHealth"]),
        "redemarrer_explorer" => executer_powershell(
            "Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Start-Process explorer.exe; Write-Output 'Explorateur Windows redÃ©marrÃ©.'",
        ),
        "sfc_scannow" => executer_cmd("sfc", &["/scannow"]),
        "dism_restore" => executer_cmd("dism", &["/Online", "/Cleanup-Image", "/RestoreHealth"]),
        "reset_reseau_complet" => {
            let a = executer_cmd("netsh", &["winsock", "reset"]);
            let b = executer_cmd("netsh", &["int", "ip", "reset"]);
            format!("{}\n{}", a, b)
        }
        "reparer_store_icones" => executer_powershell(
            r#"Get-AppXPackage -AllUsers *WindowsStore* | Foreach {Add-AppxPackage -DisableDevelopmentMode -Register "$($_.InstallLocation)\AppXManifest.xml" -ErrorAction SilentlyContinue}; Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Remove-Item "$env:LOCALAPPDATA\IconCache.db" -Force -ErrorAction SilentlyContinue; Start-Process explorer.exe; Write-Output 'Windows Store rÃ©-enregistrÃ© et cache icÃ´nes reconstruit.'"#,
        ),
        "reparer_wmi_registre" => executer_powershell(
            r#"$v = winmgmt /verifyrepository; $dir = "$env:USERPROFILE\Desktop\LullaDeck_Registry_Backup"; New-Item -Path $dir -ItemType Directory -Force | Out-Null; reg export HKCU "$dir\HKCU.reg" /y | Out-Null; Write-Output ($v -join ' '); Write-Output "Sauvegarde registre exportÃ©e vers $dir""#,
        ),
        "theme_windows_sombre" => executer_powershell(
            r"$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'; Set-ItemProperty -Path $p -Name AppsUseLightTheme -Value 0; Set-ItemProperty -Path $p -Name SystemUsesLightTheme -Value 0; Write-Output 'Mode Sombre Windows activÃ©.'",
        ),
        "theme_windows_clair" => executer_powershell(
            r"$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'; Set-ItemProperty -Path $p -Name AppsUseLightTheme -Value 1; Set-ItemProperty -Path $p -Name SystemUsesLightTheme -Value 1; Write-Output 'Mode Clair Windows restaurÃ©.'",
        ),
        "afficher_extensions_cachees" => executer_powershell(
            r"$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'; Set-ItemProperty -Path $p -Name HideFileExt -Value 0; Write-Output 'Extensions de fichiers dÃ©sormais visibles.'",
        ),
        "masquer_extensions_cachees" => executer_powershell(
            r"$p = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'; Set-ItemProperty -Path $p -Name HideFileExt -Value 1; Write-Output 'Extensions de fichiers masquÃ©es (marche arriÃ¨re).'",
        ),
        "desactiver_telemetrie" => executer_powershell(
            r"Stop-Service -Name DiagTrack -Force -ErrorAction SilentlyContinue; Set-Service -Name DiagTrack -StartupType Disabled -ErrorAction SilentlyContinue; New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' -Force | Out-Null; Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' -Name AllowTelemetry -Value 0; Write-Output 'TÃ©lÃ©mÃ©trie et service DiagTrack dÃ©sactivÃ©s.'",
        ),
        "reactiver_telemetrie" => executer_powershell(
            r"Set-Service -Name DiagTrack -StartupType Automatic -ErrorAction SilentlyContinue; Start-Service -Name DiagTrack -ErrorAction SilentlyContinue; Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' -Name AllowTelemetry -ErrorAction SilentlyContinue; Write-Output 'TÃ©lÃ©mÃ©trie et service DiagTrack rÃ©activÃ©s (marche arriÃ¨re).'",
        ),
        "desactiver_apps_arriere_plan" => executer_powershell(
            r"New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications' -Force | Out-Null; Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications' -Name GlobalUserDisabled -Value 1; Write-Output 'Applications en arriÃ¨re-plan dÃ©sactivÃ©es.'",
        ),
        "reactiver_apps_arriere_plan" => executer_powershell(
            r"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications' -Name GlobalUserDisabled -Value 0 -ErrorAction SilentlyContinue; Write-Output 'Applications en arriÃ¨re-plan rÃ©activÃ©es (marche arriÃ¨re).'",
        ),
        "plan_ultime" => executer_powershell(
            "$out = powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61; powercfg /setactive e9a42b02-d5df-448d-aa00-03f14749eb61; Write-Output 'Plan Performances Optimales activÃ©.'",
        ),
        "plan_equilibre" => executer_cmd("powercfg", &["/setactive", "381b4222-f694-41f0-9685-ff5bb260df2e"]),
        "clic_droit_rapide" => executer_powershell(
            r"$p = 'HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32'; New-Item -Path $p -Force | Out-Null; Set-ItemProperty -Path $p -Name '(Default)' -Value ''; Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Start-Process explorer.exe; Write-Output 'Menu clic droit classique rapide activÃ©.'",
        ),
        "clic_droit_win11" => executer_powershell(
            r"Remove-Item -Path 'HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}' -Recurse -Force -ErrorAction SilentlyContinue; Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Start-Process explorer.exe; Write-Output 'Menu clic droit Windows 11 moderne restaurÃ© (marche arriÃ¨re).'",
        ),
        "retirer_meteo_cortana" => executer_powershell(
            r"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Feeds' -Name ShellFeedsTaskbarViewMode -Value 2 -ErrorAction SilentlyContinue; New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' -Force | Out-Null; Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' -Name AllowCortana -Value 0; Write-Output 'Widget MÃ©tÃ©o masquÃ© et Cortana dÃ©sactivÃ©.'",
        ),
        "restaurer_meteo_cortana" => executer_powershell(
            r"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Feeds' -Name ShellFeedsTaskbarViewMode -Value 0 -ErrorAction SilentlyContinue; Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' -Name AllowCortana -ErrorAction SilentlyContinue; Write-Output 'Widget MÃ©tÃ©o et Cortana restaurÃ©s (marche arriÃ¨re).'",
        ),
        "defender_desactiver_cloud" => executer_powershell(
            "Set-MpPreference -MAPSReporting Disabled -SubmitSamplesConsent NeverSend -ErrorAction Stop; Write-Output 'Envoi Cloud et Ã©chantillons Windows Defender dÃ©sactivÃ©s.'",
        ),
        "defender_reactiver_cloud" => executer_powershell(
            "Set-MpPreference -MAPSReporting Advanced -SubmitSamplesConsent SendSafeSamples -ErrorAction Stop; Write-Output 'Envoi Cloud Windows Defender rÃ©activÃ© (marche arriÃ¨re).'",
        ),
        "defender_desactiver_temps_reel" => executer_powershell(
            "Set-MpPreference -DisableRealtimeMonitoring $true -DisableBehaviorMonitoring $true -ErrorAction Stop; Write-Output 'Protection temps rÃ©el et comportementale Defender dÃ©sactivÃ©e.'",
        ),
        "defender_reactiver_temps_reel" => executer_powershell(
            "Set-MpPreference -DisableRealtimeMonitoring $false -DisableBehaviorMonitoring $false -ErrorAction Stop; Write-Output 'Protection temps rÃ©el et comportementale Defender rÃ©activÃ©e (marche arriÃ¨re).'",
        ),
        "point_restauration" => executer_powershell(
            "Checkpoint-Computer -Description 'LullaDeck_Securite' -RestorePointType 'MODIFY_SETTINGS' -ErrorAction Stop; Write-Output 'Point de restauration systÃ¨me crÃ©Ã©.'",
        ),
        "bloquer_historique_activites" => executer_powershell(
            r"New-Item -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo' -Force | Out-Null; Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo' -Name Enabled -Value 0; New-Item -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' -Force | Out-Null; Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' -Name EnableActivityFeed -Value 0; Write-Output 'Identifiant publicitaire et historique d'activitÃ©s bloquÃ©s.'",
        ),
        "reactiver_historique_activites" => executer_powershell(
            r"Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo' -Name Enabled -Value 1 -ErrorAction SilentlyContinue; Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' -Name EnableActivityFeed -ErrorAction SilentlyContinue; Write-Output 'Historique d'activitÃ©s et pub ID rÃ©activÃ©s (marche arriÃ¨re).'",
        ),
        "durcir_uac_autorun" => executer_powershell(
            r"New-Item -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer' -Force | Out-Null; Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer' -Name NoDriveTypeAutoRun -Value 255; Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' -Name EnableLUA -Value 1; Write-Output 'AutoRun USB bloquÃ© (255) et UAC actif vÃ©rifiÃ©.'",
        ),
        "restaurer_autorun" => executer_powershell(
            r"Remove-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer' -Name NoDriveTypeAutoRun -ErrorAction SilentlyContinue; Write-Output 'AutoRun Windows restaurÃ© par dÃ©faut (marche arriÃ¨re).'",
        ),
        "tester_ping_latence" => executer_powershell(
            r#"$p1 = Test-Connection -ComputerName 1.1.1.1 -Count 2 -ErrorAction SilentlyContinue | Measure-Object ResponseTime -Average; $p2 = Test-Connection -ComputerName 8.8.8.8 -Count 2 -ErrorAction SilentlyContinue | Measure-Object ResponseTime -Average; Write-Output ("Ping Cloudflare (1.1.1.1) : " + [math]::Round($p1.Average, 1) + " ms | Ping Google (8.8.8.8) : " + [math]::Round($p2.Average, 1) + " ms")"#,
        ),
        "afficher_mdp_wifi" => executer_powershell(
            r#"$ssid = (netsh wlan show interfaces | Select-String 'SSID' | Where-Object { $_ -notmatch 'BSSID' } | Select-Object -First 1) -replace '.*:\s*', ''; if ([string]::IsNullOrWhiteSpace($ssid)) { Write-Output 'Aucune connexion Wi-Fi active dÃ©tectÃ©e.' } else { $pwd = (netsh wlan show profile name="$ssid" key=clear | Select-String 'Contenu de la cl|Key Content') -replace '.*:\s*', ''; Write-Output "RÃ©seau Wi-Fi : $ssid | Mot de passe : $pwd" }"#,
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
                format!("Commande {} terminÃ©e (code {:?}).", programme, out.status.code())
            } else {
                propre
            }
        }
        Err(e) => format!("Erreur exÃ©cution {} : {}", programme, e),
    }
}

fn executer_powershell(script: &str) -> String {
    executer_cmd(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script],
    )
}