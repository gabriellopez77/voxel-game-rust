use crate::game::GameEvents;
use crate::inputs::MouseButton;
use crate::render::UiRenderer;
use crate::ui::tools::text::TextInfos;
use crate::ui::tools::{Button, Text, UiElement};
use crate::ui::{ScreenBase, ScreenResizeArgs, ScreenStartArgs, ScreenUpdateArgs};


pub struct PauseScreen {
    quit_button: Button,
}

impl ScreenBase for PauseScreen {
    fn start(&mut self, args: &ScreenStartArgs) {
        self.quit_button.set_style(args.resources.ui_buttons_styles.get("red_button"));
        self.quit_button.set_size(145.0, 25.0);
        self.quit_button.set_text(Text::from("Leave the World", &[
            TextInfos::Font(args.resources.get_font("default"))
        ]));
    }

    fn update(&mut self, args: &mut ScreenUpdateArgs) {
        if self.quit_button.update(args.inputs, MouseButton::Left) {
            args.game.add_event(GameEvents::LeaveToWorld);
        }
    }

    fn draw(&mut self, renderer: &mut UiRenderer) {
        self.quit_button.draw(renderer);
    }

    fn resize(&mut self, args: &ScreenResizeArgs) {
        self.quit_button.set_pos(
            args.screen_center.x - self.quit_button.get_size().x / 2.0,
            args.screen_size.y - self.quit_button.get_size().y - 20.0
        );
    }
}

impl PauseScreen {
    pub fn new() -> Self {
        Self {
            quit_button: Button::new(),
        }
    }
}
