use plotters::prelude::*;


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. 描画先の準備
    let root = BitMapBackend::new("plotters-doc-data/scatter.png", (640, 480)).into_drawing_area();
    root.fill(&WHITE)?;

    // 2. チャートの構築
    let mut chart = ChartBuilder::on(&root)
        .caption("Scatter Plot Example", ("sans-serif", 40).into_font())
        .margin(5)
        .x_label_area_size(30)
        .y_label_area_size(30)
        // 座標系の範囲を定義
        .build_cartesian_2d(0f32..10f32, 0f32..10f32)?;

    chart.configure_mesh().draw()?;

    // 3. 散布図（PointSeries）の描画
    let data = vec![(1.0, 2.0), (3.0, 4.0), (5.0, 8.0), (7.0, 6.0), (9.0, 3.0)];

    chart.draw_series(
        data.iter().map(|(x, y)| Circle::new((*x, *y), 5, BLUE.filled()))
    )?
    .label("Data Points")
    .legend(|(x, y)| Circle::new((x, y), 5, BLUE.filled()));

    // 4. 凡例の描画
    chart.configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()?;

    root.present()?;
    Ok(())
}