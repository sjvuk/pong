// game boy advance has no operating system.
#![no_std]

// agb implements it's own main function.
#![no_main]

// for test running.
#![cfg_attr(test, feature(custom_test_frameworks))]
#![cfg_attr(test, reexport_test_harness_main = "test_main")]
#![cfg_attr(test, test_runner(agb::test_runner::test_runner))]

extern crate alloc;

mod paddle;
mod ball;
mod sprites;

use agb::include_background_gfx;

include_background_gfx!(
    mod background,
    PLAY_FIELD => 256 deduplicate "gfx/background.aseprite"
);

use agb::display::{
    Priority,
    tiled::{RegularBackground, RegularBackgroundSize, TileFormat, VRAM_MANAGER},
};

use agb::fixnum::{Num, num, vec2};

pub type Fixed = Num<i32, 8>;

use paddle::Paddle;
use ball::Ball;

#[agb::entry]
fn main(mut gba: agb::Gba) -> ! {

    VRAM_MANAGER.set_background_palettes(background::PALETTES);

    let mut bg = RegularBackground::new(
        Priority::P3,
        RegularBackgroundSize::Background32x32,
        TileFormat::EightBpp
    );

    bg.fill_with(&background::PLAY_FIELD);

    let mut gfx = gba.graphics.get();
    let mut button_controller = agb::input::ButtonController::new();

    let mut paddle_a = Paddle::new(vec2(num!(8), num!(8)), false);
    let paddle_b = Paddle::new(vec2(num!(240 - 16 - 8), num!(8)), true);
    let mut ball = Ball::new(vec2(num!(50), num!(50)), vec2(num!(2), num!(0.5)));

    loop {
        button_controller.update();

        let powerup = if button_controller.is_pressed(agb::input::Button::A) { 2 } else { 1 };
        paddle_a.move_by(Fixed::from(button_controller.y_tri() as i32 * powerup));

        ball.update(&paddle_a, &paddle_b);

        let mut frame = gfx.frame();
        ball.show(&mut frame);
        paddle_a.show(&mut frame);
        paddle_b.show(&mut frame);

        bg.show(&mut frame);
        frame.commit();
    }
}

