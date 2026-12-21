# aviutl2-cpui

AviUtl2 の汎用プラグインのウィンドウに [`cpui::App`](https://docs.rs/cpui/latest/cpui/trait.App.html) を描画するクレート。

## 使い方

1. `GenericPlugin::new` で `CpuiWindow::new(name, create)` を呼び、戻り値をプラグインのフィールドに保持します。専用スレッドで `create` を実行し、`cpui::App` を構築します。
2. `GenericPlugin::register` で `registry.register_window_client(name, &self.window)` にウィンドウの参照を渡します。
3. プラグイン側で表示内容を変更したら `self.window.request_repaint()` で再描画を要求します。

初期配色には `aviutl2_theme()`、表示倍率にはウィンドウの DPI を使います。AviUtl2 の表示倍率を適用するには、`register` 完了後に `edit.is_ready()` を確認してから `self.window.apply_dpi(&edit)` を呼んでください。

## 入力と制限事項

- 右クリックで親ウィンドウのメニューを表示します。
- テキスト入力欄にフォーカスがないときは、キー入力を親ウィンドウにも転送します。
- CPUI の追加ウィンドウとファイルダイアログには対応していません。
