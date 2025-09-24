use crate::sprites::sprites;
use crate::Fixed;

use agb::display::GraphicsFrame;
use agb::display::object::Object;
use agb::fixnum::{Rect, Vector2D, vec2, num};

pub struct Paddle {
    pos: Vector2D<Fixed>,
    hflip: bool,
}

impl Paddle {
    pub fn new(pos: Vector2D<Fixed>, hflip: bool) -> Self {
        Self {
            pos: pos,
            hflip: hflip,
        }
    }

    pub fn move_by(&mut self, y: Fixed) {
        self.pos += vec2(num!(0), y);
    }

    pub fn collision_rect(&self) -> Rect<Fixed> {
        return Rect::new(self.pos, vec2(num!(16), num!(16 * 3)));
    }

    pub fn show(&self, frame: &mut GraphicsFrame) {
        let sprite_pos = self.pos.round();

        Object::new(sprites::PADDLE_END.sprite(0))
            .set_pos(sprite_pos)
            .set_hflip(self.hflip)
            .show(frame);
        Object::new(sprites::PADDLE_MID.sprite(0))
            .set_pos(sprite_pos + vec2(0, 16))
            .set_hflip(self.hflip)
            .show(frame);
        Object::new(sprites::PADDLE_END.sprite(0))
            .set_pos(sprite_pos + vec2(0, 32))
            .set_hflip(self.hflip)
            .set_vflip(true)
            .show(frame);
    }
}
