use crate::render::UiRenderer;
use crate::ui::tools::text::TextInfos;
use crate::ui::tools::{Text, UiElement};
use crate::ui::{ScreenBase, ScreenResizeArgs, ScreenStartArgs, ScreenUpdateArgs};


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

    fn draw(&mut self, renderer: &mut UiRenderer) {
        self.loading_text.draw(renderer);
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
