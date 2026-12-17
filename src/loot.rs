//! Loot container source address (storage boxes, furnaces, backpacks).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LootSource {
    Storage(usize),
    Furnace(usize),
    Backpack(u32),
}
