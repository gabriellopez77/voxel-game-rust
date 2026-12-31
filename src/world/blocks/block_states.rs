use strum_macros::EnumIter;


#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter)]
pub enum Facing { Up, Down, North, South, East, West }

impl Default for Facing { fn default() -> Self { Self::North } }


#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter)]
pub enum Axis { X, Y, Z }

impl Default for Axis { fn default() -> Self { Self::X } }

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter)]
pub enum SlabType { Bottom, Top }

impl Default for SlabType { fn default() -> Self { Self::Bottom } }

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumIter)]
pub enum BlockStatesTypes {
    Facing(Facing),
    Axis(Axis),
    SlabType(SlabType),
}

pub struct SubBlockState {
    state: Vec<BlockStatesTypes>,
}

impl SubBlockState {
    pub fn new(state: Vec<BlockStatesTypes>) -> Self {
        Self { state }
    }

    /// check if states contains required_states
    pub fn has(&self, required_states: &[BlockStatesTypes]) -> bool {
        required_states.iter().all(|s| self.state.contains(s))
    }

    pub fn has_one(&self, state: BlockStatesTypes) -> bool {
        self.state.contains(&state)
    }

    pub fn get_state(&self, state: BlockStatesTypes) -> Option<BlockStatesTypes> {
        if let Some(idx) = self.state.iter().position(|s| *s == state) {
            return Some(self.state[idx]);
        }

        return None;
    }

    pub fn get_discriminant(&self, state: BlockStatesTypes) -> Option<BlockStatesTypes> {
        if let Some(idx) = self.state.iter().position(|s| std::mem::discriminant(s) == std::mem::discriminant(&state)) {
            return Some(self.state[idx]);
        }

        return None;
    }
}

pub struct BlockStates {
    states: Vec<SubBlockState>,
}

impl BlockStates {
    pub fn new() -> Self {
        Self {
            states: Vec::new(),
        }
    }

    pub fn add(&mut self, state: SubBlockState) {
        self.states.push(state);
    }

    pub fn get_idx(&self, required_states: &[BlockStatesTypes]) -> Option<u8> {
        if let Some(idx) = self.states.iter().position(|s| s.has(required_states)) {
            return Some(idx as u8);
        }

        return None;
    }

    pub fn get_from_idx(&self, idx: u8) -> &SubBlockState {
        return &self.states[idx as usize];
    }
}
