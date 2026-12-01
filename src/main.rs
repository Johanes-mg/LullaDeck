#![windows_subsystem = "windows"]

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
    nettoyer_caches_navigateurs_direct, redemarrer_windows_maintenant, reinitialiser_dns_dhcp,
    CategorieAction,
};
use admin::{
    configurer_lancement_windows, est_administrateur, ouvrir_lien_externe,
    relancer_en_administrateur,
};
use eframe::egui;
use i18n::{textes, Langue};
use services::{
    appliquer_profil_services, basculer_programme_demarrage, changer_etat_service,
    changer_mode_demarrage, lister_programmes_demarrage, lister_services, InfoService,
    ProgrammeDemarrage,
};
use session::{
    activer_licence_pour_machine, charger_session, exporter_configuration_bureau,
    obtenir_empreinte_machine, reinitialiser_session, sauvegarder_session, DonneesSession,
};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use systeme::{collecter_caracteristiques, exporter_rapport_pc, CaracteristiquesPc};
use theme::{
    appliquer_style_complet, charger_icone_fenetre, couleur_accent_depuis_code,
    installer_polices_pro, GestionnaireTextures, ModeTheme, StylePolice,
};

const COULEUR_OR_PRO: egui::Color32 = egui::Color32::from_rgb(212, 175, 55);
const COULEUR_CYAN_DOUX: egui::Color32 = egui::Color32::from_rgb(0, 180, 216);
const COULEUR_BLEU_WIN11: egui::Color32 = egui::Color32::from_rgb(0, 120, 212);
const COULEUR_SAUGE_OK: egui::Color32 = egui::Color32::from_rgb(56, 178, 152);
const COULEUR_ALERTE_DOUX: egui::Color32 = egui::Color32::from_rgb(217, 119, 119);

#[derive(Clone, Copy, PartialEq, Eq)]
enum OngletNavigation {
    Accueil,
    Nettoyage,
    Reparation,
    ServicesDemarrage,
    InfosDiagnostic,
    Optimisation,
    Securite,
    Reseau,
    Parametres,
    LicenceAPropos,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FiltreEtatService {
    Tous,
    EnCours,
    Arretes,
}

enum ReponseFond {
    ResultatAction {
        message: String,
        proposer_redemarrage: bool,
    },
    VerificationNavigateurs(Vec<String>),
    DonneesServicesEtDemarrage(Vec<InfoService>, Vec<ProgrammeDemarrage>),
    InfosPc(CaracteristiquesPc),
}

enum CommandeFond {
    ExecuterAction {
        id: String,
        demande_redemarrage: bool,
    },
    ExecuterLot {
        etapes: Vec<String>,
        demande_redemarrage: bool,
        avec_point_restauration: bool,
    },
    VerifierAvantNettoyageNav,
    FermerNavEtNettoyer,
    NettoyerNavSansFermer,
    DesinstallerApp {
        motif: String,
        nom: String,
    },
    AppliquerDns {
        primaire: String,
        secondaire: String,
    },
    ReinitialiserDns,
    ChargerServicesEtDemarrage,
    ActionService {
        nom: String,
        demarrer: bool,
    },
    ModeService {
        nom: String,
        mode: String,
    },
    ProfilServices {
        mode_gaming: bool,
    },
    BasculerDemarrage {
        nom: String,
        emplacement: String,
        activer: bool,
    },
    ChargerInfosPc {
        inclure_pro: bool,
    },
}

struct LullaDeckApp {
    session: DonneesSession,
    langue: Langue,
    mode_theme: ModeTheme,
    style_police: StylePolice,
    theme_sombre_effectif: bool,
    dernier_controle_theme: Instant,
    onglet: OngletNavigation,
    sous_onglet_nettoyage: usize,
    sous_onglet_services: usize,
    filtre_etat_service: FiltreEtatService,
    est_admin: bool,
    textures: GestionnaireTextures,
    tx_cmd: Sender<CommandeFond>,
    rx_rep: Receiver<ReponseFond>,
    tache_en_cours: bool,
    journal_sortie: String,
    services: Vec<InfoService>,
    programmes_demarrage: Vec<ProgrammeDemarrage>,
    filtre_service: String,
    infos_pc: Option<CaracteristiquesPc>,
    saisie_cle: String,
    message_licence: String,
    session_modifiee: bool,
    navigateurs_detectes: Vec<String>,
    popup_navigateurs_ouverte: bool,
    popup_redemarrage_ouverte: bool,
    popup_merci_ouverte: bool,
    dns_perso_primaire: String,
    dns_perso_secondaire: String,
}

impl LullaDeckApp {
    fn nouveau(cc: &eframe::CreationContext<'_>) -> Self {
        let session = charger_session();
        let langue = Langue::depuis_code(&session.langue);
        let mode_theme = ModeTheme::depuis_code(&session.mode_theme);
        let style_police = StylePolice::depuis_code(&session.style_police);
        let theme_sombre_effectif = mode_theme.est_sombre_effectif();

        installer_polices_pro(&cc.egui_ctx, style_police);
        appliquer_style_complet(
            &cc.egui_ctx,
            theme_sombre_effectif,
            &session.couleur_accent,
            session.echelle_police,
            session.mode_compact,
        );

        let (tx_cmd, rx_cmd) = mpsc::channel::<CommandeFond>();
        let (tx_rep, rx_rep) = mpsc::channel::<ReponseFond>();

        std::thread::spawn(move || {
            while let Ok(cmd) = rx_cmd.recv() {
                match cmd {
                    CommandeFond::ExecuterAction {
                        id,
                        demande_redemarrage,
                    } => {
                        let res = executer_action(&id);
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: res,
                            proposer_redemarrage: demande_redemarrage,
                        });
                    }
                    CommandeFond::ExecuterLot {
                        etapes,
                        demande_redemarrage,
                        avec_point_restauration,
                    } => {
                        let mut sorties = Vec::new();
                        if avec_point_restauration {
                            sorties.push(executer_action("point_restauration"));
                        }
                        for id in etapes {
                            sorties.push(executer_action(&id));
                        }
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: sorties.join("
"),
                            proposer_redemarrage: demande_redemarrage,
                        });
                    }
                    CommandeFond::VerifierAvantNettoyageNav => {
                        let navs = detecter_navigateurs_ouverts();
                        if navs.is_empty() {
                            let res = nettoyer_caches_navigateurs_direct();
                            let _ = tx_rep.send(ReponseFond::ResultatAction {
                                message: res,
                                proposer_redemarrage: false,
                            });
                        } else {
                            let _ = tx_rep.send(ReponseFond::VerificationNavigateurs(navs));
                        }
                    }
                    CommandeFond::FermerNavEtNettoyer => {
                        let res = fermer_navigateurs_et_nettoyer();
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: res,
                            proposer_redemarrage: false,
                        });
                    }
                    CommandeFond::NettoyerNavSansFermer => {
                        let res = nettoyer_caches_navigateurs_direct();
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: format!(
                                "{} (Fichiers verrouilles ignores).",
                                res
                            ),
                            proposer_redemarrage: false,
                        });
                    }
                    CommandeFond::DesinstallerApp { motif, nom } => {
                        let res = desinstaller_bloatware(&motif, &nom);
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: res,
                            proposer_redemarrage: false,
                        });
                    }
                    CommandeFond::AppliquerDns {
                        primaire,
                        secondaire,
                    } => {
                        let res = appliquer_dns_reseau(&primaire, &secondaire);
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: res,
                            proposer_redemarrage: false,
                        });
                    }
                    CommandeFond::ReinitialiserDns => {
                        let res = reinitialiser_dns_dhcp();
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: res,
                            proposer_redemarrage: false,
                        });
                    }
                    CommandeFond::ChargerServicesEtDemarrage => {
                        let srvs = lister_services();
                        let progs = lister_programmes_demarrage();
                        let _ = tx_rep.send(ReponseFond::DonneesServicesEtDemarrage(srvs, progs));
                    }
                    CommandeFond::ActionService { nom, demarrer } => {
                        let msg = changer_etat_service(&nom, demarrer);
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: msg,
                            proposer_redemarrage: false,
                        });
                        let srvs = lister_services();
                        let progs = lister_programmes_demarrage();
                        let _ = tx_rep.send(ReponseFond::DonneesServicesEtDemarrage(srvs, progs));
                    }
                    CommandeFond::ModeService { nom, mode } => {
                        let msg = changer_mode_demarrage(&nom, &mode);
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: msg,
                            proposer_redemarrage: false,
                        });
                        let srvs = lister_services();
                        let progs = lister_programmes_demarrage();
                        let _ = tx_rep.send(ReponseFond::DonneesServicesEtDemarrage(srvs, progs));
                    }
                    CommandeFond::ProfilServices { mode_gaming } => {
                        let msg = appliquer_profil_services(mode_gaming);
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: msg,
                            proposer_redemarrage: false,
                        });
                        let srvs = lister_services();
                        let progs = lister_programmes_demarrage();
                        let _ = tx_rep.send(ReponseFond::DonneesServicesEtDemarrage(srvs, progs));
                    }
                    CommandeFond::BasculerDemarrage {
                        nom,
                        emplacement,
                        activer,
                    } => {
                        let msg = basculer_programme_demarrage(&nom, &emplacement, activer);
                        let _ = tx_rep.send(ReponseFond::ResultatAction {
                            message: msg,
                            proposer_redemarrage: false,
                        });
                        let srvs = lister_services();
                        let progs = lister_programmes_demarrage();
                        let _ = tx_rep.send(ReponseFond::DonneesServicesEtDemarrage(srvs, progs));
                    }
                    CommandeFond::ChargerInfosPc { inclure_pro } => {
                        let infos = collecter_caracteristiques(inclure_pro);
                        let _ = tx_rep.send(ReponseFond::InfosPc(infos));
                    }
                }
            }
        });

        let est_pro_initial = session.est_pro;
        let mut app = Self {
            session,
            langue,
            mode_theme,
            style_police,
            theme_sombre_effectif,
            dernier_controle_theme: Instant::now(),
            onglet: OngletNavigation::Accueil,
            sous_onglet_nettoyage: 0,
            sous_onglet_services: 0,
            filtre_etat_service: FiltreEtatService::Tous,
            est_admin: est_administrateur(),
            textures: GestionnaireTextures::nouveau(),
            tx_cmd,
            rx_rep,
            tache_en_cours: false,
            journal_sortie: "Pret.".to_string(),
            services: Vec::new(),
            programmes_demarrage: Vec::new(),
            filtre_service: String::new(),
            infos_pc: None,
            saisie_cle: String::new(),
            message_licence: String::new(),
            session_modifiee: false,
            navigateurs_detectes: Vec::new(),
            popup_navigateurs_ouverte: false,
            popup_redemarrage_ouverte: false,
            popup_merci_ouverte: false,
            dns_perso_primaire: "1.1.1.1".to_string(),
            dns_perso_secondaire: "1.0.0.1".to_string(),
        };

        app.tache_en_cours = true;
        let _ = app.tx_cmd.send(CommandeFond::ChargerInfosPc {
            inclure_pro: est_pro_initial,
        });
        app
    }

    fn synchroniser_style(&mut self, ctx: &egui::Context) {
        self.theme_sombre_effectif = self.mode_theme.est_sombre_effectif();
        appliquer_style_complet(
            ctx,
            self.theme_sombre_effectif,
            &self.session.couleur_accent,
            self.session.echelle_police,
            self.session.mode_compact,
        );
    }

    fn traiter_reponses(&mut self) {
        while let Ok(rep) = self.rx_rep.try_recv() {
            self.tache_en_cours = false;
            match rep {
                ReponseFond::ResultatAction {
                    message,
                    proposer_redemarrage,
                } => {
                    self.journal_sortie = message;
                    if proposer_redemarrage {
                        self.popup_redemarrage_ouverte = true;
                    }
                }
                ReponseFond::VerificationNavigateurs(navs) => {
                    self.navigateurs_detectes = navs;
                    self.popup_navigateurs_ouverte = true;
                }
                ReponseFond::DonneesServicesEtDemarrage(srvs, progs) => {
                    self.services = srvs;
                    self.programmes_demarrage = progs;
                }
                ReponseFond::InfosPc(infos) => {
                    self.infos_pc = Some(infos);
                }
            }
        }
    }

    fn bouton_navbar(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        cible: OngletNavigation,
        titre: &str,
        sous_titre: &str,
        icone: &str,
    ) -> bool {
        let actif = self.onglet == cible;
        let accent = couleur_accent_depuis_code(&self.session.couleur_accent);
        let fond = if actif {
            accent
        } else if self.theme_sombre_effectif {
            egui::Color32::from_rgb(26, 30, 54)
        } else {
            egui::Color32::from_rgb(235, 240, 249)
        };
        let couleur_texte = if actif {
            egui::Color32::WHITE
        } else if self.theme_sombre_effectif {
            egui::Color32::from_rgb(228, 234, 246)
        } else {
            egui::Color32::from_rgb(28, 36, 56)
        };

        let mut clique = false;
        let frame = egui::Frame::none()
            .fill(fond)
            .rounding(11.0)
            .inner_margin(egui::Margin::symmetric(10.0, 6.0));

        let resp = frame
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if let Some(tex) = self.textures.obtenir(ctx, icone) {
                        ui.image((tex.id(), egui::vec2(22.0, 22.0)));
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(egui::RichText::new(titre).strong().color(couleur_texte));
                        ui.label(
                            egui::RichText::new(sous_titre)
                                .size(11.0)
                                .color(couleur_texte.linear_multiply(0.82)),
                        );
                    });
                });
            })
            .response
            .interact(egui::Sense::click());

        if resp.clicked() {
            self.onglet = cible;
            clique = true;
        }
        clique
    }

    fn afficher_barre_laterale(&mut self, ctx: &egui::Context) {
        let tr = textes(self.langue);
        egui::SidePanel::left("panneau_navigation")
            .resizable(false)
            .exact_width(258.0)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                egui::Frame::none()
                    .fill(if self.theme_sombre_effectif {
                        egui::Color32::from_rgb(28, 32, 58)
                    } else {
                        egui::Color32::from_rgb(228, 234, 246)
                    })
                    .rounding(14.0)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if let Some(tex) = self.textures.obtenir(ctx, "logo.png") {
                                ui.image((tex.id(), egui::vec2(36.0, 36.0)));
                            }
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.heading("LullaDeck");
                                if self.session.est_pro {
                                    ui.colored_label(COULEUR_OR_PRO, tr.edition_pro);
                                } else {
                                    ui.colored_label(COULEUR_CYAN_DOUX, tr.edition_free);
                                }
                            });
                        });

                        ui.add_space(4.0);
                        if self.est_admin {
                            ui.colored_label(COULEUR_SAUGE_OK, tr.admin_ok);
                        } else {
                            ui.colored_label(COULEUR_ALERTE_DOUX, tr.admin_non);
                            if ui.button(tr.btn_admin).clicked() && relancer_en_administrateur() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        }
                    });

                ui.add_space(8.0);

                egui::ScrollArea::vertical()
                    .id_source("scroll_navbar")
                    .max_height(ui.available_height() - 10.0)
                    .show(ui, |ui| {
                        self.bouton_navbar(
                            ctx,
                            ui,
                            OngletNavigation::Accueil,
                            tr.nav_accueil,
                            tr.nav_accueil_sub,
                            "cat_accueil.png",
                        );
                        ui.add_space(4.0);

                        self.bouton_navbar(
                            ctx,
                            ui,
                            OngletNavigation::Nettoyage,
                            tr.nav_nettoyage,
                            tr.nav_nettoyage_sub,
                            "cat_nettoyage.png",
                        );
                        ui.add_space(4.0);

                        self.bouton_navbar(
                            ctx,
                            ui,
                            OngletNavigation::Reparation,
                            tr.nav_reparation,
                            tr.nav_reparation_sub,
                            "cat_reparation.png",
                        );
                        ui.add_space(4.0);

                        if self.bouton_navbar(
                            ctx,
                            ui,
                            OngletNavigation::ServicesDemarrage,
                            tr.nav_services,
                            tr.nav_services_sub,
                            "cat_services.png",
                        ) && self.services.is_empty()
                            && !self.tache_en_cours
                        {
                            self.tache_en_cours = true;
                            let _ = self.tx_cmd.send(CommandeFond::ChargerServicesEtDemarrage);
                        }
                        ui.add_space(4.0);

                        if self.bouton_navbar(
                            ctx,
                            ui,
                            OngletNavigation::InfosDiagnostic,
                            tr.nav_infos,
                            tr.nav_infos_sub,
                            "cat_systeme.png",
                        ) && self.infos_pc.is_none()
                            && !self.tache_en_cours
                        {
                            self.tache_en_cours = true;
                            let _ = self.tx_cmd.send(CommandeFond::ChargerInfosPc {
                                inclure_pro: self.session.est_pro,
                            });
                        }
                        ui.add_space(4.0);

                        self.bouton_navbar(
                            ctx,
                            ui,
                            OngletNavigation::Optimisation,
                            tr.nav_optimisation,
                            tr.nav_optimisation_sub,
                            "cat_optimisation.png",
                        );
                        ui.add_space(4.0);

                        self.bouton_navbar(
                            ctx,
                            ui,
                            OngletNavigation::Securite,
                            tr.nav_securite,
                            tr.nav_securite_sub,
                            "cat_securite.png",
                        );
                        ui.add_space(4.0);

                        self.bouton_navbar(
                            ctx,
                            ui,
                            OngletNavigation::Reseau,
                            tr.nav_reseau,
                            tr.nav_reseau_sub,
                            "cat_reseau.png",
                        );

                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(6.0);

                        self.bouton_navbar(
                            ctx,
                            ui,
                            OngletNavigation::Parametres,
                            tr.nav_parametres,
                            tr.nav_parametres_sub,
                            "cat_parametres.png",
                        );
                        ui.add_space(4.0);

                        self.bouton_navbar(
                            ctx,
                            ui,
                            OngletNavigation::LicenceAPropos,
                            tr.nav_licence,
                            tr.nav_licence_sub,
                            "action_pro.png",
                        );
                    });
            });
    }

    fn hauteur_zone_centrale(&self, ui: &egui::Ui) -> f32 {
        if self.session.afficher_console {
            (ui.available_height() - 140.0).max(220.0)
        } else {
            (ui.available_height() - 16.0).max(260.0)
        }
    }

    fn afficher_parametres(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let tr = textes(self.langue);
        ui.heading(tr.param_titre);
        ui.add_space(6.0);

        let hauteur = self.hauteur_zone_centrale(ui);
        egui::ScrollArea::vertical()
            .id_source("scroll_parametres")
            .max_height(hauteur)
            .show(ui, |ui| {
                egui::Frame::group(ui.style())
                    .inner_margin(14.0)
                    .rounding(12.0)
                    .show(ui, |ui| {
                        ui.strong(tr.param_langue);
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            for &lang in Langue::toutes() {
                                let selectionne = self.langue == lang;
                                let frame = egui::Frame::none()
                                    .fill(if selectionne {
                                        couleur_accent_depuis_code(&self.session.couleur_accent)
                                    } else if self.theme_sombre_effectif {
                                        egui::Color32::from_rgb(32, 37, 66)
                                    } else {
                                        egui::Color32::from_rgb(230, 236, 245)
                                    })
                                    .rounding(8.0)
                                    .inner_margin(egui::Margin::symmetric(12.0, 8.0));

                                let resp = frame
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            if let Some(tex) =
                                                self.textures.obtenir(ctx, lang.drapeau())
                                            {
                                                ui.image((tex.id(), egui::vec2(26.0, 18.0)));
                                            }
                                            let col = if selectionne {
                                                egui::Color32::WHITE
                                            } else if self.theme_sombre_effectif {
                                                egui::Color32::from_rgb(230, 235, 245)
                                            } else {
                                                egui::Color32::from_rgb(25, 35, 50)
                                            };
                                            ui.label(
                                                egui::RichText::new(lang.nom()).strong().color(col),
                                            );
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click());

                                if resp.clicked() {
                                    self.langue = lang;
                                    self.session.langue = lang.code().to_string();
                                    self.session_modifiee = true;
                                }
                            }
                        });
                    });

                ui.add_space(10.0);
                egui::Frame::group(ui.style())
                    .inner_margin(14.0)
                    .rounding(12.0)
                    .show(ui, |ui| {
                        ui.strong(tr.param_apparence);
                        ui.add_space(6.0);

                        ui.horizontal_wrapped(|ui| {
                            let modes = [
                                (ModeTheme::AutoSysteme, "Intelligent (Sync Windows)"),
                                (ModeTheme::AutoHoraire, "Intelligent (Jour/Nuit 06h-18h)"),
                                (ModeTheme::Sombre, "Nuit Lullaby (Sombre)"),
                                (ModeTheme::Clair, "Matin Doux (Clair)"),
                            ];
                            for (m, label) in modes {
                                if ui.selectable_label(self.mode_theme == m, label).clicked() {
                                    self.mode_theme = m;
                                    self.session.mode_theme = m.code().to_string();
                                    self.session_modifiee = true;
                                    self.synchroniser_style(ctx);
                                }
                            }
                        });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label("Couleur d'accentuation :");
                            let accents = [
                                ("win11", "Bleu Windows 11"),
                                ("cyan", "Cyan Profond"),
                                ("indigo", "Violet Nuit Lullaby"),
                                ("ambre", "Or Ambre PRO"),
                                ("sauge", "Vert Sauge Doux"),
                            ];
                            for (code, nom) in accents {
                                if ui
                                    .selectable_label(self.session.couleur_accent == code, nom)
                                    .clicked()
                                {
                                    self.session.couleur_accent = code.to_string();
                                    self.session_modifiee = true;
                                    self.synchroniser_style(ctx);
                                }
                            }
                        });
                    });

                ui.add_space(10.0);
                egui::Frame::group(ui.style())
                    .inner_margin(14.0)
                    .rounding(12.0)
                    .show(ui, |ui| {
                        ui.strong(tr.param_polices);
                        ui.add_space(6.0);

                        ui.horizontal(|ui| {
                            ui.label("Famille de police :");
                            let polices = [
                                (StylePolice::ModerneSans, "Segoe UI Moderne (Sans-Serif)"),
                                (StylePolice::TechniqueMono, "Cascadia / Consolas (Technique)"),
                                (StylePolice::EditorialSerif, "Georgia (Editorial)"),
                            ];
                            for (sp, nom) in polices {
                                if ui.selectable_label(self.style_police == sp, nom).clicked() {
                                    self.style_police = sp;
                                    self.session.style_police = sp.code().to_string();
                                    self.session_modifiee = true;
                                    installer_polices_pro(ctx, sp);
                                    self.synchroniser_style(ctx);
                                }
                            }
                        });

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label("Taille globale du texte :");
                            if ui
                                .add(
                                    egui::Slider::new(&mut self.session.echelle_police, 0.85..=1.25)
                                        .step_by(0.05)
                                        .suffix("x"),
                                )
                                .changed()
                            {
                                self.session_modifiee = true;
                                self.synchroniser_style(ctx);
                            }
                            if ui.button("1.0x").clicked() {
                                self.session.echelle_police = 1.0;
                                self.session_modifiee = true;
                                self.synchroniser_style(ctx);
                            }
                        });

                        if ui
                            .checkbox(
                                &mut self.session.mode_compact,
                                "Mode affichage compact (espacements reduits pour petits ecrans)",
                            )
                            .changed()
                        {
                            self.session_modifiee = true;
                            self.synchroniser_style(ctx);
                        }
                    });

                ui.add_space(10.0);
                egui::Frame::group(ui.style())
                    .inner_margin(14.0)
                    .rounding(12.0)
                    .show(ui, |ui| {
                        ui.strong(tr.param_comportement);
                        ui.add_space(6.0);

                        if ui
                            .checkbox(
                                &mut self.session.point_restauration_auto,
                                "Creer automatiquement un point de restauration avant l'Optimisation Complete PRO",
                            )
                            .changed()
                        {
                            self.session_modifiee = true;
                        }

                        if ui
                            .checkbox(
                                &mut self.session.lancer_avec_windows,
                                "Demarrer LullaDeck automatiquement a l'ouverture de session Windows",
                            )
                            .changed()
                        {
                            self.session_modifiee = true;
                            self.journal_sortie =
                                configurer_lancement_windows(self.session.lancer_avec_windows);
                        }

                        if ui
                            .checkbox(
                                &mut self.session.afficher_console,
                                "Afficher la console d'execution en bas de la fenetre",
                            )
                            .changed()
                        {
                            self.session_modifiee = true;
                        }

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Exporter mes reglages (Bureau)").clicked() {
                                self.journal_sortie = exporter_configuration_bureau(&self.session);
                            }
                            if ui.button("Reinitialiser tous les parametres").clicked() {
                                let est_pro = self.session.est_pro;
                                let sig = self.session.signature_licence.clone();
                                let pc_id = self.session.empreinte_machine.clone();
                                self.session = reinitialiser_session();
                                self.session.est_pro = est_pro;
                                self.session.signature_licence = sig;
                                self.session.empreinte_machine = pc_id;
                                self.langue = Langue::Fr;
                                self.mode_theme = ModeTheme::AutoSysteme;
                                self.style_police = StylePolice::ModerneSans;
                                installer_polices_pro(ctx, self.style_police);
                                self.synchroniser_style(ctx);
                                self.session_modifiee = true;
                                self.journal_sortie =
                                    "Parametres reinitialises aux valeurs par defaut.".to_string();
                            }
                        });
                    });
            });
    }

    fn afficher_accueil(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let tr = textes(self.langue);
        ui.heading(tr.nav_accueil);
        ui.add_space(6.0);

        let hauteur = self.hauteur_zone_centrale(ui);
        egui::ScrollArea::vertical()
            .id_source("scroll_accueil")
            .max_height(hauteur)
            .show(ui, |ui| {
                egui::Frame::group(ui.style())
                    .inner_margin(14.0)
                    .rounding(12.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if let Some(tex) = self.textures.obtenir(ctx, "action_clean.png") {
                                ui.image((tex.id(), egui::vec2(32.0, 32.0)));
                            }
                            ui.vertical(|ui| {
                                ui.heading("Nettoyage Express (Gratuit)");
                                ui.label("Cochez les operations de nettoyage a enchainer en 1 clic :");
                            });
                        });
                        ui.add_space(8.0);

                        if ui
                            .checkbox(&mut self.session.express_corbeille, "Vider la corbeille Windows")
                            .changed()
                        {
                            self.session_modifiee = true;
                        }
                        if ui
                            .checkbox(&mut self.session.express_temp, "Purger Temp, %temp% et Prefetch")
                            .changed()
                        {
                            self.session_modifiee = true;
                        }
                        if ui
                            .checkbox(&mut self.session.express_dns, "Vider le cache DNS (ipconfig /flushdns)")
                            .changed()
                        {
                            self.session_modifiee = true;
                        }
                        if self.session.est_pro
                            && ui
                                .checkbox(
                                    &mut self.session.express_navigateurs,
                                    "Nettoyer caches navigateurs & miniatures (PRO)",
                                )
                                .changed()
                        {
                            self.session_modifiee = true;
                        }

                        ui.add_space(10.0);
                        let btn_express = egui::Button::new(
                            egui::RichText::new("LANCER LE NETTOYAGE EXPRESS")
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(COULEUR_BLEU_WIN11)
                        .min_size(egui::vec2(280.0, 38.0));

                        if ui.add_enabled(!self.tache_en_cours, btn_express).clicked() {
                            let mut etapes = Vec::new();
                            if self.session.express_corbeille {
                                etapes.push("vider_corbeille".to_string());
                            }
                            if self.session.express_temp {
                                etapes.push("nettoyer_temp".to_string());
                            }
                            if self.session.express_dns {
                                etapes.push("vider_dns".to_string());
                            }
                            if self.session.est_pro && self.session.express_navigateurs {
                                etapes.push("nettoyer_navigateurs_miniatures".to_string());
                            }
                            if etapes.is_empty() {
                                self.journal_sortie = "Cochez au moins une option.".to_string();
                            } else {
                                self.tache_en_cours = true;
                                self.journal_sortie = "Nettoyage Express en cours...".to_string();
                                let _ = self.tx_cmd.send(CommandeFond::ExecuterLot {
                                    etapes,
                                    demande_redemarrage: false,
                                    avec_point_restauration: false,
                                });
                            }
                        }
                    });

                ui.add_space(12.0);

                egui::Frame::group(ui.style())
                    .inner_margin(14.0)
                    .rounding(12.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if let Some(tex) = self.textures.obtenir(ctx, "action_boost.png") {
                                ui.image((tex.id(), egui::vec2(32.0, 32.0)));
                            }
                            ui.vertical(|ui| {
                                ui.heading("Optimisation Complete (PRO)");
                                ui.label("Applique en lot vos reglages de performance et de confidentialite :");
                            });
                        });
                        ui.add_space(8.0);

                        if ui
                            .checkbox(&mut self.session.pro_telemetrie, "Desactiver la telemetrie et DiagTrack")
                            .changed()
                        {
                            self.session_modifiee = true;
                        }
                        if ui
                            .checkbox(&mut self.session.pro_apps_fond, "Couper les applications en arriere-plan")
                            .changed()
                        {
                            self.session_modifiee = true;
                        }
                        if ui
                            .checkbox(&mut self.session.pro_plan_ultime, "Activer le plan Performances Optimales")
                            .changed()
                        {
                            self.session_modifiee = true;
                        }
                        if ui
                            .checkbox(&mut self.session.pro_clic_droit, "Activer le clic droit classique rapide (Win11)")
                            .changed()
                        {
                            self.session_modifiee = true;
                        }

                        ui.add_space(10.0);
                        if !self.session.est_pro {
                            if ui.button(tr.btn_debloquer_pro).clicked() {
                                self.onglet = OngletNavigation::LicenceAPropos;
                            }
                        } else {
                            let btn_pro = egui::Button::new(
                                egui::RichText::new("LANCER L'OPTIMISATION COMPLETE (PRO)")
                                    .strong()
                                    .color(egui::Color32::from_rgb(20, 24, 38)),
                            )
                            .fill(COULEUR_OR_PRO)
                            .min_size(egui::vec2(310.0, 38.0));

                            if ui.add_enabled(!self.tache_en_cours, btn_pro).clicked() {
                                let mut etapes = Vec::new();
                                let mut redemarrage = false;
                                if self.session.pro_telemetrie {
                                    etapes.push("desactiver_telemetrie".to_string());
                                    redemarrage = true;
                                }
                                if self.session.pro_apps_fond {
                                    etapes.push("desactiver_apps_arriere_plan".to_string());
                                }
                                if self.session.pro_plan_ultime {
                                    etapes.push("plan_ultime".to_string());
                                }
                                if self.session.pro_clic_droit {
                                    etapes.push("clic_droit_rapide".to_string());
                                }
                                if etapes.is_empty() {
                                    self.journal_sortie = "Cochez au moins une optimisation PRO.".to_string();
                                } else {
                                    self.tache_en_cours = true;
                                    self.journal_sortie = "Optimisation Complete PRO en cours...".to_string();
                                    let _ = self.tx_cmd.send(CommandeFond::ExecuterLot {
                                        etapes,
                                        demande_redemarrage: redemarrage,
                                        avec_point_restauration: self.session.point_restauration_auto,
                                    });
                                }
                            }
                        }
                    });
            });
    }

    fn afficher_grille_actions(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, cat: CategorieAction, titre_section: &str) {
        let tr = textes(self.langue);
        ui.heading(titre_section);
        ui.add_space(6.0);

        let actions: Vec<_> = catalogue_actions()
            .into_iter()
            .filter(|a| a.categorie == cat)
            .collect();

        let hauteur = self.hauteur_zone_centrale(ui);
        egui::ScrollArea::vertical()
            .id_source("scroll_actions")
            .max_height(hauteur)
            .show(ui, |ui| {
                egui::Grid::new("grille_cartes")
                    .num_columns(2)
                    .spacing([14.0, 14.0])
                    .show(ui, |ui| {
                        for (idx, act) in actions.iter().enumerate() {
                            egui::Frame::group(ui.style())
                                .inner_margin(12.0)
                                .rounding(12.0)
                                .show(ui, |ui| {
                                    ui.set_width(355.0);
                                    ui.set_min_height(132.0);
                                    ui.horizontal(|ui| {
                                        if let Some(tex) = self.textures.obtenir(ctx, act.icone) {
                                            ui.image((tex.id(), egui::vec2(32.0, 32.0)));
                                        }
                                        ui.vertical(|ui| {
                                            ui.strong(act.titre);
                                            if act.est_pro {
                                                ui.colored_label(COULEUR_OR_PRO, "EDITION PRO");
                                            } else {
                                                ui.colored_label(COULEUR_CYAN_DOUX, "GRATUIT");
                                            }
                                        });
                                    });
                                    ui.add_space(4.0);
                                    ui.label(act.description);
                                    ui.add_space(8.0);

                                    let verrouille = act.est_pro && !self.session.est_pro;
                                    if verrouille {
                                        if ui.button(tr.btn_debloquer_pro).clicked() {
                                            self.onglet = OngletNavigation::LicenceAPropos;
                                        }
                                    } else {
                                        ui.horizontal(|ui| {
                                            let bouton = ui.add_enabled(
                                                !self.tache_en_cours,
                                                egui::Button::new(tr.btn_executer),
                                            );
                                            if bouton.clicked() {
                                                if act.id == "nettoyer_navigateurs_miniatures" {
                                                    self.tache_en_cours = true;
                                                    self.journal_sortie =
                                                        "Verification des navigateurs ouverts...".to_string();
                                                    let _ = self
                                                        .tx_cmd
                                                        .send(CommandeFond::VerifierAvantNettoyageNav);
                                                } else {
                                                    self.tache_en_cours = true;
                                                    self.journal_sortie =
                                                        format!("Execution de '{}' en cours...", act.titre);
                                                    let _ = self.tx_cmd.send(CommandeFond::ExecuterAction {
                                                        id: act.id.to_string(),
                                                        demande_redemarrage: act.demande_redemarrage,
                                                    });
                                                }
                                            }

                                            if let Some(id_annul) = act.id_annulation {
                                                let btn_retour = ui.add_enabled(
                                                    !self.tache_en_cours,
                                                    egui::Button::new(act.libelle_annulation),
                                                );
                                                if btn_retour.clicked() {
                                                    self.tache_en_cours = true;
                                                    self.journal_sortie = format!(
                                                        "Marche arriere : '{}' en cours...",
                                                        act.libelle_annulation
                                                    );
                                                    let _ = self.tx_cmd.send(CommandeFond::ExecuterAction {
                                                        id: id_annul.to_string(),
                                                        demande_redemarrage: false,
                                                    });
                                                }
                                            }
                                        });
                                    }
                                });

                            if idx % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
            });
    }

    fn afficher_nettoyage_et_bloatwares(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let tr = textes(self.langue);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.sous_onglet_nettoyage, 0, "Outils de Nettoyage");
            ui.selectable_value(
                &mut self.sous_onglet_nettoyage,
                1,
                "Desinstallateur Bloatwares Windows (PRO)",
            );
        });
        ui.separator();

        if self.sous_onglet_nettoyage == 0 {
            self.afficher_grille_actions(ctx, ui, CategorieAction::Nettoyage, tr.nav_nettoyage);
        } else {
            ui.heading("Desinstallateur d'applications preinstallees (Bloatwares Windows)");
            if !self.session.est_pro {
                ui.colored_label(COULEUR_OR_PRO, "Fonctionnalite reservee a LullaDeck PRO.");
                if ui.button(tr.btn_debloquer_pro).clicked() {
                    self.onglet = OngletNavigation::LicenceAPropos;
                }
                return;
            }

            let hauteur = self.hauteur_zone_centrale(ui);
            egui::ScrollArea::vertical()
                .id_source("scroll_bloatwares")
                .max_height(hauteur)
                .show(ui, |ui| {
                    egui::Grid::new("table_bloatwares")
                        .striped(true)
                        .spacing([16.0, 8.0])
                        .show(ui, |ui| {
                            ui.strong("Application");
                            ui.strong("Paquets cibles");
                            ui.strong("Action");
                            ui.end_row();

                            for app in liste_bloatwares() {
                                ui.strong(app.nom_affiche);
                                ui.label(app.description);
                                if ui
                                    .add_enabled(!self.tache_en_cours, egui::Button::new("Desinstaller"))
                                    .clicked()
                                {
                                    self.tache_en_cours = true;
                                    self.journal_sortie =
                                        format!("Desinstallation de {} en cours...", app.nom_affiche);
                                    let _ = self.tx_cmd.send(CommandeFond::DesinstallerApp {
                                        motif: app.motif_package.to_string(),
                                        nom: app.nom_affiche.to_string(),
                                    });
                                }
                                ui.end_row();
                            }
                        });
                });
        }
    }

    fn afficher_reseau_et_dns(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let tr = textes(self.langue);
        ui.heading(tr.nav_reseau);
        ui.add_space(6.0);

        let hauteur = self.hauteur_zone_centrale(ui);
        egui::ScrollArea::vertical()
            .id_source("scroll_reseau")
            .max_height(hauteur)
            .show(ui, |ui| {
                egui::Grid::new("grille_reseau_free")
                    .num_columns(2)
                    .spacing([14.0, 14.0])
                    .show(ui, |ui| {
                        for act in catalogue_actions()
                            .into_iter()
                            .filter(|a| a.categorie == CategorieAction::Reseau)
                        {
                            egui::Frame::group(ui.style())
                                .inner_margin(12.0)
                                .rounding(12.0)
                                .show(ui, |ui| {
                                    ui.set_width(355.0);
                                    ui.horizontal(|ui| {
                                        if let Some(tex) = self.textures.obtenir(ctx, act.icone) {
                                            ui.image((tex.id(), egui::vec2(28.0, 28.0)));
                                        }
                                        ui.vertical(|ui| {
                                            ui.strong(act.titre);
                                            ui.colored_label(COULEUR_CYAN_DOUX, "GRATUIT");
                                        });
                                    });
                                    ui.add_space(4.0);
                                    ui.label(act.description);
                                    ui.add_space(6.0);
                                    if ui
                                        .add_enabled(!self.tache_en_cours, egui::Button::new(tr.btn_executer))
                                        .clicked()
                                    {
                                        self.tache_en_cours = true;
                                        let _ = self.tx_cmd.send(CommandeFond::ExecuterAction {
                                            id: act.id.to_string(),
                                            demande_redemarrage: false,
                                        });
                                    }
                                });
                        }
                        ui.end_row();
                    });

                ui.add_space(12.0);
                egui::Frame::group(ui.style())
                    .inner_margin(14.0)
                    .rounding(12.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.heading("Changeur de DNS Rapide (PRO)");
                            if ui
                                .add_enabled(
                                    self.session.est_pro && !self.tache_en_cours,
                                    egui::Button::new("Marche arriere : DNS Automatique (DHCP)"),
                                )
                                .clicked()
                            {
                                self.tache_en_cours = true;
                                let _ = self.tx_cmd.send(CommandeFond::ReinitialiserDns);
                            }
                        });
                        ui.add_space(6.0);

                        let presets = [
                            ("Top 1 - Cloudflare DNS", "1.1.1.1", "1.0.0.1", "||||"),
                            ("Top 2 - Google Public DNS", "8.8.8.8", "8.8.4.4", "|||"),
                            ("Top 3 - Quad9 Securise", "9.9.9.9", "149.112.112.112", "|||"),
                        ];

                        egui::Grid::new("grid_dns_presets")
                            .striped(true)
                            .spacing([18.0, 8.0])
                            .show(ui, |ui| {
                                ui.strong("Fournisseur");
                                ui.strong("Signal");
                                ui.strong("DNS Primaire");
                                ui.strong("DNS Secondaire");
                                ui.strong("Action");
                                ui.end_row();

                                for (nom, p1, p2, barres) in presets {
                                    ui.strong(nom);
                                    ui.colored_label(
                                        COULEUR_SAUGE_OK,
                                        egui::RichText::new(barres).strong().size(15.0),
                                    );
                                    ui.monospace(p1);
                                    ui.monospace(p2);
                                    if self.session.est_pro {
                                        if ui
                                            .add_enabled(!self.tache_en_cours, egui::Button::new("Appliquer"))
                                            .clicked()
                                        {
                                            self.tache_en_cours = true;
                                            let _ = self.tx_cmd.send(CommandeFond::AppliquerDns {
                                                primaire: p1.to_string(),
                                                secondaire: p2.to_string(),
                                            });
                                        }
                                    } else if ui.button("PRO").clicked() {
                                        self.onglet = OngletNavigation::LicenceAPropos;
                                    }
                                    ui.end_row();
                                }
                            });

                        ui.add_space(10.0);
                        ui.separator();
                        ui.strong("DNS Personnalise (PRO) :");
                        ui.horizontal(|ui| {
                            ui.label("Primaire :");
                            ui.add(egui::TextEdit::singleline(&mut self.dns_perso_primaire).desired_width(120.0));
                            ui.label("Secondaire :");
                            ui.add(egui::TextEdit::singleline(&mut self.dns_perso_secondaire).desired_width(120.0));
                            if self.session.est_pro {
                                if ui
                                    .add_enabled(!self.tache_en_cours, egui::Button::new("Appliquer DNS Personnalise"))
                                    .clicked()
                                {
                                    self.tache_en_cours = true;
                                    let _ = self.tx_cmd.send(CommandeFond::AppliquerDns {
                                        primaire: self.dns_perso_primaire.clone(),
                                        secondaire: self.dns_perso_secondaire.clone(),
                                    });
                                }
                            } else if ui.button(tr.btn_debloquer_pro).clicked() {
                                self.onglet = OngletNavigation::LicenceAPropos;
                            }
                        });
                    });
            });
    }

    fn afficher_services_et_demarrage(&mut self, ui: &mut egui::Ui) {
        let tr = textes(self.langue);
        ui.horizontal(|ui| {
            ui.heading(tr.nav_services);
            if ui
                .add_enabled(!self.tache_en_cours, egui::Button::new("Actualiser"))
                .clicked()
            {
                self.tache_en_cours = true;
                let _ = self.tx_cmd.send(CommandeFond::ChargerServicesEtDemarrage);
            }
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.sous_onglet_services, 0, "Services Windows (services.msc)");
            ui.selectable_value(&mut self.sous_onglet_services, 1, "Programmes au Demarrage (Gratuit)");
            ui.selectable_value(&mut self.sous_onglet_services, 2, "Profils 1-Clic (PRO)");
        });
        ui.separator();

        let hauteur = self.hauteur_zone_centrale(ui) - 35.0;
        if self.sous_onglet_services == 0 {
            ui.horizontal(|ui| {
                ui.label("Recherche instantanee :");
                ui.text_edit_singleline(&mut self.filtre_service);
                ui.separator();
                ui.selectable_value(&mut self.filtre_etat_service, FiltreEtatService::Tous, "Tous");
                ui.selectable_value(&mut self.filtre_etat_service, FiltreEtatService::EnCours, "En cours");
                ui.selectable_value(&mut self.filtre_etat_service, FiltreEtatService::Arretes, "Arretes");
            });
            ui.add_space(4.0);

            let filtre = self.filtre_service.to_lowercase();
            let etat_filtre = self.filtre_etat_service;
            let services_filtres: Vec<InfoService> = self
                .services
                .iter()
                .filter(|s| {
                    let match_texte = filtre.is_empty()
                        || s.nom.to_lowercase().contains(&filtre)
                        || s.nom_affiche.to_lowercase().contains(&filtre);
                    let match_etat = match etat_filtre {
                        FiltreEtatService::Tous => true,
                        FiltreEtatService::EnCours => s.etat == "Running",
                        FiltreEtatService::Arretes => s.etat != "Running",
                    };
                    match_texte && match_etat
                })
                .take(150)
                .cloned()
                .collect();

            egui::ScrollArea::vertical()
                .id_source("scroll_services")
                .max_height(hauteur)
                .show(ui, |ui| {
                    egui::Grid::new("table_services")
                        .striped(true)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.strong("Nom affiche");
                            ui.strong("Service");
                            ui.strong("Etat");
                            ui.strong("Demarrage");
                            ui.strong("Controle PRO");
                            ui.end_row();

                            for srv in services_filtres {
                                ui.label(&srv.nom_affiche);
                                ui.label(&srv.nom);
                                let couleur_etat = if srv.etat == "Running" {
                                    COULEUR_SAUGE_OK
                                } else {
                                    egui::Color32::from_rgb(156, 163, 185)
                                };
                                ui.colored_label(couleur_etat, &srv.etat);
                                ui.label(&srv.demarrage);

                                let peut_piloter = self.session.est_pro && !self.tache_en_cours;
                                ui.horizontal(|ui| {
                                    if srv.etat == "Running" {
                                        if ui.add_enabled(peut_piloter, egui::Button::new("Arreter")).clicked() {
                                            self.tache_en_cours = true;
                                            let _ = self.tx_cmd.send(CommandeFond::ActionService {
                                                nom: srv.nom.clone(),
                                                demarrer: false,
                                            });
                                        }
                                    } else if ui.add_enabled(peut_piloter, egui::Button::new("Demarrer")).clicked() {
                                        self.tache_en_cours = true;
                                        let _ = self.tx_cmd.send(CommandeFond::ActionService {
                                            nom: srv.nom.clone(),
                                            demarrer: true,
                                        });
                                    }

                                    if ui.add_enabled(peut_piloter, egui::Button::new("Auto")).clicked() {
                                        self.tache_en_cours = true;
                                        let _ = self.tx_cmd.send(CommandeFond::ModeService {
                                            nom: srv.nom.clone(),
                                            mode: "Auto".to_string(),
                                        });
                                    }
                                    if ui.add_enabled(peut_piloter, egui::Button::new("Manuel")).clicked() {
                                        self.tache_en_cours = true;
                                        let _ = self.tx_cmd.send(CommandeFond::ModeService {
                                            nom: srv.nom.clone(),
                                            mode: "Manual".to_string(),
                                        });
                                    }
                                    if ui.add_enabled(peut_piloter, egui::Button::new("Desactiver")).clicked() {
                                        self.tache_en_cours = true;
                                        let _ = self.tx_cmd.send(CommandeFond::ModeService {
                                            nom: srv.nom.clone(),
                                            mode: "Disabled".to_string(),
                                        });
                                    }
                                });
                                ui.end_row();
                            }
                        });
                });
        } else if self.sous_onglet_services == 1 {
            egui::ScrollArea::vertical()
                .id_source("scroll_startup")
                .max_height(hauteur)
                .show(ui, |ui| {
                    egui::Grid::new("table_startup")
                        .striped(true)
                        .spacing([14.0, 8.0])
                        .show(ui, |ui| {
                            ui.strong("Application");
                            ui.strong("Emplacement");
                            ui.strong("Commande");
                            ui.strong("Controle");
                            ui.end_row();

                            for prog in self.programmes_demarrage.clone() {
                                ui.label(&prog.nom);
                                ui.label(&prog.emplacement);
                                ui.label(&prog.commande);
                                ui.horizontal(|ui| {
                                    if ui
                                        .add_enabled(!self.tache_en_cours, egui::Button::new("Desactiver"))
                                        .clicked()
                                    {
                                        self.tache_en_cours = true;
                                        let _ = self.tx_cmd.send(CommandeFond::BasculerDemarrage {
                                            nom: prog.nom.clone(),
                                            emplacement: prog.emplacement.clone(),
                                            activer: false,
                                        });
                                    }
                                    if ui
                                        .add_enabled(!self.tache_en_cours, egui::Button::new("Activer"))
                                        .clicked()
                                    {
                                        self.tache_en_cours = true;
                                        let _ = self.tx_cmd.send(CommandeFond::BasculerDemarrage {
                                            nom: prog.nom.clone(),
                                            emplacement: prog.emplacement.clone(),
                                            activer: true,
                                        });
                                    }
                                });
                                ui.end_row();
                            }
                        });
                });
        } else {
            ui.add_space(8.0);
            egui::Frame::group(ui.style()).inner_margin(14.0).rounding(12.0).show(ui, |ui| {
                ui.strong("Profil Mode Gaming (PRO)");
                ui.label("Suspend temporairement les services secondaires (Spooler, WSearch, DiagTrack, SysMain, MapsBroker).");
                ui.add_space(6.0);
                if self.session.est_pro {
                    if ui
                        .add_enabled(!self.tache_en_cours, egui::Button::new("Activer Mode Gaming"))
                        .clicked()
                    {
                        self.tache_en_cours = true;
                        let _ = self
                            .tx_cmd
                            .send(CommandeFond::ProfilServices { mode_gaming: true });
                    }
                } else if ui.button(tr.btn_debloquer_pro).clicked() {
                    self.onglet = OngletNavigation::LicenceAPropos;
                }
            });

            ui.add_space(10.0);
            egui::Frame::group(ui.style()).inner_margin(14.0).rounding(12.0).show(ui, |ui| {
                ui.strong("Profil Mode Travail (PRO) - Marche arriere");
                ui.label("Reactive l'impression (Spooler), la recherche rapide (WSearch) et les services bureautiques.");
                ui.add_space(6.0);
                if self.session.est_pro {
                    if ui
                        .add_enabled(!self.tache_en_cours, egui::Button::new("Activer Mode Travail"))
                        .clicked()
                    {
                        self.tache_en_cours = true;
                        let _ = self
                            .tx_cmd
                            .send(CommandeFond::ProfilServices { mode_gaming: false });
                    }
                } else if ui.button(tr.btn_debloquer_pro).clicked() {
                    self.onglet = OngletNavigation::LicenceAPropos;
                }
            });
        }
    }

    fn afficher_caracteristiques(&mut self, ui: &mut egui::Ui) {
        let tr = textes(self.langue);
        ui.horizontal(|ui| {
            ui.heading(tr.nav_infos);
            if ui
                .add_enabled(!self.tache_en_cours, egui::Button::new("Actualiser"))
                .clicked()
            {
                self.tache_en_cours = true;
                let _ = self.tx_cmd.send(CommandeFond::ChargerInfosPc {
                    inclure_pro: self.session.est_pro,
                });
            }
        });
        ui.add_space(6.0);

        let Some(info) = self.infos_pc.clone() else {
            ui.label("Analyse materielle et capteurs en cours...");
            return;
        };

        if self.session.est_pro {
            ui.horizontal(|ui| {
                if ui.button("Exporter Rapport HTML (Bureau)").clicked() {
                    self.journal_sortie = exporter_rapport_pc(&info, true);
                }
                if ui.button("Exporter Rapport TXT (Bureau)").clicked() {
                    self.journal_sortie = exporter_rapport_pc(&info, false);
                }
            });
            ui.add_space(6.0);
        }

        let hauteur = self.hauteur_zone_centrale(ui);
        egui::ScrollArea::vertical()
            .id_source("scroll_carac")
            .max_height(hauteur)
            .show(ui, |ui| {
                egui::Frame::group(ui.style()).inner_margin(10.0).rounding(12.0).show(ui, |ui| {
                    ui.strong("Identite & Systeme (Gratuit)");
                    egui::Grid::new("grid_identite").spacing([20.0, 4.0]).show(ui, |ui| {
                        ui.label("Nom du PC :");
                        ui.strong(&info.nom_pc);
                        ui.end_row();
                        ui.label("Utilisateur actuel :");
                        ui.strong(&info.utilisateur);
                        ui.end_row();
                        ui.label("Systeme d'exploitation :");
                        ui.label(format!("{} ({})", info.os_nom, info.os_version));
                        ui.end_row();
                        ui.label("Processeur (CPU) :");
                        ui.strong(format!(
                            "{} ({} coeurs @ {} MHz - {:.1}%)",
                            info.cpu_modele, info.cpu_coeurs, info.cpu_frequence_mhz, info.cpu_usage
                        ));
                        ui.end_row();
                        ui.label("Memoire RAM :");
                        ui.strong(format!(
                            "{:.2} Go utilises / {:.2} Go totale",
                            info.ram_utilisee_go, info.ram_totale_go
                        ));
                        ui.end_row();
                    });
                });

                ui.add_space(8.0);
                egui::Frame::group(ui.style()).inner_margin(10.0).rounding(12.0).show(ui, |ui| {
                    ui.strong("Disques & Partitions (Gratuit)");
                    egui::Grid::new("grid_disques").striped(true).spacing([18.0, 4.0]).show(ui, |ui| {
                        ui.strong("Lecteur");
                        ui.strong("Nom");
                        ui.strong("Systeme fichiers");
                        ui.strong("Libre");
                        ui.strong("Total");
                        ui.end_row();
                        for part in &info.partitions {
                            ui.label(&part.point_montage);
                            ui.label(&part.nom);
                            ui.label(&part.systeme_fichiers);
                            ui.label(format!("{:.2} Go", part.libre_go));
                            ui.label(format!("{:.2} Go", part.total_go));
                            ui.end_row();
                        }
                    });
                });

                ui.add_space(8.0);
                egui::Frame::group(ui.style()).inner_margin(10.0).rounding(12.0).show(ui, |ui| {
                    ui.strong("Diagnostic Avance : Temperatures, Sante SSD (SMART) & Pilotes (PRO)");
                    if !self.session.est_pro {
                        ui.label("Activez LullaDeck PRO pour surveiller les temperatures temps reel, la sante SMART des SSD, detecter les pilotes en erreur et exporter le rapport.");
                        if ui.button(tr.btn_debloquer_pro).clicked() {
                            self.onglet = OngletNavigation::LicenceAPropos;
                        }
                    } else {
                        if !info.temperatures.is_empty() {
                            ui.strong("Temperatures capteurs :");
                            for (capteur, temp) in &info.temperatures {
                                ui.label(format!("- {} : {:.1} C", capteur, temp));
                            }
                        }
                        ui.add_space(4.0);
                        ui.strong("Sante des disques physiques (SMART) :");
                        ui.monospace(&info.sante_disques);
                        ui.add_space(4.0);
                        ui.strong("Detection pilotes obsoletes ou en erreur :");
                        ui.monospace(&info.pilotes_alertes);
                    }
                });
            });
    }

    fn afficher_licence_et_a_propos(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let tr = textes(self.langue);
        ui.heading(tr.nav_licence);
        ui.add_space(6.0);

        let hauteur = self.hauteur_zone_centrale(ui);
        egui::ScrollArea::vertical()
            .id_source("scroll_licence")
            .max_height(hauteur)
            .show(ui, |ui| {
                egui::Frame::group(ui.style())
                    .inner_margin(14.0)
                    .rounding(12.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.heading("Statut de votre licence :");
                            if self.session.est_pro {
                                ui.colored_label(
                                    COULEUR_OR_PRO,
                                    egui::RichText::new("LullaDeck PRO Active").strong().size(16.0),
                                );
                            } else {
                                ui.colored_label(
                                    COULEUR_CYAN_DOUX,
                                    egui::RichText::new("Version Gratuite (Free)").strong().size(16.0),
                                );
                            }
                        });
                        ui.add_space(6.0);
                        ui.label("Entrez votre cle d'activation LullaDeck PRO :");

                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.saisie_cle)
                                    .password(true)
                                    .hint_text("LDK-XXXX-XXXX-XXXX"),
                            );
                            if ui.button("Activer la licence").clicked() {
                                if let Some((sig, pc_id)) = activer_licence_pour_machine(&self.saisie_cle) {
                                    self.session.est_pro = true;
                                    self.session.signature_licence = sig;
                                    self.session.empreinte_machine = pc_id;
                                    self.saisie_cle.clear();
                                    self.session_modifiee = true;
                                    self.message_licence =
                                        "Licence PRO validee et liee a cet ordinateur.".to_string();
                                    self.popup_merci_ouverte = true;
                                    self.tache_en_cours = true;
                                    let _ = self
                                        .tx_cmd
                                        .send(CommandeFond::ChargerInfosPc { inclure_pro: true });
                                } else {
                                    self.message_licence =
                                        "Cle invalide ou signature incorrecte.".to_string();
                                }
                            }
                            if self.session.est_pro && ui.button("Desactiver la licence").clicked() {
                                self.session.est_pro = false;
                                self.session.signature_licence.clear();
                                self.session.empreinte_machine.clear();
                                self.session_modifiee = true;
                                self.message_licence = "Licence retiree. Retour en edition Gratuite.".to_string();
                            }
                        });

                        if !self.message_licence.is_empty() {
                            ui.add_space(4.0);
                            ui.strong(&self.message_licence);
                        }
                        ui.add_space(6.0);
                        let id_pc = obtenir_empreinte_machine();
                        ui.label(format!("Identifiant poste actuel : {}", &id_pc[..12]));
                    });

                ui.add_space(12.0);
                egui::Frame::group(ui.style())
                    .inner_margin(14.0)
                    .rounding(12.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if let Some(tex) = self.textures.obtenir(ctx, "logo.png") {
                                ui.image((tex.id(), egui::vec2(44.0, 44.0)));
                            }
                            ui.vertical(|ui| {
                                ui.heading("A propos de LullaDeck");
                                ui.label("Version installee : LullaDeck 3.5.2 (Windows x86_64)");
                                ui.label("Cree par Johanes-mg");
                            });
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Ouvrir le portfolio : johanes-mg.github.io").clicked() {
                                ouvrir_lien_externe("https://johanes-mg.github.io/");
                            }
                            if ui.button("Verifier les mises a jour LullaDeck").clicked() {
                                ouvrir_lien_externe("https://github.com/Johanes-mg");
                            }
                        });
                    });
            });
    }

    fn afficher_popups(&mut self, ctx: &egui::Context) {
        if self.popup_navigateurs_ouverte {
            egui::Window::new("Navigateurs ouverts detectes")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label("Les navigateurs suivants sont actuellement ouverts et verrouillent leurs fichiers de cache :");
                    ui.strong(self.navigateurs_detectes.join(", "));
                    ui.add_space(8.0);
                    ui.label("Souhaitez-vous les fermer automatiquement avant de nettoyer le cache ?");
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Fermer les navigateurs et nettoyer").clicked() {
                            self.popup_navigateurs_ouverte = false;
                            self.tache_en_cours = true;
                            self.journal_sortie = "Fermeture des navigateurs et nettoyage en cours...".to_string();
                            let _ = self.tx_cmd.send(CommandeFond::FermerNavEtNettoyer);
                        }
                        if ui.button("Continuer sans fermer").clicked() {
                            self.popup_navigateurs_ouverte = false;
                            self.tache_en_cours = true;
                            let _ = self.tx_cmd.send(CommandeFond::NettoyerNavSansFermer);
                        }
                        if ui.button("Annuler").clicked() {
                            self.popup_navigateurs_ouverte = false;
                            self.journal_sortie = "Nettoyage des navigateurs annule.".to_string();
                        }
                    });
                });
        }

        if self.popup_redemarrage_ouverte {
            egui::Window::new("Redemarrage de Windows conseille")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label("L'operation est terminee. Un redemarrage de l'ordinateur est recommande pour finaliser les changements systeme.");
                    ui.add_space(8.0);
                    ui.label("LullaDeck ne redemarre jamais votre PC sans votre accord. Que souhaitez-vous faire ?");
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Redemarrer maintenant").clicked() {
                            self.popup_redemarrage_ouverte = false;
                            redemarrer_windows_maintenant();
                        }
                        if ui.button("Plus tard (Ne pas redemarrer)").clicked() {
                            self.popup_redemarrage_ouverte = false;
                        }
                    });
                });
        }

        if self.popup_merci_ouverte {
            egui::Window::new("Merci pour votre soutien")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.set_max_width(430.0);
                    ui.vertical_centered(|ui| {
                        if let Some(tex) = self.textures.obtenir(ctx, "realthanks.png") {
                            ui.image((tex.id(), egui::vec2(128.0, 128.0)));
                        }
                        ui.add_space(8.0);
                        ui.colored_label(
                            COULEUR_OR_PRO,
                            egui::RichText::new("Merci beaucoup pour votre confiance").strong().size(16.0),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            "Soutenir un projet independant comme LullaDeck represente enormement pour nous et nous aide a le faire grandir chaque jour.",
                        );
                        ui.add_space(6.0);
                        ui.label(
                            "Si possible, merci de ne pas partager cette cle de licence afin d'accompagner le projet sur la duree. Merci encore !",
                        );
                        ui.add_space(12.0);
                        if ui.button("Continuer avec LullaDeck PRO").clicked() {
                            self.popup_merci_ouverte = false;
                        }
                    });
                });
        }
    }
}

impl eframe::App for LullaDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.traiter_reponses();

        if self.dernier_controle_theme.elapsed() >= Duration::from_secs(15) {
            self.dernier_controle_theme = Instant::now();
            let nouveau_sombre = self.mode_theme.est_sombre_effectif();
            if nouveau_sombre != self.theme_sombre_effectif {
                self.synchroniser_style(ctx);
            }
        }

        if self.session_modifiee {
            sauvegarder_session(&self.session);
            self.session_modifiee = false;
        }

        if self.tache_en_cours {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_millis(1000));
        }

        self.afficher_barre_laterale(ctx);
        self.afficher_popups(ctx);

        let tr = textes(self.langue);
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.onglet {
                OngletNavigation::Accueil => self.afficher_accueil(ctx, ui),
                OngletNavigation::Nettoyage => self.afficher_nettoyage_et_bloatwares(ctx, ui),
                OngletNavigation::Reparation => self.afficher_grille_actions(
                    ctx,
                    ui,
                    CategorieAction::Reparation,
                    tr.nav_reparation,
                ),
                OngletNavigation::ServicesDemarrage => self.afficher_services_et_demarrage(ui),
                OngletNavigation::InfosDiagnostic => self.afficher_caracteristiques(ui),
                OngletNavigation::Optimisation => self.afficher_grille_actions(
                    ctx,
                    ui,
                    CategorieAction::Optimisation,
                    tr.nav_optimisation,
                ),
                OngletNavigation::Securite => self.afficher_grille_actions(
                    ctx,
                    ui,
                    CategorieAction::Securite,
                    tr.nav_securite,
                ),
                OngletNavigation::Reseau => self.afficher_reseau_et_dns(ctx, ui),
                OngletNavigation::Parametres => self.afficher_parametres(ctx, ui),
                OngletNavigation::LicenceAPropos => self.afficher_licence_et_a_propos(ctx, ui),
            }

            if self.session.afficher_console {
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    egui::Frame::group(ui.style())
                        .inner_margin(8.0)
                        .rounding(10.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.set_height(92.0);
                            ui.horizontal(|ui| {
                                ui.strong(tr.console_titre);
                                if self.tache_en_cours {
                                    ui.spinner();
                                }
                            });
                            egui::ScrollArea::vertical()
                                .id_source("scroll_console")
                                .show(ui, |ui| {
                                    ui.monospace(&self.journal_sortie);
                                });
                        });
                });
            }
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        sauvegarder_session(&self.session);
        self.textures.liberer_tout();
    }
}

fn main() -> eframe::Result<()> {
    if !est_administrateur() && relancer_en_administrateur() {
        return Ok(());
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1120.0, 750.0])
        .with_min_inner_size([950.0, 620.0]);

    if let Some(icone) = charger_icone_fenetre() {
        viewport = viewport.with_icon(icone);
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
