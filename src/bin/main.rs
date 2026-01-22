use plotters::prelude::*;
use csv::ReaderBuilder;
use proconio::input;
use std::error::Error;

const OUT_FILE_NAME: &str = "plotters-doc-data/sample.png";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Err(e) = read_csv("data.csv".to_string()) {
    eprintln!("Error reading CSV: {}", e);}





    let root_area = BitMapBackend::new(OUT_FILE_NAME, (1024, 768)).into_drawing_area();

    root_area.fill(&WHITE)?;

    let root_area = root_area.titled("Image Title", ("sans-serif", 60))?;

    let (upper, lower) = root_area.split_vertically(512);

    let x_axis = (-3.4f32..3.4).step(0.1);

    let mut cc = ChartBuilder::on(&upper)
        .margin(5)
        .set_all_label_area_size(50)
        .caption("Sine and Cosine", ("sans-serif", 40))
        .build_cartesian_2d(-3.4f32..3.4, -1.2f32..1.2f32)?;

    cc.configure_mesh()
        .x_labels(20)
        .y_labels(10)
        .disable_mesh()
        .x_label_formatter(&|v| format!("{:.1}", v))
        .y_label_formatter(&|v| format!("{:.1}", v))
        .draw()?;

    cc.draw_series(LineSeries::new(x_axis.values().map(|x| (x, x.sin())), &RED))?
        .label("Sine")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RED));

    cc.draw_series(LineSeries::new(
        x_axis.values().map(|x| (x, x.cos())),
        &BLUE,
    ))?
    .label("Cosine")
    .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], BLUE));

    cc.configure_series_labels().border_style(BLACK).draw()?;
    root_area.present().expect("Unable to write result to file, please make sure 'plotters-doc-data' dir exists under current dir");
    println!("Result has been saved to {}", OUT_FILE_NAME);
    return Ok(());
}
#[test]
fn entry_point() {
    main().unwrap()
}

fn read_csv(file_path:String)-> Result<(), Box<dyn Error>>  {
    let mut reader = ReaderBuilder::new().from_path(file_path)?;

    for result in reader.records() {
        let record = result?;
        println!("{:?}", record);
        println!("{}",record[2]);
    }
    Ok(())
}

