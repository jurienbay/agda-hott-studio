mod modals;
mod sketchpad;
mod syntax;

use crate::agda::{AgdaClient, AgdaEvent};
use crate::app::{AgdaFollowUp, App, AppEffect, PromptKind};
use crate::collab::CollabSession;
use crate::config::EditorAction;
use crate::theme::ThemePalette;
use crate::CollabMode;
use anyhow::Result;
use eframe::egui::{self, text::CCursor, text_selection::CCursorRange};
use std::path::PathBuf;
use tokio::runtime::Handle;
use tokio::sync::mpsc;

fn load_math_fonts(ctx: &egui::Context) {
    let home = std::env::var("HOME").unwrap_or_default();
    let candidates = [
        // Primary preferred font: Iosevka (Linux & macOS system + user font dirs)
        "/usr/share/fonts/iosevka/Iosevka-Regular.ttf",
        "/usr/share/fonts/TTF/Iosevka-Regular.ttf",
        "/usr/share/fonts/truetype/iosevka/Iosevka-Regular.ttf",
        "/Library/Fonts/Iosevka-Regular.ttf",
        &format!("{}/.local/share/fonts/Iosevka-Regular.ttf", home),
        &format!("{}/Library/Fonts/Iosevka-Regular.ttf", home),
        // Math & Unicode glyph fallbacks
        "/usr/share/fonts/juliamono/JuliaMono-Regular.ttf",
        "/usr/share/fonts/TTF/JuliaMono-Regular.ttf",
        "/usr/share/fonts/dejavu-sans-mono-fonts/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/noto/NotoSansMath-Regular.ttf",
        "/System/Library/Fonts/Menlo.ttc",
    ];

    let mut fonts = egui::FontDefinitions::default();
    let mut loaded_names = Vec::new();

    for (idx, path) in candidates.iter().enumerate() {
        if let Ok(bytes) = std::fs::read(path) {
            let name = format!("math_fallback_{}", idx);
            fonts
                .font_data
                .insert(name.clone(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
            loaded_names.push(name);
        }
    }

    if !loaded_names.is_empty() {
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            for name in loaded_names.iter().rev() {
                family.insert(0, name.clone());
            }
        }
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            for name in &loaded_names {
                family.push(name.clone());
            }
        }
    }
    ctx.set_fonts(fonts);
}

fn describe_wgpu_adapter(cc: &eframe::CreationContext<'_>) -> String {
    if let Some(render_state) = &cc.wgpu_render_state {
        let info = render_state.adapter.get_info();
        format!("wgpu — {} ({:?})", info.name, info.backend)
    } else {
        "Software / Fallback".into()
    }
}

pub fn run_gui(file_path: PathBuf, collab_mode: CollabMode) -> Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let handle = rt.handle().clone();

    let (app, agda, rx) = handle.block_on(async {
        let mut app = App::new(file_path.clone())?;
        let initial_text = app.buffers.active().rope.to_string();
        app.collab = match collab_mode {
            CollabMode::None => None,
            CollabMode::Host(addr) => Some(CollabSession::host(&addr, &initial_text).await?),
            CollabMode::Join(url) => Some(CollabSession::join(&url, &initial_text).await?),
            CollabMode::Room { relay_url, room } => {
                let effective_relay = relay_url.unwrap_or_else(|| app.keys.relay_url.clone());
                Some(CollabSession::join_room(&effective_relay, &room, &initial_text).await?)
            }
        };
        if let Some(ref session) = app.collab {
            app.status_msg = format!("🌐 {} | {}", session.endpoint_label, app.status_msg);
        }

        let (tx, rx) = mpsc::unbounded_channel::<AgdaEvent>();
        let mut agda = AgdaClient::spawn(&file_path, tx).await?;
        agda.load().await?;
        Ok::<_, anyhow::Error>((app, agda, rx))
    })?;

    let initial_is_dark = app.theme.is_dark;
    let mut wgpu_options = eframe::egui_wgpu::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(ref mut create_new) = wgpu_options.wgpu_setup {
        create_new.power_preference = eframe::wgpu::PowerPreference::HighPerformance;
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1320.0, 840.0])
            .with_title("Agda HoTT Studio"),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options,
        ..Default::default()
    };

    eframe::run_native(
        "Agda HoTT Studio",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(if initial_is_dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            });
            load_math_fonts(&cc.egui_ctx);
            let gpu_info = describe_wgpu_adapter(cc);
            Ok(Box::new(AgdaGuiApp {
                rt: handle,
                app,
                agda,
                rx,
                gpu_info,
                editor_text: String::new(),
                synced_buf_id: usize::MAX,
                pending_cursor: None,
                last_remote_edit: None,
                last_theme_is_dark: initial_is_dark,
            }))
        }),
    )
    .map_err(|e| anyhow::anyhow!("eframe error: {}", e))
}

struct AgdaGuiApp {
    rt: Handle,
    app: App,
    agda: AgdaClient,
    rx: mpsc::UnboundedReceiver<AgdaEvent>,
    gpu_info: String,
    editor_text: String,
    synced_buf_id: usize,
    pending_cursor: Option<usize>,
    last_remote_edit: Option<std::time::Instant>,
    last_theme_is_dark: bool,
}

impl AgdaGuiApp {
    fn sync_from_rope(&mut self) {
        let buf = self.app.buffers.active();
        self.editor_text = buf.rope.to_string();
        self.synced_buf_id = self.app.buffers.active_id();
        self.pending_cursor = Some(buf.cursor_char);
    }

    fn push_edits_to_rope(&mut self) {
        let buf = self.app.buffers.active_mut();
        let current = buf.rope.to_string();
        if current != self.editor_text {
            buf.history.record(&buf.rope, buf.cursor_char);
            buf.rope = ropey::Rope::from_str(&self.editor_text);
            buf.cursor_char = buf.cursor_char.min(buf.rope.len_chars());
            buf.dirty = true;
            if let Some(ref session) = self.app.collab {
                session.broadcast_local_text(&self.editor_text);
            }
        }
    }

    fn insert_unicode_resolved(&mut self, text: &str) {
        self.push_edits_to_rope();
        let buf = self.app.buffers.active_mut();
        buf.insert_text(text);
        self.editor_text = buf.rope.to_string();
        self.pending_cursor = Some(buf.cursor_char);
        if let Some(ref session) = self.app.collab {
            session.broadcast_local_text(&self.editor_text);
        }
    }

    fn move_cursor_and_inspect(&mut self, target_char: usize) {
        let buf = self.app.buffers.active_mut();
        buf.cursor_char = target_char.min(buf.rope.len_chars());
        self.pending_cursor = Some(buf.cursor_char);
        if let Some(goal_id) = buf.goals.update_cursor(buf.cursor_char) {
            let _ = self.rt.block_on(self.agda.goal_type_and_context(goal_id));
        } else if buf.goals.active_goal_id.is_none() && !self.app.all_goals_summary.is_empty() {
            self.app.active_square = None;
            self.app.goal_display = self.app.all_goals_summary.clone();
            self.app.goal_display_gui = self.app.all_goals_summary.clone();
        }
    }

    fn drain_agda_events(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            if let Some(follow_up) = self.app.handle_agda_event(ev) {
                match follow_up {
                    AgdaFollowUp::InspectGoal(id) => {
                        let _ = self.rt.block_on(self.agda.goal_type_and_context(id));
                    }
                    AgdaFollowUp::SaveAndReload => {
                        self.sync_from_rope();
                        let _ = self.app.buffers.active_mut().save();
                        if let Some(ref session) = self.app.collab {
                            session.broadcast_local_text(&self.editor_text);
                        }
                        let _ = self.rt.block_on(self.agda.load());
                    }
                }
            }
            let rope_now = self.app.buffers.active().rope.to_string();
            if rope_now != self.editor_text {
                self.editor_text = rope_now;
                self.pending_cursor = Some(self.app.buffers.active().cursor_char);
            }
        }
    }

    fn switch_to(&mut self, path: PathBuf) {
        self.push_edits_to_rope();
        if self.app.buffers.active().dirty {
            let _ = self.app.buffers.active_mut().save();
        }
        if let Ok(opened) = self.app.buffers.open_or_switch(path) {
            let _ = self.agda.set_file(&opened);
            self.app.all_goals_summary.clear();
            self.app.error_spans.clear();
            let loading = format!("Loading {}...", opened.display());
            self.app.goal_display = loading.clone();
            self.app.goal_display_gui = loading;
            self.sync_from_rope();
            let _ = self.rt.block_on(self.agda.load());
        }
    }

    fn modal_open(&self) -> bool {
        self.app.outline.is_some()
            || self.app.switcher.is_some()
            || self.app.prompt.is_some()
            || self.app.search_about.is_some()
            || self.app.show_help
            || self.app.show_about
    }

    fn intercept_unicode_events(&mut self, ctx: &egui::Context) {
        if self.modal_open() {
            return;
        }

        let mut resolved_insertions: Vec<String> = Vec::new();
        let unicode = &mut self.app.unicode;

        ctx.input_mut(|i| {
            i.events.retain(|ev| match ev {
                egui::Event::Text(s) if unicode.is_active() || s.contains('\\') => {
                    for ch in s.chars() {
                        if let Some(resolved) = unicode.push(ch) {
                            resolved_insertions.push(resolved);
                        }
                    }
                    false
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    ..
                } if unicode.is_active() => match key {
                    egui::Key::ArrowUp => {
                        unicode.select_prev();
                        false
                    }
                    egui::Key::ArrowDown => {
                        unicode.select_next();
                        false
                    }
                    egui::Key::Tab | egui::Key::Enter => {
                        if let Some(sym) = unicode.commit_selected() {
                            resolved_insertions.push(sym);
                        }
                        false
                    }
                    egui::Key::Escape => {
                        if let Some(raw) = unicode.cancel() {
                            resolved_insertions.push(raw);
                        }
                        false
                    }
                    egui::Key::Backspace => {
                        unicode.backspace();
                        false
                    }
                    _ => true,
                },
                _ => true,
            });
        });

        for text in resolved_insertions {
            self.insert_unicode_resolved(&text);
        }
    }

    fn execute_action(&mut self, ctx: &egui::Context, action: EditorAction) {
        self.push_edits_to_rope();
        let prev_text = self.editor_text.clone();
        let Ok(effect) = self.app.perform_action(action) else {
            return;
        };
        self.sync_from_rope();
        if self.editor_text != prev_text {
            if let Some(ref session) = self.app.collab {
                session.broadcast_local_text(&self.editor_text);
            }
        }

        if let Some(effect) = effect {
            match effect {
                AppEffect::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                AppEffect::Load => {
                    self.last_remote_edit = None;
                    let _ = self.rt.block_on(self.agda.load());
                }
                AppEffect::Abort => {
                    let _ = self.rt.block_on(self.agda.abort());
                }
                AppEffect::SwitchFile(path) => {
                    let _ = self.agda.set_file(&path);
                    self.app.all_goals_summary.clear();
                    self.app.error_spans.clear();
                    let loading = format!("Loading {}...", path.display());
                    self.app.goal_display = loading.clone();
                    self.app.goal_display_gui = loading;
                    self.sync_from_rope();
                    let _ = self.rt.block_on(self.agda.load());
                }
                AppEffect::WhyInScope { name, goal_id } => {
                    let _ = self.rt.block_on(self.agda.why_in_scope(&name, goal_id));
                }
                AppEffect::HelperFunction { goal_id, expr } => {
                    let _ = self.rt.block_on(self.agda.helper_function(goal_id, &expr));
                }
                AppEffect::AutoProof { goal_id, hints } => {
                    let _ = self.rt.block_on(self.agda.auto_one(goal_id, &hints));
                }
                AppEffect::Refine { goal_id, expr } => {
                    let _ = self.rt.block_on(self.agda.refine(goal_id, &expr));
                }
                AppEffect::CaseSplit { goal_id, var } => {
                    let _ = self.rt.block_on(self.agda.case_split(goal_id, &var));
                }
            }
        }
    }
}

impl eframe::App for AgdaGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.drain_agda_events();

        if self.app.theme.is_dark != self.last_theme_is_dark {
            self.last_theme_is_dark = self.app.theme.is_dark;
            ctx.set_visuals(if self.app.theme.is_dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            });
        }

        if self.synced_buf_id != self.app.buffers.active_id() {
            self.sync_from_rope();
        }

        // 1. Intercept `\` Unicode sequences and global shortcuts before TextEdit
        self.intercept_unicode_events(&ctx);

        // Smart Agda layout indentation on Enter when editing directly
        if !self.app.unicode.is_active() && !self.modal_open() {
            let enter_pressed = ctx.input_mut(|i| {
                let pressed = i.consume_key(egui::Modifiers::NONE, egui::Key::Enter);
                if pressed {
                    i.events
                        .retain(|ev| !matches!(ev, egui::Event::Text(s) if s == "\n" || s == "\r"));
                }
                pressed
            });
            if enter_pressed {
                self.push_edits_to_rope();
                self.app.insert_newline_with_indent();
                self.sync_from_rope();
                if let Some(ref session) = self.app.collab {
                    session.broadcast_local_text(&self.editor_text);
                }
            }
        }

        // 2. Consume configured TOML keybindings when no text-input modal is active
        if !self.app.unicode.is_active()
            && !self.modal_open()
            && let Some(action) = ctx.input_mut(|i| self.app.keys.consume_egui(i))
        {
            match action {
                EditorAction::Copy | EditorAction::Cut | EditorAction::Paste => {
                    // Let `egui::TextEdit` handle native OS Copy/Cut/Paste events directly
                }
                other => self.execute_action(&ctx, other),
            }
        }

        let theme = self.app.theme;

        // Top Toolbar: Buffer Tabs + Interactive Agda Proof Tactics
        egui::Panel::top("toolbar").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let tabs: Vec<(String, bool, bool, PathBuf)> = self
                    .app
                    .buffers
                    .iter_tabs()
                    .map(|(b, is_active)| (b.display_name(), b.dirty, is_active, b.file_path.clone()))
                    .collect();

                for (name, dirty, selected, path) in tabs {
                    let label = if dirty { format!("{}*", name) } else { name };
                    if ui.selectable_label(selected, label).clicked() && !selected {
                        self.switch_to(path);
                    }
                }

                ui.separator();

                if ui.button(format!("▶ Load ({})", self.app.keys.load)).clicked() {
                    self.execute_action(&ctx, EditorAction::Load);
                }
                if ui.button(format!("🔍 Search ({})", self.app.keys.search_about)).clicked() {
                    self.execute_action(&ctx, EditorAction::SearchAbout);
                }
                if ui.button(format!("➕ Hole ({})", self.app.keys.insert_hole)).clicked() {
                    self.execute_action(&ctx, EditorAction::InsertHole);
                }
                if ui.button(format!("✨ Auto ({})", self.app.keys.auto_proof)).clicked() {
                    self.execute_action(&ctx, EditorAction::AutoProof);
                }
                if ui.button(format!("🔨 Refine ({})", self.app.keys.refine)).clicked() {
                    self.execute_action(&ctx, EditorAction::Refine);
                }
                if ui.button(format!("✂ Split ({})", self.app.keys.case_split)).clicked() {
                    self.execute_action(&ctx, EditorAction::CaseSplit);
                }
                if ui.button(format!("📑 Outline ({})", self.app.keys.open_outline)).clicked() {
                    self.execute_action(&ctx, EditorAction::OpenOutline);
                }
                if ui.button(format!("📂 Files ({})", self.app.keys.open_switcher)).clicked() {
                    self.execute_action(&ctx, EditorAction::OpenSwitcher);
                }
                if ui
                    .selectable_label(
                        self.app.sketchpad.open,
                        format!("✍ Pen Pad ({})", self.app.keys.toggle_sketchpad),
                    )
                    .clicked()
                {
                    self.app.sketchpad.open = !self.app.sketchpad.open;
                }
                if ui
                    .button(format!("🎨 {} ({})", theme.name, self.app.keys.cycle_theme))
                    .on_hover_text("Cycle editor theme preset (configured in agda-hott-studio.toml)")
                    .clicked()
                {
                    self.execute_action(&ctx, EditorAction::CycleTheme);
                }
                if ui.button(format!("❓ Help ({})", self.app.keys.help)).clicked() {
                    self.execute_action(&ctx, EditorAction::Help);
                }
                if ui.button(format!("ℹ About ({})", self.app.keys.about)).clicked() {
                    self.execute_action(&ctx, EditorAction::About);
                }

                if let Some(ref session) = self.app.collab {
                    ui.separator();
                    let (dot, fill, text_col) = if session.connected {
                        ("🟢", theme.hole_bg.egui(), theme.success.egui())
                    } else {
                        ("🔴", theme.error.egui_alpha(45), theme.error.egui())
                    };
                    let badge = egui::Button::new(
                        egui::RichText::new(format!(
                            "{} {} ({} online)",
                            dot,
                            session.endpoint_label,
                            session.peers.len() + 1
                        ))
                        .color(text_col)
                        .strong(),
                    )
                    .fill(fill);
                    if ui
                        .add(badge)
                        .on_hover_text("Click to inspect connection status, follow peers, or copy invite")
                        .clicked()
                    {
                        self.app.show_collab = !self.app.show_collab;
                    }

                    if let Some(followed_id) = self.app.following_peer {
                        if let Some(peer) = session.peers.get(&followed_id) {
                            let stop_btn = egui::Button::new(
                                egui::RichText::new(format!(" 🐾🦔 Following {} ×", peer.name))
                                    .color(egui::Color32::BLACK)
                                    .strong(),
                            )
                            .fill(egui::Color32::from_rgb(
                                peer.color[0],
                                peer.color[1],
                                peer.color[2],
                            ));
                            if ui
                                .add(stop_btn)
                                .on_hover_text("Click to stop following collaborator")
                                .clicked()
                            {
                                self.app.following_peer = None;
                            }
                        }
                    }
                }
            });
        });

        // Bottom Status Bar
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                let (line, col) = self.app.buffers.active().cursor_line_col();
                let status = match self.app.unicode.active_seq() {
                    Some(seq) => {
                        format!("Unicode input: \\{} (Tab/Enter to commit, Esc to cancel)", seq)
                    }
                    None => format!("Ln {}, Col {} | {}", line + 1, col + 1, self.app.status_msg),
                };
                ui.monospace(status);
            });
        });

        // Right Split Panel: Goal & Cubical Boundaries + Normalizer/Errors
        let font_size = self.app.keys.font_size.clamp(10.0, 36.0);
        let mono_font = egui::FontId::monospace(font_size);

        egui::Panel::right("agda_panes")
            .default_size(470.0)
            .resizable(true)
            .show(ui, |ui| {
                let half_h = ui.available_height() * 0.6;
                ui.horizontal(|ui| {
                    ui.heading("Goal & Cubical Boundaries");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.toggle_value(&mut self.app.narrator.auto_narrate, "Auto")
                            .on_hover_text("Automatically narrate goals and errors on inspection");
                        if ui
                            .small_button(format!("🔊 Read ({})", self.app.keys.narrate_goal))
                            .on_hover_text("Read current goal & Cubical boundaries aloud")
                            .clicked()
                        {
                            self.app.narrate_current();
                        }
                    });
                });
                if let Some(ref sq) = self.app.active_square {
                    let goal_id = self.app.buffers.active().goals.active_goal_id;
                    draw_cubical_square_gui(ui, sq, goal_id, &theme);
                    ui.add_space(4.0);
                }
                egui::ScrollArea::vertical()
                    .id_salt("goal_scroll")
                    .max_height(half_h)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.app.goal_display_gui.as_str())
                                .font(mono_font.clone())
                                .desired_width(f32::INFINITY),
                        );
                    });

                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.heading("Normalizer / Type Inference / Errors");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Clear").clicked() {
                            self.app.scratch_display.clear();
                            self.app.error_spans.clear();
                        }
                    });
                });

                if !self.app.error_spans.is_empty() {
                    let mut jump_target: Option<usize> = None;
                    let ranges = self.app.error_char_ranges();
                    ui.horizontal_wrapped(|ui| {
                        for (idx, sp) in self.app.error_spans.iter().enumerate() {
                            let label = format!("⚠ Jump to Ln {}, Col {}", sp.line, sp.col_start);
                            let btn = egui::Button::new(
                                egui::RichText::new(label)
                                    .color(theme.bg_base.egui())
                                    .strong(),
                            )
                            .fill(theme.error.egui());
                            if ui.add(btn).on_hover_text(&sp.summary).clicked() {
                                if let Some(r) = ranges.get(idx) {
                                    jump_target = Some(r.start);
                                }
                            }
                        }
                    });
                    if let Some(target_char) = jump_target {
                        self.move_cursor_and_inspect(target_char);
                    }
                }

                egui::ScrollArea::vertical()
                    .id_salt("scratch_scroll")
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.app.scratch_display.as_str())
                                .font(mono_font)
                                .desired_width(f32::INFINITY),
                        );
                    });
            });

        // Central Syntax-Highlighted Code Editor Pane (consumes local edits FIRST)
        egui::CentralPanel::default().show(ui, |ui| {
            let error_ranges = self.app.error_char_ranges();
            let base_job = syntax::build_highlighted_job(
                &self.editor_text,
                self.app.buffers.active(),
                font_size,
                &theme,
                &error_ranges,
            );

            if self.app.sketchpad.open && !self.app.sketchpad.popped_out {
                let inserted = sketchpad::render_gui_sketchpad(
                    ui,
                    &mut self.app.sketchpad,
                    self.app.collab.as_ref(),
                    &theme,
                );
                if let Some(text) = inserted {
                    self.insert_unicode_resolved(&text);
                }
                ui.separator();
            }

            egui::ScrollArea::both().show(ui, |ui| {
                let mut layouter = |ui: &egui::Ui, _buf: &dyn egui::TextBuffer, wrap_width: f32| {
                    let mut job = base_job.clone();
                    job.wrap.max_width = wrap_width;
                    ui.fonts_mut(|f| f.layout_job(job))
                };

                let mut output = egui::TextEdit::multiline(&mut self.editor_text)
                    .id_salt("agda_main_editor")
                    .font(egui::FontId::monospace(font_size))
                    .code_editor()
                    .layouter(&mut layouter)
                    .desired_width(f32::INFINITY)
                    .desired_rows(38)
                    .show(ui);

                if let Some(target_char) = self.pending_cursor.take() {
                    let ccursor = CCursor::new(target_char.min(self.editor_text.chars().count()));
                    output.state.cursor.set_char_range(Some(CCursorRange::one(ccursor)));
                    output.state.store(&ctx, output.response.id);
                    output.response.request_focus();
                }

                if output.response.changed() {
                    self.push_edits_to_rope();
                }

                if let Some(cursor_range) = output.cursor_range {
                    let char_idx: usize = cursor_range.primary.index.into();
                    let buf = self.app.buffers.active_mut();
                    if buf.cursor_char != char_idx {
                        self.app.following_peer = None;
                        buf.cursor_char = char_idx.min(buf.rope.len_chars());
                        if let Some(ref session) = self.app.collab {
                            session.broadcast_cursor(buf.cursor_char, buf.goals.active_goal_id);
                        }
                        if let Some(goal_id) = buf.goals.update_cursor(buf.cursor_char) {
                            let _ = self.rt.block_on(self.agda.goal_type_and_context(goal_id));
                        } else if buf.goals.active_goal_id.is_none()
                            && !self.app.all_goals_summary.is_empty()
                        {
                            self.app.active_square = None;
                            self.app.goal_display = self.app.all_goals_summary.clone();
                            self.app.goal_display_gui = self.app.all_goals_summary.clone();
                        }
                    }
                }

                // Render colored remote peer cursor carets & floating name/goal badges
                if let Some(ref session) = self.app.collab {
                    let painter = ui.painter_at(output.response.rect);
                    let total_chars = self.editor_text.chars().count();
                    let galley_origin = output.galley_pos;

                    for peer in session.peers.values() {
                        let clamped = peer.cursor_char.min(total_chars);
                        let caret_rect = monospace_caret_rect(
                            galley_origin,
                            &self.editor_text,
                            clamped,
                            font_size,
                            &ctx,
                        );

                        let peer_col =
                            egui::Color32::from_rgb(peer.color[0], peer.color[1], peer.color[2]);

                        painter.line_segment(
                            [caret_rect.left_top(), caret_rect.left_bottom()],
                            egui::Stroke::new(2.0, peer_col),
                        );

                        let tag = match peer.active_goal {
                            Some(g) => format!("{} ?{}", peer.name, g),
                            None => peer.name.clone(),
                        };
                        let label_galley = painter.layout_no_wrap(
                            tag,
                            egui::FontId::monospace(10.5),
                            egui::Color32::BLACK,
                        );
                        let badge_pos = egui::Pos2::new(
                            caret_rect.left(),
                            (caret_rect.top() - 14.0).max(output.response.rect.top()),
                        );
                        let badge_rect = egui::Rect::from_min_size(
                            badge_pos,
                            label_galley.size() + egui::vec2(6.0, 2.0),
                        );
                        painter.rect_filled(badge_rect, 3.0, peer_col);
                        painter.galley(
                            badge_pos + egui::vec2(3.0, 1.0),
                            label_galley,
                            egui::Color32::BLACK,
                        );
                    }
                }
            });
        });

        // Delegate all GUI modals & popups to `gui::modals`
        let outcome = modals::render_modals(&ctx, &mut self.app, &self.gpu_info);
        if let Some(sym) = outcome.insert_unicode {
            self.insert_unicode_resolved(&sym);
        }
        if let Some(query) = outcome.submit_search_about {
            let _ = self.rt.block_on(self.agda.search_about(&query));
        }
        if let Some(offset) = outcome.jump_to_char {
            self.move_cursor_and_inspect(offset);
        }
        if let Some(path) = outcome.switch_to_path {
            self.switch_to(path);
        }
        if let Some((kind, expr)) = outcome.submit_prompt {
            let active_goal = self.app.buffers.active().goals.active_goal_id;
            match kind {
                PromptKind::Normalize => {
                    let _ = self.rt.block_on(self.agda.normalize(&expr, active_goal));
                }
                PromptKind::InferType => {
                    let _ = self.rt.block_on(self.agda.infer_type(&expr, active_goal));
                }
            }
        }

        // Native OS multi-monitor viewport when Pen Scratchpad is popped out
        if self.app.sketchpad.open && self.app.sketchpad.popped_out {
            let mut popout_inserted = None;
            let mut close_requested = false;
            let pad = &mut self.app.sketchpad;
            let collab_ref = self.app.collab.as_ref();

            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("pen_scratchpad_viewport"),
                egui::ViewportBuilder::default()
                    .with_title("✍ Pen Scratchpad — Agda HoTT Studio")
                    .with_inner_size([920.0, 520.0])
                    .with_min_inner_size([480.0, 320.0]),
                |ui, _class| {
                    if ui.ctx().input(|i| i.viewport().close_requested()) {
                        close_requested = true;
                    }
                    egui::CentralPanel::default().show(ui, |ui| {
                        popout_inserted =
                            sketchpad::render_gui_sketchpad(ui, pad, collab_ref, &theme);
                    });
                },
            );

            if close_requested {
                self.app.sketchpad.popped_out = false;
            }
            if let Some(text) = popout_inserted {
                self.insert_unicode_resolved(&text);
            }
        }

        // Drain inbound CRDT updates AFTER local frame edits are committed
        let (text_changed, follow_cursor) = self.app.poll_collab();
        if text_changed {
            self.sync_from_rope();
            self.last_remote_edit = Some(std::time::Instant::now());
            ctx.request_repaint();
        }
        if let Some(target_char) = follow_cursor {
            self.move_cursor_and_inspect(target_char);
            ctx.request_repaint();
        }

        // Debounced Agda reload 600ms after peer pauses typing
        if let Some(t) = self.last_remote_edit {
            if t.elapsed() >= std::time::Duration::from_millis(600) {
                self.last_remote_edit = None;
                let _ = self.app.buffers.active_mut().save();
                let _ = self.rt.block_on(self.agda.load());
            }
        }

        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
}

fn draw_cubical_square_gui(
    ui: &mut egui::Ui,
    sq: &crate::cubical::CubicalSquare,
    goal_id: Option<usize>,
    theme: &ThemePalette,
) {
    use egui::{Align2, FontId, Pos2, Sense, Stroke, Vec2};

    let desired_size = Vec2::new(ui.available_width(), 175.0);
    let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, 8.0, theme.bg_base.egui());
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, theme.border.egui()),
        egui::StrokeKind::Inside,
    );

    let center = rect.center();
    let half_w = (rect.width() * 0.22).clamp(48.0, 95.0);
    let half_h = 44.0;

    let bl = Pos2::new(center.x - half_w, center.y + half_h);
    let br = Pos2::new(center.x + half_w, center.y + half_h);
    let tl = Pos2::new(center.x - half_w, center.y - half_h);
    let tr = Pos2::new(center.x + half_w, center.y - half_h);

    let solid_stroke = Stroke::new(2.2, theme.accent_primary.egui());
    let open_stroke = Stroke::new(2.0, theme.error.egui());
    let mono_small = FontId::monospace(11.5);
    let mono_bold = FontId::monospace(12.5);

    let draw_edge = |p0: Pos2, p1: Pos2, present: bool| {
        if present {
            painter.line_segment([p0, p1], solid_stroke);
            let mid = Pos2::new(0.5 * (p0.x + p1.x), 0.5 * (p0.y + p1.y));
            let dir = (p1 - p0).normalized();
            let perp = Vec2::new(-dir.y, dir.x);
            let tip = mid + dir * 5.0;
            let wing1 = mid - dir * 4.0 + perp * 4.0;
            let wing2 = mid - dir * 4.0 - perp * 4.0;
            painter.line_segment([wing1, tip], solid_stroke);
            painter.line_segment([wing2, tip], solid_stroke);
        } else {
            let steps = 8;
            for s in (0..steps).step_by(2) {
                let t0 = s as f32 / steps as f32;
                let t1 = (s + 1) as f32 / steps as f32;
                painter.line_segment([p0.lerp(p1, t0), p0.lerp(p1, t1)], open_stroke);
            }
        }
    };

    draw_edge(bl, br, sq.bottom.is_some());
    draw_edge(tl, tr, sq.top.is_some());
    draw_edge(bl, tl, sq.left.is_some());
    draw_edge(br, tr, sq.right.is_some());

    for corner in [bl, br, tl, tr] {
        painter.circle_filled(corner, 4.0, theme.warning.egui());
    }

    let hole_text = match goal_id {
        Some(id) => format!("?{}({}, {})", id, sq.axis_x, sq.axis_y),
        None => format!("filler({}, {})", sq.axis_x, sq.axis_y),
    };
    painter.text(
        center,
        Align2::CENTER_CENTER,
        hole_text,
        mono_bold,
        theme.success.egui(),
    );

    let (top_txt, top_col) = match &sq.top {
        Some(e) => (
            format!("{} = i1 ↦ {}", sq.axis_y, e),
            theme.text_primary.egui(),
        ),
        None => (
            format!("{} = i1 ↦ [OPEN LID]", sq.axis_y),
            theme.error.egui(),
        ),
    };
    painter.text(
        Pos2::new(center.x, tl.y - 12.0),
        Align2::CENTER_BOTTOM,
        top_txt,
        mono_small.clone(),
        top_col,
    );

    let (bot_txt, bot_col) = match &sq.bottom {
        Some(e) => (
            format!("{} = i0 ↦ {}", sq.axis_y, e),
            theme.text_primary.egui(),
        ),
        None => (
            format!("{} = i0 ↦ [OPEN LID]", sq.axis_y),
            theme.error.egui(),
        ),
    };
    painter.text(
        Pos2::new(center.x, bl.y + 12.0),
        Align2::CENTER_TOP,
        bot_txt,
        mono_small.clone(),
        bot_col,
    );

    let (left_txt, left_col) = match &sq.left {
        Some(e) => (
            format!("{} = i0\n↦ {}", sq.axis_x, e),
            theme.type_ctor.egui(),
        ),
        None => (
            format!("{} = i0\n[OPEN]", sq.axis_x),
            theme.error.egui(),
        ),
    };
    painter.text(
        Pos2::new(tl.x - 10.0, center.y),
        Align2::RIGHT_CENTER,
        left_txt,
        mono_small.clone(),
        left_col,
    );

    let (right_txt, right_col) = match &sq.right {
        Some(e) => (
            format!("{} = i1\n↦ {}", sq.axis_x, e),
            theme.type_ctor.egui(),
        ),
        None => (
            format!("{} = i1\n[OPEN]", sq.axis_x),
            theme.error.egui(),
        ),
    };
    painter.text(
        Pos2::new(tr.x + 10.0, center.y),
        Align2::LEFT_CENTER,
        right_txt,
        mono_small,
        right_col,
    );
}

fn monospace_caret_rect(
    galley_pos: egui::Pos2,
    text: &str,
    char_offset: usize,
    font_size: f32,
    ctx: &egui::Context,
) -> egui::Rect {
    let font_id = egui::FontId::monospace(font_size);
    let char_w = ctx.fonts_mut(|f| f.glyph_width(&font_id, ' '));
    let row_h = ctx.fonts_mut(|f| f.row_height(&font_id));

    let prefix: String = text.chars().take(char_offset).collect();
    let line = prefix.matches('\n').count();
    let col = prefix.rsplit('\n').next().map_or(0, |s| s.chars().count());

    let x = galley_pos.x + (col as f32) * char_w;
    let y = galley_pos.y + (line as f32) * row_h;
    egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(2.0, row_h))
}
