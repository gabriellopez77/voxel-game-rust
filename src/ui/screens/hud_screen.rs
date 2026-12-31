use std::array;

use crate::{
    math::Color3b,
    render::UiRenderer,
    ui::{
        ScreenBase, ScreenResizeArgs, ScreenStartArgs, ScreenUpdateArgs, ScreenDrawArgs,
        tools::{
            ElementsGrid, Slice, Sprite, Text, UiElement,
            elements_grid::Alignment,
            inventory::SlotData,
            text::TextInfos,
        }
    },
    world::player::{PlayerInventory, player_inventory::SlotType},
};


pub struct HudScreen {
    crosshair: Sprite,

    item_name_text: Text,
    hotbar_selected_slot: Sprite,
    hotbar_slots: [SlotData; PlayerInventory::HOTBAR_SLOTS_COUNT],
    hotbar_slots_background: [Slice; PlayerInventory::HOTBAR_SLOTS_COUNT],
}

impl ScreenBase for HudScreen {
    fn start(&mut self, args: &ScreenStartArgs) {
        self.crosshair.set_texture_from_atlas(&args.resources.ui_sprites_texture, "crosshair");
        self.crosshair.set_size(16.0, 16.0);

        self.item_name_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.item_name_text.set_info(TextInfos::Background(Color3b::BLACK));

        self.hotbar_selected_slot.set_texture_from_atlas(&args.resources.ui_sprites_texture, "hotbar_selected_slot");
        self.hotbar_selected_slot.set_size(24.0, 24.0);

        for i in 0..PlayerInventory::HOTBAR_SLOTS_COUNT {
            let slot = &mut self.hotbar_slots[i];

            slot.start(SlotType::Inventory, i as i32, args.resources.get_font("default"));
            slot.set_size(20.0, 20.0);
        }

        for i in 0..PlayerInventory::HOTBAR_SLOTS_COUNT {
            let slot = &mut self.hotbar_slots_background[i];

            slot.set_texture(&args.resources.ui_sprites_texture, "hotbar_slot", 2);
            slot.set_size(20.0, 20.0);
        }
    }

    fn update(&mut self, args: &mut ScreenUpdateArgs) {
        let player_inventory = &args.game.world.player.inventory;

        let mut hotbar_grid = ElementsGrid::new(
            &mut self.hotbar_slots_background,
            Alignment::Horizontal, PlayerInventory::HOTBAR_SLOTS_COUNT, 2.0
        );

        hotbar_grid.set_pos(
            args.screen_center.x - hotbar_grid.get_size().x / 2.0,
            args.screen_size.y - hotbar_grid.get_size().y - 6.0
        );

        hotbar_grid.update();

        for i in 0..PlayerInventory::HOTBAR_SLOTS_COUNT {
            self.hotbar_slots[i].set_center(&self.hotbar_slots_background[i]);
        }

        // update selected slot position
        let selected_index = player_inventory.get_selected_hotbar_index() as usize;
        self.hotbar_selected_slot.set_center(&self.hotbar_slots[selected_index]);

        // update item name text
        if let Some(item) = player_inventory.get_hand_slot().get_item() {
            self.item_name_text.set_text(item.name);

            self.item_name_text.set_pos(
                self.item_name_text.get_centerx(&self.hotbar_selected_slot),
                &self.hotbar_selected_slot.get_pos().y - self.item_name_text.get_size().y - 5.0
            );
        }
        else {
            self.item_name_text.clear_text();
        }

        // update hotbar item slot
        for slot in &mut self.hotbar_slots {
            slot.update(player_inventory);
        }
    }

    fn draw(&mut self, args: &mut ScreenDrawArgs) {
        self.crosshair.draw(args.renderer);

        self.item_name_text.draw(args.renderer);

        for slot in &mut self.hotbar_slots_background {
            slot.draw(args.renderer);
        }

        self.hotbar_selected_slot.draw(args.renderer);

        for slot in &mut self.hotbar_slots {
            slot.draw(args.renderer);
        }
    }

    fn resize(&mut self, args: &ScreenResizeArgs) {
        self.crosshair.set_posv(args.screen_center - self.crosshair.get_size() / 2.0);
    }
}

impl HudScreen {
    pub fn new() -> Self {
        Self {
            crosshair: Sprite::new(),

            item_name_text: Text::new(),
            hotbar_selected_slot: Sprite::new(),
            hotbar_slots: array::from_fn(|_| SlotData::new()),
            hotbar_slots_background: array::from_fn(|_| Slice::new()),
        }
    }
}
