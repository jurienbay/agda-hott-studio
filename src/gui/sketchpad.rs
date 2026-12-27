use crate::sketchpad::{InkPoint, PenSketchpad};
use eframe::egui::{self, Color32, Pos2, Sense, Stroke, Vec2};

pub fn render_gui_sketchpad(ui: &mut egui::Ui, pad: &mut PenSketchpad) -> Option<&'static str> {
    let mut chosen_symbol = None;

    ui.horizontal(|ui| {
        ui.heading("✍ Pen Scratchpad");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Clear").clicked() {
                pad.clear();
            }
            if ui.button("Undo").clicked() {
                pad.undo_stroke();
            }
            ui.checkbox(&mut pad.diagram_mode, "Keep Diagram");
        });
    });

    ui.horizontal(|ui| {
        ui.label("Matches:");
        if pad.candidates.is_empty() {
            ui.weak("Write a symbol below (→, ≡, ∼, ≃, λ, ∀, ∃, Σ, Π, ♭, ♯, ◯, ∂, ∇, □, ⊗)...");
        } else {
            for (idx, &(sym, name, _dist)) in pad.candidates.iter().enumerate() {
                let btn = egui::Button::new(
                    egui::RichText::new(format!("  {}  ", sym))
                        .monospace()
                        .size(18.0)
                        .strong(),
                )
                .fill(Color32::from_rgb(26, 56, 72));
                if ui.add(btn).on_hover_text(name).clicked() {
                    chosen_symbol = Some((idx, sym));
                }
            }
        }
    });

    if let Some((idx, sym)) = chosen_symbol {
        pad.pick_candidate(idx);
        return Some(sym);
    }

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

    let desired_size = Vec2::new(ui.available_width(), 190.0);
    let (response, painter) = ui.allocate_painter(desired_size, Sense::drag());
    let rect = response.rect;

    painter.rect_filled(rect, 8.0, Color32::from_rgb(18, 22, 30));
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0, Color32::from_rgb(42, 51, 70)),
        egui::StrokeKind::Inside,
    );

    let grid_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(42, 51, 70, 90));
    let step = 24.0;
    let mut gx = rect.left() + step;
    while gx < rect.right() {
        painter.line_segment(
            [Pos2::new(gx, rect.top()), Pos2::new(gx, rect.bottom())],
            grid_stroke,
        );
        gx += step;
    }
    let mut gy = rect.top() + step;
    while gy < rect.bottom() {
        painter.line_segment(
            [Pos2::new(rect.left(), gy), Pos2::new(rect.right(), gy)],
            grid_stroke,
        );
        gy += step;
    }

    if response.dragged() {
        if let Some(pos) = response.interact_pointer_pos() {
            if rect.contains(pos) {
                let nx = (pos.x - rect.left()) / rect.width().max(1.0);
                let ny = (pos.y - rect.top()) / rect.height().max(1.0);
                pad.push_point(nx, ny, pad.last_pressure);
            }
        }
    } else if response.drag_stopped() {
        pad.finish_stroke();
    }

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

    None
}

fn draw_normalized_stroke(
    painter: &egui::Painter,
    rect: egui::Rect,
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
