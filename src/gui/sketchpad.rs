use crate::collab::CollabSession;
use crate::sketchpad::{InkPoint, PenSketchpad, StrokeFinishOutcome};
use eframe::egui::{self, Align2, Color32, FontId, PointerButton, Pos2, Rect, Sense, Stroke, Vec2};

pub fn render_gui_sketchpad(
    ui: &mut egui::Ui,
    pad: &mut PenSketchpad,
    collab: Option<&CollabSession>,
) -> Option<String> {
    let mut inserted_text: Option<String> = pad.poll_auto_commit();

    ui.horizontal_wrapped(|ui| {
        ui.heading("✍ Pen Scratchpad");

        if ui
            .selectable_label(pad.continuous_mode, "Continuous")
            .on_hover_text("Write multiple symbols left-to-right like paper")
            .clicked()
        {
            pad.continuous_mode = !pad.continuous_mode;
            pad.recompute_tokens();
        }

        let auto_on = pad.auto_commit_ms.is_some();
        if ui
            .selectable_label(auto_on, "Auto-Insert (1.1s)")
            .on_hover_text("Automatically insert recognized expression 1.1s after lifting pen")
            .clicked()
        {
            pad.auto_commit_ms = if auto_on { None } else { Some(1100) };
        }

        ui.checkbox(&mut pad.diagram_mode, "Keep Diagram");

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let pop_label = if pad.popped_out {
                "↙ Dock"
            } else {
                "↗ Pop Out"
            };
            let pop_hint = if pad.popped_out {
                "Dock Pen Scratchpad back into the main editor window"
            } else {
                "Pop out into an independent OS window for a second monitor or pen display"
            };
            if ui.button(pop_label).on_hover_text(pop_hint).clicked() {
                pad.popped_out = !pad.popped_out;
            }

            if ui.button("Clear").clicked() {
                pad.clear();
                if let Some(session) = collab {
                    session.broadcast_clear_pad();
                }
            }
            if ui
                .add_enabled(!pad.redo_stack.is_empty(), egui::Button::new("↷ Redo"))
                .on_hover_text("Restore undone or erased stroke")
                .clicked()
            {
                pad.redo_stroke();
            }
            if ui
                .add_enabled(
                    !pad.strokes.is_empty() || !pad.active_stroke.is_empty(),
                    egui::Button::new("↶ Undo"),
                )
                .on_hover_text("Undo last stroke")
                .clicked()
            {
                pad.undo_stroke();
            }
            if !pad.tokens.is_empty() {
                let insert_btn = egui::Button::new(
                    egui::RichText::new("⏎ Insert All")
                        .color(Color32::BLACK)
                        .strong(),
                )
                .fill(Color32::from_rgb(166, 227, 161));
                if ui.add(insert_btn).clicked() {
                    inserted_text = pad.commit_all_tokens();
                }
            }
        });
    });

    // Live Continuous Expression Strip (`[ ∀ ] [ x ] [ → ] [ Σ ]`)
    ui.horizontal_wrapped(|ui| {
        ui.label("Expression:");
        if pad.tokens.is_empty() {
            ui.weak("Write symbols left-to-right; scribble zig-zag or right-drag to erase...");
        } else {
            let mut clicked_tok = None;
            for (idx, tok) in pad.tokens.iter().enumerate() {
                let is_sel = pad.selected_token == Some(idx);
                let btn = egui::Button::new(
                    egui::RichText::new(format!(" {} ", tok.chosen))
                        .monospace()
                        .size(18.0)
                        .strong(),
                )
                .fill(if is_sel {
                    Color32::from_rgb(58, 92, 128)
                } else {
                    Color32::from_rgb(26, 56, 72)
                });
                if ui
                    .add(btn)
                    .on_hover_text("Click to choose alternates or teach handwriting")
                    .clicked()
                {
                    clicked_tok = Some(idx);
                }
            }
            if let Some(idx) = clicked_tok {
                pad.selected_token = if pad.selected_token == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            }
        }
    });

    // Alternates & Online Handwriting Training Bar
    let active_tok_idx = pad
        .selected_token
        .or_else(|| pad.tokens.len().checked_sub(1));
    if let Some(tok_idx) = active_tok_idx {
        if let Some(tok) = pad.tokens.get(tok_idx).cloned() {
            ui.horizontal_wrapped(|ui| {
                ui.small(format!("Token #{}:", tok_idx + 1));
                let mut picked_alt = None;
                for (sym, name, _) in &tok.alternates {
                    let selected = sym == &tok.chosen;
                    if ui
                        .selectable_label(
                            selected,
                            egui::RichText::new(sym).monospace().size(15.0),
                        )
                        .on_hover_text(name)
                        .clicked()
                    {
                        picked_alt = Some(sym.clone());
                    }
                }
                if let Some(sym) = picked_alt {
                    pad.replace_token_choice(tok_idx, &sym);
                }

                ui.separator();
                ui.small("Teach as:");
                ui.add(
                    egui::TextEdit::singleline(&mut pad.train_input)
                        .desired_width(64.0)
                        .hint_text("e.g. λ"),
                );
                if ui.button("🎓 Learn").clicked() {
                    let label = pad.train_input.clone();
                    if pad.learn_symbol(&label, Some(tok_idx)) {
                        pad.train_input.clear();
                    }
                }
                if let Some(ref fb) = pad.train_feedback {
                    ui.colored_label(Color32::from_rgb(166, 227, 161), fb);
                }
            });
        }
    } else if let Some(ref fb) = pad.train_feedback {
        ui.horizontal(|ui| {
            ui.colored_label(Color32::from_rgb(249, 226, 175), fb);
        });
    }

    // Read stylus force from touch/tablet events
    ui.input(|i| {
        for ev in &i.events {
            if let egui::Event::Touch {
                force: Some(f), ..
            } = ev
            {
                if *f > 0.0 {
                    pad.last_pressure = f.clamp(0.15, 1.0);
                }
            }
        }
    });

    // Wide Ruled Paper Canvas for Continuous Writing
    let canvas_height = if pad.popped_out {
        (ui.available_height() - 8.0).max(240.0)
    } else {
        170.0
    };
    let desired_size = Vec2::new(ui.available_width(), canvas_height);
    let (response, painter) = ui.allocate_painter(desired_size, Sense::drag());
    let rect = response.rect;

    painter.rect_filled(rect, 8.0, Color32::from_rgb(18, 22, 30));
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, Color32::from_rgb(42, 51, 70)),
        egui::StrokeKind::Inside,
    );

    // Subtle ruled baseline & grid lines
    let grid_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(42, 51, 70, 80));
    let baseline_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(137, 220, 235, 45));
    let step = 28.0;
    let mut gx = rect.left() + step;
    while gx < rect.right() {
        painter.line_segment(
            [Pos2::new(gx, rect.top()), Pos2::new(gx, rect.bottom())],
            grid_stroke,
        );
        gx += step;
    }
    let baseline_y = rect.top() + rect.height() * 0.78;
    painter.line_segment(
        [
            Pos2::new(rect.left() + 8.0, baseline_y),
            Pos2::new(rect.right() - 8.0, baseline_y),
        ],
        baseline_stroke,
    );

    // Draw subtle segmentation boxes around each recognized symbol cluster
    for (idx, tok) in pad.tokens.iter().enumerate() {
        let box_rect = Rect::from_min_max(
            Pos2::new(rect.left() + tok.x_min * rect.width() - 4.0, rect.top() + 8.0),
            Pos2::new(rect.left() + tok.x_max * rect.width() + 4.0, rect.bottom() - 8.0),
        );
        let is_sel = pad.selected_token == Some(idx);
        let box_col = if is_sel {
            Color32::from_rgba_unmultiplied(249, 226, 175, 110)
        } else {
            Color32::from_rgba_unmultiplied(137, 220, 235, 45)
        };
        painter.rect_stroke(
            box_rect,
            4.0,
            Stroke::new(1.0, box_col),
            egui::StrokeKind::Inside,
        );
    }

    // Secondary-button / stylus barrel-eraser drag erases strokes directly under pointer
    if response.dragged_by(PointerButton::Secondary) {
        if let Some(pos) = response.interact_pointer_pos() {
            if rect.contains(pos) {
                let nx = (pos.x - rect.left()) / rect.width().max(1.0);
                let ny = (pos.y - rect.top()) / rect.height().max(1.0);
                let erased = pad.erase_at(nx, ny, 0.035);
                if erased > 0 {
                    pad.train_feedback = Some(format!("Erased {} stroke(s) ⌫", erased));
                }
                painter.circle_stroke(
                    pos,
                    12.0,
                    Stroke::new(1.5, Color32::from_rgb(243, 139, 168)),
                );
            }
        }
    } else if response.dragged_by(PointerButton::Primary) {
        if let Some(pos) = response.interact_pointer_pos() {
            if rect.contains(pos) {
                let nx = (pos.x - rect.left()) / rect.width().max(1.0);
                let ny = (pos.y - rect.top()) / rect.height().max(1.0);
                pad.push_point(nx, ny, pad.last_pressure);
                if let Some(session) = collab {
                    session.broadcast_live_ink(pad.current_stroke_tuples());
                }
            }
        }
    } else if response.drag_stopped() {
        match pad.finish_stroke() {
            StrokeFinishOutcome::Committed(tuples) => {
                if let Some(session) = collab {
                    session.broadcast_commit_stroke(tuples);
                }
            }
            StrokeFinishOutcome::Erased(_) | StrokeFinishOutcome::Ignored => {}
        }
    }

    // Render remote peers' committed strokes, live strokes, and floating stylus name tags
    for (rgb, stroke) in &pad.remote_strokes {
        let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        draw_normalized_stroke(&painter, rect, stroke, col);
    }
    if let Some(session) = collab {
        for peer in session.peers.values() {
            if !peer.live_stroke.is_empty() {
                let col = Color32::from_rgb(peer.color[0], peer.color[1], peer.color[2]);
                let pts: Vec<InkPoint> = peer
                    .live_stroke
                    .iter()
                    .map(|&(x, y, pressure)| InkPoint { x, y, pressure })
                    .collect();
                draw_normalized_stroke(&painter, rect, &pts, col);

                if let Some(&(nx, ny, _)) = peer.live_stroke.last() {
                    let tip = Pos2::new(
                        rect.left() + nx * rect.width(),
                        rect.top() + ny * rect.height(),
                    );
                    painter.text(
                        tip + Vec2::new(8.0, -8.0),
                        Align2::LEFT_BOTTOM,
                        &peer.name,
                        FontId::monospace(11.0),
                        col,
                    );
                }
            }
        }
    }

    // Render local committed and active strokes
    let ink_color = Color32::from_rgb(137, 220, 235);
    for stroke in &pad.strokes {
        draw_normalized_stroke(&painter, rect, stroke, ink_color);
    }
    if !pad.active_stroke.is_empty() {
        draw_normalized_stroke(
            &painter,
            rect,
            &pad.active_stroke,
            Color32::from_rgb(249, 226, 175),
        );
    }

    inserted_text
}

fn draw_normalized_stroke(
    painter: &egui::Painter,
    rect: Rect,
    stroke: &[InkPoint],
    color: Color32,
) {
    let to_pos = |pt: &InkPoint| {
        Pos2::new(
            rect.left() + pt.x * rect.width(),
            rect.top() + pt.y * rect.height(),
        )
    };
    if stroke.len() == 1 {
        let r = 1.2 + stroke[0].pressure * 2.2;
        painter.circle_filled(to_pos(&stroke[0]), r, color);
        return;
    }
    for win in stroke.windows(2) {
        let avg_p = 0.5 * (win[0].pressure + win[1].pressure);
        let width = 1.2 + avg_p * 3.0;
        painter.line_segment([to_pos(&win[0]), to_pos(&win[1])], Stroke::new(width, color));
    }
}
