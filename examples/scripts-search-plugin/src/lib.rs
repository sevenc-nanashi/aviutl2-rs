mod search;
mod ui;

use aviutl2::{
    AnyResult, anyhow,
    config::translate as tr,
    generic::{
        Effect, EffectType, GenericPlugin, GenericPluginTable, GlobalEditHandle, HostAppHandle,
        ProjectFile,
    },
    tracing,
};
use aviutl2_cpui::CpuiWindow;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf, sync::mpsc};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT};

const NAME: &str = "Rusty Scripts Search Plugin";
static EDIT: GlobalEditHandle = GlobalEditHandle::new();

#[aviutl2::plugin(GenericPlugin)]
struct Plugin {
    window: CpuiWindow,
    updates: mpsc::Sender<AnyResult<Vec<search::Entry>>>,
}

impl GenericPlugin for Plugin {
    fn new(_: aviutl2::AviUtl2Info) -> AnyResult<Self> {
        Self::init_logging();
        tracing::info!("Initializing Rusty Scripts Search Plugin...");
        let (updates, rx) = mpsc::channel();
        let settings = Settings::load()?;
        let window = CpuiWindow::new(NAME, move || ui::Search::new(rx, settings))?;
        Ok(Self { window, updates })
    }

    fn plugin_info(&self) -> GenericPluginTable {
        GenericPluginTable {
            name: NAME.into(),
            information: format!(
                "Scripts Search for AviUtl2, written in Rust / v{version} / https://github.com/sevenc-nanashi/aviutl2-rs/tree/main/examples/scripts-search-plugin",
                version = env!("CARGO_PKG_VERSION")
            ),
        }
    }

    fn register(&mut self, registry: &mut HostAppHandle) {
        registry.register_window_client(NAME, &self.window).unwrap();
        EDIT.init(registry.create_edit_handle());
    }

    fn on_project_load(&mut self, _: &mut ProjectFile) {
        self.reload();
    }

    fn event_reload_language(&mut self) {
        if EDIT.is_ready() {
            self.reload();
        }
    }
}

impl Plugin {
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

    fn reload(&self) {
        self.updates.send(search::load()).unwrap();
        self.window.apply_dpi(&EDIT).unwrap();
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
enum Action {
    Focused,
    Object,
    FilterObject,
}

impl Action {
    fn label(self) -> String {
        tr(match self {
            Self::Focused => "選択中のオブジェクトに追加",
            Self::Object => "フィルタ効果オブジェクトとして追加",
            Self::FilterObject => "フィルタオブジェクトとして追加",
        })
    }

    fn apply(self, effect: &Effect) -> AnyResult<()> {
        let action = match effect.effect_type {
            EffectType::Output => Self::Focused,
            EffectType::Filter if self == Self::FilterObject && !effect.flag.as_filter => {
                Self::Object
            }
            EffectType::Filter => self,
            _ => Self::Object,
        };
        EDIT.call_edit_section(|edit| {
            let name = &effect.name;
            let (layer, frame) = (edit.info.layer, edit.info.frame);
            match action {
                Self::Focused => {
                    let object = edit
                        .get_focused_object()?
                        .ok_or_else(|| anyhow::anyhow!(tr("オブジェクトが選択されていません。")))?;
                    edit.create_effect(object, name)?;
                }
                Self::Object => {
                    let object = edit.create_object(name, layer, frame, None)?;
                    edit.set_focus_object(Some(object))?;
                }
                Self::FilterObject => {
                    let object = edit.create_object("フィルタオブジェクト", layer, frame, None)?;
                    edit.create_effect(object, name)?;
                    edit.set_focus_object(Some(object))?;
                }
            }
            anyhow::Ok(())
        })?
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Settings {
    collapsed: bool,
    normal: Action,
    shift: Action,
    alt: Action,
    ctrl: Action,
}

impl Settings {
    fn path() -> PathBuf {
        aviutl2::config::app_data_path().join("rusty_scripts_search.json")
    }

    fn load() -> AnyResult<Self> {
        match fs::read(Self::path()) {
            Ok(data) => Ok(serde_json::from_slice(&data)?),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Self {
                collapsed: false,
                normal: Action::Object,
                shift: Action::Focused,
                alt: Action::FilterObject,
                ctrl: Action::Object,
            }),
            Err(err) => Err(err.into()),
        }
    }

    fn save(&self) -> AnyResult<()> {
        let path = Self::path();
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)?;
        Ok(())
    }

    fn click(&self) -> Action {
        let down = |vk: u16| unsafe { GetKeyState(vk as i32) < 0 };
        if down(VK_CONTROL) {
            self.ctrl
        } else if down(VK_MENU) {
            self.alt
        } else if down(VK_SHIFT) {
            self.shift
        } else {
            self.normal
        }
    }
}

aviutl2::register_generic_plugin!(Plugin);
