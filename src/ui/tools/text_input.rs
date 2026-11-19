use glfw::Key;

use crate::{
    inputs::{InputActions, Inputs, MouseButton},
    math::{Color4b, Vec2},
    render::UiRenderer,
    resources::{ResourcesManager, TexCoords},
    ui::tools::{
        Slice,
        Sprite,
        Text,
        UiElement,
        text::TextInfos
    }
};

pub struct TextInput {
    position: Vec2,
    size: Vec2,

    raw_text: String,

    text: Text,
    cursor: Sprite,
    background: Slice,

    background_default_coords: TexCoords,
    background_hover_coords: TexCoords,

    cursor_position: usize,
    cursor_visible: bool,

    selected: bool,
}

impl UiElement for TextInput {
    fn get_pos(&self) -> Vec2 { self.position }
    fn get_size(&self) -> Vec2 { self.size }

    fn set_pos(&mut self, x: f32, y: f32) {
        self.position = Vec2::new(x, y);

        self.background.set_pos(x, y);
        self.text.set_pos(
            x + 5.0,
            self.text.get_centery(&self.background)
        );
    }

    fn set_size(&mut self, x: f32, y: f32) {
        let y = if y < 18.0 { 18.0 } else { y };

        self.size = Vec2::new(x, y);

        self.background.set_size(x, y);
        self.text.set_posy(self.text.get_centery(&self.background));
    }
}

impl TextInput {
    pub fn new() -> Self {
        Self {
            position: Vec2::ZERO,
            size: Vec2::ZERO,
            raw_text: String::new(),

            text: Text::new(),
            cursor: Sprite::new(),
            background: Slice::new(),

            background_default_coords: TexCoords::DEFAULT,
            background_hover_coords: TexCoords::DEFAULT,

            cursor_visible: false,
            cursor_position: 0,

            selected: false,
        }
    }

    pub fn start(&mut self, resources: &ResourcesManager, text_infos: &[TextInfos]) {
        self.background_default_coords = resources.ui_sprites_texture.get_coords("text_input_background");
        self.background_hover_coords = resources.ui_sprites_texture.get_coords("text_input_background_hover");

        self.text.set_infos(text_infos);

        self.cursor.color = Color4b::new(108, 195, 73, 255);
        self.cursor.set_size(1.0, 10.0);
    }

    pub fn update(&mut self, inputs: &Inputs) {
        let hover = self.mouse_hover(inputs.get_mouse_pos());

        if hover {
            self.background.set_texture_from_coords(&self.background_hover_coords, 2);
        }
        else {
            self.background.set_texture_from_coords(&self.background_default_coords, 2);
        }

        if inputs.get_mouse_action(MouseButton::Left) == InputActions::Pressed {
            self.cursor_visible = hover;
            self.selected = hover;
        }


        match inputs.get_input_key() {
            Key::Backspace => {
                self.remove_char_left();

                self.text.create_mesh_from(&self.raw_text);
                self.text.set_posy(self.text.get_centery(&self.background));

            }
            Key::Delete => {
                self.remove_char_right();

                self.text.create_mesh_from(&self.raw_text);
                self.text.set_posy(self.text.get_centery(&self.background));
            }
            Key::Left => {
                if self.cursor_position > 0 {
                    self.cursor_position -= 1;
                }
            }
            Key::Right => {
                if self.cursor_position < self.raw_text.chars().count() {
                    self.cursor_position += 1;
                }
            }
            Key::Home => self.cursor_position = 0,
            Key::End => self.cursor_position = self.raw_text.chars().count(),
            Key::Escape => {
                self.cursor_visible = false;
                self.selected = false;
            }
            _ => {},
        }

        if !self.selected { return }


        if let ch = inputs.get_text_input_char() && ch != '\0' {
            // cursor is at the end, then insert the new char at the end of string
            if self.cursor_position == self.raw_text.chars().count() {
                self.raw_text.push(inputs.get_text_input_char());
            }
            else {
                // insert the new char at cursor position
                self.raw_text.insert(self.raw_text.char_indices().nth(self.cursor_position).unwrap().0, ch);
            }

            self.cursor_position += 1;
            self.text.create_mesh_from(&self.raw_text);
            self.text.set_posy(self.text.get_centery(&self.background));
        }

        self.cursor.set_pos(
            self.text.get_finalx(),
            self.cursor.get_centery(&self.background)
        );


        if self.cursor_visible && let Some(font) = self.text.get_font() {
            let mut cursor_offset = 0;
            let mut idx = 0;

            for ch in self.raw_text.chars() {
                idx += 1;

                if idx > self.cursor_position {
                   break;
                }

                cursor_offset += font.get_info(ch).advance[0] as usize;
            }

            self.cursor.set_posx(self.text.get_pos().x + cursor_offset as f32 - 1.0);
        }
    }

    pub fn draw(&mut self, renderer: &mut UiRenderer) {
        self.background.draw(renderer);
        self.text.draw(renderer);

        if self.cursor_visible {
            self.cursor.draw(renderer);
        }
    }

    fn remove_char_left(&mut self) {
        if self.cursor_position == 0 {
            return;
        }

        if let Some((byte_idx, _)) = self.raw_text.char_indices().nth(self.cursor_position - 1) {
            self.raw_text.remove(byte_idx);
        }

        self.cursor_position -= 1;
    }

    fn remove_char_right(&mut self) {
        if self.cursor_position >= self.raw_text.chars().count() {
            return;
        }

        if let Some((byte_idx, _)) = self.raw_text.char_indices().nth(self.cursor_position) {
            self.raw_text.remove(byte_idx);
        }
    }
}
