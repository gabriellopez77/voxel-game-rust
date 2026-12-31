use crate::{
    inputs::{InputActions, MouseButton},
    math::{Color3b, Color4b, Vec2},
    ui::{
        ScreenBase, ScreenResizeArgs, ScreenStartArgs, ScreenUpdateArgs, ScreenDrawArgs,
        tools::{
            Button,
            ElementsGrid,
            Slice,
            Sprite,
            Text,
            UiElement,
            elements_grid::Alignment,
            text::TextInfos
        }
    }
};

const TRANSLATE_ACTION_ID: usize = 0;
const SCALE_ACTION_ID: usize = 1;

pub struct UiMakerScreen {
    sprites_vec: Vec<Sprite>,

    selected_idx: Option<usize>,
    move_selected_idx: Option<usize>,

    add_sprite_button: Button,

    left_bar_background: Slice,
    top_bar_background: Slice,
    top_bar_buttons: [Button; 2],

    action_id: Option<usize>,
}

impl ScreenBase for UiMakerScreen {
    fn start(&mut self, args: &ScreenStartArgs) {
        self.add_sprite_button.set_style(args.resources.ui_buttons_styles.get("white_button"));
        self.add_sprite_button.set_size(145.0, 25.0);
        self.add_sprite_button.set_text(Text::from("Add Sprte", &[
            TextInfos::Font(args.resources.get_font("default")),
            TextInfos::Color(Color3b::new(76, 76, 76))
        ]));

        self.top_bar_background.set_size(100.0, 20.0);
        self.top_bar_background.set_texture(&args.resources.ui_sprites_texture, "ui_maker_top_bar", 4);

        self.left_bar_background.set_size(120.0, 300.0);
        self.left_bar_background.set_texture(&args.resources.ui_sprites_texture, "ui_maker_left_bar", 4);

        self.top_bar_buttons[0].set_style(args.resources.ui_buttons_styles.get("white_button"));
        self.top_bar_buttons[0].set_size(20.0, 20.0);
        self.top_bar_buttons[0].set_sprite(Sprite::from(
            Vec2::ZERO,
            Vec2::from1(16.0),
            &args.resources.ui_sprites_texture.get_coords("ui_maker_translate_icon"),
            Some(Color4b::new(128, 128, 128, 255))
        ));

        self.top_bar_buttons[1].set_style(args.resources.ui_buttons_styles.get("white_button"));
        self.top_bar_buttons[1].set_size(20.0, 20.0);
        self.top_bar_buttons[1].set_sprite(Sprite::from(
            Vec2::ZERO,
            Vec2::from1(16.0),
            &args.resources.ui_sprites_texture.get_coords("ui_maker_scale_icon"),
            Some(Color4b::new(128, 128, 128, 255))
        ));
    }

    fn update(&mut self, args: &mut ScreenUpdateArgs) {
        let left_button_action = args.inputs.get_mouse_action(MouseButton::Left);

        let mut top_bar_grid = ElementsGrid::new(
            &mut self.top_bar_buttons,
            Alignment::Horizontal, 0, 3.0
        );
        top_bar_grid.border = Vec2::new(6.0, 4.0);

        top_bar_grid.set_pos(
            args.screen_center.x - top_bar_grid.get_size().x,
            0.0
        );

        top_bar_grid.update();

        self.top_bar_background.set_center(&top_bar_grid);
        self.top_bar_background.set_sizev(top_bar_grid.get_size());

        if self.top_bar_buttons[TRANSLATE_ACTION_ID].update(&args.inputs, MouseButton::Left) {
            self.action_id = Some(TRANSLATE_ACTION_ID);
        }

        if self.top_bar_buttons[SCALE_ACTION_ID].update(&args.inputs, MouseButton::Left) {
            self.action_id = Some(SCALE_ACTION_ID);
        }


        if left_button_action == InputActions::Release {
            self.move_selected_idx = None;
            self.selected_idx = None;
        }

        if self.add_sprite_button.update(&args.inputs, MouseButton::Left) {
            let mut new_sprite = Sprite::new();
            new_sprite.set_size(100.0, 100.0);
            new_sprite.color = Color4b::from3(Color3b::rand(), 255);

            self.sprites_vec.push(new_sprite);
        }

        for i in 0..self.sprites_vec.len() {
            let sprite = &self.sprites_vec[i];

            if sprite.mouse_hover(args.inputs.get_mouse_pos()) {
                if left_button_action == InputActions::Pressed {
                    self.selected_idx = Some(i);
                }

                if left_button_action == InputActions::Repeat && self.move_selected_idx.is_none() {
                    self.move_selected_idx = Some(i);
                    break;
                }

            }
        }

        if let Some(idx) = self.move_selected_idx && let Some(action_id) = self.action_id && action_id == TRANSLATE_ACTION_ID {
            let sprite = &mut self.sprites_vec[idx];

            let mouse_delta = args.inputs.get_mouse_delta();

            let mut move_delta = Vec2::ZERO;
            if mouse_delta.x.abs() > 0.1 { move_delta.x += mouse_delta.x }
            if mouse_delta.y.abs() > 0.1 { move_delta.y += mouse_delta.y }

            sprite.set_posv(sprite.get_pos() + move_delta);
        }
    }

    fn draw(&mut self, args: &mut ScreenDrawArgs) {
        for sprite in &mut self.sprites_vec {
            sprite.draw(args.renderer);
        }

        self.top_bar_background.draw(args.renderer);

        for button in &mut self.top_bar_buttons {
            button.draw(args.renderer);
        }

        self.left_bar_background.draw(args.renderer);

        self.add_sprite_button.draw(args.renderer);
    }

    fn resize(&mut self, args: &ScreenResizeArgs) {
        self.top_bar_background.set_pos(
            args.screen_center.x - self.top_bar_background.get_size().x / 2.0,
            0.0
        );

        self.left_bar_background.set_pos(
            args.screen_size.x - self.left_bar_background.get_size().x - 10.0,
            args.screen_center.y - self.left_bar_background.get_size().y / 2.0
        );

        self.add_sprite_button.set_pos(
            args.screen_center.x - self.add_sprite_button.get_size().x / 2.0,
            args.screen_center.y - self.add_sprite_button.get_size().y / 2.0
        );
    }
}

impl UiMakerScreen {
    pub fn new() -> Self {
        Self {
            sprites_vec: Vec::new(),

            selected_idx: None,
            move_selected_idx: None,

            add_sprite_button: Button::new(),

            left_bar_background: Slice::new(),

            top_bar_background: Slice::new(),
            top_bar_buttons: std::array::from_fn(|_| Button::new()),

            action_id: None,
        }
    }
}
