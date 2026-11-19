use crate::{
    inputs::{InputActions, Inputs, MouseButton},
    math::Vec2,
    render::UiRenderer,
    ui::{
        buttons_styles::ButtonStyleInfo,
        tools::{Slice, Sprite, Text, UiElement}
    }
};

enum SpriteOrText {
    Text(Text),
    Sprite(Sprite),
    None,
}

pub struct Button {
    pos: Vec2,
    size: Vec2,

    background: Slice,
    content: SpriteOrText,

    locked: bool,
    pressed: bool,

    style: Option<ButtonStyleInfo>,
}

impl UiElement for Button {
    fn get_pos(&self) -> Vec2 { self.pos }
    fn get_size(&self) -> Vec2 { self.size }

    fn set_pos(&mut self, x: f32, y: f32) {
        self.pos = Vec2::new(x, y);

        self.background.set_pos(x, y);

        match &mut self.content {
            SpriteOrText::Text(text) => text.set_center(&self.background),
            SpriteOrText::Sprite(sprite) => sprite.set_center(&self.background),
            _ => {}
        }
    }

    fn set_size(&mut self, x: f32, y: f32) {
        self.size = Vec2::new(x, y);

        self.background.set_size(x, y);

        match &mut self.content {
            SpriteOrText::Text(text) => text.set_center(&self.background),
            SpriteOrText::Sprite(sprite) => sprite.set_center(&self.background),
            _ => {}
        }
    }
}

impl Button {
    pub fn new() -> Self {
        Self {
            pos: Vec2::ZERO,
            size: Vec2::ZERO,

            background: Slice::new(),
            content: SpriteOrText::None,

            locked: false,
            pressed: false,

            style: None,
        }
    }

    pub fn set_style(&mut self, style: ButtonStyleInfo) {
        self.style = Some(style);
    }

    pub fn set_text(&mut self, text: Text) {
        self.content = SpriteOrText::Text(text);
    }

    pub fn set_sprite(&mut self, sprite: Sprite) {
        self.content = SpriteOrText::Sprite(sprite)
    }

    pub fn update(&mut self, inputs: &Inputs, button: MouseButton) -> bool {
        self.pressed = false;
        if self.locked { return false }

        let hover = self.mouse_hover(inputs.get_mouse_pos());
        let action = inputs.get_mouse_action(button);

        let style = self.style.as_ref().unwrap();

        if hover {
            if action == InputActions::Repeat {
                self.pressed = true;
                self.background.set_texture_from_coords(&style.pressed_tex, style.pressed_corner);
            }
            else {
                self.background.set_texture_from_coords(&style.hover_tex, style.hover_corner);
            }
        }
        else {
            self.background.set_texture_from_coords(&style.default_tex, style.default_corner);
        }

        return hover && action == InputActions::Release;
    }

    pub fn draw(&mut self, renderer: &mut UiRenderer) {
        self.background.draw(renderer);

        match &mut self.content {
            SpriteOrText::Sprite(sprite) => {
                let temp_pos = sprite.get_pos();

                if self.pressed {
                    sprite.set_posv(temp_pos + Vec2::new(0.0, 2.0));
                }

                sprite.draw(renderer);
                sprite.set_posv(temp_pos);
            }
            SpriteOrText::Text(text) => {
                let temp_pos = text.get_pos();

                if self.pressed {
                    text.set_posv(temp_pos + Vec2::new(0.0, 2.0));
                }

                text.draw(renderer);
                text.set_posv(temp_pos);
            }
            _ => {}
        }
    }

    //pub fn lock(&mut self) {
    //    self.locked = true;
    //    self.background.color.a = 128;
    //}

    //pub fn unlock(&mut self) {
    //    self.locked = false;
    //    self.background.color.a = 255;
    //}
}
