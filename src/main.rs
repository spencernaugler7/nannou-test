#![allow(dead_code)]

use nannou::prelude::*;

struct Model {}

fn main() {
    // nannou::app(model)
    //     .event(event)
    //     .simple_window(view)
    //     .run();
    nannou::sketch(view).run();
}

fn model(app: &App) -> Model {
    Model {}
}

fn event(app: &App, model: &mut Model, event: Event) {

}

// fn view(app: &App, model: &Model, frame: Frame) {

// }

fn view(app: &App, frame: Frame) {
    let draw = app.draw();

    draw.background().color(WHITE);
    draw.to_frame(app, &frame).unwrap();
    draw.ellipse().color(RED).height(300.0).width(300.0);

    // let vector = Vec3::new(3.0, 3.0, 3.0);


    draw.to_frame(app, &frame).unwrap();
}
