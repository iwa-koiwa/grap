use plotters::prelude::*;
use csv::ReaderBuilder;
use std::error::Error;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (time, position, velocity, acceleration) = read_csv_all("csvs/data.csv".to_string())?;
    
    // 1. 描画先の準備
    let root = BitMapBackend::new("plotters-doc-data/scatter_multi.png", (640, 480)).into_drawing_area();
    root.fill(&WHITE)?;

    // 2. チャートの構築
    let mut chart = ChartBuilder::on(&root)
        .caption("Multiple Data Series", ("sans-serif", 40).into_font())
        .margin(5)
        .x_label_area_size(30)
        .y_label_area_size(30)
        // 座標系の範囲を定義
        .build_cartesian_2d(0f32..1.5f32, -0.2f32..1.2f32)?;

    chart.configure_mesh().draw()?;

    // 3. 複数の散布図を異なるシンボルで描画
    // Position: 塗りつぶし円（青）
    chart.draw_series(
        time.iter().zip(position.iter()).map(|(t, p)| Circle::new((*t, *p), 3, BLUE.filled()))
    )?
    .label("Position")
    .legend(|(x, y)| Circle::new((x, y), 3, BLUE.filled()));

    // Velocity: 白い円（赤のストロークのみ）
    chart.draw_series(
        time.iter().zip(velocity.iter()).map(|(t, v)| Circle::new((*t, *v), 3, RED.stroke_width(1)))
    )?
    .label("Velocity")
    .legend(|(x, y)| Circle::new((x, y), 3, RED.stroke_width(1)));

    // Acceleration: 四角形（緑）
    chart.draw_series(
        time.iter().zip(acceleration.iter()).map(|(t, a)| {
            Rectangle::new([(*t - 0.03, *a - 0.03), (*t + 0.03, *a + 0.03)], GREEN.filled())
        })
    )?
    .label("Acceleration")
    .legend(|(x, y)| Circle::new((x, y), 3, GREEN.filled()));

    // 4. 凡例の描画
    chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()?;

    root.present()?;
    Ok(())
}

fn read_csv_all(file_path: String) -> Result<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>), Box<dyn Error>> {
    let mut reader = ReaderBuilder::new().has_headers(true).from_path(file_path)?;
    let mut time = Vec::new();
    let mut position = Vec::new();
    let mut velocity = Vec::new();
    let mut acceleration = Vec::new();

    for result in reader.records() {
        let record = result?;
        
        // 空の値をスキップ
        if record.get(3).unwrap_or("").is_empty() {
            continue;
        }
        
        let t: f32 = record.get(0).ok_or("Missing time")?.parse()?;
        let p: f32 = record.get(1).ok_or("Missing position")?.parse()?;
        let v: f32 = record.get(2).ok_or("Missing velocity")?.parse()?;
        let a: f32 = record.get(3).ok_or("Missing acceleration")?.parse()?;
        
        time.push(t);
        position.push(p);
        velocity.push(v);
        acceleration.push(a);
    }
    
    Ok((time, position, velocity, acceleration))
}
