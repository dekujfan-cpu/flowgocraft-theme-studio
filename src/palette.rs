use eframe::egui::Color32;
use std::collections::HashMap;
use std::fmt::Write;

#[derive(Clone, Debug, PartialEq)]
pub struct BlockStyle {
    pub gradient_enabled: bool,
    pub extra_colors: Vec<Color32>,
    pub angle_deg: f32,
    pub opacity: f32,
}

impl BlockStyle {
    pub fn new(default_extra: Color32) -> Self {
        Self {
            gradient_enabled: false,
            extra_colors: vec![default_extra],
            angle_deg: 90.0,
            opacity: 1.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExtraThemeData {
    pub bg_image_path: Option<String>,
    pub bg_opacity: f32,
    pub end_fill: Color32,
    pub end_border: Color32,
    pub end_text: Color32,
    pub style_start: BlockStyle,
    pub style_end: BlockStyle,
    pub style_declare: BlockStyle,
    pub style_assign: BlockStyle,
    pub style_input: BlockStyle,
    pub style_output: BlockStyle,
    pub style_decision: BlockStyle,
    pub style_loop: BlockStyle,
    pub style_call: BlockStyle,
    pub style_comment: BlockStyle,
}

/// Complete FlowgoCraft / Flowgorithm color palette (.fclr).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    pub name: String,
    pub author: String,
    pub about: String,
    pub page: Color32,
    pub page_border: Color32,
    pub page_text: Color32,
    pub window: Color32,
    pub window_text: Color32,
    pub line: Color32,
    pub hover_line: Color32,
    pub terminator: Color32,
    pub terminator_border: Color32,
    pub terminator_text: Color32,
    pub declare: Color32,
    pub declare_border: Color32,
    pub declare_text: Color32,
    pub assign: Color32,
    pub assign_border: Color32,
    pub assign_text: Color32,
    pub input: Color32,
    pub input_border: Color32,
    pub input_text: Color32,
    pub output: Color32,
    pub output_border: Color32,
    pub output_text: Color32,
    pub decision: Color32,
    pub decision_border: Color32,
    pub decision_text: Color32,
    pub loop_fill: Color32,
    pub loop_border: Color32,
    pub loop_text: Color32,
    pub call_fill: Color32,
    pub call_border: Color32,
    pub call_text: Color32,
    pub comment_fill: Color32,
    pub comment_border: Color32,
    pub comment_text: Color32,
    pub breakpoint_fill: Color32,
    pub breakpoint_border: Color32,
    pub breakpoint_text: Color32,
    pub incomplete_fill: Color32,
    pub incomplete_border: Color32,
    pub incomplete_text: Color32,
    pub selected: Color32,
    pub executing: Color32,
    pub executing_border: Color32,
    pub error_fill: Color32,
    pub error_text: Color32,
    pub integer: Color32,
    pub real: Color32,
    pub string: Color32,
    pub boolean: Color32,
    pub line_numbers_bg: Color32,
    pub line_numbers_text: Color32,
}

impl Palette {
    pub fn classic() -> Self {
        Self {
            name: "Pastel (Classico)".into(),
            author: "Flowgorithm".into(),
            about: "Combinazione di colori classica pastello di Flowgorithm.".into(),
            page: Color32::WHITE,
            page_border: Color32::from_rgb(160, 160, 160),
            page_text: Color32::from_rgb(20, 20, 20),
            window: Color32::from_rgb(240, 240, 240),
            window_text: Color32::from_rgb(20, 20, 20),
            line: Color32::from_rgb(50, 50, 50),
            hover_line: Color32::from_rgb(242, 130, 30),
            terminator: Color32::from_rgb(240, 208, 255),
            terminator_border: Color32::from_rgb(128, 96, 160),
            terminator_text: Color32::BLACK,
            declare: Color32::from_rgb(255, 255, 208),
            declare_border: Color32::from_rgb(160, 160, 96),
            declare_text: Color32::BLACK,
            assign: Color32::from_rgb(255, 255, 208),
            assign_border: Color32::from_rgb(160, 160, 96),
            assign_text: Color32::BLACK,
            input: Color32::from_rgb(208, 232, 255),
            input_border: Color32::from_rgb(96, 128, 160),
            input_text: Color32::BLACK,
            output: Color32::from_rgb(208, 255, 208),
            output_border: Color32::from_rgb(96, 160, 96),
            output_text: Color32::BLACK,
            decision: Color32::from_rgb(255, 208, 208),
            decision_border: Color32::from_rgb(160, 96, 96),
            decision_text: Color32::BLACK,
            loop_fill: Color32::from_rgb(255, 224, 168),
            loop_border: Color32::from_rgb(160, 120, 64),
            loop_text: Color32::BLACK,
            call_fill: Color32::from_rgb(240, 208, 255),
            call_border: Color32::from_rgb(128, 96, 160),
            call_text: Color32::BLACK,
            comment_fill: Color32::from_rgb(244, 244, 244),
            comment_border: Color32::from_rgb(140, 140, 140),
            comment_text: Color32::from_rgb(70, 70, 70),
            breakpoint_fill: Color32::from_rgb(235, 96, 96),
            breakpoint_border: Color32::from_rgb(140, 30, 30),
            breakpoint_text: Color32::WHITE,
            incomplete_fill: Color32::from_rgb(218, 218, 218),
            incomplete_border: Color32::from_rgb(120, 120, 120),
            incomplete_text: Color32::from_rgb(60, 60, 60),
            selected: Color32::from_rgb(51, 153, 255),
            executing: Color32::from_rgb(120, 220, 120),
            executing_border: Color32::from_rgb(20, 130, 40),
            error_fill: Color32::from_rgb(220, 50, 50),
            error_text: Color32::WHITE,
            integer: Color32::from_rgb(63, 96, 181),
            real: Color32::from_rgb(123, 63, 140),
            string: Color32::from_rgb(160, 64, 56),
            boolean: Color32::from_rgb(60, 122, 122),
            line_numbers_bg: Color32::from_rgb(184, 224, 250),
            line_numbers_text: Color32::from_rgb(35, 55, 80),
        }
    }

    pub fn dark_classic() -> Self {
        let mut p = Self::classic();
        p.name = "Scuro (Dark)".into();
        p.about = "Tema scuro ad alto contrasto ispirato a Flowgorithm Dark Mode.".into();
        p.page = Color32::from_rgb(16, 18, 22);
        p.page_border = Color32::from_rgb(70, 74, 82);
        p.page_text = Color32::from_rgb(230, 232, 236);
        p.window = Color32::from_rgb(36, 38, 42);
        p.window_text = Color32::from_rgb(230, 232, 236);
        p.line = Color32::from_rgb(200, 204, 210);
        p.terminator = Color32::from_rgb(128, 64, 148);
        p.terminator_border = Color32::from_rgb(200, 150, 220);
        p.terminator_text = Color32::WHITE;
        p.declare = Color32::from_rgb(128, 120, 32);
        p.declare_border = Color32::from_rgb(210, 200, 90);
        p.declare_text = Color32::WHITE;
        p.assign = Color32::from_rgb(128, 120, 32);
        p.assign_border = Color32::from_rgb(210, 200, 90);
        p.assign_text = Color32::WHITE;
        p.input = Color32::from_rgb(32, 92, 168);
        p.input_border = Color32::from_rgb(130, 180, 240);
        p.input_text = Color32::WHITE;
        p.output = Color32::from_rgb(34, 122, 68);
        p.output_border = Color32::from_rgb(130, 220, 160);
        p.output_text = Color32::WHITE;
        p.decision = Color32::from_rgb(160, 48, 48);
        p.decision_border = Color32::from_rgb(235, 140, 140);
        p.decision_text = Color32::WHITE;
        p.loop_fill = Color32::from_rgb(176, 108, 24);
        p.loop_border = Color32::from_rgb(240, 185, 110);
        p.loop_text = Color32::WHITE;
        p.call_fill = Color32::from_rgb(128, 64, 148);
        p.call_border = Color32::from_rgb(200, 150, 220);
        p.call_text = Color32::WHITE;
        p.comment_fill = Color32::from_rgb(48, 52, 60);
        p.comment_border = Color32::from_rgb(110, 116, 128);
        p.comment_text = Color32::from_rgb(200, 204, 212);
        p.incomplete_fill = Color32::from_rgb(64, 68, 76);
        p.incomplete_border = Color32::from_rgb(130, 136, 148);
        p.incomplete_text = Color32::from_rgb(215, 218, 224);
        p.line_numbers_bg = Color32::from_rgb(30, 45, 68);
        p.line_numbers_text = Color32::from_rgb(170, 205, 240);
        p
    }

    pub fn from_fclr_extended(
        content: &str,
        fallback_name: &str,
    ) -> Result<(Self, ExtraThemeData), String> {
        let p = Self::from_fclr(content, fallback_name)?;
        let cleaned = content.trim_start_matches('\u{feff}');
        let mut values: HashMap<(String, String), String> = HashMap::new();
        let mut section = String::new();
        for raw_line in cleaned.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_ascii_lowercase();
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                values.insert(
                    (section.clone(), k.trim().to_ascii_lowercase()),
                    v.trim().to_string(),
                );
            }
        }

        let get = |sec: &str, key: &str, fallback: Color32| -> Color32 {
            values
                .get(&(sec.to_ascii_lowercase(), key.to_ascii_lowercase()))
                .and_then(|hex| parse_color(hex))
                .unwrap_or(fallback)
        };

        let get_style = |secs: &[&str], default_extra: Color32| -> BlockStyle {
            let mut st = BlockStyle::new(default_extra);
            for sec in secs {
                let s = sec.to_ascii_lowercase();
                let mut found = false;
                if let Some(v) = values.get(&(s.clone(), "gradient".into())) {
                    st.gradient_enabled = matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1" | "yes");
                    found = true;
                }
                if let Some(v) = values.get(&(s.clone(), "gradientangle".into())) {
                    if let Ok(a) = v.trim().parse::<f32>() {
                        st.angle_deg = a;
                        found = true;
                    }
                }
                if let Some(v) = values.get(&(s.clone(), "opacity".into())) {
                    if let Ok(o) = v.trim().parse::<f32>() {
                        st.opacity = o.clamp(0.0, 1.0);
                        found = true;
                    }
                }
                if let Some(v) = values.get(&(s.clone(), "gradientcolors".into())) {
                    let cols: Vec<Color32> = v.split(',').filter_map(parse_color).collect();
                    if !cols.is_empty() {
                        st.extra_colors = cols;
                        found = true;
                    }
                }
                if found {
                    break;
                }
            }
            st
        };

        let dark_mix = Color32::from_rgb(24, 28, 42);
        let bg_image_path = values
            .get(&("page".into(), "image".into()))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let bg_opacity = values
            .get(&("page".into(), "imageopacity".into()))
            .and_then(|s| s.trim().parse::<f32>().ok())
            .unwrap_or(0.85)
            .clamp(0.0, 1.0);

        let extra = ExtraThemeData {
            bg_image_path,
            bg_opacity,
            end_fill: get("End", "Fill", p.terminator),
            end_border: get("End", "Border", p.terminator_border),
            end_text: get("End", "Text", p.terminator_text),
            style_start: get_style(&["Start", "Terminator"], mix_color(p.terminator, dark_mix, 0.30)),
            style_end: get_style(&["End", "Terminator"], mix_color(p.terminator, dark_mix, 0.30)),
            style_declare: get_style(&["Declare"], mix_color(p.declare, dark_mix, 0.25)),
            style_assign: get_style(&["Assign"], mix_color(p.assign, dark_mix, 0.25)),
            style_input: get_style(&["Input"], mix_color(p.input, dark_mix, 0.25)),
            style_output: get_style(&["Output"], mix_color(p.output, dark_mix, 0.25)),
            style_decision: get_style(&["If"], mix_color(p.decision, dark_mix, 0.25)),
            style_loop: get_style(&["Loop", "While", "For", "Do"], mix_color(p.loop_fill, dark_mix, 0.25)),
            style_call: get_style(&["Call"], mix_color(p.call_fill, dark_mix, 0.25)),
            style_comment: get_style(&["Comment"], mix_color(p.comment_fill, dark_mix, 0.20)),
        };

        Ok((p, extra))
    }

    pub fn from_fclr(content: &str, fallback_name: &str) -> Result<Self, String> {
        let cleaned = content.trim_start_matches('\u{feff}');
        let mut values: HashMap<(String, String), String> = HashMap::new();
        let mut section = String::new();

        for raw_line in cleaned.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_ascii_lowercase();
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                values.insert(
                    (section.clone(), k.trim().to_ascii_lowercase()),
                    v.trim().to_string(),
                );
            }
        }

        if !values.contains_key(&("page".into(), "fill".into())) {
            return Err("Schema .fclr non riconosciuto: manca [Page] Fill.".into());
        }

        let get = |sec: &str, key: &str, fallback: Color32| -> Color32 {
            values
                .get(&(sec.to_ascii_lowercase(), key.to_ascii_lowercase()))
                .and_then(|hex| parse_color(hex))
                .unwrap_or(fallback)
        };
        let get_any = |secs: &[&str], key: &str, fallback: Color32| -> Color32 {
            for sec in secs {
                if let Some(c) = values
                    .get(&(sec.to_ascii_lowercase(), key.to_ascii_lowercase()))
                    .and_then(|hex| parse_color(hex))
                {
                    return c;
                }
            }
            fallback
        };

        let fb = Self::classic();
        let name = values
            .get(&("main".into(), "name".into()))
            .or_else(|| values.get(&("name".into(), "name".into())))
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| fallback_name.to_string());
        let author = values
            .get(&("main".into(), "author".into()))
            .cloned()
            .unwrap_or_default();
        let about = values
            .get(&("main".into(), "about".into()))
            .cloned()
            .unwrap_or_default();

        let page = get("Page", "Fill", fb.page);
        let page_text = get("Page", "Text", contrasting_text(page));
        let page_border = get("Page", "Border", fb.page_border);
        let window_default = if luminance(page) < 0.35 {
            mix_color(page, Color32::from_rgb(48, 50, 56), 0.45)
        } else {
            Color32::from_rgb(240, 240, 240)
        };
        let window = get("Window", "Fill", window_default);
        let window_text = get("Window", "Text", contrasting_text(window));

        let assign = get("Assign", "Fill", fb.assign);
        let assign_border = get("Assign", "Border", fb.assign_border);
        let assign_text = get("Assign", "Text", contrasting_text(assign));

        let loop_fill = get_any(&["Loop", "While", "For", "Do"], "Fill", fb.loop_fill);
        let loop_border = get_any(&["Loop", "While", "For", "Do"], "Border", fb.loop_border);
        let loop_text = get_any(
            &["Loop", "While", "For", "Do"],
            "Text",
            contrasting_text(loop_fill),
        );

        Ok(Self {
            name,
            author,
            about,
            page,
            page_border,
            page_text,
            window,
            window_text,
            line: get("Line", "Fill", fb.line),
            hover_line: get("Hover", "Fill", fb.hover_line),
            terminator: get("Terminator", "Fill", fb.terminator),
            terminator_border: get("Terminator", "Border", fb.terminator_border),
            terminator_text: get("Terminator", "Text", fb.terminator_text),
            declare: get("Declare", "Fill", assign),
            declare_border: get("Declare", "Border", assign_border),
            declare_text: get("Declare", "Text", assign_text),
            assign,
            assign_border,
            assign_text,
            input: get("Input", "Fill", fb.input),
            input_border: get("Input", "Border", fb.input_border),
            input_text: get("Input", "Text", fb.input_text),
            output: get("Output", "Fill", fb.output),
            output_border: get("Output", "Border", fb.output_border),
            output_text: get("Output", "Text", fb.output_text),
            decision: get("If", "Fill", fb.decision),
            decision_border: get("If", "Border", fb.decision_border),
            decision_text: get("If", "Text", fb.decision_text),
            loop_fill,
            loop_border,
            loop_text,
            call_fill: get("Call", "Fill", fb.call_fill),
            call_border: get("Call", "Border", fb.call_border),
            call_text: get("Call", "Text", fb.call_text),
            comment_fill: get("Comment", "Fill", fb.comment_fill),
            comment_border: get("Comment", "Border", fb.comment_border),
            comment_text: get("Comment", "Text", fb.comment_text),
            breakpoint_fill: get("Breakpoint", "Fill", fb.breakpoint_fill),
            breakpoint_border: get("Breakpoint", "Border", fb.breakpoint_border),
            breakpoint_text: get("Breakpoint", "Text", fb.breakpoint_text),
            incomplete_fill: get("Incomplete", "Fill", fb.incomplete_fill),
            incomplete_border: get("Incomplete", "Border", fb.incomplete_border),
            incomplete_text: get("Incomplete", "Text", fb.incomplete_text),
            selected: get("Selected", "Fill", fb.selected),
            executing: get("Executing", "Fill", fb.executing),
            executing_border: get("Executing", "Border", fb.executing_border),
            error_fill: get("Error", "Fill", fb.error_fill),
            error_text: get("Error", "Text", fb.error_text),
            integer: get("Integer", "Fill", fb.integer),
            real: get("Real", "Fill", fb.real),
            string: get("String", "Fill", fb.string),
            boolean: get("Boolean", "Fill", fb.boolean),
            line_numbers_bg: get("Line Numbers", "Fill", fb.line_numbers_bg),
            line_numbers_text: get("Line Numbers", "Text", fb.line_numbers_text),
        })
    }

    pub fn to_fclr(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "[Main]");
        let _ = writeln!(out, "Name={}", self.name);
        let _ = writeln!(out, "Author={}", self.author);
        let _ = writeln!(out, "About={}", self.about);
        let _ = writeln!(out);

        let write_fbt = |buf: &mut String, sec: &str, fill: Color32, border: Color32, text: Color32| {
            let _ = writeln!(buf, "[{sec}]");
            let _ = writeln!(buf, "Fill={}", color_to_hex(fill));
            let _ = writeln!(buf, "Border={}", color_to_hex(border));
            let _ = writeln!(buf, "Text={}", color_to_hex(text));
            let _ = writeln!(buf);
        };

        let write_ft = |buf: &mut String, sec: &str, fill: Color32, text: Color32| {
            let _ = writeln!(buf, "[{sec}]");
            let _ = writeln!(buf, "Fill={}", color_to_hex(fill));
            let _ = writeln!(buf, "Text={}", color_to_hex(text));
            let _ = writeln!(buf);
        };

        let write_f = |buf: &mut String, sec: &str, fill: Color32| {
            let _ = writeln!(buf, "[{sec}]");
            let _ = writeln!(buf, "Fill={}", color_to_hex(fill));
            let _ = writeln!(buf);
        };

        write_fbt(&mut out, "Page", self.page, self.page_border, self.page_text);
        write_ft(&mut out, "Window", self.window, self.window_text);
        write_f(&mut out, "Line", self.line);
        write_f(&mut out, "Hover", self.hover_line);
        write_fbt(&mut out, "Terminator", self.terminator, self.terminator_border, self.terminator_text);
        write_fbt(&mut out, "Declare", self.declare, self.declare_border, self.declare_text);
        write_fbt(&mut out, "Assign", self.assign, self.assign_border, self.assign_text);
        write_fbt(&mut out, "Input", self.input, self.input_border, self.input_text);
        write_fbt(&mut out, "Output", self.output, self.output_border, self.output_text);
        write_fbt(&mut out, "If", self.decision, self.decision_border, self.decision_text);
        write_fbt(&mut out, "Loop", self.loop_fill, self.loop_border, self.loop_text);
        write_fbt(&mut out, "Call", self.call_fill, self.call_border, self.call_text);
        write_fbt(&mut out, "Comment", self.comment_fill, self.comment_border, self.comment_text);
        write_fbt(&mut out, "Breakpoint", self.breakpoint_fill, self.breakpoint_border, self.breakpoint_text);
        write_fbt(&mut out, "Incomplete", self.incomplete_fill, self.incomplete_border, self.incomplete_text);
        write_f(&mut out, "Selected", self.selected);

        let _ = writeln!(out, "[Executing]");
        let _ = writeln!(out, "Fill={}", color_to_hex(self.executing));
        let _ = writeln!(out, "Border={}", color_to_hex(self.executing_border));
        let _ = writeln!(out);

        write_ft(&mut out, "Error", self.error_fill, self.error_text);
        write_f(&mut out, "Integer", self.integer);
        write_f(&mut out, "Real", self.real);
        write_f(&mut out, "String", self.string);
        write_f(&mut out, "Boolean", self.boolean);
        write_ft(&mut out, "Line Numbers", self.line_numbers_bg, self.line_numbers_text);

        out
    }

    pub fn to_fclr_extended(&self, extra: &ExtraThemeData) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "[Main]");
        let _ = writeln!(out, "Name={}", self.name);
        let _ = writeln!(out, "Author={}", self.author);
        let _ = writeln!(out, "About={}", self.about);
        let _ = writeln!(out);

        let write_style = |buf: &mut String, st: &BlockStyle| {
            let _ = writeln!(buf, "Opacity={:.2}", st.opacity.clamp(0.0, 1.0));
            let _ = writeln!(buf, "Gradient={}", st.gradient_enabled);
            let _ = writeln!(buf, "GradientAngle={:.1}", st.angle_deg);
            if !st.extra_colors.is_empty() {
                let cols: Vec<String> = st.extra_colors.iter().copied().map(color_to_hex).collect();
                let _ = writeln!(buf, "GradientColors={}", cols.join(","));
            }
        };

        let write_fbt_styled = |buf: &mut String,
                                sec: &str,
                                fill: Color32,
                                border: Color32,
                                text: Color32,
                                st: &BlockStyle| {
            let _ = writeln!(buf, "[{sec}]");
            let _ = writeln!(buf, "Fill={}", color_to_hex(fill));
            let _ = writeln!(buf, "Border={}", color_to_hex(border));
            let _ = writeln!(buf, "Text={}", color_to_hex(text));
            write_style(buf, st);
            let _ = writeln!(buf);
        };

        let write_fbt = |buf: &mut String, sec: &str, fill: Color32, border: Color32, text: Color32| {
            let _ = writeln!(buf, "[{sec}]");
            let _ = writeln!(buf, "Fill={}", color_to_hex(fill));
            let _ = writeln!(buf, "Border={}", color_to_hex(border));
            let _ = writeln!(buf, "Text={}", color_to_hex(text));
            let _ = writeln!(buf);
        };

        let write_ft = |buf: &mut String, sec: &str, fill: Color32, text: Color32| {
            let _ = writeln!(buf, "[{sec}]");
            let _ = writeln!(buf, "Fill={}", color_to_hex(fill));
            let _ = writeln!(buf, "Text={}", color_to_hex(text));
            let _ = writeln!(buf);
        };

        let write_f = |buf: &mut String, sec: &str, fill: Color32| {
            let _ = writeln!(buf, "[{sec}]");
            let _ = writeln!(buf, "Fill={}", color_to_hex(fill));
            let _ = writeln!(buf);
        };

        let _ = writeln!(out, "[Page]");
        let _ = writeln!(out, "Fill={}", color_to_hex(self.page));
        let _ = writeln!(out, "Border={}", color_to_hex(self.page_border));
        let _ = writeln!(out, "Text={}", color_to_hex(self.page_text));
        if let Some(img) = &extra.bg_image_path {
            let _ = writeln!(out, "Image={img}");
            let _ = writeln!(out, "ImageOpacity={:.2}", extra.bg_opacity.clamp(0.0, 1.0));
        }
        let _ = writeln!(out);

        write_ft(&mut out, "Window", self.window, self.window_text);
        write_f(&mut out, "Line", self.line);
        write_f(&mut out, "Hover", self.hover_line);
        write_fbt_styled(&mut out, "Terminator", self.terminator, self.terminator_border, self.terminator_text, &extra.style_start);
        write_fbt_styled(&mut out, "End", extra.end_fill, extra.end_border, extra.end_text, &extra.style_end);
        write_fbt_styled(&mut out, "Declare", self.declare, self.declare_border, self.declare_text, &extra.style_declare);
        write_fbt_styled(&mut out, "Assign", self.assign, self.assign_border, self.assign_text, &extra.style_assign);
        write_fbt_styled(&mut out, "Input", self.input, self.input_border, self.input_text, &extra.style_input);
        write_fbt_styled(&mut out, "Output", self.output, self.output_border, self.output_text, &extra.style_output);
        write_fbt_styled(&mut out, "If", self.decision, self.decision_border, self.decision_text, &extra.style_decision);
        write_fbt_styled(&mut out, "Loop", self.loop_fill, self.loop_border, self.loop_text, &extra.style_loop);
        write_fbt_styled(&mut out, "Call", self.call_fill, self.call_border, self.call_text, &extra.style_call);
        write_fbt_styled(&mut out, "Comment", self.comment_fill, self.comment_border, self.comment_text, &extra.style_comment);
        write_fbt(&mut out, "Breakpoint", self.breakpoint_fill, self.breakpoint_border, self.breakpoint_text);
        write_fbt(&mut out, "Incomplete", self.incomplete_fill, self.incomplete_border, self.incomplete_text);
        write_f(&mut out, "Selected", self.selected);

        let _ = writeln!(out, "[Executing]");
        let _ = writeln!(out, "Fill={}", color_to_hex(self.executing));
        let _ = writeln!(out, "Border={}", color_to_hex(self.executing_border));
        let _ = writeln!(out);

        write_ft(&mut out, "Error", self.error_fill, self.error_text);
        write_f(&mut out, "Integer", self.integer);
        write_f(&mut out, "Real", self.real);
        write_f(&mut out, "String", self.string);
        write_f(&mut out, "Boolean", self.boolean);
        write_ft(&mut out, "Line Numbers", self.line_numbers_bg, self.line_numbers_text);

        out
    }
}

pub fn parse_color(hex: &str) -> Option<Color32> {
    let hex = hex.trim().trim_start_matches('#');
    let (a, rgb) = if hex.len() == 8 {
        (u8::from_str_radix(&hex[..2], 16).ok()?, &hex[2..])
    } else if hex.len() == 6 {
        (255, hex)
    } else {
        return None;
    };
    Some(Color32::from_rgba_unmultiplied(
        u8::from_str_radix(&rgb[0..2], 16).ok()?,
        u8::from_str_radix(&rgb[2..4], 16).ok()?,
        u8::from_str_radix(&rgb[4..6], 16).ok()?,
        a,
    ))
}

pub fn mix_color(a: Color32, b: Color32, amount: f32) -> Color32 {
    let amount = amount.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| (x as f32 * (1.0 - amount) + y as f32 * amount).round() as u8;
    Color32::from_rgb(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()))
}

pub fn luminance(c: Color32) -> f32 {
    (0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32) / 255.0
}

pub fn contrasting_text(bg: Color32) -> Color32 {
    if luminance(bg) < 0.45 {
        Color32::WHITE
    } else {
        Color32::BLACK
    }
}

pub fn color_to_hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_fclr() {
        let orig = Palette::dark_classic();
        let fclr = orig.to_fclr();
        let parsed = Palette::from_fclr(&fclr, "Fallback").expect("should parse");
        assert_eq!(orig, parsed);
    }

    #[test]
    fn extended_fclr_contains_image_gradients_and_end() {
        let pal = Palette::classic();
        let mut st_start = BlockStyle::new(Color32::from_rgb(0xFF, 0x00, 0xAA));
        st_start.gradient_enabled = true;
        st_start.angle_deg = 45.0;
        st_start.opacity = 0.9;
        st_start.extra_colors.push(Color32::from_rgb(0x00, 0xCC, 0xFF));

        let extra = ExtraThemeData {
            bg_image_path: Some("/tmp/wallpaper.png".into()),
            bg_opacity: 0.75,
            end_fill: Color32::from_rgb(0x22, 0x55, 0x88),
            end_border: Color32::from_rgb(0x88, 0xCC, 0xFF),
            end_text: Color32::WHITE,
            style_start: st_start,
            style_end: BlockStyle::new(Color32::BLACK),
            style_declare: BlockStyle::new(Color32::BLACK),
            style_assign: BlockStyle::new(Color32::BLACK),
            style_input: BlockStyle::new(Color32::BLACK),
            style_output: BlockStyle::new(Color32::BLACK),
            style_decision: BlockStyle::new(Color32::BLACK),
            style_loop: BlockStyle::new(Color32::BLACK),
            style_call: BlockStyle::new(Color32::BLACK),
            style_comment: BlockStyle::new(Color32::BLACK),
        };

        let out = pal.to_fclr_extended(&extra);
        assert!(out.contains("Image=/tmp/wallpaper.png"));
        assert!(out.contains("ImageOpacity=0.75"));
        assert!(out.contains("[End]"));
        assert!(out.contains("Fill=#225588"));
        assert!(out.contains("Gradient=true"));
        assert!(out.contains("GradientAngle=45.0"));
        assert!(out.contains("GradientColors=#FF00AA,#00CCFF"));
    }
}
