use crate::world::{blocks::{BlockBehaviors, block_registry}, items::{ItemBaseProperties, ItemIdState}};


pub struct ItemStack {
    item: Option<&'static ItemBaseProperties>,
    count: i32,
}

impl ItemStack {
    pub const MAX_STACK_COUNT: i32 = 64;
    pub const EMPTY: ItemStack = ItemStack { item: None, count: 0 };

    pub fn new(item: &'static ItemBaseProperties, count: i32) -> Self {
        Self {
            item: Some(item),
            count,
        }
    }

    pub fn is_empty(&self) -> bool { self.item.is_none() || self.count == 0 }
    pub fn get_count(&self) -> i32 { self.count }

    pub fn set(&mut self, item: &'static ItemBaseProperties, count: i32) {
        self.item = Some(item);
        self.count = count;
    }

    pub fn get_as_block(&self) -> Option<(&'static dyn BlockBehaviors, ItemIdState)> {
        if let Some(item) = self.item && item.is_block {
            return Some((block_registry::get().get(item.id_state), item.id_state));
        }

        return None;
    }

    pub fn get_item(&self) -> Option<&'static ItemBaseProperties> {
        self.item
    }

    pub fn is_same(&self, other: &ItemStack) -> bool {
        if let Some(ref this) = self.item && let Some(ref other) = other.item {
            return this.id_state == other.id_state
        }

        return false;
    }

    pub fn decrement_count(&mut self) {
        if let Some(_) = self.item {
            self.count -= 1;

            if self.count <= 0 {
                self.count = 0;
                self.item = None;
            }
        }
    }

    pub fn swap(&mut self, other: &mut ItemStack) {
        std::mem::swap(&mut self.item, &mut other.item);
        std::mem::swap(&mut self.count, &mut other.count);
    }

    pub fn clear(&mut self) {
        self.count = 0;
        self.item = None;
    }
}
