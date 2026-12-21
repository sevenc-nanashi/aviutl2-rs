use super::{
    Action, NAME, Settings,
    search::{self, Entry, Hit},
};
use aviutl2::{
    AnyResult,
    config::translate as tr,
    generic::{Effect, EffectType},
};
use aviutl2_cpui::cpui::{self, IconName as Icon, Style, Ui};
use nucleo_matcher::Matcher;
use std::{borrow::Cow, sync::mpsc::Receiver};
use unicode_segmentation::UnicodeSegmentation;

pub struct Search {
    updates: Receiver<AnyResult<Vec<Entry>>>,
    entries: Option<AnyResult<Vec<Entry>>>,
    settings: Settings,
    query: String,
    last_query: String,
    matcher: Matcher,
    hits: Vec<Hit>,
    hovered: Option<usize>,
    error: Option<String>,
}

impl Search {
    pub fn new(updates: Receiver<AnyResult<Vec<Entry>>>, settings: Settings) -> Self {
        Self {
            updates,
            settings,
            entries: None,
            query: String::new(),
            last_query: String::new(),
            matcher: Matcher::new(nucleo_matcher::Config::DEFAULT),
            hits: Vec::new(),
            hovered: None,
            error: None,
        }
    }

    fn results(&mut self, ui: &mut Ui<'_>) {
        let mut changed = false;
        for update in self.updates.try_iter() {
            self.entries = Some(update);
            changed = true;
        }
        let entries = match &self.entries {
            None => {
                ui.text(tr("エフェクト情報を読み込み中..."));
                return;
            }
            Some(Err(err)) => {
                ui.text(format_args!(
                    "{} {err}",
                    tr("エフェクトの読み込みに失敗しました。")
                ));
                return;
            }
            Some(Ok(entries)) => entries,
        };
        ui.text(
            tr("登録されているエフェクト数: {count}")
                .replace("{count}", &entries.len().to_string()),
        );
        ui.row().w_fill().gap(4).children(|ui| {
            let input = ui
                .text_input(&mut self.query)
                .placeholder(tr("検索..."))
                .w_fill()
                .response();
            let clear = icon_button(ui, Icon::Close, tr("クリア"));
            if clear {
                self.query.clear();
            }
            let mut query = Cow::Borrowed(&self.query);
            if !clear
                && let Some(ime) = ui.ime_on(&input)
                && !ime.preedit().is_empty()
            {
                let range = ui.text_selection(&input).unwrap().range();
                query.to_mut().replace_range(range, ime.preedit());
            }
            if *query != self.last_query {
                self.last_query = query.into_owned();
                changed = true;
            }
        });
        if changed {
            self.hits = search::search(entries, self.last_query.trim(), &mut self.matcher);
            self.hovered = None;
        }
        if self.hits.is_empty() {
            ui.text(tr("一致するエフェクトが見つかりませんでした。"));
            return;
        }
        let mut hovered = None;
        let list = ui
            .list(self.hits.len())
            .row_height(56)
            .fill()
            .scrollbar_gutter()
            .row_key(|i| self.hits[i].index)
            .show(|ui, row| {
                let hit = &self.hits[row];
                let entry = &entries[hit.index];
                let theme = ui.theme();
                let style = Style::row()
                    .w_fill()
                    .h(52)
                    .items_center()
                    .gap(6)
                    .px(6)
                    .rounded(4)
                    .bg(theme.surface);
                let (action, card) = ui
                    .container(style)
                    .hover(|s| s.bg(theme.muted))
                    .children_with_response(|ui| {
                        let (icon, kind) = effect_icon(&entry.effect);
                        ui.icon(icon).tooltip(tr(kind));
                        ui.column().w_fill().children(|ui| {
                            highlighted(ui, &entry.name, &hit.name, false);
                            if entry.label.is_empty() {
                                highlighted(ui, &tr("（なし）"), &[], true);
                            } else {
                                highlighted(ui, &entry.label, &hit.label, true);
                            }
                        });
                        if self.hovered == Some(hit.index)
                            && entry.effect.effect_type == EffectType::Filter
                        {
                            for (action, icon) in [
                                (Action::FilterObject, Icon::Layers),
                                (Action::Focused, Icon::Plus),
                                (Action::Object, Icon::FilePlus),
                            ] {
                                if action == Action::FilterObject && !entry.effect.flag.as_filter {
                                    continue;
                                }
                                if icon_button(ui, icon, action.label()) {
                                    return Some(action);
                                }
                            }
                        }
                        None
                    });
                if card.hovered() {
                    hovered = Some(hit.index);
                    ui.set_cursor(cpui::CursorIcon::Pointer);
                }
                if let Some(action) =
                    action.or_else(|| card.clicked().then(|| self.settings.click()))
                {
                    self.error = action
                        .apply(&entry.effect)
                        .err()
                        .map(|err| format!("{} {err}", tr("追加に失敗しました。")));
                }
            });
        if changed {
            ui.scroll_to_row(&list, 0);
        }
        if self.hovered != hovered {
            self.hovered = hovered;
            ui.request_repaint();
        }
    }
}

impl cpui::App for Search {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let previous = self.settings;
        ui.container(Style::column().fill().p(8).gap(6))
            .children(|ui| {
                if self.settings.collapsed {
                    let theme = ui.theme();
                    let (_, expand) = ui
                        .container(Style::row().w_fill().h(8).rounded(4).bg(theme.muted))
                        .hover(|s| s.bg(theme.accent))
                        .children_with_response(|_| {});
                    ui.tooltip(&expand, tr("ヘッダーを展開"));
                    if expand.hovered() {
                        ui.set_cursor(cpui::CursorIcon::Pointer);
                    }
                    if expand.clicked() {
                        self.settings.collapsed = false;
                    }
                } else {
                    ui.row().w_fill().items_center().gap(4).children(|ui| {
                        ui.text(NAME).font_bold().w_fill().truncate();
                        if icon_button(ui, Icon::ChevronUp, tr("ヘッダーを折りたたむ")) {
                            self.settings.collapsed = true;
                        }
                        if icon_button(ui, Icon::Settings, tr("クリック動作の設定")) {
                            ui.open_dialog("settings");
                        }
                        if icon_button(ui, Icon::Info, tr("プラグイン情報")) {
                            ui.open_dialog("info");
                        }
                    });
                }
                if let Some(error) = &self.error {
                    ui.text(error);
                }
                self.results(ui);
            });
        dialogs(ui, &mut self.settings);
        if previous != self.settings {
            self.error = self
                .settings
                .save()
                .err()
                .map(|err| format!("{} {err}", tr("設定の保存に失敗しました。")));
        }
    }
}

fn icon_button(ui: &mut Ui<'_>, icon: Icon, label: String) -> bool {
    ui.button(&label)
        .icon(icon)
        .icon_only()
        .small()
        .ghost()
        .tooltip(label)
        .clicked()
}

fn highlighted(ui: &mut Ui<'_>, text: &str, indices: &[u32], small: bool) {
    let theme = ui.theme();
    let line = ui
        .rich_text::<()>(|runs| {
            // CPUI groups adjacent same-font CJK runs. Keep each match in its own font run.
            let mut start = 0;
            let mut graphemes = text.grapheme_indices(true).enumerate();
            for group in indices.chunk_by(|a, b| *a + 1 == *b) {
                let (_, (offset, first)) =
                    graphemes.find(|(i, _)| *i == group[0] as usize).unwrap();
                if offset > start {
                    runs.text(&text[start..offset]);
                }
                start = offset + first.len();
                for _ in &group[1..] {
                    start += graphemes.next().unwrap().1.1.len();
                }
                runs.bold(&text[offset..start])
                    .bg(theme.accent)
                    .text_color(theme.accent_foreground);
            }
            if start < text.len() {
                runs.text(&text[start..]);
            }
        })
        .w_fill()
        .truncate();
    if small {
        line.text_size(12).text_color(theme.muted_foreground);
    }
}

fn dialogs(ui: &mut Ui<'_>, settings: &mut Settings) {
    ui.dialog("settings")
        .title(tr("クリック動作の設定"))
        .children(|ui| {
            ui.text(tr("フィルタ効果クリック時の動作を割り当てます。"));
            let actions =
                [Action::Focused, Action::Object, Action::FilterObject].map(|a| (a, a.label()));
            for (label, current) in [
                ("通常クリック", &mut settings.normal),
                ("Shift+クリック", &mut settings.shift),
                ("Alt+クリック", &mut settings.alt),
                ("Ctrl+クリック", &mut settings.ctrl),
            ] {
                ui.row().w_fill().items_center().gap(4).children(|ui| {
                    ui.text(tr(label));
                    ui.select(current, &actions).w_fill();
                });
            }
            ui.text(tr(
                "非対応の効果はフィルタ効果オブジェクトとして追加します。",
            ));
            if ui.button(tr("閉じる")).clicked() {
                ui.close_dialog("settings");
            }
        });
    ui.dialog("info").title(NAME).children(|ui| {
        ui.text(tr("バージョン: {version}").replace("{version}", env!("CARGO_PKG_VERSION")));
        ui.text(tr("オブジェクト・エフェクトを検索するプラグイン。"));
        ui.text(tr("開発者:"));
        link(ui, "Nanashi.", "https://sevenc7c.com");
        ui.text(tr("ソースコード:"));
        link(
            ui,
            "sevenc-nanashi/aviutl2-rs",
            "https://github.com/sevenc-nanashi/aviutl2-rs",
        );
        link(
            ui,
            "examples/scripts-search-plugin",
            "https://github.com/sevenc-nanashi/aviutl2-rs/tree/HEAD/examples/scripts-search-plugin",
        );
        if ui.button(tr("閉じる")).clicked() {
            ui.close_dialog("info");
        }
    });
}

fn link(ui: &mut Ui<'_>, text: &str, url: &str) {
    if ui
        .button(text)
        .ghost()
        .icon_end(Icon::ExternalLink)
        .tooltip(url)
        .clicked()
        && let Err(err) = open::that(url)
    {
        aviutl2::tracing::error!("{err}");
    }
}

fn effect_icon(effect: &Effect) -> (Icon, &'static str) {
    let flags = &effect.flag;
    match effect.effect_type {
        EffectType::Input => match (flags.video, flags.audio) {
            (true, true) => (Icon::Film, "入力（映像・音声）"),
            (true, false) => (Icon::FileVideo, "入力（映像）"),
            (false, true) => (Icon::FileAudio, "入力（音声）"),
            _ => (Icon::File, "入力"),
        },
        EffectType::Filter if flags.camera => (Icon::Camera, "カメラ効果"),
        EffectType::Filter => match (flags.video, flags.audio) {
            (true, true) => (Icon::Palette, "フィルタ（映像・音声）"),
            (true, false) => (Icon::Brush, "フィルタ（映像）"),
            (false, true) => (Icon::Volume, "フィルタ（音声）"),
            _ => (Icon::Settings, "フィルタ"),
        },
        EffectType::SceneChange => (Icon::ArrowLeftRight, "シーンチェンジ"),
        EffectType::Control => (Icon::Layers, "オブジェクト制御"),
        EffectType::Output => (Icon::LogOut, "出力"),
    }
}
