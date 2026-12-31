use std::fmt::Write;
use std::rc::Rc;

use crate::{
    math::{Color3b, Vec2}, render::UiRenderer, resources::FontInfo, ui::tools::{
        Sprite,
        Text,
        UiElement,
        text::TextInfos
    }, world::{blocks::block_registry, player::{
        PlayerInventory,
        player_inventory::SlotType
    }},
};


pub struct SlotData {
    position: Vec2,
    size: Vec2,

    pub slot_index: i32,
    pub slot_type: SlotType,

    count_text: Text,
    icon: Sprite,

    last_count: i32,
    count_text_visible: bool,
    visible: bool,
}

impl UiElement for SlotData {
    fn get_pos(&self) -> Vec2 { self.position }
    fn get_size(&self) -> Vec2 { self.size }

    fn set_pos(&mut self, x: f32, y: f32) {
        self.position = Vec2::new(x, y);

        self.icon.set_posv(self.icon.get_center(self));
        self.count_text.set_posv(self.icon.get_final() - self.count_text.get_size());
    }

    fn set_size(&mut self, x: f32, y: f32) {
        self.size = Vec2::new(x, y);

        self.icon.set_size(16.0, 16.0);
    }

    fn draw(&mut self, renderer: &mut UiRenderer) {
        if !self.visible { return }

        self.icon.draw(renderer);

        if self.count_text_visible {
            self.count_text.draw(renderer);
        }
    }
}

impl SlotData {
    pub fn new() -> Self {
        Self {
            position: Vec2::ZERO,
            size: Vec2::ZERO,

            slot_index: 0,
            slot_type: SlotType::Inventory,

            count_text: Text::new(),
            icon: Sprite::new(),

            last_count: 0,
            count_text_visible: false,
            visible: false,
        }
    }

    pub fn start(&mut self, slot_type: SlotType, slot_index: i32, text_font: Rc<FontInfo>) {
        self.slot_index = slot_index;
        self.slot_type = slot_type;

        self.count_text.set_info(TextInfos::Font(text_font));
        self.count_text.set_info(TextInfos::Background(Color3b::new(0, 0, 0)));
    }

    pub fn update(&mut self, inventory: &PlayerInventory) {
        self.visible = false;

        if self.slot_type ==  SlotType::Creative {
            self.visible = true;
            let item = inventory.get_creative_item(self.slot_index);

            self.icon.set_texture_from_coords(&item.model.icon_coords);
        }

        let (item, count) = match self.slot_type {
            SlotType::Inventory => {
                let slot = inventory.get_inventory_slot(self.slot_index);

                (slot.get_item(), slot.get_count())
            }
            SlotType::Creative => (Some(inventory.get_creative_item(self.slot_index)), 1),
            SlotType::FlyingItem => {
                let slot = inventory.get_flying_slot();

                (slot.get_item(), slot.get_count())
            }
        };

        if let Some(item) = item {
            self.visible = true;
            self.count_text_visible = count > 1;

            // avoids update text chars mesh in every frame
            if self.last_count != count && self.count_text_visible {
                self.count_text.set_text_string(|text| write!(text, "{}", count));
                self.count_text.set_posv(self.icon.get_final() - self.count_text.get_size());
            }

            self.icon.set_texture_from_coords(&item.model.icon_coords);
            self.last_count = count;
        }
    }
}
