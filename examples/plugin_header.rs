use aviutl2::config::{app_data_path, translate as tr};
use aviutl2_cpui::cpui::{IconName, Style, Ui};
use std::{fs, path::PathBuf};

pub struct Header {
    marker: PathBuf,
    collapsed: bool,
}

impl Header {
    pub fn new() -> Self {
        let marker = app_data_path().join(concat!(env!("CARGO_PKG_NAME"), ".collapsed"));
        Self {
            collapsed: marker.exists(),
            marker,
        }
    }

    pub fn show(&mut self, ui: &mut Ui<'_>, name: &str, description: &str) {
        let mut toggle = false;
        if self.collapsed {
            let theme = ui.theme();
            let (_, expand) = ui
                .container(Style::row().w_fill().h(8).rounded(4).bg(theme.muted))
                .hover(|s| s.bg(theme.accent))
                .children_with_response(|_| {});
            toggle = expand.clicked();
        } else {
            ui.row().w_fill().items_center().gap(4).children(|ui| {
                ui.text(name).font_bold().w_fill().truncate();
                toggle = ui
                    .button("^")
                    .icon(IconName::ChevronUp)
                    .icon_only()
                    .ghost()
                    .small()
                    .tooltip(tr("ヘッダーを折りたたむ"))
                    .clicked();
                if ui
                    .button("i")
                    .icon(IconName::Info)
                    .icon_only()
                    .ghost()
                    .small()
                    .tooltip(tr("プラグイン情報"))
                    .clicked()
                {
                    ui.open_dialog("info");
                }
            });
        }
        if toggle {
            self.collapsed = !self.collapsed;
            let result = if self.collapsed {
                fs::write(&self.marker, [])
            } else {
                fs::remove_file(&self.marker)
            };
            if let Err(err) = result {
                tracing::error!("{err}");
            }
        }
        ui.dialog("info").title(name).children(|ui| {
            ui.text(tr("バージョン: {version}").replace("{version}", env!("CARGO_PKG_VERSION")));
            ui.text(description);
            ui.text(tr("開発者"));
            link(ui, "Nanashi.", "https://sevenc7c.com");
            ui.text(tr("ソースコード:"));
            link(
                ui,
                "sevenc-nanashi/aviutl2-rs",
                env!("CARGO_PKG_REPOSITORY"),
            );
            let path = format!(
                "examples/{}",
                env!("CARGO_PKG_NAME").strip_prefix("example-").unwrap()
            );
            link(
                ui,
                &path,
                &format!(
                    "{}/tree/{}/{path}",
                    env!("CARGO_PKG_REPOSITORY"),
                    env!("CARGO_PKG_VERSION")
                ),
            );
        });
    }
}

fn link(ui: &mut Ui<'_>, text: &str, url: &str) {
    if ui
        .button(text)
        .ghost()
        .icon_end(IconName::ExternalLink)
        .tooltip(url)
        .clicked()
        && let Err(err) = open::that(url)
    {
        tracing::error!("{err}");
    }
}
