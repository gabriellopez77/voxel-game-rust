use crate::game::GameEvents;
use crate::inputs::MouseButton;
use crate::math::Vec2;
use crate::resources::TexCoords;
use crate::ui::tools::text::TextInfos;
use crate::ui::tools::{Sprite, Button, Text, UiElement};
use crate::ui::ui_manager::ScreensId;
use crate::ui::{ScreenBase, ScreenResizeArgs, ScreenStartArgs, ScreenUpdateArgs, ScreenDrawArgs};


pub struct PauseScreen {
    resume_button: Button,
    options_button: Button,
    quit_button: Button,
}

impl ScreenBase for PauseScreen {
    fn start(&mut self, args: &ScreenStartArgs) {
        self.resume_button.set_style(args.resources.ui_buttons_styles.get("black_button"));
        self.resume_button.set_size(145.0, 25.0);
        self.resume_button.set_text(Text::from("Resume", &[
            TextInfos::Font(args.resources.get_font("default")),
        ]));

        self.options_button.set_style(args.resources.ui_buttons_styles.get("black_button"));
        self.options_button.set_size(145.0, 25.0);
        self.options_button.set_text(Text::from("Options", &[
            TextInfos::Font(args.resources.get_font("default")),
        ]));

        self.quit_button.set_style(args.resources.ui_buttons_styles.get("red_button"));
        self.quit_button.set_size(145.0, 25.0);
        self.quit_button.set_text(Text::from("Leave the World", &[
            TextInfos::Font(args.resources.get_font("default")),
        ]));
    }

    fn update(&mut self, args: &mut ScreenUpdateArgs) {
        if self.resume_button.update(args.inputs, MouseButton::Left) {
            args.game.add_event(GameEvents::ReturnBackScreen);
        }

        if self.options_button.update(args.inputs, MouseButton::Left) {
            args.game.add_event(GameEvents::ChangeScreen(ScreensId::OptionsScreen));
        }

        if self.quit_button.update(args.inputs, MouseButton::Left) {
            args.game.add_event(GameEvents::LeaveToWorld);
        }
    }

    fn draw(&mut self, args: &mut ScreenDrawArgs) {
        args.renderer.add_inline_sprite(&mut Sprite::from(
            Vec2::new(args.screen_center.x - 200.0 / 2.0, 10.0),
            Vec2::new(200.0, 80.0),
            &TexCoords::new_default_idx(&args.resources.game_title_texture),
            None
        ));

        self.resume_button.draw(args.renderer);
        self.options_button.draw(args.renderer);
        self.quit_button.draw(args.renderer);
    }

    fn resize(&mut self, args: &ScreenResizeArgs) {
        self.resume_button.set_pos(
            30.0,
            args.screen_size.y - self.quit_button.get_size().y - 140.0
        );

        self.options_button.set_pos(
            30.0,
            self.resume_button.get_finaly() + 3.0
        );

        self.quit_button.set_pos(
            30.0,
            args.screen_size.y - self.quit_button.get_size().y - 60.0
        );
    }
}

impl PauseScreen {
    pub fn new() -> Self {
        Self {
            resume_button: Button::new(),
            options_button: Button::new(),
            quit_button: Button::new(),
        }
    }
}
