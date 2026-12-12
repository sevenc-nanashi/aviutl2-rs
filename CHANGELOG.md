# 変更履歴

## Unreleased

（なし）

### デモプラグイン

（なし）

## [0.58.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.58.0)

- **Breaking**: 最小サポートを2.1.22に引き上げ

### デモプラグイン

（なし）

## [0.57.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.57.0)

- **Breaking**: 最小サポートを2.1.21に引き上げ
- **Breaking**: `exec_effect`のparamの型を`&str`に固定

### デモプラグイン

（なし）

## [0.56.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.56.0)

- **Breaking**: 最小サポートを2.1.20に引き上げ
- **Breaking**: アンカー関連のAPIを更新

### デモプラグイン

（なし）

## [0.55.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.55.0)

- **Breaking**: 最小サポートを2.1.19に引き上げ

### デモプラグイン

（なし）

## [0.54.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.54.0)

- **Breaking**: 最小サポートを2.1.18aに引き上げ

### デモプラグイン

（なし）

## [0.53.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.53.0)

- **Breaking**: 最小サポートを2.1.17に引き上げ

### デモプラグイン

（なし）

## [0.52.1](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.52.1)

- **Breaking**: `#[hide]`の条件をグループ内の項目と付属セパレーターにも適用するように変更（`$group_only`、`$field_only`で無効化可能）
- `#[hide]`をグループと単独のセパレーターに指定できるように変更

### デモプラグイン

（なし）

## [0.52.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.52.0)

- **Breaking**: 最小サポートを2.1.16に引き上げ
- **Breaking**: `FilterPluginTable`、`SceneInfo`、`ObjectInfo`の`flags`フィールドを`flag`に変更
- **Breaking**: `FilterPluginFlags`、`SceneInfoFlags`、`ObjectInfoFlags`をそれぞれ`FilterPluginFlag`、`SceneInfoFlag`、`ObjectInfoFlag`に変更

### デモプラグイン

（なし）

## [0.51.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.51.0)

- **Breaking**: 最小サポートを2.1.15に引き上げ
- **Breaking**: COMオブジェクトを返す関数の戻り値をwindows-rsのCOMオブジェクトから`*mut IObject`に変更

### デモプラグイン

（なし）

## [0.50.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.50.0)

- **Breaking**: 最小サポートを2.1.14に引き上げ

### デモプラグイン

（なし）

## [0.49.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.49.0)

- **Breaking**: 最小サポートを2.1.13に引き上げ
- **Breaking**: 依存関係を更新
- chore: DPI関連を改善

### デモプラグイン

（なし）

## [0.48.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.48.0)

- **Breaking**: 最小サポートを2.1.11に引き上げ
- **Breaking**: SDKから受け取る情報用structに`#[non_exhaustive]`を追加

### デモプラグイン

（なし）

## [0.47.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.47.0)

- **Breaking**: 最小サポートを2.1.10に引き上げ
- **Breaking**: macros(`filter_config_items`): `"indeterminate"`を`$indeterminate`に変更
- **Breaking**: filter: `FilterConfigItem::Button`のコールバックの引数を変更

### デモプラグイン

（なし）

## [0.46.1](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.46.1)

- **Breaking**: 最小サポートを2.1.8に引き上げ
- **Breaking**: `get_object_track_info`、`get_effect_track_info`の移動無し時の挙動を変更
  - `TrackInfo`の`mode`は`String`から`Option<String>`に変更しました。
  - `get_object_track_info`、`get_effect_track_info`は`Option<TrackInfo>`を返していましたが、
    常に`TrackInfo`を返すように変更しました。
  - 移動無しの場合は`TrackInfo.mode`が`None`になります。
- BI_RGBの画像のストライドを正しく計算するように修正

### デモプラグイン

（なし）

## 0.46.0

（公開が失敗したためスキップ）

## [0.45.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.45.0)

- **Breaking**: 最小サポートを2.1.7aに引き上げ
- **Breaking**: 依存関係を更新
- **Breaking**: filter: `FilterConfigItem::Checkbox`を`FilterConfigItem::Check`に改名（SDKに合わせる）
- eframe: レンダラーをglowに変更
  - wgpuだと一部環境で動かなくなったのでglowに戻しました。クラッシュはまだ調査中...
- bitflags系にビット演算のトレイトを実装

### デモプラグイン

（なし）

## [0.44.2](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.44.2)

- eframe: レンダラーをwgpuに変更
  - 今までglow（OpenGL）でしたが、ファイナライズの関係でwgpuに変更しました。

### デモプラグイン

（なし）

## [0.44.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.44.0)

- **Breaking**: 最小サポートを2.1.5に引き上げ
- **Breaking**: generic: `EditHandle::get_effect_item_group_names`を`EditHandle::get_effect_item_group_names`と`EditHandle::get_effect_item_group_index`に分割
- module: `get_param_userdata`を追加
- `try_into`が一意に定まらないときのコンパイルエラーを修正

### デモプラグイン

（なし）

## [0.43.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.43.0)

- **Breaking**: 最小サポートを2.1.4に引き上げ
- **Breaking**: filter: 画像リソースをImageResourceに統合
- **Breaking**: generic: `EditInfo.select_range_start`・`EditInfo.select_range_end`を`EditInfo.select_range`に統合
- **Breaking**: generic: `EditInfo.display_frame_start`、`EditInfo.display_frame_num`を`EditInfo.display_frame`に統合
- **Breaking**: generic: `EditInfo.display_layer_start`、`EditInfo.display_layer_num`を`EditInfo.display_layer`に統合
- **Breaking**: generic: EditInfoからCopyを削除
- eframe: eguiのデフォルトの保存先のフォルダをPluginフォルダの横に移動
  - 自動的に移動するので、ユーザーが手動で移動する必要はありません。

### デモプラグイン

（なし）

## [0.42.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.42.0)

- **Breaking**: 最小サポートを2.1.3に引き上げ
- **Breaking**: filter: `get_output_image_param`の`ObjectHandle`を`Option<ObjectHandle>`に変更
- **Breaking**: module: パラメーター取得関連を`Result<T, GetParamError>`に変更
- module: テーブルの整数を任意の数値型として取得するAPIを追加
- module: 数値の配列・連想配列を`i32`・`f64`以外にも対応
- filter: FilterAudioProcのレシーバを`&self`にする

### デモプラグイン

- scripts-search: フィルタ追加APIを使うようにする

## [0.41.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.41.0)

- **Breaking**: generic: 最小サポートを2.1.2に引き上げ
- **Breaking**: generic: `ReadSection::get_object_section_frame`の戻り値を`EditSectionResult<usize>`に
- **Breaking**: filter: トレイトに`Userdata`型を追加
- **Breaking**: filter: FilterVideoProc・FilterAudioProcに`Userdata`ジェネリクスを追加
- input: 高速なAPIを追加
- generic: ReadSectionProviderをpubにする
- eframe: フォント読み込みで大文字小文字違いを許容するようにする
- eframe: Yu Gothic UIを常に読み込むようにする

### デモプラグイン

（なし）

## [0.40.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.40.0)

- **Breaking**: generic: 最小サポートを2.1.1に引き上げ
- **Breaking**: generic: `ProjectFile::get_path`も戻り値が正しくNoneになるように
- **Breaking**: generic: `EditSection::focus_object`を`EditSection::set_focus_object`に改名
- **Breaking**: generic: `EditSection::set_focus_object`の引数を`Option<ObjectHandle>`に変更
- generic: 複数の種類のメニューを登録できるようにする
- alias: iter_subtables_as_array_mutを追加

### デモプラグイン

（なし）

## [0.39.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.39.0)

- **Breaking**: 最小サポートを2.1.0に引き上げ
- **Breaking**: 依存関係を更新
- eframe: 終了処理を改善
- generic: `ReadSection::get_object_section_ranges`を追加
- generic: serdeのシリアライズにzlib-rsを使用するように変更
- generic: `EffectHandle`にSend・Syncを実装

> [!IMPORTANT]
> aviutl2-eframeの終了周りの処理が大幅に改善されました。
> aviutl2-eframeを使っている場合はアップデートを強く推奨します。

### デモプラグイン

（なし）

## [0.38.2](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.38.2)

- common: `AviUtl2Version`を2.0.54以上のバージョンに対応

> [!NOTE]
> [aviutl2-rsは2026/07/08で一周年になります！](https://github.com/sevenc-nanashi/aviutl2-rs/commit/f69525646dceac72b02e1053e733527338083c2f)

### デモプラグイン

（なし）

## [0.38.1](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.38.1)

（なし）

### デモプラグイン

- image-rs-input: 透明度周りの処理を修正

## [0.38.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.38.0)

- **Breaking**: 最小サポートをbeta53aに引き上げ

### デモプラグイン

- metronome: 自動でBPMが更新されるように

## [0.37.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.37.0)

- **Breaking**: generic: `GenericPlugin::on_change_scene`を無効化（詳細についてはcrates/aviutl2/src/generic/binding/mod.rsのコメントを参照してください）
- **Breaking**: generic: `HostAppHandle::register_xxx_handler`系のコールバックを`extern "C" fn`ではなく`Fn`に変更

### デモプラグイン

（なし）

## [0.36.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.36.0)

- **Breaking**: 最小サポートをbeta53に引き上げ
- **Breaking**: module: パラメーター取得系の関数を`Option`から`Result<T, GetParamError>`にする
  - Note: `#[aviutl2::module::functions]`を使っていて、かつ`#[direct]`を使用していない場合は追従は不要です。
- **Breaking**: generic: `EditInfo`のBPMグリッド系のフィールドを削除
- **Breaking**: generic: `EditSection`の単一BPMグリッド系のメソッドを削除
- **Breaking**: alias: `TrackItem`を削除（正しいパースができなくなったため）

### デモプラグイン

- metronome-plugin: 複数BPMグリッドに対応

## [0.35.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.35.0)

- **Breaking**: 最小サポートをbeta52に引き上げ
- **Breaking**: `FilterProcVideo::get_font` を削除し、`EditSection::get_font` に移動
- **Breaking**: `ScriptModuleReturnValue`からCloneを削除

### デモプラグイン

- regex-moduleを追加

## [0.34.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.34.0)

- **Breaking**: get_language_textの戻り値をStringに変更
- **Breaking**: 最小サポートをbeta51に引き上げ

### デモプラグイン

（なし）

## [0.33.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.33.0)

- **Breaking**: 最小サポートをbeta50に引き上げ

### デモプラグイン

- metronome-plugin: 0:00以外においたときに壊れるのを修正
- equalizer-filter: バイパスをchecksectionとして追加

## [0.32.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.32.0)

- **Breaking**: 最小サポートをbeta49に引き上げ

### デモプラグイン

（なし）

## [0.31.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.31.0)

- **Breaking**: 最小サポートをbeta48に引き上げ

### デモプラグイン

（なし）

## [0.30.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.30.0)

- **Breaking**: 最小サポートをbeta47に引き上げ
- module: `ReadSection`を`#[aviutl2::module::functions]`で受け取れるように
- eframe: eguiのデフォルトフォントを同梱するように（feature flagによって制御できます）

### デモプラグイン

（なし）

## [0.29.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.29.0)

- **Breaking**: 最小サポートをbeta46に引き上げ
- **Breaking**: `From<*mut aviutl2_sys::module2::SCRIPT_MODULE_PARAM> for ScriptModuleCallHandle`を削除
- **Breaking**: 依存を更新
- eframe: FontDefinitionsを作る関数を追加

### デモプラグイン

- フォントをAviUtl2で指定されているものに変更

## [0.28.1](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.28.1)

- alias: テーブル名で改行を許可

### デモプラグイン

- scripts-search-plugin: [エイプリルゴシック](https://booth.pm/ja/items/6764171)によってプラグインが起動できなくなるのを修正

## [0.28.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.28.0)

- **Breaking**: 最小サポートをbeta45に引き上げ

### デモプラグイン

- ffmpeg-output: 設定をプロジェクト内に保存するように

## [0.27.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.27.0)

- **Breaking**: 最小サポートをbeta44に引き上げ
- **Breaking**: `aviutl2::filter::FilterPluginFlags`の`as_object`を`input`、`as_filter`を`filter`に改名
- generic: `ObjectLayerFrame::frame_range`、`ObjectLayerFrame::frame_range_inclusive`を追加
- generic: `EditSectionLayersIterator`に`DoubleEndedIterator`を実装
- generic: `EditSectionObjectCaller`に`Deref<Target=ObjectHandle>`を実装
- generic: `ReadSection`に`get_object_alias_parsed`を追加

### デモプラグイン

- image-rs-input: JPEG XLに対応

## [0.26.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.26.0)

- **Breaking**: 最小サポートをbeta43bに引き上げ
- generic: EffectFlag::cameraを追加

### デモプラグイン

（なし）

## [0.25.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.25.0)

- **Breaking**: 最小サポートをbeta43に引き上げ
- **Breaking**: generic: `Other`を削除し、スキップまたは呼び出し側のエラーとして扱うように
  - **Breaking**: その影響で、`EditHandle::get_edit_state`の戻り値をResultに変更

### デモプラグイン

- scripts-search-plugin: メディア出力・オブジェクト制御を追加

## [0.24.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.24.0)

- **Breaking**: 最小サポートをbeta42に引き上げ
- **Breaking**: EditSectionObjectCaller、EditSectionLayerCallerに型引数を追加
- filter: ObjectInfo.is_filter_objectを追加
- generic: ReadSectionを追加

### デモプラグイン

（なし）

## [0.23.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.23.0)

- **Breaking**: 最小サポートをbeta41aに引き上げ
- **Breaking**: generic: `&ObjectHandle`を`ObjectHandle`に変更
- module: FromScriptModuleParamTableを実装する型を追加
- traitの型をRust Analyzerが扱いやすくなるように変更

### デモプラグイン

- restart-shortcut-plugin: 削除（逆輸入されたため）
- scripts-search-plugin: ライトテーマでの表示を修正

## [0.22.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.22.0)

- **Breaking**: 最小サポートをbeta39に引き上げ
- **Breaking**: 依存関係を更新
- **Breaking**: filter: stepを10^-nなら何でも指定できるように（その影響により、シグネチャを変更）
- **Breaking**: eframe: newを非同期に
- filter: filter_config_itemsに`salt = "..."`属性を追加
- module: push_result_table_boolean、push_result_array_boolean、get_param_table_booleanを追加

### デモプラグイン

- scripts-search-plugin: クリアボタンを追加

## [0.21.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.21.0)

- **Breaking**: 最小サポートをbeta36に引き上げ
- generic: file_drop_handlerを追加

### デモプラグイン

（なし）

## [0.20.3](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.20.3)

- output: Parsed系の画像が上下反転しているのを修正

### デモプラグイン

（なし）

## [0.20.2](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.20.2)

（なし）

### デモプラグイン

- image-rs-single-output: 画像の保存に失敗することがあるのを修正

## [0.20.1](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.20.1)

- generic: `create_table`のデッドロックを修正

### デモプラグイン

（なし）

## <s>[0.20.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.20.0)</s>

- **Breaking**: 最小サポートをbeta35に引き上げ
- **Breaking**: `log`から`tracing`に移行
  - 詳細は`aviutl2::logger`モジュールのドキュメントを参照してください。
- eframe: panic時にログを吐くように
- eframe: フォーカス周りの挙動を改善

### デモプラグイン

- scripts-search-plugin: スコアの順序を修正
- scripts-search-plugin: 挙動設定を追加

## [0.19.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.19.0)

- **Breaking**: デバッグビルドでの`(Debug)`付与を削除

### デモプラグイン

（なし）

## [0.18.1](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.18.1)

- generic: `GlobalEditHandle::is_ready`を追加
- generic: `EditHandle::is_ready`を追加
- generic: `EditHandle`に`std::hash::Hash`を実装

### デモプラグイン

（なし）

## [0.18.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.18.0)

- **Breaking**: 最小バージョンをbeta34に引き上げ
- **Breaking**: `aviutl2::config::translate`の戻り値を`Result<String>`から`String`に変更
- output: `aviutl2::output::OutputType::Image`を追加
- eframe: persistence feature flagを追加
- generic: デフォルトでエラー時にビープ音を鳴らすように
- generic: `EditSection::objects_in_layer`を追加

### デモプラグイン

- image-rs-input: アルファ値周りの処理を修正
- image-rs-single-outputを追加（静止画出力）

## [0.17.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.17.0)

- **Breaking**: 最小バージョンをbeta33に引き上げ
- **Breaking**: generic: `try_get_edit_info`を削除
- generic: [beta33の変更](https://github.com/aviutl2/aviutl2_sdk_mirror/commit/c5a364cffbab058bed2b4aa8fd5c4931e3c3f817)に追従

### デモプラグイン

（なし）

## [0.16.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.16.0)

- **Breaking**: 依存関係を更新
- **Breaking**: デフォルトのエラーダイアログを削除
- **Breaking**: generic: register_menu系のコールバックをFnに変更
- **Breaking**: aviutl2-macros: `generic::menus`の引数から`&mut EditSection`を削除
- **Breaking**: aviutl2-macros: `error="alert"`を削除
- generic: `get_host_app_window`、`get_host_app_window_raw`を追加
- eframe: 終了処理を改善

### デモプラグイン

- metronome、local-alias、scripts-search: ヘッダーを折りたためるように

## [0.15.1](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.15.1)

- aviutl2-eframe: ウィンドウ作成時の挙動を改善

### デモプラグイン

（なし）

## [0.15.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.15.0)

- **Breaking**: パスを受け取る箇所で`AsRef<std::path::Path>`を使うように

### デモプラグイン

（なし）

## [0.14.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.14.0)

- **Breaking**: aviutl2の最小サポートをbeta31に引き上げ
- **Breaking**: aviutl2-eframe: `new_with_force_kill_timeout`を削除
- **Breaking**: config: `get_color_code`の戻り値をOptionに変更
- config: `get_all_color_codes`を追加

### デモプラグイン

（なし）

## [0.13.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.13.0)

- **Breaking**: aviutl2-eframe: eframeを0.33.3に更新
- **Breaking**: filter: `file`、`folder`属性の型を`Option<std::path::PathBuf>`または`std::path::PathBuf`に変更
- **Breaking**: filter: `button`属性の戻り値を`anyhow::Result<()>`に変更
- **Breaking**: generic: `SubPlugin::new`の引数を`&AviUtl2Info`に変更
- **Breaking**: `au2pkg.zip`の名前にバージョンを含めるように
- aviutl2-alias: get_tableで`.`を使うと子テーブルを辿れるように
- generic: `try_get_edit_info`、`get_effect_item_parsed`を追加
- `registered_effect_name`を追加
- package.txtを追加

### デモプラグイン

- scripts-search-plugin: エフェクトを読み込んでもマウスオーバーしないと名前が表示されなかったのを修正
- 英語翻訳を追加
- 再起動できなくなるバグを修正

## [0.12.2](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.12.2)

（なし）

### デモプラグイン

- pixelsort: 高速化
- local-alias、scripts-search: 同梱するM+を変更

## [0.12.1](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.12.1)

- **Breaking**: beta30a未満を明示的に弾くように
- **Breaking**: generic: get_effect_namesをget_effectsに変更
- module: i32・f64以外にもFromScriptModuleParamを実装
- generic: enumerate_modulesを追加
- aviutl2-eframeを追加
- config2.h相当を実装
- ログを自動で折り返すように
- デフォルトでpanicしたときにunwindするように

### デモプラグイン

- pixelsort: ソートを高速化
- Scripts Search Pluginを追加
- aviutl2-rs.au2pkg.zipを追加

## [0.11.3](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.11.3)

- module: functionsでparamsという引数名が使えなかったのを修正

### デモプラグイン

- Restart Shortcut Pluginを追加

## [0.11.2](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.11.2)

- module: ユーザーポインタを取得・返却できるように

### デモプラグイン

（なし）

## [0.11.1](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.11.1)

- **Breaking:** generic: ProjectFileのserdeの読み書きの戻り値をanyhow::Resultから変更
- generic: ProjectFileのserdeの読み書きのzstdを削除

### デモプラグイン

- local-alias: トップページが表示されないバグを修正

## [0.11.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.11.0)

- **Breaking:** APIからのResultはanyhow::Resultを使わないように変更
- **Breaking:** `odbg!`、`oprintln!`を削除
- **Breaking:** module: `IntoScriptModuleReturnValue` traitの返り値をanyhow::Errorから変更
- **Breaking:** module: `&[T]`、`[T]`は`Vec<T>`として返すように変更
- **Breaking:** filter: `FilterPluginTable::filter_type`、`as_object`を`FilterPluginTable::flags`に統合
- **Breaking:** filter: `#[derive(FilterConfigItems)]`を`#[aviutl2::filter::filter_config_items]`に変更
- **Breaking:** filter: `#[aviutl2::filter::filter_config_items]`の`#[path]`が`std::path::PathBuf`を受け取るように変更
- 汎用プラグインを追加
- `log`クレートで本体のログに出力できるように
- aviutl2-aliasを追加
- filter: `ObjectInfo::effect_id`、`FilterProcVideo::get_image_texture2d`、`FilterProcVideo::get_framebuffer_texture2d`を追加
- filter: `#[aviutl2::filter::filter_config_items]`に`#[data]`、`#[group]`、`#[string]`、`#[text]`、`#[folder]`属性を追加

### デモプラグイン

- binaural、equalizer: effect_idに対応
- wgpu: バグが多かったので削除

## [0.10.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.10.0)

- **Breaking:** AviUtl2Version::newの引数をu32からu8に変更
- **Breaking:** プラグイン定義に`#[aviutl2::plugin(...)]`属性を必須化
- **Breaking:** VideoFrame系を`aviutl2::output::video_frame`モジュールに移動
- スクリプトモジュールを追加

### デモプラグイン

- ユーザー名を取得するスクリプトモジュールを追加

## [0.9.6](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.9.6)

- ドキュメントのビルドが通らなかったのを修正

### デモプラグイン

- pixelsort: パフォーマンスを向上

## [0.9.5](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.9.5)

（なし）

### デモプラグイン

- binaural: 今度こそクラッシュを修正

## [0.9.4](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.9.4)

（なし）

### デモプラグイン

- binaural: クラッシュを修正

## [0.9.2](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.9.2)

- 公開手順を修正

### デモプラグイン

（なし）

## <s>[0.9.1](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.9.1)</s>

- **Breaking:** MSRVを1.90.0に
- crates.ioへの公開を同時に行うようにする

### デモプラグイン

（なし）

## <s>[0.9.0](https://github.com/sevenc-nanashi/aviutl2-rs/releases/tag/0.9.0)</s>

- **Breaking:** AviUtl2の最小サポートをbeta14に引き上げ
- **Breaking:** aviutl2-sysの共通定義をaviutl2_sys::commonに移動
- **Breaking:** `InputPlugin::new`、`OutputPlugin::new`の引数に`AvUtl2Info`を追加

- 変更履歴を追加
- フィルタプラグインを追加
- `aviutl2-macros`クレートを追加
- `aviutl2::file_filters!`マクロを追加

### デモプラグイン

- **Breaking:** 名前を`Rusty [...] (Input|Output|Filter)`に変更
