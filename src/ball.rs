use crate::paddle::Paddle;
use crate::sprites::sprites;
use crate::Fixed;

use agb::display::GraphicsFrame;
use agb::display::object::Object;
use agb::fixnum::{Rect, Vector2D, vec2, num};

pub struct Ball {
    pos: Vector2D<Fixed>,
    velocity: Vector2D<Fixed>,
}

impl Ball {
    pub fn new(pos: Vector2D<Fixed>, velocity: Vector2D<Fixed>) -> Self {
        Self { pos, velocity }
    }

    pub fn update(&mut self, paddle_a: &Paddle, paddle_b: &Paddle) {
        let potential_ball_pos = self.pos + self.velocity;

        let ball_rect = Rect::new(potential_ball_pos, vec2(num!(16), num!(16)));

        if paddle_a.collision_rect().touches(ball_rect) {
            self.velocity.x = self.velocity.x.abs();
            let y_difference = (ball_rect.centre().y - paddle_a.collision_rect().centre().y) / 32;
            self.velocity.y += y_difference;
        }

        if paddle_b.collision_rect().touches(ball_rect) {
            self.velocity.x = -self.velocity.x.abs();
            let y_difference = (ball_rect.centre().y - paddle_b.collision_rect().centre().y) / 32;
            self.velocity.y += y_difference;
        }

        if potential_ball_pos.x <= num!(0) || potential_ball_pos.x >= num!(agb::display::WIDTH - 16) {
            self.velocity.x *= -1;
        }

        if potential_ball_pos.y <= num!(0) || potential_ball_pos.y >= num!(agb::display::HEIGHT - 16) {
            self.velocity.y *= -1;
        }

        self.pos += self.velocity;
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        let sprite_pos = self.pos.round();

        Object::new(sprites::BALL.sprite(0))
            .set_pos(sprite_pos)
            .show(frame)
    }
}

