use raylib::prelude::*;

fn main() {
    let image_width = 200;
    let image_height = 100;

    let mut image = Image::gen_image_color(
        image_width,
        image_height,
        Color::WHITE,
    );

    let pixel_position_x = 50;
    let pixel_position_y = 25;

    image.draw_pixel(
        pixel_position_x,
        pixel_position_y,
        Color::RED,
    );
    image.draw_pixel(
        pixel_position_x - 1 ,
        pixel_position_y + 1,
        Color::RED,
    );
    image.draw_pixel (
        pixel_position_x + 1,
        pixel_position_y,
        Color::BLUE,
    );
    image.draw_pixel (
        pixel_position_x,
        pixel_position_y + 1,
        Color::RED,
    );
    image.draw_pixel (
        pixel_position_x + 1,
        pixel_position_y + 1,
        Color::RED,
    );
    image.draw_pixel (
        pixel_position_x + 2,
        pixel_position_y + 1,
        Color::RED,
    );
    image.draw_pixel (
        pixel_position_x + 2,
        pixel_position_y + 2,
        Color::BLACK,
    );
    image.draw_pixel (
        pixel_position_x - 1,
        pixel_position_y + 2,
        Color::BLACK,
    );

    let output_file_name = "my_first_image.png";

    image.export_image(output_file_name);

    println!("Image saved successfully as '{}'!", output_file_name);
}