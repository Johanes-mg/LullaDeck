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
                "LullaDeck v3.5.2 initialisÃ©. PrÃªt pour la maintenance systÃ¨me.".to_string(),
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
            self.log("Point de restauration automatique crÃ©Ã© avant action.");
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
            .stroke(Stroke::new(1.0_f32, bord))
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
                        ui.label(RichText::new(format!("v3.5.2 Â· {}", tier_txt)).size(11.5).color(tier_col));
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
                            self.log("Impossible d'Ã©lever les privilÃ¨ges administrateur.");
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
                                RichText::new("RedÃ©marrage")
                                    .small()
                                    .color(Color32::from_rgb(245, 158, 11)),
                            );
                        }
                    });
                    ui.label(RichText::new(carte.description).size(12.5).weak());
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let btn_texte = if verrouille {
                            "DÃ©bloquer PRO"
                        } else {
                            "ExÃ©cuter"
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
                ui.label(RichText::new("LullaDeck Â· Tableau de maintenance").heading().size(20.0));
                ui.label(
                    RichText::new("Outil Windows fermÃ©, clair et direct pour l'entretien, la rÃ©paration et la sÃ©curitÃ©.")
                        .weak(),
                );
            });
        });

        ui.add_space(12.0);

        ui.columns(4, |cols| {
            let raccourcis: &[(usize, &str, &str, CategorieAction)] = &[
                (0, "Nettoyer", "action_clean.png", CategorieAction::Nettoyage),
                (1, "RÃ©parer", "action_repair.png", CategorieAction::Reparation),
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
                    self.log(format!("[Express Â· Corbeille] {}", r));
                }
                if self.session.express_temp {
                    let r = executer_action("nettoyer_temp");
                    self.log(format!("[Express Â· Temp] {}", r));
                }
                if self.session.express_dns {
                    let r = executer_action("vider_dns");
                    self.log(format!("[Express Â· DNS] {}", r));
                }
                if self.session.express_navigateurs {
                    if self.session.est_pro {
                        let r = executer_action("nettoyer_navigateurs_miniatures");
                        self.log(format!("[Express Â· Navigateurs] {}", r));
                    } else {
                        self.afficher_modale_pro = true;
                    }
                }
            }
        });

        ui.add_space(10.0);

        let resume_sys = self.infos_systeme.as_ref().map(|info| {
            format!(
                "CPU : {:.1}% ({} cÅ“urs) Â· RAM : {:.1} / {:.1} Go ({:.0}%)",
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
                    ui.label(RichText::new("Ã‰tat systÃ¨me").strong().size(15.0));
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
                ui.label(RichText::new("Programmes au dÃ©marrage").strong().size(15.0));
                ui.add_space(4.0);
                for p in self.programmes_demarrage.clone() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&p.nom).strong());
                        ui.label(RichText::new(&p.emplacement).small().weak());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("DÃ©sactiver").clicked() {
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
                            RichText::new(format!("{} Â· {} Â· {}", srv.nom, srv.etat, srv.demarrage))
                                .small()
                                .weak(),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("DÃ©sactiver").clicked() {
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
                        if ui.small_button("ArrÃªter").clicked() {
                            let r = changer_etat_service(&srv.nom, false);
                            self.log(r);
                        }
                        if ui.small_button("DÃ©marrer").clicked() {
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
                format!("SystÃ¨me : {} ({})", info.os_nom, info.architecture),
                format!("Nom d'hÃ´te : {}", info.hote),
                format!(
                    "Processeur : {} ({} cÅ“urs Â· {:.1}%)",
                    info.cpu_modele, info.cpu_coeurs, info.cpu_charge_pct
                ),
                format!(
                    "MÃ©moire vive : {:.2} Go / {:.2} Go ({:.1}%)",
                    info.ram_utilisee_go, info.ram_totale_go, info.ram_pct
                ),
            ];
            let disques: Vec<(String, f32)> = info
                .disques
                .iter()
                .map(|d| {
                    (
                        format!(
                            "{} ({}) â€” {:.1} Go libres sur {:.1} Go ({:.0}% utilisÃ©)",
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
                ("fr", "FranÃ§ais", "flag_fr.png"),
                ("en", "English", "flag_en.png"),
                ("es", "EspaÃ±ol", "flag_es.png"),
                ("mg", "Malagasy", "flag_mg.png"),
            ];
            ui.horizontal(|ui| {
                for &(code, nom, drapeau) in langues {
                    let selectionne = self.session.langue == code;
                    let resp = Frame::none()
                        .fill(if selectionne { accent } else { Color32::TRANSPARENT })
                        .stroke(Stroke::new(1.0_f32, accent))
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
                ui.label("ThÃ¨me :");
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
                    ("ambre", "Or AmbrÃ©"),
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
                    ("serif", "Ã‰ditorial Serif"),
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
                .checkbox(&mut self.session.afficher_console, "Afficher le journal d'exÃ©cution")
                .changed()
            {
                sauvegarder_session(&self.session);
            }
            if ui
                .checkbox(
                    &mut self.session.point_restauration_auto,
                    "CrÃ©er un point de restauration avant chaque action",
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
                    ui.label("ClÃ© :");
                    ui.text_edit_singleline(&mut self.cle_saisie);
                    if ui.add(egui::Button::new("Activer").fill(accent)).clicked() {
                        if let Some((sig, pc_id)) = activer_licence_pour_machine(&self.cle_saisie) {
                            self.session.est_pro = true;
                            self.session.signature_licence = sig;
                            self.session.empreinte_machine = pc_id;
                            sauvegarder_session(&self.session);
                            self.message_licence = "Licence PRO activÃ©e.".to_string();
                            self.afficher_modale_merci = true;
                        } else if verifier_cle_pro(&self.cle_saisie) {
                            self.message_licence = "Erreur de liaison machine.".to_string();
                        } else {
                            self.message_licence = "ClÃ© invalide (format attendu : LDK-XXXX-XXXX-XXXX).".to_string();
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
                if ui.button("RÃ©initialiser paramÃ¨tres").clicked() {
                    self.session = reinitialiser_session();
                    self.synchroniser_apparence(ui.ctx());
                    self.log("ParamÃ¨tres rÃ©initialisÃ©s par dÃ©faut.");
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
            egui::Window::new("Ã‰dition PRO Â· LullaDeck")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(340.0);
                    ui.label("Cette fonctionnalitÃ© appartient Ã  l'Ã©dition PRO de LullaDeck.");
                    ui.label("Activation locale liÃ©e Ã  ce poste uniquement.");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("ClÃ© PRO :");
                        ui.text_edit_singleline(&mut self.cle_saisie);
                        if ui.add(egui::Button::new("Valider").fill(accent)).clicked() {
                            if let Some((sig, pc_id)) = activer_licence_pour_machine(&self.cle_saisie)
                            {
                                self.session.est_pro = true;
                                self.session.signature_licence = sig;
                                self.session.empreinte_machine = pc_id;
                                sauvegarder_session(&self.session);
                                self.message_licence = "Licence PRO activÃ©e.".to_string();
                                self.afficher_modale_pro = false;
                                self.afficher_modale_merci = true;
                            } else {
                                self.message_licence = "ClÃ© PRO invalide.".to_string();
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
                        ui.label("Votre Ã©dition PRO est active sur cet ordinateur.");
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
            egui::Window::new("Confirmation d'exÃ©cution")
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
            egui::Window::new("Navigateurs actifs dÃ©tectÃ©s")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(330.0);
                    ui.label("Fermez les navigateurs pour Ã©viter les fichiers verrouillÃ©s :");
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
            egui::Window::new("RedÃ©marrage recommandÃ©")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_min_width(320.0);
                    ui.label(format!("L'action Â« {} Â» recommande un redÃ©marrage.", titre_action));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new("RedÃ©marrer maintenant").fill(accent)).clicked() {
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