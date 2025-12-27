use bracket_lib::terminal::{BTermBuilder, main_loop};

mod state;

fn main() {
    let result = BTermBuilder::simple80x50()
        .with_title("Space bar terminal game")
        .build();

    match result {
        Ok(context) => {
            let _ = main_loop(context, state::new());
        }
        Err(e) => {
            println!("Failed to create terminal context: {}", e);
        }
    }
}
