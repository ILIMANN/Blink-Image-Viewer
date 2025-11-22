#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::{NativeOptions, egui};
use image::DynamicImage;

// Define the thickness of the border/space around the image
const PADDING: f32 = 20.0;
const TOOLBAR_HEIGHT: f32 = 40.0;
const MIN_ZOOM: f32 = 0.2;
const MAX_ZOOM: f32 = 5.0;

fn main() -> eframe::Result {
    // 1. Check for Command Line Arguments (File dropped or "Open With")
    let args: Vec<String> = std::env::args().collect();

    // Default start values
    let mut initial_width = 800.0;
    let mut initial_height = 600.0;
    let mut start_image = None;

    // If an argument exists (args[0] is the app name, args[1] is the file)
    if args.len() > 1 {
        let image_path = &args[1];
        match image::open(image_path) {
            Ok(img) => {
                println!("Opened via args: {}x{}", img.width(), img.height());
                initial_width = img.width() as f32 + (PADDING * 2.0);
                initial_height = img.height() as f32 + (PADDING * 2.0) + TOOLBAR_HEIGHT;
                start_image = Some(img);
            }
            Err(err) => {
                println!("Failed to load arg image: {}", err);
            }
        }
    }

    let native_options = NativeOptions {
        vsync: true,
        multisampling: 4,
        renderer: eframe::Renderer::default(),
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([initial_width, initial_height])
            .with_active(true)
            .with_drag_and_drop(true)
            .with_min_inner_size([400.0, 400.0])
            .with_title("Blink Image Viewer")
            .with_resizable(true)
            .with_transparent(true)
            .with_maximize_button(true),
        ..Default::default()
    };

    eframe::run_native(
        "Blink",
        native_options,
        Box::new(move |cc| Ok(Box::new(BlinkApp::new(cc, start_image)))),
    )
}

struct BlinkApp {
    texture: Option<egui::TextureHandle>,
    scale: f32,
    offset: egui::Vec2, // Added: Tracks the Pan position (X, Y)
}

impl BlinkApp {
    fn new(cc: &eframe::CreationContext<'_>, image_data: Option<DynamicImage>) -> Self {
        configure_custom_style(&cc.egui_ctx);

        let texture = if let Some(image) = image_data {
            Some(create_texture_from_image(&cc.egui_ctx, image))
        } else {
            None
        };

        Self {
            texture,
            scale: 1.0,
            offset: egui::Vec2::ZERO, // Start centered
        }
    }
}

fn configure_custom_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = egui::Color32::from_rgb(30, 30, 35);
    visuals.panel_fill = egui::Color32::from_rgb(30, 30, 35);

    visuals.window_corner_radius = egui::CornerRadius::same(10);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(45, 45, 50);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(60, 60, 70);
    visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 215);

    ctx.set_style(style);
    ctx.set_visuals(visuals);
}

fn create_texture_from_image(ctx: &egui::Context, image: DynamicImage) -> egui::TextureHandle {
    let image_buffer = image.to_rgba8();
    let size = [
        image_buffer.width() as usize,
        image_buffer.height() as usize,
    ];
    let pixels = image_buffer.as_flat_samples();
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, pixels.as_slice());

    ctx.load_texture("displayed_image", color_image, egui::TextureOptions::LINEAR)
}

impl eframe::App for BlinkApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Handle Zoom
        let zoom_delta = ctx.input(|i| i.zoom_delta());
        if zoom_delta != 1.0 {
            self.scale = (self.scale * zoom_delta).clamp(MIN_ZOOM, MAX_ZOOM);
        }

        egui::TopBottomPanel::top("toolbox_panel")
            .exact_height(TOOLBAR_HEIGHT)
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        if ui
                            .button("📂 Open")
                            .on_hover_text("Open a new image")
                            .clicked()
                        {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"])
                                .pick_file()
                            {
                                match image::open(&path) {
                                    Ok(img) => {
                                        self.texture =
                                            Some(create_texture_from_image(ctx, img.clone()));

                                        // Reset State on new load
                                        self.scale = 1.0;
                                        self.offset = egui::Vec2::ZERO;

                                        let new_width = img.width() as f32 + (PADDING * 2.0);
                                        let new_height =
                                            img.height() as f32 + (PADDING * 2.0) + TOOLBAR_HEIGHT;
                                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
                                            [new_width, new_height].into(),
                                        ));
                                    }
                                    Err(err) => println!("Failed to load image: {}", err),
                                }
                            }
                        }
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("⟲").on_hover_text("Reset View").clicked() {
                            self.scale = 1.0;
                            self.offset = egui::Vec2::ZERO; // Reset position too
                        }

                        ui.separator();

                        ui.label(
                            egui::RichText::new(format!("{:.0}%", self.scale * 100.0))
                                .strong()
                                .monospace(),
                        );

                        let mut zoom_percent = self.scale * 100.0;
                        let slider = egui::Slider::new(
                            &mut zoom_percent,
                            (MIN_ZOOM * 100.0)..=(MAX_ZOOM * 100.0),
                        )
                        .show_value(false)
                        .step_by(1.0);

                        if ui.add_sized([150.0, 20.0], slider).changed() {
                            self.scale = zoom_percent / 100.0;
                        }

                        ui.label("🔍");
                    });
                });
            });

        // 2. The Canvas Area
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(0.0)) // No margin, we handle it
            .show(ctx, |ui| {
                // A. Handle Panning Input
                // We create an interaction rect that covers the whole central panel
                let available_rect = ui.available_rect_before_wrap();
                let response = ui.interact(available_rect, ui.id(), egui::Sense::drag());

                if response.dragged() {
                    self.offset += response.drag_delta();
                }

                // B. Draw Image
                if let Some(texture) = &self.texture {
                    let original_size = texture.size_vec2();
                    let current_size = original_size * self.scale;

                    // Calculate where the image should be: Center of screen + Offset
                    let center = available_rect.center() + self.offset;

                    // Create the Rectangle for the image
                    let image_rect = egui::Rect::from_center_size(center, current_size);

                    // Draw Shadow manually (since we aren't using a wrapping Frame anymore)
                    let shadow = egui::Shadow {
                        blur: 20,
                        spread: 5,
                        color: egui::Color32::from_black_alpha(120),
                        ..Default::default()
                    };
                    ui.painter()
                        .add(shadow.as_shape(image_rect, egui::CornerRadius::same(8)));

                    // Draw the Image Widget at the specific rectangle
                    ui.put(
                        image_rect,
                        egui::Image::new(texture)
                            .corner_radius(8)
                            .fit_to_exact_size(current_size),
                    );
                } else {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            egui::RichText::new("No Image Loaded")
                                .size(20.0)
                                .color(egui::Color32::GRAY),
                        );
                    });
                }
            });
    }
}
