mod modals;
mod sketchpad;
mod syntax;

use crate::agda::{AgdaClient, AgdaEvent};
use crate::app::{AgdaFollowUp, App, PromptKind};
use crate::config::EditorAction;
use crate::outline::build_outline_picker;
use crate::switcher::build_file_switcher;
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

pub fn run_gui(file_path: PathBuf) -> Result<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let handle = rt.handle().clone();

    let (app, agda, rx) = handle.block_on(async {
        let app = App::new(file_path.clone())?;
        let (tx, rx) = mpsc::unbounded_channel::<AgdaEvent>();
        let mut agda = AgdaClient::spawn(&file_path, tx).await?;
        agda.load().await?;
        Ok::<_, anyhow::Error>((app, agda, rx))
    })?;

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
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            load_math_fonts(&cc.egui_ctx);
            let gpu_info = describe_wgpu_adapter(cc);
            Ok(Box::new(AgdaGuiApp {
                rt: handle,
                app,
                agda,
                rx,
                gpu_info,
                editor_text: String::new(),
                synced_buf_idx: usize::MAX,
                pending_cursor: None,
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
    synced_buf_idx: usize,
    pending_cursor: Option<usize>,
}

impl AgdaGuiApp {
    fn sync_from_rope(&mut self) {
        let buf = self.app.buffers.active();
        self.editor_text = buf.rope.to_string();
        self.synced_buf_idx = self.app.buffers.active_idx;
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
        }
    }

    fn insert_unicode_resolved(&mut self, text: &str) {
        self.push_edits_to_rope();
        let buf = self.app.buffers.active_mut();
        buf.insert_text(text);
        self.editor_text = buf.rope.to_string();
        self.pending_cursor = Some(buf.cursor_char);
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

    fn trigger_load(&mut self) {
        self.push_edits_to_rope();
        let _ = self.app.buffers.active_mut().save();
        self.app.status_msg = "Typechecking...".into();
        let _ = self.rt.block_on(self.agda.load());
    }

    fn switch_to(&mut self, path: PathBuf) {
        self.push_edits_to_rope();
        if self.app.buffers.active().dirty {
            let _ = self.app.buffers.active_mut().save();
        }
        if let Ok(opened) = self.app.buffers.open_or_switch(path) {
            let _ = self.agda.set_file(&opened);
            self.app.all_goals_summary.clear();
            self.app.goal_display = format!("Loading {}...", opened.display());
            self.sync_from_rope();
            let _ = self.rt.block_on(self.agda.load());
        }
    }

    fn modal_open(&self) -> bool {
        self.app.outline.is_some()
            || self.app.switcher.is_some()
            || self.app.prompt.is_some()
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
        if action != EditorAction::Quit {
            self.app.quit_armed = false;
        }

        match action {
            EditorAction::Quit => {
                if self.app.show_about {
                    self.app.show_about = false;
                } else if self.app.show_help {
                    self.app.show_help = false;
                } else if self.app.has_unsaved_buffers() && !self.app.quit_armed {
                    self.app.quit_armed = true;
                    self.app.status_msg = format!(
                        "Unsaved changes! Press {} again to quit, or {} to save.",
                        self.app.keys.quit, self.app.keys.save
                    );
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            EditorAction::Help => self.app.show_help = !self.app.show_help,
            EditorAction::About => self.app.show_about = !self.app.show_about,
            EditorAction::Save => {
                self.push_edits_to_rope();
                if self.app.buffers.active_mut().save().is_ok() {
                    self.app.status_msg = "Saved file ✓".into();
                }
            }
            EditorAction::Load => self.trigger_load(),
            EditorAction::Abort => {
                self.app.status_msg = "Aborting Agda command...".into();
                let _ = self.rt.block_on(self.agda.abort());
            }
            EditorAction::WhyInScope => {
                self.push_edits_to_rope();
                let active_goal = self.app.buffers.active().goals.active_goal_id;
                if let Some(ident) = self.app.buffers.active().identifier_at_cursor() {
                    let _ = self.rt.block_on(self.agda.why_in_scope(&ident, active_goal));
                } else {
                    self.app.status_msg = "Place cursor on a symbol before querying scope.".into();
                }
            }
            EditorAction::ToggleComment => {
                self.push_edits_to_rope();
                self.app.buffers.active_mut().toggle_comment();
                self.sync_from_rope();
            }
            EditorAction::ToggleSketchpad => {
                self.app.sketchpad.open = !self.app.sketchpad.open;
            }
            EditorAction::GotoDefinition => {
                self.push_edits_to_rope();
                let site = {
                    let buf = self.app.buffers.active();
                    buf.highlighter.definition_at(buf.cursor_char).cloned()
                };
                if let Some(site) = site {
                    if self.app.buffers.active().dirty {
                        let _ = self.app.buffers.active_mut().save();
                    }
                    if let Ok(opened) = self.app.buffers.open_or_switch(site.filepath) {
                        let buf = self.app.buffers.active_mut();
                        buf.selection_anchor = None;
                        buf.cursor_char = site.char_offset.min(buf.rope.len_chars());
                        let _ = self.agda.set_file(&opened);
                        self.app.all_goals_summary.clear();
                        self.sync_from_rope();
                        let _ = self.rt.block_on(self.agda.load());
                    }
                } else {
                    self.app.status_msg = format!(
                        "No definition under cursor (load with {} first).",
                        self.app.keys.load
                    );
                }
            }
            EditorAction::InsertHole => {
                self.push_edits_to_rope();
                self.app.insert_hole();
                self.sync_from_rope();
            }
            EditorAction::DeleteLine => {
                self.push_edits_to_rope();
                self.app.buffers.active_mut().delete_line();
                self.sync_from_rope();
            }
            EditorAction::OpenSwitcher => {
                self.push_edits_to_rope();
                self.app.switcher = Some(build_file_switcher(&self.app.buffers));
            }
            EditorAction::CloseBuffer => {
                self.push_edits_to_rope();
                match self.app.buffers.close_active() {
                    Ok(Some(next)) => self.switch_to(next),
                    Ok(None) => self.app.status_msg = "Cannot close the last open buffer.".into(),
                    Err(e) => self.app.scratch_display = format!("Close error:\n{}", e),
                }
            }
            EditorAction::PrevBuffer | EditorAction::NextBuffer => {
                if self.app.buffers.buffers.len() > 1 {
                    self.push_edits_to_rope();
                    if self.app.buffers.active().dirty {
                        let _ = self.app.buffers.active_mut().save();
                    }
                    let delta = if action == EditorAction::PrevBuffer { -1 } else { 1 };
                    if let Some(target) = self.app.buffers.cycle(delta) {
                        self.switch_to(target);
                    }
                }
            }
            EditorAction::OpenOutline => {
                self.push_edits_to_rope();
                self.app.outline = Some(build_outline_picker(&self.app.buffers.active().rope));
            }
            EditorAction::Undo => {
                if self.app.buffers.active_mut().undo() {
                    self.sync_from_rope();
                    let _ = self.app.buffers.active_mut().save();
                    let _ = self.rt.block_on(self.agda.load());
                }
            }
            EditorAction::Redo => {
                if self.app.buffers.active_mut().redo() {
                    self.sync_from_rope();
                    let _ = self.app.buffers.active_mut().save();
                    let _ = self.rt.block_on(self.agda.load());
                }
            }
            EditorAction::PromptNormalize => {
                self.push_edits_to_rope();
                self.app.open_prompt(PromptKind::Normalize);
            }
            EditorAction::PromptInferType => {
                self.push_edits_to_rope();
                self.app.open_prompt(PromptKind::InferType);
            }
            EditorAction::HelperFunction
            | EditorAction::AutoProof
            | EditorAction::Refine
            | EditorAction::CaseSplit => {
                self.push_edits_to_rope();
                let goal = {
                    let buf = self.app.buffers.active();
                    buf.goals
                        .goal_at(buf.cursor_char)
                        .map(|g| (g.id, g.inner_text(&buf.rope)))
                };
                let Some((goal_id, inner)) = goal else {
                    self.app.status_msg = "Move cursor inside a {! !} hole first.".into();
                    return;
                };
                match action {
                    EditorAction::HelperFunction => {
                        if inner.is_empty() {
                            self.app.status_msg =
                                "Type helper call inside {! helper args !} first.".into();
                        } else {
                            let _ = self.app.buffers.active_mut().save();
                            let _ = self.rt.block_on(self.agda.helper_function(goal_id, &inner));
                        }
                    }
                    EditorAction::AutoProof => {
                        let _ = self.app.buffers.active_mut().save();
                        self.app.status_msg = format!("Searching proof for ?{}...", goal_id);
                        let _ = self.rt.block_on(self.agda.auto_one(goal_id, &inner));
                    }
                    EditorAction::Refine => {
                        let _ = self.app.buffers.active_mut().save();
                        let _ = self.rt.block_on(self.agda.refine(goal_id, &inner));
                    }
                    EditorAction::CaseSplit => {
                        if inner.is_empty() {
                            self.app.status_msg =
                                "Type variable name inside {! var !} first.".into();
                        } else {
                            let _ = self.app.buffers.active_mut().save();
                            let _ = self.rt.block_on(self.agda.case_split(goal_id, &inner));
                        }
                    }
                    _ => unreachable!(),
                }
            }
            EditorAction::InsertHelper => {
                self.push_edits_to_rope();
                if self.app.insert_helper_above_current_decl() {
                    self.sync_from_rope();
                    let _ = self.app.buffers.active_mut().save();
                    let _ = self.rt.block_on(self.agda.load());
                }
            }
            EditorAction::Copy => {
                self.push_edits_to_rope();
                self.app.copy_selection();
            }
            EditorAction::Cut => {
                self.push_edits_to_rope();
                self.app.cut_selection();
                self.sync_from_rope();
            }
            EditorAction::Paste => {
                self.push_edits_to_rope();
                self.app.paste_clipboard();
                self.sync_from_rope();
            }
            EditorAction::ScrollGoalUp => {
                self.app.goal_scroll = self.app.goal_scroll.saturating_sub(2);
            }
            EditorAction::ScrollGoalDown => {
                self.app.goal_scroll = self.app.goal_scroll.saturating_add(2);
            }
            EditorAction::NextGoal => {
                self.push_edits_to_rope();
                let buf = self.app.buffers.active_mut();
                if let Some(pos) = buf.goals.next_goal_cursor(buf.cursor_char) {
                    buf.cursor_char = pos;
                    self.pending_cursor = Some(pos);
                }
            }
        }
    }
}

impl eframe::App for AgdaGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.drain_agda_events();

        if self.synced_buf_idx != self.app.buffers.active_idx {
            self.sync_from_rope();
        }

        // 1. Intercept `\` Unicode sequences prior to TextEdit processing
        self.intercept_unicode_events(&ctx);

        // 2. Consume configured TOML keybindings when no text-input modal is active
        if !self.app.unicode.is_active()
            && self.app.outline.is_none()
            && self.app.switcher.is_none()
            && self.app.prompt.is_none()
        {
            if let Some(action) = ctx.input_mut(|i| self.app.keys.consume_egui(i)) {
                self.execute_action(&ctx, action);
            }
        }

        // Top Toolbar: Buffer Tabs + Interactive Agda Proof Tactics
        egui::Panel::top("toolbar").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let tab_count = self.app.buffers.buffers.len();
                for idx in 0..tab_count {
                    let (name, dirty, path) = {
                        let b = &self.app.buffers.buffers[idx];
                        (b.display_name(), b.dirty, b.file_path.clone())
                    };
                    let label = if dirty { format!("{}*", name) } else { name };
                    let selected = idx == self.app.buffers.active_idx;
                    if ui.selectable_label(selected, label).clicked() && !selected {
                        self.switch_to(path);
                    }
                }

                ui.separator();

                if ui.button(format!("▶ Load ({})", self.app.keys.load)).clicked() {
                    self.execute_action(&ctx, EditorAction::Load);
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
                if ui.button(format!("❓ Help ({})", self.app.keys.help)).clicked() {
                    self.execute_action(&ctx, EditorAction::Help);
                }
                if ui.button(format!("ℹ About ({})", self.app.keys.about)).clicked() {
                    self.execute_action(&ctx, EditorAction::About);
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
                ui.heading("Goal & Cubical Boundaries");
                egui::ScrollArea::vertical()
                    .id_salt("goal_scroll")
                    .max_height(half_h)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.app.goal_display.as_str())
                                .font(mono_font.clone())
                                .desired_width(f32::INFINITY),
                        );
                    });

                ui.separator();
                ui.heading("Normalizer / Type Inference / Errors");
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

        // Central Syntax-Highlighted Code Editor Pane
        egui::CentralPanel::default().show(ui, |ui| {
            let base_job = syntax::build_highlighted_job(
                &self.editor_text,
                self.app.buffers.active(),
                font_size,
            );

            if self.app.sketchpad.open {
                if let Some(sym) = sketchpad::render_gui_sketchpad(ui, &mut self.app.sketchpad) {
                    self.insert_unicode_resolved(sym);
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
                        buf.cursor_char = char_idx.min(buf.rope.len_chars());
                        if let Some(goal_id) = buf.goals.update_cursor(buf.cursor_char) {
                            let _ = self.rt.block_on(self.agda.goal_type_and_context(goal_id));
                        } else if buf.goals.active_goal_id.is_none()
                            && !self.app.all_goals_summary.is_empty()
                        {
                            self.app.goal_display = self.app.all_goals_summary.clone();
                        }
                    }
                }
            });
        });

        // Delegate all GUI modals & popups to `gui::modals`
        let outcome = modals::render_modals(&ctx, &mut self.app, &self.gpu_info);
        if let Some(sym) = outcome.insert_unicode {
            self.insert_unicode_resolved(&sym);
        }
        if let Some(offset) = outcome.jump_to_char {
            let buf = self.app.buffers.active_mut();
            buf.cursor_char = offset.min(buf.rope.len_chars());
            self.pending_cursor = Some(buf.cursor_char);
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

        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
}
