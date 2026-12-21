use crate::{AliasState, plugin_header::Header};
use aviutl2::config::translate as tr;
use aviutl2_cpui::cpui::{self, Style, Ui};
use std::sync::{Arc, Mutex};

pub(crate) struct LocalAliasApp {
    state: Arc<Mutex<AliasState>>,
    header: Header,
    dialog_index: usize,
    name: String,
}

impl LocalAliasApp {
    pub(crate) fn new(state: Arc<Mutex<AliasState>>) -> Self {
        Self {
            state,
            header: Header::new(),
            dialog_index: 0,
            name: String::new(),
        }
    }
}

impl cpui::App for LocalAliasApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().fill().p(8).gap(6)).children(|ui| {
            self.header.show(
                ui,
                "Rusty Local Alias Plugin",
                &format!(
                    "{}\n{}",
                    tr("プロジェクトローカルなエイリアスを管理するAviUtl2プラグイン。"),
                    tr("ここでエイリアスを選択した後、「ローカルエイリアスを配置」メニューで配置してください。")
                ),
            );
            let mut state = self.state.lock().unwrap();
            let len = state.aliases.len();
            if len == 0 {
                ui.text(tr("エイリアスがありません。オブジェクトを選択して「ローカルエイリアスに追加」メニューで追加してください。"));
                return;
            }
            ui.list(len).row_height(36).fill().scrollbar_gutter().show(|ui, index| {
                ui.row().w_fill().items_center().gap(4).children(|ui| {
                    let selected = state.selected_index == Some(index);
                    let button = ui.button(&state.aliases[index].name).w_fill();
                    if (if selected { button.primary() } else { button.ghost() }).clicked() {
                        state.set_selected_index(Some(index));
                    }
                    if ui.button(tr("名前変更")).small().clicked() {
                        self.dialog_index = index;
                        self.name.clone_from(&state.aliases[index].name);
                        ui.open_dialog("rename");
                    }
                    if ui.button(tr("削除")).small().clicked() {
                        self.dialog_index = index;
                        ui.open_dialog("delete");
                    }
                    if ui.button(tr("上へ")).small().disabled(index == 0).clicked() {
                        state.move_alias(index, -1);
                    }
                    if ui.button(tr("下へ")).small().disabled(index + 1 == len).clicked() {
                        state.move_alias(index, 1);
                    }
                });
            });
        });
        let index = self.dialog_index;
        ui.dialog("rename").title(tr("名前変更")).children(|ui| {
            ui.text(tr("新しいエイリアス名"));
            let input = ui.text_input(&mut self.name).w_fill().response();
            ui.row().gap(4).children(|ui| {
                let name = self.name.trim();
                if (ui.button(tr("保存")).disabled(name.is_empty()).clicked() || input.submitted())
                    && !name.is_empty()
                {
                    self.state
                        .lock()
                        .unwrap()
                        .rename_alias(index, name.to_owned());
                    ui.close_dialog("rename");
                }
                if ui.button(tr("キャンセル")).clicked() {
                    ui.close_dialog("rename");
                }
            });
        });
        ui.dialog("delete").title(tr("削除")).children(|ui| {
            let mut state = self.state.lock().unwrap();
            let Some(alias) = state.aliases.get(index) else {
                ui.close_dialog("delete");
                return;
            };
            ui.text(tr("エイリアス \"{}\" を削除しますか？").replace("{}", &alias.name));
            ui.row().gap(4).children(|ui| {
                if ui.button(tr("削除")).danger().clicked() {
                    state.delete_alias(index);
                    ui.close_dialog("delete");
                }
                if ui.button(tr("キャンセル")).clicked() {
                    ui.close_dialog("delete");
                }
            });
        });
    }
}
