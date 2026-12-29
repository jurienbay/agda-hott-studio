use crate::app::{App, PromptKind};
use crate::switcher::resolve_switcher_target;
use eframe::egui::{self, Color32};

pub struct GuiModalOutcome {
    pub submit_prompt: Option<(PromptKind, String)>,
    pub submit_search_about: Option<String>,
    pub jump_to_char: Option<usize>,
    pub switch_to_path: Option<std::path::PathBuf>,
    pub insert_unicode: Option<String>,
}

pub fn render_modals(ctx: &egui::Context, app: &mut App, gpu_info: &str) -> GuiModalOutcome {
    let mut outcome = GuiModalOutcome {
        submit_prompt: None,
        submit_search_about: None,
        jump_to_char: None,
        switch_to_path: None,
        insert_unicode: None,
    };

    // 1. Floating HoTT & Physics Unicode Candidate Popup (`\` active)
    if app.unicode.is_active() {
        let matches = app.unicode.candidates();
        let seq = app.unicode.active_seq().unwrap_or("").to_string();
        let selected = app.unicode.selected_index();
        let mut clicked_sym = None;

        egui::Area::new(egui::Id::unique("unicode_popup"))
            .anchor(egui::Align2::LEFT_BOTTOM, [16.0, -32.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(Color32::from_rgb(18, 22, 30))
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        Color32::from_rgb(137, 220, 235),
                    ))
                    .show(ui, |ui| {
                        ui.set_min_width(340.0);
                        ui.colored_label(
                            Color32::from_rgb(137, 220, 235),
                            format!("HoTT Symbols: \\{} ({} matches)", seq, matches.len()),
                        );
                        ui.separator();

                        if matches.is_empty() {
                            ui.label("No matching symbol (Space inserts literal)");
                        } else {
                            for (idx, entry) in matches.iter().take(10).enumerate() {
                                let is_sel = idx == selected;
                                let row_text = format!(
                                    " {:<3}  \\{:<10}  {}",
                                    entry.sym, entry.seq, entry.desc
                                );
                                if ui.selectable_label(is_sel, row_text).clicked() {
                                    clicked_sym = Some(entry.sym.to_string());
                                }
                            }
                        }
                    });
            });

        if let Some(sym) = clicked_sym {
            let _ = app.unicode.cancel();
            outcome.insert_unicode = Some(sym);
        }
    }

    // 2. Normalize / Infer Type Prompt Modal (`Ctrl+N` / `Ctrl+D`)
    if let Some(mut prompt) = app.prompt.take() {
        let mut open = true;
        let mut submitted = false;
        let mut cancelled = false;
        egui::Window::new(prompt.label())
            .open(&mut open)
            .collapsible(false)
            .show(ctx, |ui| {
                let resp = ui.text_edit_singleline(&mut prompt.input);
                resp.request_focus();
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submitted = true;
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancelled = true;
                }
            });

        if submitted {
            let expr = prompt.input.trim().to_string();
            if !expr.is_empty() {
                outcome.submit_prompt = Some((prompt.kind, expr));
            }
        } else if open && !cancelled {
            app.prompt = Some(prompt);
        }
    }

    // 3. Outline Window (`Ctrl+O`)
    if let Some(mut outline) = app.outline.take() {
        let mut open = true;
        let mut jumped = false;
        let mut cancelled = false;
        egui::Window::new("Outline / Jump to Lemma")
            .open(&mut open)
            .collapsible(false)
            .show(ctx, |ui| {
                let resp = ui.text_edit_singleline(&mut outline.query);
                resp.request_focus();
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancelled = true;
                }
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for item in outline.filtered() {
                        let label = format!(
                            "Ln {:>3} [{}] {} {}",
                            item.line_idx + 1,
                            item.kind,
                            item.name,
                            item.detail
                        );
                        if ui.selectable_label(false, label).clicked() {
                            outcome.jump_to_char = Some(item.char_offset);
                            jumped = true;
                        }
                    }
                });
            });
        if open && !jumped && !cancelled {
            app.outline = Some(outline);
        }
    }

    // 4. File Switcher Window (`Ctrl+P`)
    if let Some(mut switcher) = app.switcher.take() {
        let mut open = true;
        let mut chosen_path = None;
        let mut cancelled = false;
        egui::Window::new("Switch or Create Agda Module")
            .open(&mut open)
            .collapsible(false)
            .show(ctx, |ui| {
                let resp = ui.text_edit_singleline(&mut switcher.query);
                resp.request_focus();
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    chosen_path = resolve_switcher_target(&switcher);
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancelled = true;
                }
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    for item in switcher.filtered() {
                        let tag = if item.is_open { "[open]" } else { "[disk]" };
                        let label = format!("{} {}", tag, item.path.display());
                        if ui.selectable_label(false, label).clicked() {
                            chosen_path = Some(item.path.clone());
                        }
                    }
                });
            });
        if chosen_path.is_some() {
            outcome.switch_to_path = chosen_path;
        } else if open && !cancelled {
            app.switcher = Some(switcher);
        }
    }

    // 5. Search Library Lemmas Window (`Alt+S`)
    if let Some(mut search) = app.search_about.take() {
        let mut open = true;
        let mut cancelled = false;
        let mut picked_lemma = None;

        egui::Window::new("Search Library Lemmas (Agda SearchAbout)")
            .open(&mut open)
            .collapsible(false)
            .default_width(640.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut search.query)
                            .desired_width(480.0)
                            .hint_text("e.g. PathP, transport, isContr"),
                    );
                    resp.request_focus();
                    let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if (ui.button("Search").clicked() || enter_pressed)
                        && !search.query.trim().is_empty()
                    {
                        search.searching = true;
                        outcome.submit_search_about = Some(search.query.trim().to_string());
                    }
                });

                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancelled = true;
                }

                ui.separator();

                if search.searching {
                    ui.label("Searching imported Agda modules...");
                } else if search.items.is_empty() {
                    egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                        ui.monospace(&search.raw_output);
                    });
                } else {
                    ui.small("Click a lemma to insert its name at the cursor:");
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        for item in &search.items {
                            let row = format!("{} : {}", item.name, item.signature);
                            if ui.selectable_label(false, row).clicked() {
                                picked_lemma = Some(item.name.clone());
                            }
                        }
                    });
                }
            });

        if let Some(name) = picked_lemma {
            outcome.insert_unicode = Some(name);
        } else if open && !cancelled {
            app.search_about = Some(search);
        }
    }

    // 6. Collaborative Blackboard Status, Invite & Follow Peer Window
    if app.show_collab {
        if let Some(ref session) = app.collab {
            let mut open = true;
            let mut copy_invite = None;
            let mut toggle_follow: Option<(u64, usize, String)> = None;

            egui::Window::new("🌐 Collaborative Blackboard Status")
                .open(&mut open)
                .collapsible(false)
                .default_width(540.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong("Connection:");
                        if session.connected {
                            ui.colored_label(
                                Color32::from_rgb(166, 227, 161),
                                "● Connected (CRDT + Live Ink active)",
                            );
                        } else {
                            ui.colored_label(
                                Color32::from_rgb(243, 139, 168),
                                "● Disconnected from relay",
                            );
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.strong("Endpoint:");
                        ui.monospace(&session.endpoint_label);
                    });
                    ui.horizontal(|ui| {
                        ui.strong("Your Identity:");
                        ui.monospace(format!(
                            "{} (ID {:04x})",
                            session.peer_name,
                            session.peer_id & 0xFFFF
                        ));
                    });

                    ui.separator();
                    ui.strong("Invite Collaborator:");
                    ui.horizontal_wrapped(|ui| {
                        ui.monospace(&session.invite_cmd);
                        if ui.button("📋 Copy").clicked() {
                            copy_invite = Some(session.invite_cmd.clone());
                        }
                    });

                    ui.separator();
                    ui.strong(format!("Connected Peers ({}):", session.peers.len() + 1));
                    ui.label(format!("• {} (you)", session.peer_name));
                    for (&pid, peer) in &session.peers {
                        let col = Color32::from_rgb(peer.color[0], peer.color[1], peer.color[2]);
                        let goal_info = match peer.active_goal {
                            Some(g) => format!("working in ?{}", g),
                            None => format!("char {}", peer.cursor_char),
                        };
                        let is_following = app.following_peer == Some(pid);
                        ui.horizontal(|ui| {
                            ui.colored_label(
                                col,
                                format!("• {} ({:04x}) — {}", peer.name, pid & 0xFFFF, goal_info),
                            );
                            let btn_label = if is_following {
                                "🐾🦔 Following"
                            } else {
                                "🦆 Follow"
                            };
                            if ui.selectable_label(is_following, btn_label).clicked() {
                                toggle_follow = Some((pid, peer.cursor_char, peer.name.clone()));
                            }
                        });
                    }
                });

            if let Some((pid, cursor_offset, name)) = toggle_follow {
                if app.following_peer == Some(pid) {
                    app.following_peer = None;
                    app.status_msg = format!("Stopped following {}", name);
                } else {
                    app.following_peer = Some(pid);
                    outcome.jump_to_char = Some(cursor_offset);
                    app.status_msg = format!("🐾🦔 Following {}'s cursor & goal", name);
                }
            }
            if let Some(cmd) = copy_invite {
                if let Some(ref mut cb) = app.clipboard {
                    let _ = cb.set_text(cmd);
                    app.status_msg = "Copied collab invite command to clipboard ✓".into();
                }
            }
            if !open {
                app.show_collab = false;
            }
        } else {
            app.show_collab = false;
        }
    }

    // 7. Keybinding Reference Modal (`F1`)
    if app.show_help {
        let mut open = true;
        egui::Window::new("Agda HoTT Studio — Keybindings (agda-hott-studio.toml)")
            .open(&mut open)
            .collapsible(false)
            .default_width(680.0)
            .show(ctx, |ui| {
                egui::Grid::new("help_grid").striped(true).show(ui, |ui| {
                    let k = &app.keys;
                    let pairs = [
                        (&k.load, "Save & typecheck", &k.open_switcher, "Switch / create module"),
                        (&k.next_goal, "Jump to next hole", &k.close_buffer, "Close active tab"),
                        (&k.insert_hole, "Insert {!  !} hole", &k.open_outline, "Jump to lemma / decl"),
                        (&k.refine, "Refine / give goal", &k.goto_definition, "Go to definition"),
                        (&k.auto_proof, "Auto-proof search", &k.search_about, "Search library lemmas"),
                        (&k.case_split, "Case split {! var !}", &k.prompt_normalize, "Normalize expression"),
                        (&k.helper_function, "Generate helper sig", &k.prompt_infer_type, "Infer expression type"),
                        (&k.why_in_scope, "Why in scope", &k.insert_helper, "Insert helper above"),
                        (&k.toggle_comment, "Toggle -- comment", &k.undo, "Undo (+ reload)"),
                        (&k.copy, "Copy selection / line", &k.paste, "Paste from clipboard"),
                        (&k.delete_line, "Delete current line", &k.about, "About & License info"),
                        (&k.quit, "Quit (unsaved guard)", &k.help, "Toggle this help modal"),
                    ];
                    for (k1, d1, k2, d2) in pairs {
                        ui.monospace(k1);
                        ui.label(d1);
                        ui.separator();
                        ui.monospace(k2);
                        ui.label(d2);
                        ui.end_row();
                    }
                });
            });
        if !open {
            app.show_help = false;
        }
    }

    // 8. About Modal (`Shift+F1`)
    if app.show_about {
        let mut open = true;
        egui::Window::new("About Agda HoTT Studio")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(480.0)
            .show(ctx, |ui| {
                ui.heading(format!(
                    "Loki — Agda HoTT Studio v{}",
                    env!("CARGO_PKG_VERSION")
                ));
                ui.label("Interactive proof assistant environment for Cubical Agda, Homotopy Type Theory, and synthetic differential geometry.");
                ui.separator();

                egui::Grid::new("about_grid").spacing([12.0, 6.0]).show(ui, |ui| {
                    ui.strong("Author(s):");
                    ui.label(
                        option_env!("CARGO_PKG_AUTHORS")
                            .filter(|s| !s.is_empty())
                            .unwrap_or("Edward <nobody@example.com>"),
                    );
                    ui.end_row();

                    ui.strong("License:");
                    ui.label(
                        option_env!("CARGO_PKG_LICENSE")
                            .filter(|s| !s.is_empty())
                            .unwrap_or("AGPL"),
                    );
                    ui.end_row();

                    ui.strong("Renderer:");
                    ui.monospace(gpu_info);
                    ui.end_row();

                    ui.strong("Protocol:");
                    ui.monospace("agda --interaction-json");
                    ui.end_row();

                    ui.strong("Manuals:");
                    ui.monospace("man 1 agda-hott-studio | man 7 agda-hott-tutorial");
                    ui.end_row();
                });

                ui.separator();
                ui.small("Copyright (c) 2026 Agda HoTT Studio Contributors — Released under the AGPL License.");
            });
        if !open {
            app.show_about = false;
        }
    }

    outcome
}
