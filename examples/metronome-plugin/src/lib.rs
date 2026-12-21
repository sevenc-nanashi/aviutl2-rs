use aviutl2::AnyResult;

mod gui;
mod metronome;
#[path = "../../plugin_header.rs"]
mod plugin_header;
mod wav;

pub static EDIT_HANDLE: aviutl2::generic::GlobalEditHandle =
    aviutl2::generic::GlobalEditHandle::new();

#[aviutl2::plugin(GenericPlugin)]
pub struct MetronomePlugin {
    window: aviutl2_cpui::CpuiWindow,
    metronome: aviutl2::generic::SubPlugin<crate::metronome::MetronomeFilter>,
}

impl aviutl2::generic::GenericPlugin for MetronomePlugin {
    fn new(info: aviutl2::AviUtl2Info) -> AnyResult<Self> {
        Self::init_logging();
        tracing::info!("Initializing Rusty Metronome Plugin...");
        let window = aviutl2_cpui::CpuiWindow::new("RustyMetronomePlugin", gui::MetronomeApp::new)?;

        Ok(Self {
            window,
            metronome: aviutl2::generic::SubPlugin::new_filter_plugin(&info)?,
        })
    }

    fn plugin_info(&self) -> aviutl2::generic::GenericPluginTable {
        aviutl2::generic::GenericPluginTable {
            name: "Rusty Metronome Plugin".to_string(),
            information: format!(
                "Metronome for AviUtl2, written in Rust / v{version} / https://github.com/sevenc-nanashi/aviutl2-rs/tree/main/examples/metronome-plugin",
                version = env!("CARGO_PKG_VERSION")
            ),
        }
    }

    fn register(&mut self, registry: &mut aviutl2::generic::HostAppHandle) {
        registry.register_filter_plugin(&self.metronome);
        registry
            .register_window_client("Rusty Metronome Plugin", &self.window)
            .unwrap();
        let edit_handle = registry.create_edit_handle();
        EDIT_HANDLE.init(edit_handle);
    }

    fn event_reload_language(&mut self) {
        self.window.request_repaint().unwrap();
    }

    fn on_project_load(&mut self, _: &mut aviutl2::generic::ProjectFile) {
        crate::gui::update_current_bpm();
        self.window.apply_dpi(&EDIT_HANDLE).unwrap();
    }

    fn on_clear_cache(&mut self, _edit_section: &aviutl2::generic::EditSection) {
        crate::wav::clear_sample_cache();
    }

    fn event_change_edit_frame(&mut self) {
        crate::gui::update_current_bpm();
        self.window.request_repaint().unwrap();
    }

    fn event_change_scene_info(&mut self) {
        self.event_change_edit_frame();
    }
}

impl MetronomePlugin {
    fn init_logging() {
        aviutl2::tracing_subscriber::fmt()
            .with_max_level(if cfg!(debug_assertions) {
                tracing::Level::DEBUG
            } else {
                tracing::Level::INFO
            })
            .event_format(aviutl2::logger::AviUtl2Formatter)
            .with_writer(aviutl2::logger::AviUtl2LogWriter)
            .init();
    }
}

aviutl2::register_generic_plugin!(MetronomePlugin);
