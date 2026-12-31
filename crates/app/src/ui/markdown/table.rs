//! A table that always fits: wide columns wrap, narrow ones keep their size.

use egui::{Sense, Stroke, Ui, WidgetInfo, vec2};

use super::inline;
use crate::ui::theme;

const PAD: f32 = 9.0;

pub fn show(ui: &mut Ui, rows: &[Vec<String>], size: f32) {
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    if columns == 0 {
        return;
    }
    let cell = |row: usize, column: usize| {
        let text = rows[row].get(column).map_or("", String::as_str);
        inline::job(text, size, theme::TEXT, row == 0)
    };
    let natural: Vec<f32> = (0..columns)
        .map(|c| (0..rows.len()).map(|r| ui.painter().layout_job(cell(r, c)).size().x).fold(0.0, f32::max).ceil() + 1.0)
        .collect();
    let widths = fit(&natural, ui.available_width() - PAD * 2.0 * columns as f32);
    let total: f32 = widths.iter().map(|w| w + PAD * 2.0).sum();
    ui.spacing_mut().item_spacing.y = 0.0;
    for (r, row) in rows.iter().enumerate() {
        let galleys: Vec<_> = (0..columns)
            .map(|c| {
                let mut job = cell(r, c);
                job.wrap.max_width = widths[c];
                ui.painter().layout_job(job)
            })
            .collect();
        let height = galleys.iter().map(|g| g.size().y).fold(0.0, f32::max) + 9.0;
        let (rect, response) = ui.allocate_exact_size(vec2(total, height), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, row.join(", ")));
        if r == 0 {
            ui.painter().rect_filled(rect, 5.0, theme::LINE.gamma_multiply(0.6));
        } else if r + 1 < rows.len() {
            ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, theme::LINE));
        }
        let mut x = rect.left() + PAD;
        for (galley, width) in galleys.into_iter().zip(&widths) {
            ui.painter().galley(egui::pos2(x, rect.top() + 4.0), galley, theme::TEXT);
            x += width + PAD * 2.0;
        }
    }
}

/// Columns that fit in an equal share keep their width; the rest share what is left.
fn fit(natural: &[f32], room: f32) -> Vec<f32> {
    let room = room.max(30.0 * natural.len() as f32);
    let mut order: Vec<usize> = (0..natural.len()).collect();
    order.sort_by(|a, b| natural[*a].total_cmp(&natural[*b]));
    let mut widths = natural.to_vec();
    let mut left = room;
    for (done, i) in order.into_iter().enumerate() {
        widths[i] = natural[i].min(left / (natural.len() - done) as f32);
        left -= widths[i];
    }
    widths
}

#[cfg(test)]
mod tests {
    use super::fit;

    #[test]
    fn wide_columns_give_way() {
        assert_eq!(fit(&[50.0, 60.0], 300.0), [50.0, 60.0]);
        assert_eq!(fit(&[50.0, 900.0], 300.0), [50.0, 250.0]);
        assert_eq!(fit(&[900.0, 900.0], 300.0), [150.0, 150.0]);
    }
}
