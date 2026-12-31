use crate::{game::GameEvents, inputs::MouseButton, ui::{ScreenBase, ScreenDrawArgs, ScreenResizeArgs, ScreenStartArgs, ScreenUpdateArgs, tools::{Button, Text, UiElement, text::TextInfos}}};


pub struct OptionsScreen {
    return_button: Button,
}

impl ScreenBase for OptionsScreen {
    fn start(&mut self, args: &ScreenStartArgs) {
        self.return_button.set_style(args.resources.ui_buttons_styles.get("red_button"));
        self.return_button.set_size(145.0, 25.0);
        self.return_button.set_text(Text::from("Back", &[
            TextInfos::Font(args.resources.get_font("default")),
        ]));
    }

    fn update(&mut self, args: &mut ScreenUpdateArgs) {
        if self.return_button.update(&args.inputs, MouseButton::Left) {
            args.game.add_event(GameEvents::ReturnBackScreen);
        }
    }

    fn draw(&mut self, args: &mut ScreenDrawArgs) {
        self.return_button.draw(args.renderer);
    }

    fn resize(&mut self, args: &ScreenResizeArgs) {
        self.return_button.set_pos(
            args.screen_center.x - self.return_button.get_size().x / 2.0,
            args.screen_size.y - self.return_button.get_size().y - 30.0
        );
    }
}

impl OptionsScreen {
    pub fn new() -> Self {
        Self {
            return_button: Button::new(),
        }
    }
}
