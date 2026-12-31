use crate::game::GameEvents;
use crate::inputs::MouseButton;
use crate::math::{Color3b, Color4b, Vec2};
use crate::resources::TexCoords;
use crate::ui::tools::text::TextInfos;
use crate::ui::tools::{Button, Sprite, Text, TextInput, UiElement};
use crate::ui::ui_manager::ScreensId;
use crate::ui::{ScreenBase, ScreenResizeArgs, ScreenStartArgs, ScreenUpdateArgs, ScreenDrawArgs};


pub struct StartScreen {
    start_button: Button,
    options_button: Button,
    quit_button: Button,

    text_input: TextInput,
}

impl ScreenBase for StartScreen {
    fn start(&mut self, args: &ScreenStartArgs) {
        self.start_button.set_style(args.resources.ui_buttons_styles.get("black_button"));
        self.start_button.set_size(145.0, 25.0);
        self.start_button.set_text(Text::from("Start", &[
            TextInfos::Font(args.resources.get_font("default")),
        ]));

        self.options_button.set_style(args.resources.ui_buttons_styles.get("black_button"));
        self.options_button.set_size(145.0, 25.0);
        self.options_button.set_text(Text::from("Options", &[
            TextInfos::Font(args.resources.get_font("default")),
        ]));

        self.quit_button.set_style(args.resources.ui_buttons_styles.get("red_button"));
        self.quit_button.set_size(145.0, 25.0);
        self.quit_button.set_text(Text::from("Quit", &[
            TextInfos::Font(args.resources.get_font("default")),
        ]));

        self.text_input.start(&args.resources, &[TextInfos::Font(args.resources.get_font("default"))]);
        self.text_input.set_size(100.0, 18.0);
    }

    fn update(&mut self, args: &mut ScreenUpdateArgs) {
        if self.start_button.update(args.inputs, MouseButton::Left) {
            args.game.add_event(GameEvents::LoadChunks);
        }

        if self.options_button.update(args.inputs, MouseButton::Left) {
            args.game.add_event(GameEvents::ChangeScreen(ScreensId::UiMakerScreen));
        }

        if self.quit_button.update(args.inputs, MouseButton::Left) {
            args.game.add_event(GameEvents::QuitGame);
        }

        //self.text_input.update(&args.inputs);
    }

    fn draw(&mut self, args: &mut ScreenDrawArgs) {
        args.renderer.add_inline_sprite(&mut Sprite::from(
            Vec2::new(args.screen_center.x - 200.0 / 2.0, 10.0),
            Vec2::new(200.0, 80.0),
            &TexCoords::new_default_idx(&args.resources.game_title_texture),
            None
        ));


        self.start_button.draw(args.renderer);
        self.options_button.draw(args.renderer);
        self.quit_button.draw(args.renderer);

        //self.text_input.draw(renderer);
    }

    fn resize(&mut self, args: &ScreenResizeArgs) {
        self.start_button.set_posv(args.screen_center - self.start_button.get_size() / 2.0);
        self.options_button.set_pos(
            self.start_button.get_pos().x,
            self.start_button.get_finaly() + 3.0
        );

        self.quit_button.set_pos(
            self.options_button.get_pos().x,
            self.options_button.get_finaly() + 3.0
        );

        self.text_input.set_pos(
            args.screen_center.x - self.text_input.get_size().x / 2.0,
            40.0
        );
    }
}

impl StartScreen {
    pub fn new() -> Self {
        Self {
            start_button: Button::new(),
            options_button: Button::new(),
            quit_button: Button::new(),

            text_input: TextInput::new(),
        }
    }
}
