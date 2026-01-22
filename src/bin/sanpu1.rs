use plotters::prelude::*;
use csv::ReaderBuilder;
use std::error::Error;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = read_csv("csvs/time.csv".to_string(),"csvs/acceleration.csv".to_string())?;
    
    // 1. 描画先の準備
    let root = BitMapBackend::new("plotters-doc-data/scatter.png", (640, 480)).into_drawing_area();
    root.fill(&WHITE)?;

    // 2. チャートの構築
    let mut chart = ChartBuilder::on(&root)
        .caption("加速度", ("sans-serif", 40).into_font())
        .margin(5)
        .x_label_area_size(60)
        .y_label_area_size(80)
        .build_cartesian_2d(0f32..2f32, 0f32..2f32)?;

    chart.configure_mesh()
        .x_desc("時間 (s)")
        .y_desc("加速度 (m/s^2)")
        .axis_desc_style(("sans-serif", 25).into_font())
        .draw()?;
        // 座標系の範囲を定義

    // 3. 散布図（PointSeries）の描画
    chart.draw_series(
        data.iter().map(|(x, y)| Circle::new((*x, *y), 2, BLUE.filled()))
    )?
    .label("a(m/s^2)")
    .legend(|(x, y)| Circle::new((x, y), 5, BLUE.filled()));

    // 4. 凡例の描画
    chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()?;

    root.present()?;
    Ok(())
}

fn read_csv(file_path1:String,file_path2:String)-> Result<Vec<(f32, f32)>, Box<dyn Error>>{
    let mut reader1 = ReaderBuilder::new().from_path(file_path1)?;
    let mut reader2 = ReaderBuilder::new().from_path(file_path2)?;
    let mut data = Vec::new();

    let mut records1 = reader1.records();
    let mut records2 = reader2.records();

    loop {
        let recordx = match records1.next() {
            Some(r) => r?,
            None => break,
        };
        let recordy = match records2.next() {
            Some(r) => r?,
            None => break,
        };
        // Assume each record has at least two fields that can be parsed as f32
        let x: f32 = recordx.get(0).ok_or("Missing x value")?.parse()?;
        // Velocity.csv は単一列のため 0 列目を使用
        let y: f32 = recordy.get(0).ok_or("Missing y value")?.parse()?;
        data.push((x, y));
    }
    Ok(data)
}
