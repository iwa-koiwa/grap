use plotters::prelude::*;
use csv::ReaderBuilder;

pub fn makegrap(csv_path:String,x_grapsize:u32,y_grapsize:u32,x_name:String,y_name:String) {
    let data = read_csv(csv_path);

    let root = BitmapBackend::new("images/grap.png",(x_grapsize,y_grapsize)).into_drawing_area();
    let mut chart = ChartBuilder::on(&root)
        .caption(y_name,("sans-serif", 40).into_font())
        .margin(5)
        .x_label_area_size(60)
        .y_label_area_size(80)
        .build_cartesian_2d(0f32..2f32, 0f32..2f32)?;
}