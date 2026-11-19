use crate::game::GameEvents;
use crate::inputs::MouseButton;
use crate::math::Color3b;
use crate::render::UiRenderer;
use crate::ui::tools::text::TextInfos;
use crate::ui::tools::{Button, Text, TextInput, UiElement};
use crate::ui::ui_manager::ScreensId;
use crate::ui::{ScreenBase, ScreenResizeArgs, ScreenStartArgs, ScreenUpdateArgs};


pub struct StartScreen {
    start_button: Button,
    ui_maker_button: Button,
    quit_button: Button,

    text_input: TextInput,
}

impl ScreenBase for StartScreen {
    fn start(&mut self, args: &ScreenStartArgs) {
        self.start_button.set_style(args.resources.ui_buttons_styles.get("white_button"));
        self.start_button.set_size(145.0, 25.0);
        self.start_button.set_text(Text::from("Start", &[
            TextInfos::Font(args.resources.get_font("default")),
            TextInfos::Color(Color3b::new(76, 76, 76))
        ]));

        self.ui_maker_button.set_style(args.resources.ui_buttons_styles.get("white_button"));
        self.ui_maker_button.set_size(145.0, 25.0);
        self.ui_maker_button.set_text(Text::from("Ui Maker", &[
            TextInfos::Font(args.resources.get_font("default")),
            TextInfos::Color(Color3b::new(76, 76, 76))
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

        if self.ui_maker_button.update(args.inputs, MouseButton::Left) {
            args.game.add_event(GameEvents::ChangeScreen(ScreensId::UiMakerScreen));
        }

        if self.quit_button.update(args.inputs, MouseButton::Left) {
            args.game.add_event(GameEvents::QuitGame);
        }

        self.text_input.update(&args.inputs);
    }

    fn draw(&mut self, renderer: &mut UiRenderer) {
        self.start_button.draw(renderer);
        self.ui_maker_button.draw(renderer);
        self.quit_button.draw(renderer);

        self.text_input.draw(renderer);
    }

    fn resize(&mut self, args: &ScreenResizeArgs) {
        self.start_button.set_posv(args.screen_center - self.start_button.get_size() / 2.0);
        self.ui_maker_button.set_pos(
            self.start_button.get_pos().x,
            self.start_button.get_finaly() + 3.0
        );

        self.quit_button.set_pos(
            self.ui_maker_button.get_pos().x,
            self.ui_maker_button.get_finaly() + 3.0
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
            ui_maker_button: Button::new(),
            quit_button: Button::new(),

            text_input: TextInput::new(),
        }
    }
}
