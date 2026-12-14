mod palette;

use eframe::egui::{
    self, Align2, Color32, FontId, Mesh, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2,
};
use palette::{mix_color, BlockStyle, ExtraThemeData, Palette};

fn generate_app_icon() -> egui::IconData {
    let size = 64u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let idx = ((y * size + x) * 4) as usize;
            let fx = x as f32 / (size - 1) as f32;
            let fy = y as f32 / (size - 1) as f32;

            // Rounded square mask
            let cx = (fx - 0.5).abs();
            let cy = (fy - 0.5).abs();
            let r = 0.18;
            let dx = (cx - (0.5 - r)).max(0.0);
            let dy = (cy - (0.5 - r)).max(0.0);
            if dx * dx + dy * dy > r * r {
                continue;
            }

            // Background gradient (indigo -> cyan)
            let mut cr = (45.0 + 40.0 * fx) as u8;
            let mut cg = (50.0 + 140.0 * fy) as u8;
            let mut cb = (140.0 + 100.0 * (1.0 - fx * 0.5)) as u8;

            // Central diamond (flowchart decision)
            let d = (fx - 0.5).abs() + (fy - 0.5).abs();
            if d < 0.26 {
                cr = 255;
                cg = (180.0 + 60.0 * fx) as u8;
                cb = (90.0 + 120.0 * fy) as u8;
            } else if d < 0.30 {
                cr = 255;
                cg = 255;
                cb = 255;
            }

            rgba[idx] = cr;
            rgba[idx + 1] = cg;
            rgba[idx + 2] = cb;
            rgba[idx + 3] = 255;
        }
    }
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("FlowgoCraft Theme Studio")
            .with_icon(generate_app_icon())
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([880.0, 580.0]),
        ..Default::default()
    };
    eframe::run_native(
        "FlowgoCraft Theme Studio",
        options,
        Box::new(|_cc| Ok(Box::new(ThemeStudioApp::default()))),
    )
}

#[derive(Clone, Debug)]
struct BlockStyles {
    start: BlockStyle,
    end: BlockStyle,
    declare: BlockStyle,
    assign: BlockStyle,
    input: BlockStyle,
    output: BlockStyle,
    decision: BlockStyle,
    loop_block: BlockStyle,
    call: BlockStyle,
    comment: BlockStyle,
}

impl BlockStyles {
    fn from_palette(p: &Palette) -> Self {
        let dark_mix = Color32::from_rgb(24, 28, 42);
        Self {
            start: BlockStyle::new(mix_color(p.terminator, dark_mix, 0.30)),
            end: BlockStyle::new(mix_color(p.terminator, dark_mix, 0.30)),
            declare: BlockStyle::new(mix_color(p.declare, dark_mix, 0.25)),
            assign: BlockStyle::new(mix_color(p.assign, dark_mix, 0.25)),
            input: BlockStyle::new(mix_color(p.input, dark_mix, 0.25)),
            output: BlockStyle::new(mix_color(p.output, dark_mix, 0.25)),
            decision: BlockStyle::new(mix_color(p.decision, dark_mix, 0.25)),
            loop_block: BlockStyle::new(mix_color(p.loop_fill, dark_mix, 0.25)),
            call: BlockStyle::new(mix_color(p.call_fill, dark_mix, 0.25)),
            comment: BlockStyle::new(mix_color(p.comment_fill, dark_mix, 0.20)),
        }
    }
}

struct ThemeStudioApp {
    palette: Palette,
    end_fill: Color32,
    end_border: Color32,
    end_text: Color32,
    styles: BlockStyles,
    status: String,
    bg_texture: Option<egui::TextureHandle>,
    bg_image_name: Option<String>,
    bg_image_path: Option<String>,
    bg_opacity: f32,
}

impl Default for ThemeStudioApp {
    fn default() -> Self {
        let mut palette = Palette::classic();
        palette.name = "Il Mio Tema".into();
        palette.author = "Utente".into();
        palette.about = "Tema personalizzato per FlowgoCraft.".into();
        let styles = BlockStyles::from_palette(&palette);
        Self {
            end_fill: palette.terminator,
            end_border: palette.terminator_border,
            end_text: palette.terminator_text,
            palette,
            styles,
            status: "Pronto. Modifica i colori ed esporta in formato .fclr".into(),
            bg_texture: None,
            bg_image_name: None,
            bg_image_path: None,
            bg_opacity: 0.85,
        }
    }
}

impl eframe::App for ThemeStudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("FlowgoCraft Theme Studio");
                ui.separator();
                if ui.button("Preset: Classico").clicked() {
                    self.apply_palette(Palette::classic());
                    self.status = "Caricato preset Pastel (Classico).".into();
                }
                if ui.button("Preset: Scuro").clicked() {
                    self.apply_palette(Palette::dark_classic());
                    self.status = "Caricato preset Scuro (Dark).".into();
                }
                ui.separator();
                if ui.button("Importa .fclr...").clicked() {
                    self.import_fclr(ctx);
                }
                if ui.button("Esporta .fclr...").clicked() {
                    self.export_fclr();
                }
            });
        });

        egui::TopBottomPanel::bottom("statusbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
            });
        });

        egui::SidePanel::left("editor_panel")
            .default_width(450.0)
            .min_width(360.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.draw_editor(ctx, ui);
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Anteprima Live");
            ui.add_space(6.0);
            self.draw_preview(ui);
        });
    }
}

impl ThemeStudioApp {
    fn apply_palette(&mut self, p: Palette) {
        self.end_fill = p.terminator;
        self.end_border = p.terminator_border;
        self.end_text = p.terminator_text;
        self.styles = BlockStyles::from_palette(&p);
        self.palette = p;
    }

    fn import_fclr(&mut self, ctx: &egui::Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Flowgorithm Color Scheme", &["fclr", "FCLR"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read_to_string(&path) {
            Ok(content) => {
                let fallback = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Importato");
                match Palette::from_fclr_extended(&content, fallback) {
                    Ok((p, extra)) => {
                        self.palette = p;
                        self.end_fill = extra.end_fill;
                        self.end_border = extra.end_border;
                        self.end_text = extra.end_text;
                        self.styles.start = extra.style_start;
                        self.styles.end = extra.style_end;
                        self.styles.declare = extra.style_declare;
                        self.styles.assign = extra.style_assign;
                        self.styles.input = extra.style_input;
                        self.styles.output = extra.style_output;
                        self.styles.decision = extra.style_decision;
                        self.styles.loop_block = extra.style_loop;
                        self.styles.call = extra.style_call;
                        self.styles.comment = extra.style_comment;
                        self.bg_opacity = extra.bg_opacity;
                        self.bg_image_path = extra.bg_image_path.clone();
                        self.bg_texture = None;
                        self.bg_image_name = None;
                        if let Some(img_path) = &extra.bg_image_path {
                            if let Ok(img) = image::open(img_path) {
                                let rgba = img.to_rgba8();
                                let size = [rgba.width() as usize, rgba.height() as usize];
                                let color_image =
                                    egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                                self.bg_texture = Some(ctx.load_texture(
                                    "bg_photo",
                                    color_image,
                                    egui::TextureOptions::LINEAR,
                                ));
                                self.bg_image_name = std::path::Path::new(img_path)
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .map(|s| s.to_string());
                            }
                        }
                        self.status = format!("Importato: {}", path.display());
                    }
                    Err(e) => {
                        self.status = format!("Errore parsing: {e}");
                    }
                }
            }
            Err(e) => {
                self.status = format!("Errore lettura file: {e}");
            }
        }
    }

    fn export_fclr(&mut self) {
        let default_name = format!(
            "{}.fclr",
            self.palette
                .name
                .trim()
                .replace(' ', "_")
                .to_lowercase()
        );
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Flowgorithm Color Scheme", &["fclr"])
            .set_file_name(&default_name)
            .save_file()
        else {
            return;
        };
        let extra = ExtraThemeData {
            bg_image_path: self.bg_image_path.clone(),
            bg_opacity: self.bg_opacity,
            end_fill: self.end_fill,
            end_border: self.end_border,
            end_text: self.end_text,
            style_start: self.styles.start.clone(),
            style_end: self.styles.end.clone(),
            style_declare: self.styles.declare.clone(),
            style_assign: self.styles.assign.clone(),
            style_input: self.styles.input.clone(),
            style_output: self.styles.output.clone(),
            style_decision: self.styles.decision.clone(),
            style_loop: self.styles.loop_block.clone(),
            style_call: self.styles.call.clone(),
            style_comment: self.styles.comment.clone(),
        };
        let content = self.palette.to_fclr_extended(&extra);
        match std::fs::write(&path, content) {
            Ok(_) => {
                self.status = format!("Esportato con successo: {}", path.display());
            }
            Err(e) => {
                self.status = format!("Errore salvataggio: {e}");
            }
        }
    }

    fn load_background_photo(&mut self, ctx: &egui::Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Immagini", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
        else {
            return;
        };
        match image::open(&path) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let tex = ctx.load_texture(
                    "bg_photo",
                    color_image,
                    egui::TextureOptions::LINEAR,
                );
                self.bg_texture = Some(tex);
                self.bg_image_path = Some(path.display().to_string());
                self.bg_image_name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string());
                self.status = format!("Foto sfondo caricata: {}", path.display());
            }
            Err(e) => {
                self.status = format!("Errore caricamento immagine: {e}");
            }
        }
    }

    fn draw_editor(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        ui.collapsing("Metadati Tema", |ui| {
            egui::Grid::new("meta_grid").num_columns(2).show(ui, |ui| {
                ui.label("Nome:");
                ui.text_edit_singleline(&mut self.palette.name);
                ui.end_row();

                ui.label("Autore:");
                ui.text_edit_singleline(&mut self.palette.author);
                ui.end_row();

                ui.label("Descrizione:");
                ui.text_edit_multiline(&mut self.palette.about);
                ui.end_row();
            });
        });

        ui.collapsing("Pagina, Finestra & Linee", |ui| {
            ui.horizontal(|ui| {
                if ui.button("Scegli foto sfondo...").clicked() {
                    self.load_background_photo(ctx);
                }
                if self.bg_texture.is_some() && ui.button("Rimuovi foto").clicked() {
                    self.bg_texture = None;
                    self.bg_image_name = None;
                    self.bg_image_path = None;
                    self.status = "Foto sfondo rimossa.".into();
                }
            });
            if let Some(name) = &self.bg_image_name {
                ui.label(format!("Immagine: {name}"));
                ui.add(egui::Slider::new(&mut self.bg_opacity, 0.1..=1.0).text("Opacità foto"));
            }
            ui.separator();
            color_row(ui, "Sfondo Pagina", &mut self.palette.page);
            color_row(ui, "Bordo Pagina", &mut self.palette.page_border);
            color_row(ui, "Testo Pagina", &mut self.palette.page_text);
            color_row(ui, "Sfondo Finestra", &mut self.palette.window);
            color_row(ui, "Testo Finestra", &mut self.palette.window_text);
            color_row(ui, "Linee Connessione", &mut self.palette.line);
            color_row(ui, "Linea Hover", &mut self.palette.hover_line);
            color_row(ui, "Numeri Riga (Sfondo)", &mut self.palette.line_numbers_bg);
            color_row(ui, "Numeri Riga (Testo)", &mut self.palette.line_numbers_text);
        });

        ui.collapsing("Blocchi Flowchart", |ui| {
            block_group_styled(
                ui,
                "Inizio (Start)",
                &mut self.palette.terminator,
                &mut self.palette.terminator_border,
                &mut self.palette.terminator_text,
                &mut self.styles.start,
            );
            block_group_styled(
                ui,
                "Fine (End)",
                &mut self.end_fill,
                &mut self.end_border,
                &mut self.end_text,
                &mut self.styles.end,
            );
            block_group_styled(
                ui,
                "Declare (Dichiarazione)",
                &mut self.palette.declare,
                &mut self.palette.declare_border,
                &mut self.palette.declare_text,
                &mut self.styles.declare,
            );
            block_group_styled(
                ui,
                "Assign (Assegnamento)",
                &mut self.palette.assign,
                &mut self.palette.assign_border,
                &mut self.palette.assign_text,
                &mut self.styles.assign,
            );
            block_group_styled(
                ui,
                "Input",
                &mut self.palette.input,
                &mut self.palette.input_border,
                &mut self.palette.input_text,
                &mut self.styles.input,
            );
            block_group_styled(
                ui,
                "Output",
                &mut self.palette.output,
                &mut self.palette.output_border,
                &mut self.palette.output_text,
                &mut self.styles.output,
            );
            block_group_styled(
                ui,
                "If (Decisione)",
                &mut self.palette.decision,
                &mut self.palette.decision_border,
                &mut self.palette.decision_text,
                &mut self.styles.decision,
            );
            block_group_styled(
                ui,
                "Loop (While / For / Do)",
                &mut self.palette.loop_fill,
                &mut self.palette.loop_border,
                &mut self.palette.loop_text,
                &mut self.styles.loop_block,
            );
            block_group_styled(
                ui,
                "Call (Chiamata)",
                &mut self.palette.call_fill,
                &mut self.palette.call_border,
                &mut self.palette.call_text,
                &mut self.styles.call,
            );
            block_group_styled(
                ui,
                "Comment (Commento)",
                &mut self.palette.comment_fill,
                &mut self.palette.comment_border,
                &mut self.palette.comment_text,
                &mut self.styles.comment,
            );
        });

        ui.collapsing("Stati & Debug", |ui| {
            color_row(ui, "Selezionato", &mut self.palette.selected);
            color_row(ui, "In Esecuzione (Sfondo)", &mut self.palette.executing);
            color_row(ui, "In Esecuzione (Bordo)", &mut self.palette.executing_border);
            color_row(ui, "Errore (Sfondo)", &mut self.palette.error_fill);
            color_row(ui, "Errore (Testo)", &mut self.palette.error_text);
            block_group_simple(
                ui,
                "Breakpoint",
                &mut self.palette.breakpoint_fill,
                &mut self.palette.breakpoint_border,
                &mut self.palette.breakpoint_text,
            );
            block_group_simple(
                ui,
                "Incompleto",
                &mut self.palette.incomplete_fill,
                &mut self.palette.incomplete_border,
                &mut self.palette.incomplete_text,
            );
        });

        ui.collapsing("Tipi di Dato", |ui| {
            color_row(ui, "Integer", &mut self.palette.integer);
            color_row(ui, "Real", &mut self.palette.real);
            color_row(ui, "String", &mut self.palette.string);
            color_row(ui, "Boolean", &mut self.palette.boolean);
        });
    }

    fn draw_preview(&self, ui: &mut egui::Ui) {
        let avail = ui.available_size();
        let (rect, _) = ui.allocate_exact_size(avail, egui::Sense::hover());
        let p = ui.painter_at(rect);

        // Page background & optional photo
        p.rect_filled(rect, 8.0, self.palette.page);
        if let Some(tex) = &self.bg_texture {
            let tint = Color32::from_white_alpha((self.bg_opacity.clamp(0.0, 1.0) * 255.0) as u8);
            p.image(
                tex.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                tint,
            );
        }
        p.rect_stroke(
            rect,
            8.0,
            Stroke::new(2.0_f32, self.palette.page_border),
            StrokeKind::Inside,
        );

        let cx = rect.center().x - 40.0;
        let mut y = rect.top() + 34.0;
        let line_stroke = Stroke::new(2.0_f32, self.palette.line);

        // Title on page
        p.text(
            Pos2::new(rect.left() + 16.0, rect.top() + 16.0),
            Align2::LEFT_TOP,
            format!("{} — {}", self.palette.name, self.palette.author),
            FontId::proportional(13.0),
            self.palette.page_text,
        );

        // 1. Inizio (Start)
        let r_start = Rect::from_center_size(Pos2::new(cx, y), Vec2::new(120.0, 34.0));
        draw_styled_box(
            &p,
            r_start,
            17.0,
            self.palette.terminator,
            self.palette.terminator_border,
            self.palette.terminator_text,
            "Inizio",
            &self.styles.start,
        );
        y += 56.0;
        p.line_segment([r_start.center_bottom(), Pos2::new(cx, y - 17.0)], line_stroke);

        // 2. Declare
        let r_decl = Rect::from_center_size(Pos2::new(cx, y), Vec2::new(160.0, 34.0));
        draw_styled_box(
            &p,
            r_decl,
            3.0,
            self.palette.declare,
            self.palette.declare_border,
            self.palette.declare_text,
            "Intero n",
            &self.styles.declare,
        );
        y += 56.0;
        p.line_segment([r_decl.center_bottom(), Pos2::new(cx, y - 17.0)], line_stroke);

        // 3. Input
        let r_in = Rect::from_center_size(Pos2::new(cx, y), Vec2::new(150.0, 34.0));
        draw_styled_box(
            &p,
            r_in,
            4.0,
            self.palette.input,
            self.palette.input_border,
            self.palette.input_text,
            "Leggi n",
            &self.styles.input,
        );
        y += 62.0;
        p.line_segment([r_in.center_bottom(), Pos2::new(cx, y - 24.0)], line_stroke);

        // 4. Decision (diamond)
        let d_top = Pos2::new(cx, y - 24.0);
        let d_right = Pos2::new(cx + 68.0, y);
        let d_bottom = Pos2::new(cx, y + 24.0);
        let d_left = Pos2::new(cx - 68.0, y);
        let diamond_pts = vec![d_top, d_right, d_bottom, d_left];
        draw_styled_polygon(
            &p,
            &diamond_pts,
            Pos2::new(cx, y),
            self.palette.decision,
            self.palette.decision_border,
            &self.styles.decision,
        );
        p.text(
            Pos2::new(cx, y),
            Align2::CENTER_CENTER,
            "n > 0",
            FontId::proportional(13.0),
            with_opacity(self.palette.decision_text, self.styles.decision.opacity),
        );

        // Branch right -> Output
        let out_cx = cx + 150.0;
        p.line_segment([d_right, Pos2::new(out_cx, y)], line_stroke);
        p.line_segment([Pos2::new(out_cx, y), Pos2::new(out_cx, y + 34.0)], line_stroke);
        let r_out = Rect::from_center_size(Pos2::new(out_cx, y + 51.0), Vec2::new(130.0, 34.0));
        draw_styled_box(
            &p,
            r_out,
            4.0,
            self.palette.output,
            self.palette.output_border,
            self.palette.output_text,
            "Scrivi \"OK\"",
            &self.styles.output,
        );

        // Branch down -> Assign
        y += 62.0;
        p.line_segment([d_bottom, Pos2::new(cx, y - 17.0)], line_stroke);
        let r_assign = Rect::from_center_size(Pos2::new(cx, y), Vec2::new(150.0, 34.0));
        draw_styled_box(
            &p,
            r_assign,
            3.0,
            self.palette.assign,
            self.palette.assign_border,
            self.palette.assign_text,
            "n = n - 1",
            &self.styles.assign,
        );

        y += 56.0;
        p.line_segment([r_assign.center_bottom(), Pos2::new(cx, y - 17.0)], line_stroke);

        // 5. Loop
        let r_loop = Rect::from_center_size(Pos2::new(cx, y), Vec2::new(140.0, 34.0));
        draw_styled_box(
            &p,
            r_loop,
            14.0,
            self.palette.loop_fill,
            self.palette.loop_border,
            self.palette.loop_text,
            "While n > 0",
            &self.styles.loop_block,
        );
        y += 56.0;
        p.line_segment([r_loop.center_bottom(), Pos2::new(cx, y - 17.0)], line_stroke);

        // 6. Fine (End)
        let r_end = Rect::from_center_size(Pos2::new(cx, y), Vec2::new(120.0, 34.0));
        draw_styled_box(
            &p,
            r_end,
            17.0,
            self.end_fill,
            self.end_border,
            self.end_text,
            "Fine",
            &self.styles.end,
        );

        // Comment box on the right
        let c_rect = Rect::from_min_size(
            Pos2::new(rect.right() - 190.0, rect.top() + 50.0),
            Vec2::new(170.0, 44.0),
        );
        draw_styled_box(
            &p,
            c_rect,
            4.0,
            self.palette.comment_fill,
            self.palette.comment_border,
            self.palette.comment_text,
            "// Commento",
            &self.styles.comment,
        );

        // Data types legend at bottom-left
        let types = [
            ("Integer", self.palette.integer),
            ("Real", self.palette.real),
            ("String", self.palette.string),
            ("Boolean", self.palette.boolean),
        ];
        let mut lx = rect.left() + 18.0;
        let ly = rect.bottom() - 24.0;
        for (label, col) in types {
            p.circle_filled(Pos2::new(lx, ly), 6.0, col);
            p.text(
                Pos2::new(lx + 11.0, ly),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(12.0),
                self.palette.page_text,
            );
            lx += 82.0;
        }
    }
}

fn with_opacity(c: Color32, opacity: f32) -> Color32 {
    let a = ((c.a() as f32) * opacity.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn sample_gradient(stops: &[Color32], t: f32) -> Color32 {
    if stops.is_empty() {
        return Color32::TRANSPARENT;
    }
    if stops.len() == 1 {
        return stops[0];
    }
    let t = t.clamp(0.0, 1.0);
    let segments = (stops.len() - 1) as f32;
    let scaled = t * segments;
    let idx = (scaled.floor() as usize).min(stops.len() - 2);
    let local_t = scaled - idx as f32;
    mix_color(stops[idx], stops[idx + 1], local_t)
}

fn rounded_rect_polygon(rect: Rect, rounding: f32) -> Vec<Pos2> {
    let r = rounding.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
    if r <= 0.5 {
        return vec![
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ];
    }
    let steps = 8usize;
    let corners = [
        (Pos2::new(rect.right() - r, rect.top() + r), -std::f32::consts::FRAC_PI_2, 0.0_f32),
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0_f32, std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(rect.left() + r, rect.top() + r), std::f32::consts::PI, std::f32::consts::TAU - std::f32::consts::FRAC_PI_2),
    ];
    let mut pts = Vec::with_capacity(corners.len() * (steps + 1));
    for (center, start_a, end_a) in corners {
        for i in 0..=steps {
            let a = start_a + (end_a - start_a) * (i as f32 / steps as f32);
            pts.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    }
    pts
}

fn draw_styled_polygon(
    p: &egui::Painter,
    pts: &[Pos2],
    center: Pos2,
    base_fill: Color32,
    border: Color32,
    style: &BlockStyle,
) {
    let opacity = style.opacity.clamp(0.0, 1.0);
    if style.gradient_enabled && !style.extra_colors.is_empty() {
        let mut stops = Vec::with_capacity(1 + style.extra_colors.len());
        stops.push(base_fill);
        stops.extend_from_slice(&style.extra_colors);

        let rad = style.angle_deg.to_radians();
        let dir = Vec2::new(rad.cos(), rad.sin());
        let mut min_proj = f32::INFINITY;
        let mut max_proj = f32::NEG_INFINITY;
        for &pt in pts {
            let proj = (pt - center).dot(dir);
            min_proj = min_proj.min(proj);
            max_proj = max_proj.max(proj);
        }
        let span = (max_proj - min_proj).max(1e-4);
        let color_at = |pt: Pos2| -> Color32 {
            let t = ((pt - center).dot(dir) - min_proj) / span;
            with_opacity(sample_gradient(&stops, t), opacity)
        };

        let mut mesh = Mesh::default();
        mesh.colored_vertex(center, color_at(center));
        for &pt in pts {
            mesh.colored_vertex(pt, color_at(pt));
        }
        let n = pts.len() as u32;
        for i in 0..n {
            let next = (i + 1) % n;
            mesh.add_triangle(0, 1 + i, 1 + next);
        }
        p.add(Shape::mesh(mesh));
        p.add(Shape::closed_line(
            pts.to_vec(),
            Stroke::new(2.0_f32, with_opacity(border, opacity)),
        ));
    } else {
        p.add(Shape::convex_polygon(
            pts.to_vec(),
            with_opacity(base_fill, opacity),
            Stroke::new(2.0_f32, with_opacity(border, opacity)),
        ));
    }
}

fn draw_styled_box(
    p: &egui::Painter,
    rect: Rect,
    rounding: f32,
    base_fill: Color32,
    border: Color32,
    text_col: Color32,
    label: &str,
    style: &BlockStyle,
) {
    let opacity = style.opacity.clamp(0.0, 1.0);
    if style.gradient_enabled && !style.extra_colors.is_empty() {
        let pts = rounded_rect_polygon(rect, rounding);
        draw_styled_polygon(p, &pts, rect.center(), base_fill, border, style);
    } else {
        p.rect_filled(rect, rounding, with_opacity(base_fill, opacity));
        p.rect_stroke(
            rect,
            rounding,
            Stroke::new(2.0_f32, with_opacity(border, opacity)),
            StrokeKind::Inside,
        );
    }
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(13.0),
        with_opacity(text_col, opacity),
    );
}

fn color_row(ui: &mut egui::Ui, label: &str, color: &mut Color32) {
    ui.horizontal(|ui| {
        ui.color_edit_button_srgba(color);
        ui.label(label);
    });
}

fn block_group_simple(
    ui: &mut egui::Ui,
    title: &str,
    fill: &mut Color32,
    border: &mut Color32,
    text: &mut Color32,
) {
    ui.group(|ui| {
        ui.strong(title);
        ui.horizontal(|ui| {
            ui.color_edit_button_srgba(fill);
            ui.label("Sfondo");
            ui.add_space(8.0);
            ui.color_edit_button_srgba(border);
            ui.label("Bordo");
            ui.add_space(8.0);
            ui.color_edit_button_srgba(text);
            ui.label("Testo");
        });
    });
}

fn block_group_styled(
    ui: &mut egui::Ui,
    title: &str,
    fill: &mut Color32,
    border: &mut Color32,
    text: &mut Color32,
    style: &mut BlockStyle,
) {
    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.strong(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(&mut style.gradient_enabled, "Sfumatura");
            });
        });
        ui.horizontal(|ui| {
            ui.color_edit_button_srgba(fill);
            ui.label("Sfondo");
            ui.add_space(6.0);
            ui.color_edit_button_srgba(border);
            ui.label("Bordo");
            ui.add_space(6.0);
            ui.color_edit_button_srgba(text);
            ui.label("Testo");
        });
        ui.add(egui::Slider::new(&mut style.opacity, 0.05..=1.0).text("Opacità"));
        if style.gradient_enabled {
            ui.add(egui::Slider::new(&mut style.angle_deg, 0.0..=360.0).text("Angolo (°)"));
            ui.horizontal_wrapped(|ui| {
                ui.label("Colori sfumatura:");
                let colors_len = style.extra_colors.len();
                let mut remove_idx = None;
                for (i, col) in style.extra_colors.iter_mut().enumerate() {
                    ui.color_edit_button_srgba(col);
                    if colors_len > 1 && ui.small_button("✕").clicked() {
                        remove_idx = Some(i);
                    }
                }
                if let Some(i) = remove_idx {
                    style.extra_colors.remove(i);
                }
                if ui.small_button("+ Colore").clicked() {
                    let last = style.extra_colors.last().copied().unwrap_or(*fill);
                    style.extra_colors.push(last);
                }
            });
        }
    });
}
