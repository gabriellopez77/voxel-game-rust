use crate::math::{Color3b, Color4b, Vec2};
use crate::resources::TexCoords;
use crate::ui::tools::text::TextInfos;
use crate::ui::tools::{Slice, Sprite, Text, UiElement};
use crate::ui::{ScreenBase, ScreenResizeArgs, ScreenStartArgs, ScreenUpdateArgs, ScreenDrawArgs};


pub struct LoadingScreen {
    loading_text: Text,
}

impl ScreenBase for LoadingScreen {
    fn start(&mut self, args: &ScreenStartArgs) {
        self.loading_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.loading_text.set_text("Loading World...");

    }

    fn update(&mut self, args: &mut ScreenUpdateArgs) {

    }

    fn draw(&mut self, args: &mut ScreenDrawArgs) {
        args.renderer.add_inline_sprite(&mut Sprite::from(
            Vec2::new(args.screen_center.x - 200.0 / 2.0, 10.0),
            Vec2::new(200.0, 80.0),
            &TexCoords::new_default_idx(&args.resources.game_title_texture),
            None
        ));

        self.loading_text.draw(args.renderer);
    }

    fn resize(&mut self, args: &ScreenResizeArgs) {
        self.loading_text.set_posv(args.screen_center - self.loading_text.get_size() / 2.0);
    }
}

impl LoadingScreen {
    pub fn new() -> Self {
        Self {
            loading_text: Text::new(),
        }
    }
}
