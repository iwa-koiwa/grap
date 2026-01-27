mod sanpu1;
mod sanpu2;

use sanpu1::*;
use sanpu2::*;

use eframe::egui::{self, StrokeKind};
use egui::FontFamily;
use std::sync::Arc;


fn main() -> eframe::Result<()> {
    // ウィンドウの設定
    let options = eframe::NativeOptions {
        viewport: egui::viewport::ViewportBuilder::default()
            .with_inner_size([400.0, 300.0]),
        ..Default::default()
    };
    
    // アプリケーションの実行
    eframe::run_native(
        "My egui App",
        options,
        Box::new(|cc| {
            // 日本語フォントの設定
            setup_custom_fonts(&cc.egui_ctx);
            Ok(Box::new(MyApp::default()))
        }),
    )
}

// フォント設定用の関数
fn setup_custom_fonts(ctx: &egui::Context) {
    // フォント設定を取得
    let mut fonts = egui::FontDefinitions::default();
    
    // 日本語フォント（可変ウェイト）を追加
    fonts.font_data.insert(
        "noto_sans_jp".to_owned(),
        egui::FontData::from_static(include_bytes!("assets/NotoSansJP-VariableFont_wght.ttf")).into(),
    );
    
    // フォントファミリーに追加
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "noto_sans_jp".to_owned()); // 一番優先度高く追加
    
    // モノスペースフォントにも日本語フォントを追加
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .push("noto_sans_jp".to_owned());
    
    // フォント設定を適用
    ctx.set_fonts(fonts);
}

// アプリケーションの状態を保持する構造体
struct MyApp {
    name: String,
    x_name: String,
    y_name:String,
    x: f32,
    y: f32,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            name: "グラフの名前".to_owned(),
            x_name:"x軸の名前".to_owned(),
            y_name:"y軸の名前".to_owned(),
            x: 1.0,
            y: 1.0,
        }
    }
}

// アプリケーションの描画とロジックを実装
impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("My egui Application");
            ui.horizontal(|ui| {
                ui.label("グラフ名: ");
                ui.text_edit_singleline(&mut self.name);
            });
            ui.horizontal(|ui| {
                ui.label("X軸: ");
                ui.text_edit_singleline(&mut self.y_name);
            });
            ui.horizontal(|ui| {
                ui.label("y軸: ");
                ui.text_edit_singleline(&mut self.x_name);
            });
            ui.add(egui::Slider::new(&mut self.x, 0.0..=2.0).text("x"));
            ui.add(egui::Slider::new(&mut self.y, 0.0..=2.0).text("y"));
            // if ui.button("年齢+1").clicked() {
            //     self.x += 1;
            // }
            //ui.label(format!("こんにちは、{}さん({}歳)", self.name, self.age));
        });
    }
}
