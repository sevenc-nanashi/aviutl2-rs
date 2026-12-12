use aviutl2::{
    AnyResult,
    filter::{
        FilterConfigColorValue, FilterConfigDataHandle, FilterConfigItemSliceExt,
        FilterConfigItems, FilterPlugin, FilterPluginTable, FilterProcVideo, ImageResource,
    },
};
use rand::RngExt;

#[derive(aviutl2::filter::FilterConfigSelectItems, Debug, Clone, Copy)]
enum Shape {
    #[item(name = "Rectangle")]
    Rectangle,
    #[item(name = "Ellipse")]
    Ellipse,
    #[item(name = "Triangle")]
    Triangle,
    #[item(name = "Figure")]
    Figure,
}

#[aviutl2::filter::filter_config_items]
#[derive(Debug, Clone)]
struct FilterConfig {
    #[track(name = "Width", range = 1..=4096, step = 1.0, default = 640, group = "size")]
    width: u32,
    #[track(name = "Height", range = 1..=4096, step = 1.0, default = 640, group = "size")]
    height: u32,

    #[select(name = "Shape", default = Shape::Rectangle, items = Shape)]
    shape: Shape,

    #[color(
        name = "Color Override",
        default = None,
        use_undefined = true,
        use_alpha_channel = true
    )]
    color_override: Option<FilterConfigColorValue>,

    #[data]
    color: FilterConfigDataHandle<Color>,

    #[track(name = "Triangle Tip X", range = -2048..=2048, step = 0.1, default = 0)]
    #[hide(shape != Shape::Triangle)]
    triangle_tip_x: f32,
    #[track(name = "Triangle Tip Y Offset", range = 0..=4096, step = 0.1, default = 0)]
    #[hide(shape != Shape::Triangle)]
    triangle_tip_y_offset: f32,

    #[figure(name = "Figure", default = "星形")]
    #[hide(shape != Shape::Figure)]
    figure: String,
}

#[derive(Debug, Clone, Copy, Default)]
struct Color {
    initialized: bool,
    r: u8,
    g: u8,
    b: u8,
}

#[aviutl2::plugin(FilterPlugin)]
struct RandomColorFilter {}

impl FilterPlugin for RandomColorFilter {
    type Userdata = ();

    fn new(_info: aviutl2::AviUtl2Info) -> AnyResult<Self> {
        aviutl2::tracing_subscriber::fmt()
            .with_max_level(if cfg!(debug_assertions) {
                tracing::Level::DEBUG
            } else {
                tracing::Level::INFO
            })
            .event_format(aviutl2::logger::AviUtl2Formatter)
            .with_writer(aviutl2::logger::AviUtl2LogWriter)
            .init();
        Ok(Self {})
    }

    fn plugin_info(&self) -> FilterPluginTable {
        FilterPluginTable {
            name: "Rusty Random Color Filter".to_string(),
            label: None,
            information: format!(
                "Example render filter plugin, written in Rust / v{version} / https://github.com/sevenc-nanashi/aviutl2-rs/tree/main/examples/random-color-filter",
                version = env!("CARGO_PKG_VERSION")
            ),
            flag: aviutl2::bitflag!(aviutl2::filter::FilterPluginFlag {
                video: true,
                input: true,
            }),
            config_items: FilterConfig::to_config_items(),
        }
    }

    fn proc_video(
        &self,
        config: &[aviutl2::filter::FilterConfigItem],
        video: &mut FilterProcVideo<Self::Userdata>,
    ) -> AnyResult<()> {
        let config: FilterConfig = config.to_struct();
        let width = config.width;
        let height = config.height;
        let triangle_tip = [
            config
                .triangle_tip_x
                .clamp(-(width as f32) * 0.5, width as f32 * 0.5),
            (-(height as f32) * 0.5 + config.triangle_tip_y_offset)
                .clamp(-(height as f32) * 0.5, height as f32 * 0.5),
            0.0,
        ];
        let color_handle = config.color.read();

        let mut color = if !color_handle.initialized {
            let mut rng = rand::rng();
            let mut color = *color_handle;
            color.r = rng.random_range(0..=255);
            color.g = rng.random_range(0..=255);
            color.b = rng.random_range(0..=255);
            color.initialized = true;
            drop(color_handle);
            *config.color.write() = color;
            color
        } else {
            *color_handle
        };

        if let Some(override_color) = config.color_override {
            let alpha;
            (color.r, color.g, color.b, alpha) = override_color.to_rgba();
            video.param.alpha *= f32::from(alpha) / 255.0;
        }

        let resource = ImageResource::Resource("random_color".to_string());
        let blank_image = vec![0u8; width as usize * height as usize * 4];
        video.create_image_resource(&resource, &blank_image, width, height)?;
        match config.shape {
            Shape::Rectangle => {
                video.clear_image_resource(&resource, (color.r, color.g, color.b, 255).into())?;
            }
            Shape::Triangle => {
                if let Some(mut anchor) = video.anchor() {
                    let flag = aviutl2::bitflag!(aviutl2::filter::AnchorFlag { snap: true });
                    anchor.set_anchor_target(&[[0.0, -(height as f32) / 2.0, 0.0]], flag);
                    anchor.set_anchor_move_point(0, triangle_tip, flag, |items, anchor| {
                        let config: FilterConfig = items.to_struct();
                        let half_width = config.width as f32 * 0.5;
                        let half_height = config.height as f32 * 0.5;
                        anchor.set_filter_item_track_value(
                            aviutl2::filter_config_field_name!(FilterConfig, triangle_tip_x),
                            0,
                            anchor.x.clamp(-half_width, half_width),
                        );
                        anchor.set_filter_item_track_value(
                            aviutl2::filter_config_field_name!(FilterConfig, triangle_tip_y_offset),
                            0,
                            anchor.y.clamp(-half_height, half_height) + half_height,
                        );
                        Ok(())
                    });
                    for x in [-(width as f32) * 0.5, width as f32 * 0.5] {
                        anchor.set_anchor_line(
                            triangle_tip,
                            [x, height as f32 * 0.5, 0.0],
                            Default::default(),
                            Some((255, 255, 255, 255).into()),
                        );
                    }
                }
                video.draw_poly_to_resource(
                    &resource,
                    &aviutl2::filter::VertexList::TriangleColor(vec![[
                        aviutl2::filter::VertexColor {
                            x: triangle_tip[0],
                            y: triangle_tip[1],
                            z: 0.0,
                            r: color.r as f32 / 255.0,
                            g: color.g as f32 / 255.0,
                            b: color.b as f32 / 255.0,
                            a: 1.0,
                        },
                        aviutl2::filter::VertexColor {
                            x: (width as f32) * 0.5,
                            y: (height as f32) * 0.5,
                            z: 0.0,
                            r: color.r as f32 / 255.0,
                            g: color.g as f32 / 255.0,
                            b: color.b as f32 / 255.0,
                            a: 1.0,
                        },
                        aviutl2::filter::VertexColor {
                            x: (width as f32) * -0.5,
                            y: (height as f32) * 0.5,
                            z: 0.0,
                            r: color.r as f32 / 255.0,
                            g: color.g as f32 / 255.0,
                            b: color.b as f32 / 255.0,
                            a: 1.0,
                        },
                    ]]),
                    Some(&resource),
                )?;
            }
            Shape::Ellipse => {
                let mut vertices = Vec::new();
                let segments = 64;
                for i in 0..segments {
                    let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
                    let angle2 = ((i + 1) as f32 / segments as f32) * std::f32::consts::TAU;
                    vertices.push([
                        aviutl2::filter::VertexColor {
                            x: 0.0,
                            y: 0.0,
                            z: 0.0,
                            r: color.r as f32 / 255.0,
                            g: color.g as f32 / 255.0,
                            b: color.b as f32 / 255.0,
                            a: 1.0,
                        },
                        aviutl2::filter::VertexColor {
                            x: (width as f32) * 0.5 * angle.cos(),
                            y: (height as f32) * 0.5 * angle.sin(),
                            z: 0.0,
                            r: color.r as f32 / 255.0,
                            g: color.g as f32 / 255.0,
                            b: color.b as f32 / 255.0,
                            a: 1.0,
                        },
                        aviutl2::filter::VertexColor {
                            x: (width as f32) * 0.5 * angle2.cos(),
                            y: (height as f32) * 0.5 * angle2.sin(),
                            z: 0.0,
                            r: color.r as f32 / 255.0,
                            g: color.g as f32 / 255.0,
                            b: color.b as f32 / 255.0,
                            a: 1.0,
                        },
                    ]);
                }
                video.draw_poly_to_resource(
                    &resource,
                    &aviutl2::filter::VertexList::TriangleColor(vertices),
                    Some(&resource),
                )?;
            }
            Shape::Figure => {
                let size_str = config.width.max(config.height).to_string();
                video.exec_effect(
                    "図形",
                    [
                        ("図形の種類", config.figure.as_str()),
                        ("サイズ", &size_str),
                        (
                            "色",
                            &format!("{:02X}{:02X}{:02X}", color.r, color.g, color.b),
                        ),
                    ],
                    &resource,
                )?;
                video.exec_effect(
                    "リサイズ",
                    [
                        ("ピクセル数でサイズ指定", "1"),
                        ("X", &config.width.to_string()),
                        ("Y", &config.height.to_string()),
                    ],
                    &resource,
                )?;
            }
        }
        video.copy_image_resource(&resource, &ImageResource::Object)?;

        Ok(())
    }
}

aviutl2::register_filter_plugin!(RandomColorFilter);
