//! # aviutl2-macros
//!
//! [aviutl2-rs](https://docs.rs/aviutl2)のためのproc macroを提供するクレート。
//! 詳細は[aviutl2-rs](https://docs.rs/aviutl2)のドキュメントを参照してください。

mod filter_config_items;
mod filter_config_select_items;
mod from_script_module_param;
mod generic_menus;
mod into_script_module_return_value;
mod module_functions;
mod module_metatable;
mod plugin;
mod script_module_bridge;
mod script_module_callback;
mod utils;

/// `FilterConfigItems` を自動で実装するためのマクロ。
///
/// このマクロは他の`derive`などのマクロより先に適用する必要があります。
///
/// # Attributes
///
/// - structのフィールドはすべてちょうど1つの属性を持つ必要があります。
/// - `name`を持つ属性には`salt = "識別子"`を指定できます。内部の設定名は`識別子::名前`になり、設定画面には名前のみ表示されます。
///   - 同じ表示名の項目を区別するために使用します。省略した場合、設定名に接頭辞は付きません。
///   - `salt`は指定した属性にのみ適用されます。グループ内の項目や、同じフィールドに付けた別の属性には適用されません。
///
/// ## `track`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[track(name = "サンプル整数", range = 0..=100, default = 50, step = 1.0)]
/// int_field: i32,
/// #[track(
///     name = "サンプル小数",
///     group = "サンプルグループ",
///     range = 0.0..=1.0,
///     default = 0.5,
///     step = 0.01,
///     zero_display = "なし",
///     slider_ratio = 0.5
/// )]
/// float_field: f64,
/// # }
/// ```
///
/// - `name`: トラックバーの名前。省略した場合、フィールド名が使用されます。
/// - `range`: トラックバーの範囲。閉区間で指定します（例: `0.0..=1.0`）。
/// - `default`: トラックバーの初期値。
/// - `step`: トラックバーのステップ値。`1.0`, `0.1`, `0.01`, `0.001` のいずれかを指定します。
/// - `group`: トラックバーグループの名前。指定した場合、同じグループ名を持つトラックバーがグループ化されます。省略した場合、グループ化されません。
/// - `zero_display`: 値が0のときに表示する文字列。省略した場合、通常の0表示になります。
/// - `slider_ratio`: 設定値の範囲に対するトラックバー操作範囲の倍率。省略した場合、`1.0`になります。
///
/// - `range`、`default`は`step`で割り切れる値である必要があります。
/// - `slider_ratio`は(0.0, 1.0]の範囲の値である必要があります。
/// - 値の型はプリミティブ、厳密には`value as _`で変換可能な型である必要があります。
///
/// ## `check`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[check(name = "サンプルチェックボックス", default = true)]
/// bool_field: bool,
/// # }
/// ```
///
/// - `name`: チェックボックスの名前。省略した場合、フィールド名が使用されます。
/// - `default`: チェックボックスの初期値。
///
/// - 値の型は`bool`である必要があります。
///
/// ## `checksection`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[checksection(name = "サンプルセクションチェック", default = true)]
/// section_bool_field: bool,
/// # }
/// ```
///
/// - `name`: セクションごとのチェックボックスの名前。省略した場合、フィールド名が使用されます。
/// - `default`: セクションごとのチェックボックスの初期値。
///
/// - 値の型は`bool`である必要があります。
///
/// ## `color`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[color(name = "サンプルカラー", default = 0x48b0d5)]
/// color_field: aviutl2::filter::FilterConfigColorValue,
/// #[color(name = "サンプルカラー2", default = "#48b0d5")]
/// color_field2: aviutl2::filter::FilterConfigColorValue,
/// #[color(name = "サンプルカラー3", default = (72, 176, 213))]
/// color_field3: aviutl2::filter::FilterConfigColorValue,
/// #[color(default = None, use_alpha_channel = true, use_undefined = true)]
/// color_field4: Option<aviutl2::filter::FilterConfigColorValue>,
/// # }
/// ```
///
/// - `name`: 色選択の名前。省略した場合、フィールド名が使用されます。
/// - `default`: 色の初期値。
///   - アルファ値を使用しない場合は以下のフォーマットで指定できます：
///     - `0xRRGGBB`形式の整数。
///     - `"#RRGGBB"`形式の文字列。
///     - `(R, G, B)`形式のタプル。
///   - アルファ値を使用する場合は以下のフォーマットで指定できます：
///     - `0xAARRGGBB`形式の整数。
///     - `"#RRGGBB"`形式、あるいは`"#AARRGGBB"`形式の文字列。
///     - `(R, G, B)`形式、あるいは`(R, G, B, A)`形式のタプル。
/// - `use_undefined`: 未定義色を使用するかどうか。省略した場合、`false`になります。
///   - `true`の場合、`default`は`None`を指定することができます。
/// - `use_alpha_channel`: アルファ値を使用するかどうか。省略した場合、`false`になります。
///
/// - `use_undefined = false`の場合、値の型は`From<aviutl2::filter::FilterConfigColorValue>`を実装している必要があります。
/// - `use_undefined = true`の場合は`From<Option<aviutl2::filter::FilterConfigColorValue>>`を実装している必要があります。
///
/// ## `color_list`
///
/// ```rust
/// use aviutl2::filter::{FilterConfigColorListValue, RgbaPixel};
///
/// fn default_colors() -> Vec<FilterConfigColorListValue> {
///     vec![FilterConfigColorListValue {
///         color: Some(RgbaPixel { r: 72, g: 176, b: 213, a: 255 }),
///         position: 0,
///     }]
/// }
///
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[color_list(
///     name = "基準色|中間色",
///     max_count = 8,
///     default = default_colors,
///     use_position = true,
///     use_alpha_channel = true
/// )]
/// colors: Vec<aviutl2::filter::FilterConfigColorListValue>,
/// # }
/// ```
///
/// - `name`: 設定名。`|`区切りで各色の名前を指定できます。省略時はフィールド名になります。
/// - `max_count`: 最大色数。1以上、`i32::MAX`以下の整数リテラルが必要です。
/// - `default`: 引数なしの関数。戻り値は`Vec<FilterConfigColorListValue>`に変換できる必要があります。
///   色数は`max_count`以下である必要があります。
/// - `use_undefined`、`use_position`、`fixed_color_num`、`use_alpha_channel`:
///   未指定・位置・色数固定・アルファ値をそれぞれ有効にします。省略時はすべて`false`です。
/// - 値の型は`From<Vec<aviutl2::filter::FilterConfigColorListValue>>`を実装している必要があります。
///
/// ## `select`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[select(
///     name = "サンプルセレクトボックス",
///     items = ["オプション1", "オプション2", "オプション3"],
///     default = 0
/// )]
/// select_field: usize,
/// # }
/// ```
///
/// ```rust
/// #[derive(aviutl2::filter::FilterConfigSelectItems)]
/// enum MySelectItem {
///    #[item(name = "Hoge")]
///    Hoge,
///    #[item(name = "Fuga")]
///    Fuga,
/// }
///
/// #[aviutl2_macros::filter_config_items]
/// struct MyConfig {
///     #[select(
///         name = "サンプルセレクトボックス",
///         items = MySelectItem,
///         default = MySelectItem::Hoge
///     )]
///     select_field: MySelectItem,
/// }
/// ```
///
/// - `name`: セレクトボックスの名前。省略した場合、フィールド名が使用されます。
/// - `items`: セレクトボックスの項目のリスト、または`aviutl2::filter::FilterConfigSelectItems`を実装したenumの名前。
/// - `default`: セレクトボックスの初期値。`items`のインデックス、またはenumのVariantを指定します。
///
/// - 値の型は`default`が`items`のインデックスの場合は`usize`、
///   `default`がenumのVariantの場合はそのenumである必要があります。
///
/// ## `font`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[font(name = "フォント", default = "MS UI Gothic")]
/// font: String,
/// # }
/// ```
///
/// - `name`: 項目名。省略した場合、フィールド名が使用されます。
/// - `default`: フォント名の初期値。省略した場合、空文字列になります。
/// - フィールドの型は`String`である必要があります。
///
/// ## `figure`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[figure(name = "図形", default = "三角形")]
/// figure: String,
/// # }
/// ```
///
/// - `name`: 項目名。省略した場合、フィールド名が使用されます。
/// - `default`: 図形名の初期値。省略した場合、空文字列になります。
/// - フィールドの型は`String`である必要があります。
///
/// ## `string`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[string(name = "サンプル文字列", default = "初期値")]
/// string_field: String,
/// # }
/// ```
///
/// - `name`: 文字列項目の名前。省略した場合、フィールド名が使用されます。
/// - `default`: 文字列の初期値。省略した場合、空文字列になります。
///
/// - 値の型は`String`である必要があります。
///
/// ## `text`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[text(name = "サンプルテキスト", default = "複数行テキスト")]
/// text_field: String,
/// # }
/// ```
///
/// - `name`: テキスト項目の名前。省略した場合、フィールド名が使用されます。
/// - `default`: テキストの初期値。省略した場合、空文字列になります。
///
/// - 値の型は`String`である必要があります。
///
/// ## `file`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[file(name = "サンプルファイル", filters = {
///     "テキストファイル" => ["txt"],
///     "すべてのファイル" => []
/// })]
/// file_field: std::path::PathBuf,
/// #[file(name = "オプションファイル", filters = {
///     "テキストファイル" => ["txt"],
/// })]
/// optional_file_field: Option<std::path::PathBuf>,
/// # }
/// ```
///
/// - `name`: ファイル選択の名前。省略した場合、フィールド名が使用されます。
/// - `filters`: ファイルフィルタのリスト。キーがフィルタ名、値が拡張子のリストです。
/// - `default`: ファイルの初期値。省略した場合、空文字列または`None`になります。
///
/// - 値の型は`std::path::PathBuf`または`Option<std::path::PathBuf>`である必要があります。
///
/// ## `folder`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[folder(name = "サンプルフォルダ", default = "C:\\\\")]
/// folder_field: std::path::PathBuf,
/// #[folder(name = "オプションフォルダ")]
/// optional_folder_field: Option<std::path::PathBuf>,
/// # }
/// ```
///
/// - `name`: フォルダ選択の名前。省略した場合、フィールド名が使用されます。
/// - `default`: フォルダの初期値。省略した場合、空文字列または`None`になります。
///
/// - 値の型は`std::path::PathBuf`または`Option<std::path::PathBuf>`である必要があります。
///
/// ## `data`
///
/// ```rust
/// # use aviutl2::filter::{FilterConfigDataHandle, VariableLengthFilterConfigDataHandle};
/// # #[derive(Debug, Default, Clone, Copy)]
/// # struct MyData {
/// #    value: i32,
/// # }
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[data(name = "サンプル固定長データ", default = MyData { value: 0 })]
/// data_field: FilterConfigDataHandle<MyData>,
/// #[data(name = "サンプル可変長データ")]
/// variable_data_field: VariableLengthFilterConfigDataHandle,
/// # }
/// ```
///
/// - `name`: データの名前。省略した場合、フィールド名が使用されます。
/// - `default`: データの初期値。省略した場合、`Default::default()`が使用されます。
///
/// - 値の型は`aviutl2::filter::FilterConfigDataHandle<T>`または
///   `aviutl2::filter::VariableLengthFilterConfigDataHandle`である必要があります。
///
/// ## `group`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[group(name = "サンプルグループ", opened = true)]
/// group: group! {
///     // ...
/// #   #[check(name = "フィールド", default = false)]
/// #   field: bool,
/// },
/// # }
/// ```
///
/// グループとしてフィールドをまとめます。
///
/// - `name`: グループの名前。省略した場合、フィールド名が使用されます。
/// - `opened`: グループが初期状態で開いているかどうか。省略した場合、`true`になります。
///
/// - 型には`group! { ... }`と記述する必要があります。
///   - `group! { ... }`の中には他のフィールドを同様に記述します。
/// - このフィールドは構造体としては削除されます。
///
/// ## `separator`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[separator(name = "サンプルセパレーター")]
/// separator: (),
/// #[separator(name = "サンプルセパレーター2")]
/// #[track(name = "サンプル整数", range = 0..=100, default = 50, step = 1.0)]
/// separator_with_field: i32,
/// # }
/// ```
///
/// セパレーターを挿入します。
///
/// - `name`: セパレーターの名前。省略した場合、フィールド名が使用されます。
///
/// - `separator`属性は複数指定することができます。
/// - この属性のみが指定されているフィールドは構造体としては削除されます。
/// - この属性と他の属性が同時に指定されているフィールドは、このフィールドの上にセパレーターが挿入されます。
///
/// ## `button`
///
/// ```rust
/// # fn on_button_pressed(
/// #     _edit_section: &mut aviutl2::generic::EditSection,
/// #     _object: aviutl2::generic::ObjectHandle,
/// #     _effect: String,
/// #     _index: usize,
/// #     _item: String,
/// # ) -> aviutl2::AnyResult<()>
/// # { unimplemented!() }
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[button(name = "サンプルボタン")]
/// button: on_button_pressed,
/// # }
/// ```
///
/// `aviutl2::filter::FilterConfigItem::Button`を挿入します。
///
/// - `name`: ボタンの名前。省略した場合、フィールド名が使用されます。
/// - `error`: エラー発生時のハンドリング方法を指定します。`"log"`、`"log_only"`、`"ignore"`のいずれかを指定します。
///   省略した場合は`"log"`になります。
/// - `unwind`: panicを捕捉するかどうかを指定します。省略した場合は`true`になります。
/// - 型には関数名を指定します。また、関数名とフィールド名が同じ場合は`fn()`と省略できます。
/// - 関数のシグネチャは以下のようになります。
///
/// ```rust
/// fn on_button_pressed(
///     edit_section: &mut aviutl2::generic::EditSection,
///     object: aviutl2::generic::ObjectHandle,
///     effect: String,
///     index: usize,
///     item: String,
/// ) -> aviutl2::AnyResult<()>
/// # { unimplemented!() }
/// ```
///
/// - このフィールドは構造体としては削除されます。
///
/// ## `hide`
///
/// ```rust
/// # #[aviutl2_macros::filter_config_items]
/// # struct S {
/// #[check(name = "サンプルチェックボックス", default = true)]
/// sample_checkbox: bool,
/// #[hide(sample_checkbox == false)]
/// #[track(name = "サンプル整数", range = 0..=100, default = 50, step = 1.0)]
/// hide_field: i32,
///
/// #[hide(!sample_checkbox)]
/// #[hide($filter)]
/// #[check(name = "サンプルチェックボックス2", default = true)]
/// sample_checkbox2: bool,
///
/// #[checksection(name = "サンプルチェックボックス3", default = true)]
/// sample_checkbox3: bool,
/// #[hide(sample_checkbox3 == $indeterminate)]
/// #[track(name = "サンプル整数2", range = 0..=100, default = 50, step = 1.0)]
/// hide_field2: i32,
///
/// #[hide]
/// #[track(name = "サンプル整数3", range = 0..=100, default = 50, step = 1.0)]
/// hide_field3: i32,
/// # }
/// ```
///
/// 非表示条件を指定します。
///
/// - `hide`属性は複数指定することができます。
/// - `hide`属性は値を持つフィールド、グループ、単独のセパレーターに指定できます。
///   - デフォルトでは、グループに`hide`を指定した場合、グループ内のすべてのフィールドに対して同じ条件が適用されます。
///     - この挙動は`#[hide(..., $group_only)]`を指定することで無効化できます。
///   - デフォルトでは、セパレーターを持つフィールドに`hide`を指定した場合、セパレーターに対しても同じ条件が適用されます。
///     - この挙動は`#[hide(..., $field_only)]`を指定することで無効化できます。
/// - `hide`単体、あるいは上記のモディファイアのみを指定した場合、常に非表示になります。
/// - 複数指定された場合はいずれかの条件を満たすと非表示になります。
/// - 非表示条件は参照フィールド・演算子・値の組み合わせで指定します。
///   - 参照フィールドはフィールド名または特殊なキーワードを使用して指定します。
///     - 特殊なキーワードは以下の通りです：
///       - `$filter`：フィルタオブジェクトかどうかを判定し、フィルタオブジェクトの場合は`1`になります。
///       - `$input`：オブジェクトの入力項目の種別。`0`は入力項目なし、`1`は画像のみ、`2`は音声のみ、`3`は画像と音声の両方になります。
///       - `$output`：オブジェクトの出力項目の種別。`0`は出力項目なし、`1`は画像のみ、`2`は音声のみ、`3`は画像と音声の両方になります。
///     - フィールドの種類は以下のいずれかのうち一つである必要があります：
///       - `check`。値がオンの場合は`1`、オフの場合は`0`になります。
///       - `checksection`。セクションごとに変更される場合は`2`、全体で固定の場合は`check`と同様です。
///       - `select`。EnumのVariantの値になります。
///       - `file`、`folder`。設定されている場合は`1`、設定されていない場合は`0`になります。
///   - 演算子は`==`、`!=`、`>`、`<`、`>=`、`<=`のいずれかを使用します。
///     - `<=`、`>=`は内部的には`<`、`>`と`==`に展開されます。
///   - 比較値は以下のいずれかのうち一つである必要があります：
///     - `as i32`で変換可能な型。主に`bool`と`FilterConfigSelectItems`を実装したenumのVariant。
///     - `$indeterminate`。これは`2`に変換されます。
///     - `$video_only`。これは`1`に変換されます。
///     - `$audio_only`。これは`2`に変換されます。
///     - `$video_and_audio`。これは`3`に変換されます。
///   - 短縮記法として、`field`は`field != 0`、`!field`は`field == 0`に展開されます。
///
/// # Example
///
/// ```rust
/// use aviutl2::filter::{FilterConfigDataHandle, VariableLengthFilterConfigDataHandle};
///
/// #[derive(Debug, Default, Clone, Copy)]
/// struct MyData {
///    value: i32,
/// }
///
/// fn my_button_handler(
///     edit_section: &mut aviutl2::generic::EditSection,
///     object: aviutl2::generic::ObjectHandle,
///     effect: String,
///     index: usize,
///     item: String,
/// ) -> aviutl2::AnyResult<()> {
///     // ボタンが押されたときの処理
/// #   unimplemented!()
/// }
///
/// #[aviutl2_macros::filter_config_items]
/// #[derive(Debug)]
/// struct FilterConfig {
///     #[group(name = "サンプルグループ", opened = true)]
///     sample_group: group! {
///         #[track(name = "サンプル整数", range = -100..=100, default = 0, step = 1.0)]
///         sample_integer: i32,
///         #[track(name = "サンプル小数", range = -1.0..=1.0, default = 0.0, step = 0.01)]
///         sample_float: f64,
///     },
///     #[check(name = "サンプルチェックボックス", default = true)]
///     sample_checkbox: bool,
///     #[select(
///         name = "サンプルセレクトボックス",
///         items = ["オプション1", "オプション2", "オプション3"],
///         default = 0
///     )]
///     sample_select: usize,
///     #[color(name = "サンプルカラー", default = 0x48b0d5)]
///     sample_color: aviutl2::filter::FilterConfigColorValue,
///     #[file(name = "サンプルファイル", filters = {
///         "テキストファイル" => ["txt"],
///         "すべてのファイル" => [],
///     })]
///     sample_file: std::path::PathBuf,
///     #[folder(name = "サンプルフォルダ", default = "C:\\\\")]
///     sample_folder: std::path::PathBuf,
///     #[data(name = "サンプル固定長データ")]
///     sample_data: FilterConfigDataHandle<MyData>,
///     #[data(name = "サンプル可変長データ")]
///     sample_variable_data: VariableLengthFilterConfigDataHandle,
///
///     #[button(name = "サンプルボタン")]
///     on_button_pressed: my_button_handler,
/// }
/// ```
///
/// # See Also
///
/// - [`FilterConfigSelectItems`]
#[proc_macro_attribute]
pub fn filter_config_items(
    _attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    filter_config_items::filter_config_items(item.into())
        .unwrap_or_else(|e| e)
        .into()
}

/// `FilterConfigSelectItems` を自動で実装するためのマクロ。
///
/// # Attributes
///
/// - enumのフィールドはすべて最大1つのitem属性を持つことができます。
/// - enumは値を持つことができません（Unit-only Enumである必要があります）。
///
/// ## `item`
///
/// ```rust
/// # #[derive(aviutl2::filter::FilterConfigSelectItems)]
/// # enum MySelectItem {
/// #[item(name = "hoge")]
/// Hoge,
/// #[item(name = "fuga")]
/// Fuga = 4,
/// Piyo,
/// # }
/// ```
///
/// - `name`: AviUtl2上で表示されるテキスト。省略された場合はVariantの名前になります。
///
/// # Example
///
/// ```rust
/// #[derive(Debug, aviutl2::filter::FilterConfigSelectItems)]
/// enum MySelectItem {
///     #[item(name = "Hoge")]
///     Hoge,
///     #[item(name = "Fuga")]
///     Fuga,
/// }
/// ```
#[proc_macro_derive(FilterConfigSelectItems, attributes(item))]
pub fn filter_config_select_items(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    filter_config_select_items::filter_config_select_items(item.into())
        .unwrap_or_else(|e| e)
        .into()
}

/// `FromScriptModuleParam` を自動で実装するためのマクロ。
///
/// このマクロを利用するには、構造体の各フィールドが `aviutl2::module::FromScriptModuleParamTable`
/// トレイトを実装している必要があります。
///
/// # Example
///
/// ```rust
/// #[derive(aviutl2::module::FromScriptModuleParam)]
/// struct MyStruct {
///     foo: i32,
///     bar: String,
/// }
/// ```
#[proc_macro_derive(FromScriptModuleParam)]
pub fn from_script_module_param(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    from_script_module_param::from_script_module_param(item.into())
        .unwrap_or_else(|e| e)
        .into()
}

/// `IntoScriptModuleReturnValue` を自動で実装するためのマクロ。
///
/// このマクロを利用するには、
///
/// - 構造体のすべてのフィールドが同じ`T`または`Option<T>`型、かつ
/// - `std::collections::HashMap<String, T>`が`IntoScriptModuleReturnValue`を実装している
///
/// 必要があります。
///
/// # Example
///
/// ```rust
/// #[derive(aviutl2::module::IntoScriptModuleReturnValue)]
/// struct MyStruct {
///     foo: Option<String>,
///     bar: String,
/// }
/// ```
///
/// 以下は動きません：
///
/// ```rust,compile_fail
/// #[derive(aviutl2::module::IntoScriptModuleReturnValue)]
/// struct MyBadStruct {
///    foo: String,
///    bar: i32, // 異なる型
/// }
/// ```
///
/// # See Also
///
/// - [`FromScriptModuleParam`]
#[proc_macro_derive(IntoScriptModuleReturnValue)]
pub fn into_script_module_return_value(item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    into_script_module_return_value::into_script_module_return_value(item.into())
        .unwrap_or_else(|e| e)
        .into()
}

/// `ScriptModuleFunctions` を実装するためのマクロ。
///
/// このマクロは`impl`ブロックに対して適用されます。
/// `impl`ブロック内で定義された関数がスクリプトモジュールの関数として登録されます。
///
/// # Note
///
/// `&aviutl2::generic::ReadSection`を引数とすると`&aviutl2::generic::ReadSection`を受け取ることができますが、
/// これは他の引数よりも後ろに配置する必要があります。
///
/// ```rust
/// # #[aviutl2::plugin(ScriptModule)]
/// # struct MyModule;
/// # impl aviutl2::module::ScriptModule for MyModule {
/// #     fn new(info: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
/// #         let _ = info;
/// #         unimplemented!()
/// #     }
/// #     fn plugin_info(&self) -> aviutl2::module::ScriptModuleTable {
/// #         unimplemented!()
/// #     }
/// # }
/// #[aviutl2::module::functions]
/// impl MyModule {
///     // Good
///     fn good_func(int: i32, section: &aviutl2::generic::ReadSection) -> i32 {
///         todo!()
///     }
///
///     // Bad（`int`を正常に受け取ることができない）
///     fn bad_func(section: &aviutl2::generic::ReadSection, int: i32) -> i32 {
///         todo!()
///     }
/// }
/// ```
///
/// # Attributes
///
/// ### `direct`
///
/// 関数の引数を手動で処理する関数として登録します。
/// 関数のシグネチャは以下のようになります。
///
/// ```rust
/// # use aviutl2::module::IntoScriptModuleReturnValue;
/// # #[aviutl2::plugin(ScriptModule)]
/// # struct MyModule {
/// #     counter: std::sync::atomic::AtomicI32,
/// # }
/// # impl aviutl2::module::ScriptModule for MyModule {
/// #     fn new(info: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
/// #         let _ = info;
/// #         unimplemented!()
/// #     }
/// #     fn plugin_info(&self) -> aviutl2::module::ScriptModuleTable {
/// #         unimplemented!()
/// #     }
/// # }
/// # #[aviutl2::module::functions]
/// # impl MyModule {
/// #     #[direct]
/// fn function_name(params: &mut aviutl2::module::ScriptModuleCallHandle) -> ()
/// #     {}
/// # }
/// ```
///
/// # Example
///
/// ```rust
/// use aviutl2::module::IntoScriptModuleReturnValue;
///
/// #[aviutl2::plugin(ScriptModule)]
/// struct MyModule {
///     counter: std::sync::atomic::AtomicI32,
/// }
/// # impl aviutl2::module::ScriptModule for MyModule {
/// #     fn new(info: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
/// #         let _ = info;
/// #         unimplemented!()
/// #     }
/// #     fn plugin_info(&self) -> aviutl2::module::ScriptModuleTable {
/// #         unimplemented!()
/// #     }
/// # }
/// #[aviutl2::module::functions]
/// impl MyModule {
///     fn sum(a: i32, b: i32) -> i32 {
///         a + b
///     }
///
///     fn return_overload(a: i32) -> impl aviutl2::module::IntoScriptModuleReturnValue {
///         if a % 2 == 0 {
///             "Even".into_return_values().map_err(anyhow::Error::from)
///         } else {
///             ("Odd", a).into_return_values()
///         }
///     }
///
///     fn increment_counter(&self) -> i32 {
///         self.counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
///     }
///
///     #[direct]
///     fn direct_sum(params: &mut aviutl2::module::ScriptModuleCallHandle) {
///         let a: i32 = params.get_param(0).unwrap_or(0);
///         let b: i32 = params.get_param(1).unwrap_or(0);
///         params.push_result(a + b);
///     }
///
///     #[direct]
///     fn direct_sum_with_counter(
///         &self,
///         params: &mut aviutl2::module::ScriptModuleCallHandle,
///     ) {
///         let a: i32 = params.get_param(0).unwrap_or(0);
///         let b: i32 = params.get_param(1).unwrap_or(0);
///         let count = self.increment_counter();
///         params.push_result((a + b, count));
///     }
/// }
/// # fn main() {}
/// ```
///
/// ### `unwind`
///
/// 関数呼び出し時のpanicを捕捉するかどうかを指定します。
/// デフォルトは`true`です。
#[proc_macro_attribute]
pub fn module_functions(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    module_functions::module_functions(attr.into(), item.into())
        .unwrap_or_else(|e| e)
        .into()
}

/// `AsScriptModuleUserData` を実装するためのマクロ。
///
/// このマクロは`impl`ブロックに対して適用されます。
/// `impl`ブロック内で定義された関数が、メタテーブルのメタメソッドとして登録されます。
///
/// # Attributes
///
/// ### `direct`
///
/// 関数の引数を手動で処理するメタメソッドとして登録します。
/// `functions`マクロの`direct`と同じく、`ScriptModuleCallHandle`を直接受け取ります。
///
/// ### `unwind`
///
/// 関数呼び出し時のpanicを捕捉するかどうかを指定します。
/// デフォルトは`true`です。
#[proc_macro_attribute]
pub fn module_metatable(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    module_metatable::module_metatable(attr.into(), item.into())
        .unwrap_or_else(|e| e)
        .into()
}

/// `push_result_function` で返せるスクリプトモジュール関数コールバックを作成します。
#[proc_macro]
pub fn script_module_callback(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    script_module_callback::script_module_callback(input.into())
        .unwrap_or_else(|e| e)
        .into()
}

/// `push_result_function` で返せるdirect形式のスクリプトモジュール関数コールバックを作成します。
#[proc_macro]
pub fn script_module_direct_callback(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    script_module_callback::script_module_direct_callback(input.into())
        .unwrap_or_else(|e| e)
        .into()
}

/// プラグインを定義するためのマクロ。
///
/// # Attributes
///
/// - 引数には`InputPlugin`、`OutputPlugin`、`FilterPlugin`、`ScriptModule`、`GenericPlugin`のいずれかを指定します。
///
/// # Example
///
/// ```rust
/// #[aviutl2::plugin(OutputPlugin)]
/// struct MyOutputPlugin;
///
/// impl aviutl2::output::OutputPlugin for MyOutputPlugin {
///     // ...
/// #   fn new(info: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
/// #       let _ = info;
/// #       todo!()
/// #   }
/// #
/// #   fn plugin_info(&self) -> aviutl2::output::OutputPluginTable {
/// #       todo!()
/// #   }
/// #
/// #   fn output(&self, info: aviutl2::output::OutputInfo) -> aviutl2::AnyResult<()> {
/// #       todo!()
/// #   }
/// }
///
/// aviutl2::register_output_plugin!(MyOutputPlugin);
///
/// # fn main() {}
/// ```
#[proc_macro_attribute]
pub fn plugin(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    plugin::plugin(attr.into(), item.into())
        .unwrap_or_else(|e| e)
        .into()
}

/// 汎用プラグインのメニュー登録実装を生成するマクロ。
///
/// このマクロは`impl`ブロックに対して適用されます。
/// `impl`ブロック内で定義された関数が汎用プラグインのメニューとして登録されます。
/// 1つの関数に、同じシグネチャを持つ複数のメニュー属性を指定できます。
///
/// # Attributes
///
/// ### `import`
///
/// インポートメニューとして登録します。
///
/// - `name`: メニューに表示される名前を指定します。
/// - `error`: エラー発生時のハンドリング方法を指定します。`"log"`、`"log_only"`、`"ignore"`のいずれかを指定します。
///   - `"log"`: エラー発生時にログにエラーメッセージを出力し、警告音を鳴らします。
///   - `"log_only"`: エラー発生時にログにエラーメッセージを出力します。
///   - `"ignore"`: エラー発生時に何も行いません。
///
/// 関数は以下のシグネチャのうちいずれかを持つ必要があります：
/// ```rust
/// # #[aviutl2::plugin(GenericPlugin)]
/// # struct MyGenericPlugin;
/// # impl aviutl2::generic::GenericPlugin for MyGenericPlugin {
/// #     fn new(info: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
/// #         let _ = info;
/// #         unimplemented!()
/// #     }
/// #     fn plugin_info(&self) -> aviutl2::generic::GenericPluginTable {
/// #         unimplemented!()
/// #     }
/// #     fn register(&mut self, handle: &mut aviutl2::generic::HostAppHandle<'_>) {
/// #         let _ = handle;
/// #         unimplemented!()
/// #     }
/// # }
/// # type E = aviutl2::anyhow::Error;
/// # #[aviutl2::generic::menus]
/// # impl MyGenericPlugin {
/// #     #[import(name = "")]
/// fn func1() -> ()
/// #     {}
/// #     #[export(name = "")]
/// fn func2() -> Result<(), E>
/// #     { unimplemented!() }
/// #     #[layer(name = "")]
/// fn func3(&self) -> ()
/// #     {}
/// #     #[object(name = "")]
/// fn func4(&self) -> Result<(), E>
/// #     { unimplemented!() }
/// #     #[edit(name = "")]
/// fn func5(&mut self) -> ()
/// #     {}
/// #     #[edit(name = "")]
/// fn func6(&mut self) -> Result<(), E>
/// #     { unimplemented!() }
/// # }
/// # fn test<E>() -> Result<(), E>
/// where
///     Box<dyn std::error::Error>: From<E>,
/// # { unimplemented!() }
/// ```
///
/// ### `export`
///
/// エクスポートメニューとして登録します。
/// パラメーター、シグネチャは`import`属性と同様です。
///
/// ### `layer`
///
/// レイヤーメニューとして登録します。
/// パラメーター、シグネチャは`import`属性と同様です。
///
/// ### `object`
///
/// オブジェクトメニューとして登録します。
/// パラメーター、シグネチャは`import`属性と同様です。
///
/// ### `object_item`
///
/// オブジェクト編集の設定項目メニューとして登録します。
/// 関数は以下のシグネチャのうちいずれかを持つ必要があります：
///
/// ```rust
/// # #[aviutl2::plugin(GenericPlugin)]
/// # struct MyGenericPlugin;
/// # impl aviutl2::generic::GenericPlugin for MyGenericPlugin {
/// #     fn new(info: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
/// #         let _ = info;
/// #         unimplemented!()
/// #     }
/// #     fn plugin_info(&self) -> aviutl2::generic::GenericPluginTable {
/// #         unimplemented!()
/// #     }
/// #     fn register(&mut self, handle: &mut aviutl2::generic::HostAppHandle<'_>) {
/// #         let _ = handle;
/// #         unimplemented!()
/// #     }
/// # }
/// # type E = aviutl2::anyhow::Error;
/// # #[aviutl2::generic::menus]
/// # impl MyGenericPlugin {
/// #     #[object_item(name = "")]
/// fn func1(object: aviutl2::generic::ObjectHandle, effect: &str, index: usize, item: &str) -> ()
/// #     {}
/// #     #[object_item(name = "")]
/// fn func2(&self, object: aviutl2::generic::ObjectHandle, effect: &str, index: usize, item: &str) -> Result<(), E>
/// #     { unimplemented!() }
/// #     #[object_item(name = "")]
/// fn func3(&mut self, object: aviutl2::generic::ObjectHandle, effect: &str, index: usize, item: &str) -> Result<(), E>
/// #     { unimplemented!() }
/// # }
/// ```
///
/// ### `object_item_and_effect`
///
/// オブジェクト編集の設定項目メニューとして登録します。
/// `object_item`と違い、エフェクトそのものに対してもメニューが表示されます。
/// 関数は以下のシグネチャのうちいずれかを持つ必要があります：
///
/// ```rust
/// # #[aviutl2::plugin(GenericPlugin)]
/// # struct MyGenericPlugin;
/// # impl aviutl2::generic::GenericPlugin for MyGenericPlugin {
/// #     fn new(info: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
/// #         let _ = info;
/// #         unimplemented!()
/// #     }
/// #     fn plugin_info(&self) -> aviutl2::generic::GenericPluginTable {
/// #         unimplemented!()
/// #     }
/// #     fn register(&mut self, handle: &mut aviutl2::generic::HostAppHandle<'_>) {
/// #         let _ = handle;
/// #         unimplemented!()
/// #     }
/// # }
/// # type E = aviutl2::anyhow::Error;
/// # #[aviutl2::generic::menus]
/// # impl MyGenericPlugin {
/// #     #[object_item_and_effect(name = "")]
/// fn func1(object: aviutl2::generic::ObjectHandle, effect: &str, index: usize, item: Option<&str>) -> ()
/// #     {}
/// #     #[object_item_and_effect(name = "")]
/// fn func2(&self, object: aviutl2::generic::ObjectHandle, effect: &str, index: usize, item: Option<&str>) -> Result<(), E>
/// #     { unimplemented!() }
/// #     #[object_item_and_effect(name = "")]
/// fn func3(&mut self, object: aviutl2::generic::ObjectHandle, effect: &str, index: usize, item: Option<&str>) -> Result<(), E>
/// #     { unimplemented!() }
/// # }
/// ```
///
/// ### `edit`
///
/// 編集メニューとして登録します。
/// パラメーター、シグネチャは`import`属性と同様です。
///
/// ### `config`
///
/// 設定メニューとして登録します。
/// 設定メニューの登録後にウィンドウクライアントを登録するとシステムメニューに「設定」が追加されます。
/// 関数は以下のシグネチャのうちいずれかを持つ必要があります：
///
/// ```rust
/// # #[aviutl2::plugin(GenericPlugin)]
/// # struct MyGenericPlugin;
/// # impl aviutl2::generic::GenericPlugin for MyGenericPlugin {
/// #     fn new(info: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
/// #         let _ = info;
/// #         unimplemented!()
/// #     }
/// #     fn plugin_info(&self) -> aviutl2::generic::GenericPluginTable {
/// #         unimplemented!()
/// #     }
/// #     fn register(&mut self, handle: &mut aviutl2::generic::HostAppHandle<'_>) {
/// #         let _ = handle;
/// #         unimplemented!()
/// #     }
/// # }
/// # type E = aviutl2::anyhow::Error;
/// # #[aviutl2::generic::menus]
/// # impl MyGenericPlugin {
/// #     #[config(name = "")]
/// fn func1(hwnd: aviutl2::Win32WindowHandle) -> ()
/// #     {}
/// #     #[config(name = "")]
/// fn func2(hwnd: aviutl2::Win32WindowHandle) -> Result<(), E>
/// #     { unimplemented!() }
/// #     #[config(name = "")]
/// fn func3(&self, hwnd: aviutl2::Win32WindowHandle) -> ()
/// #     {}
/// #     #[config(name = "")]
/// fn func4(&self, hwnd: aviutl2::Win32WindowHandle) -> Result<(), E>
/// #     { unimplemented!() }
/// #     #[config(name = "")]
/// fn func5(&mut self, hwnd: aviutl2::Win32WindowHandle) -> ()
/// #     {}
/// #     #[config(name = "")]
/// fn func6(&mut self, hwnd: aviutl2::Win32WindowHandle) -> Result<(), E>
/// #     { unimplemented!() }
/// # }
/// # fn test<E>() -> Result<(), E>
/// where
///     Box<dyn std::error::Error>: From<E>,
/// # { unimplemented!() }
/// ```
///
/// # Example
///
/// ```rust
/// #[aviutl2::plugin(GenericPlugin)]
/// struct MyGenericPlugin;
/// # impl aviutl2::generic::GenericPlugin for MyGenericPlugin {
/// #     fn new(info: aviutl2::AviUtl2Info) -> aviutl2::AnyResult<Self> {
/// #         let _ = info;
/// #         unimplemented!()
/// #     }
/// #     fn plugin_info(&self) -> aviutl2::generic::GenericPluginTable {
/// #         unimplemented!()
/// #     }
/// #     fn register(&mut self, handle: &mut aviutl2::generic::HostAppHandle<'_>) {
/// #         let _ = handle;
/// #         unimplemented!()
/// #     }
/// # }
///
/// #[aviutl2::generic::menus]
/// impl MyGenericPlugin {
///     #[import(name = ".txtファイルをインポート")]
///     fn import_text() -> aviutl2::AnyResult<()> {
///         // ...
/// #       Ok(())
///     }
///
///     #[export(name = ".txtファイルをエクスポート")]
///     fn export_text() -> aviutl2::AnyResult<()> {
///         // ...
/// #       Ok(())
///     }
///
///     #[layer(name = "レイヤーを複製")]
///     fn duplicate_layer() -> aviutl2::AnyResult<()> {
///         // ...
/// #       Ok(())
///     }
///
///     #[object(name = "オブジェクトを削除")]
///     fn delete_object() -> aviutl2::AnyResult<()> {
///         // ...
/// #       Ok(())
///     }
///
///     #[object_item(name = "設定項目を編集")]
///     fn edit_object_item(
///         _object: aviutl2::generic::ObjectHandle,
///         _effect: &str,
///         _index: usize,
///         _item: &str,
///     ) -> aviutl2::AnyResult<()> {
///         // ...
/// #       Ok(())
///     }
///
///     #[edit(name = "BPMグリッドを消去")]
///     fn register_edit_menu() -> aviutl2::AnyResult<()> {
///         // ...
/// #       Ok(())
///     }
///
///     #[config(name = "オブジェクトを削除")]
///     fn show_config(hwnd: aviutl2::Win32WindowHandle) -> aviutl2::AnyResult<()> {
///         // ...
/// #       Ok(())
///     }
/// }
/// ```
///
/// ### `unwind`
///
/// 関数呼び出し時のpanicを捕捉するかどうかを指定します。
/// デフォルトは`true`です。
#[proc_macro_attribute]
pub fn generic_menus(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    generic_menus::generic_menus(attr.into(), item.into())
        .unwrap_or_else(|e| e)
        .into()
}
