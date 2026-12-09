use eframe::egui;
use std::f32::consts::PI;
use std::time::{Duration, Instant};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([360.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Countdown Timer",
        options,
        Box::new(|cc| {
            setup_custom_fonts(&cc.egui_ctx);
            Ok(Box::new(CountdownApp::default()))
        }),
    )
}

fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "noto_sans_jp".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/NotoSansJP-Regular.ttf"))
            .into(),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "noto_sans_jp".to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("noto_sans_jp".to_owned());
    ctx.set_fonts(fonts);
}

struct CountdownApp {
    selected_seconds: f32,
    total_duration: Duration,
    remaining: Duration,
    running: bool,
    last_tick: Option<Instant>,
    finished_alert: bool,
    alert_started_at: Option<Instant>,
}

impl Default for CountdownApp {
    fn default() -> Self {
        let initial = 30.0;
        let dur = Duration::from_secs_f32(initial);
        Self {
            selected_seconds: initial,
            total_duration: dur,
            remaining: dur,
            running: false,
            last_tick: None,
            finished_alert: false,
            alert_started_at: None,
        }
    }
}

impl CountdownApp {
    fn clear_alert(&mut self) {
        self.finished_alert = false;
        self.alert_started_at = None;
    }

    fn sync_from_slider(&mut self) {
        let dur = Duration::from_secs_f32(self.selected_seconds);
        self.total_duration = dur;
        self.remaining = dur;
        self.running = false;
        self.last_tick = None;
        self.clear_alert();
    }

    fn update_timer(&mut self) {
        if !self.running {
            return;
        }
        let now = Instant::now();
        if let Some(prev) = self.last_tick {
            let elapsed = now.saturating_duration_since(prev);
            if elapsed >= self.remaining {
                self.remaining = Duration::ZERO;
                self.running = false;
                self.last_tick = None;
                self.finished_alert = true;
                self.alert_started_at = Some(now);
            } else {
                self.remaining -= elapsed;
                self.last_tick = Some(now);
            }
        } else {
            self.last_tick = Some(now);
        }
    }

    fn ratio(&self) -> f32 {
        let total = self.total_duration.as_secs_f32();
        if total <= 0.0 {
            0.0
        } else {
            (self.remaining.as_secs_f32() / total).clamp(0.0, 1.0)
        }
    }
}

impl eframe::App for CountdownApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update_timer();

        // 稼働中、または終了演出中（約4秒間）は再描画を継続
        if self.running {
            ctx.request_repaint();
        } else if let Some(started) = self.alert_started_at {
            if started.elapsed() < Duration::from_secs(4) {
                ctx.request_repaint();
            }
        }

        // 終了直後の背景フラッシュ色
        let panel_fill = if self.finished_alert {
            let pulse = ((ctx.input(|i| i.time) * 8.0).sin() * 0.5 + 0.5) as f32;
            egui::Color32::from_rgb(
                (55.0 + pulse * 85.0) as u8,
                (25.0 + pulse * 15.0) as u8,
                (25.0 + pulse * 15.0) as u8,
            )
        } else {
            ctx.style().visuals.panel_fill
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).fill(panel_fill))
            .show(ctx, |ui| {
                // 終了通知バナー
                if self.finished_alert {
                    egui::Frame::group(ui.style())
                        .fill(egui::Color32::from_rgb(180, 40, 40))
                        .rounding(6.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.colored_label(
                                    egui::Color32::WHITE,
                                    egui::RichText::new("時間になりました！").strong(),
                                );
                                if ui.small_button("閉じる").clicked() {
                                    self.clear_alert();
                                }
                            });
                        });
                    ui.add_space(8.0);
                }

                ui.vertical_centered(|ui| {
                    ui.add_space(12.0);
                    ui.heading("カウントダウンタイマー");
                    ui.add_space(16.0);

                    ui.allocate_ui_with_layout(
                        egui::vec2(220.0, 24.0),
                        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                        |ui| {
                            let slider =
                                egui::Slider::new(&mut self.selected_seconds, 5.0..=120.0)
                                    .text("秒")
                                    .step_by(1.0);
                            if ui.add(slider).changed() {
                                self.sync_from_slider();
                            }
                        },
                    );

                    ui.add_space(24.0);

                    let pie_size = 200.0;
                    let (rect, _response) = ui.allocate_exact_size(
                        egui::vec2(pie_size, pie_size),
                        egui::Sense::hover(),
                    );
                    draw_pie_countdown(ui.painter(), rect, self.ratio());

                    ui.add_space(16.0);

                    let rem_secs = self.remaining.as_secs_f32().ceil() as u64;
                    ui.label(
                        egui::RichText::new(format!("{:02}:{:02}", rem_secs / 60, rem_secs % 60))
                            .size(28.0)
                            .monospace(),
                    );

                    ui.add_space(20.0);

                    ui.allocate_ui_with_layout(
                        egui::vec2(160.0, 32.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let start_label = if self.running { "一時停止" } else { "スタート" };
                            if ui
                                .add_sized([76.0, 28.0], egui::Button::new(start_label))
                                .clicked()
                            {
                                self.clear_alert();
                                if self.remaining.is_zero() {
                                    self.sync_from_slider();
                                }
                                self.running = !self.running;
                                self.last_tick = if self.running {
                                    Some(Instant::now())
                                } else {
                                    None
                                };
                            }

                            ui.add_space(8.0);

                            if ui
                                .add_sized([76.0, 28.0], egui::Button::new("リセット"))
                                .clicked()
                            {
                                self.sync_from_slider();
                            }
                        },
                    );
                });
            });
    }
}

fn draw_pie_countdown(painter: &egui::Painter, rect: egui::Rect, ratio: f32) {
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.5 - 4.0;

    painter.circle_filled(center, radius, egui::Color32::from_gray(45));
    painter.circle_stroke(
        center,
        radius,
        egui::Stroke::new(2.0, egui::Color32::from_gray(90)),
    );

    if ratio <= 0.0 {
        return;
    }

    let start_angle = -PI / 2.0;
    let sweep = ratio * 2.0 * PI;
    let segments = ((sweep / (2.0 * PI)) * 96.0).ceil().max(2.0) as usize;

    let fill_color = if ratio > 0.25 {
        egui::Color32::from_rgb(76, 175, 80)
    } else {
        egui::Color32::from_rgb(239, 83, 80)
    };

    let mut points = Vec::with_capacity(segments + 2);
    points.push(center);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let angle = start_angle + sweep * t;
        points.push(egui::pos2(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        ));
    }

    painter.add(egui::Shape::convex_polygon(
        points,
        fill_color,
        egui::Stroke::NONE,
    ));
}