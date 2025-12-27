use bracket_lib::prelude::*;

const WINDOW_HEIGHT: i32 = 50;
const WINDOW_WIDTH: i32 = 80;
const BOX_HEIGHT: i32 = 5;
const BOX_WIDTH: i32 = 5;
const CEILING_POS: i32 = 5;
const FLOOR_POS: i32 = 45;
const CEILING_COLLISION: i32 = CEILING_POS + 1;
const FLOOR_COLLISION: i32 = FLOOR_POS - BOX_HEIGHT - 1;

enum Moving {
    Not,
    Up,
    Down,
}

pub struct State {
    box_y: i32,
    box_moving: Moving,
}

pub fn new() -> State {
    State {
        box_y: FLOOR_COLLISION,
        box_moving: Moving::Not,
    }
}

impl GameState for State {
    fn tick(&mut self, ctx: &mut BTerm) {
        self.keyboard_input(ctx);
        self.render(ctx);
    }
}

impl State {
    fn keyboard_input(&mut self, bterm: &mut BTerm) {
        match bterm.key {
            None => {}
            Some(VirtualKeyCode::Space) => {
                if self.box_y == FLOOR_COLLISION {
                    self.box_moving = Moving::Up;
                }
            }
            _ => {}
        };
    }

    fn render(&mut self, bterm: &mut BTerm) {
        bterm.cls_bg(WHITE);
        bterm.draw_bar_horizontal(
            0,             // x
            CEILING_POS,   // y
            WINDOW_WIDTH,  // width
            WINDOW_HEIGHT, // n
            WINDOW_HEIGHT, // max
            YELLOW,        // foreground color
            YELLOW,        // background color
        );
        bterm.draw_bar_horizontal(
            0,             // x
            FLOOR_POS,     // y
            WINDOW_WIDTH,  // width
            WINDOW_HEIGHT, // n
            WINDOW_HEIGHT, // max
            YELLOW,        // foreground color
            YELLOW,        // background color
        );
        bterm.draw_box_double(
            (WINDOW_WIDTH / 2) - 3, // x
            self.box_y,             // y
            BOX_WIDTH,              // width
            BOX_WIDTH,              // height
            RED,                    // foreground color
            RED,                    // background color
        );

        match self.box_moving {
            Moving::Down => {
                self.box_y += 1;
                if self.box_y == FLOOR_COLLISION {
                    self.box_moving = Moving::Not;
                }
            }
            Moving::Up => {
                self.box_y -= 1;
                if self.box_y == CEILING_COLLISION {
                    self.box_moving = Moving::Down;
                }
            }
            Moving::Not => {}
        }
    }
}
