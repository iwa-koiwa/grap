use plotters::{prelude::*, style::full_palette::ORANGE};
use csv::{ReaderBuilder};
use std::error::Error;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (time,k_1,k_2,k,u,ku) = read_csv("csvs/data.csv".to_string())?;
    
    // 1. 描画先の準備
    let root = BitMapBackend::new("plotters-doc-data/scatter2.png", (840, 680)).into_drawing_area();
    root.fill(&WHITE)?;

    // 2. チャートの構築
    let mut chart = ChartBuilder::on(&root)
        .caption("力学的エネルギー", ("sans-serif", 40).into_font())
        .margin(5)
        .x_label_area_size(60)
        .y_label_area_size(80)
        // 座標系の範囲を定義
        .build_cartesian_2d(0f32..1.4f32, 0f32..0.6f32)?;

    chart.configure_mesh()
        .x_desc("時間 (s)")
        .y_desc("エネルギー (J)")
        .axis_desc_style(("sans-serif", 25).into_font())
        .draw()?;

// 3. 散布図（PointSeries）の描画
    let series_data = vec![
        (&k_1, "K_1", BLUE),
        (&k_2, "K_2", YELLOW),
        (&k, "K", ORANGE),
        (&u, "U", GREEN),
        (&ku, "K+U", RED),
    ];

    for (data, label, color) in series_data {
        let color_copy = color.clone();
        chart.draw_series(
            time.iter().zip(data.iter()).map(|(t, val)| Circle::new((*t, *val), 3, color.filled()))
        )?
        .label(label)
        .legend(move |(x, y)| Circle::new((x, y), 3, color_copy.filled()));
    
    }
    // 4. 凡例の描画
    chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()?;

    root.present()?;
    Ok(())
}

fn read_csv(file_path1:String)-> Result<(Vec<f32>,Vec<f32>,Vec<f32>,Vec<f32>,Vec<f32>,Vec<f32>), Box<dyn Error>>{
    let mut reader1 = ReaderBuilder::new().from_path(file_path1)?;

    let mut time = Vec::new();
    let mut k_1 = Vec::new();
    let mut k_2 = Vec::new();
    let mut k = Vec::new();
    let mut u = Vec::new();
    let mut ku = Vec::new();

    let mut records1 = reader1.records();

    let m1 = 0.243; //台車の質量
    let m2 = 0.049; //おもりの質量
    let h0 = 0.7; //最初の高さ
    let g = 9.8; //重力加速度

    loop {
        
        let record = match records1.next() {
            Some(r) => r?,
            None => break,
        };
        if record.get(3).unwrap_or("").is_empty() {
            continue;
        }
        
        // Assume each record has at least two fields that can be parsed as f32
        let t: f32 = record.get(0).ok_or("Missing x value")?.parse()?;
        let position:f32 = record.get(1).ok_or("Missing position value")?.parse()?;
        let mut_position:f32 = h0-position;
        // Velocity.csv は単一列のため 0 列目を使用
        let speed: f32 = record.get(2).ok_or("Missing y value")?.parse()?;
        let k1: f32 = m1*speed*speed*0.5;
        let k2: f32 = m2*speed*speed*0.5;
        let k_add: f32 = k1+k2;
        let u_add:f32 = mut_position*m2*g;
        let ku_add:f32 =k_add + u_add;

        time.push(t);
        k_1.push(k1);
        k_2.push(k2);
        k.push(k_add);
        u.push(u_add);
        ku.push(ku_add);
    }
    Ok((time,k_1,k_2,k,u,ku))
}
