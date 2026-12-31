use std::collections::VecDeque;
use std::{rc::Rc, cell::RefCell};

use crate::world::world::WorldTickArgs;
use crate::{
    window::Window,
    inputs::{self, Inputs},
    resources::ResourcesManager,
    render::{GlobalRenderer, core::vulkan_app},
    world::World,
    ui::{ui_manager::ScreensId, UiManager},
};


#[derive(Copy, Clone, Eq, PartialEq)]
pub enum Directions {
    Up,
    Down,
    North,
    South,
    West,
    East,
}

impl Directions {
    pub fn is_vertical(self) -> bool {
        self == Self::Up || self == Self::Down
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GameStates {
    Loading,
    None,
    Saving,
}


#[derive(Clone, Copy)]
pub struct GameFlags(u32);

impl std::ops::BitOr for GameFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self { GameFlags(self.0 | rhs.0) }
}

impl GameFlags {
    pub const EMPTY: Self = Self(0b0000_0000);
    pub const PLAYABLE: Self = Self(0b0000_0001);
    pub const PAUSED: Self = Self(0b0000_0010);
    pub const IN_WORLD: Self = Self(0b0000_0100);

    pub fn contains(self, state: GameFlags) -> bool { self.0 & state.0 != 0 }

    pub fn turn_on(&mut self, state: GameFlags) { self.0 |= state.0 }
    pub fn turn_off(&mut self, state: GameFlags) { self.0 &= !state.0 }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlayerStates {
    Active,
    Menu,
}

pub enum GameEvents {
    QuitGame,
    SetCursorMode(glfw::CursorMode),
    ChangeScreen(ScreensId),
    LoadChunks,
    EnterToWorld,
    LeaveToWorld,
    PauseGame,
    UnpauseGame,
    ReturnBackScreen,
}


pub struct Game {
    pub resources_manager: ResourcesManager,
    pub global_renderer: GlobalRenderer,

    pub world: World,

    ui_manager: Rc<RefCell<UiManager>>,

    flags: GameFlags,
    state: GameStates,
    player_state: PlayerStates,

    tick_accumulator: f32,
    world_tick_accumulator: f32,
    tick: u32,

    events_queue: VecDeque<GameEvents>,

    pub imgui_renderer: Option<imgui_rs_vulkan_renderer::Renderer>,
}

impl Game {
    pub const TICKS_PER_SECONDS: u32 = 20;
    pub const FIXED_DT: f32 = 1.0 / Self::TICKS_PER_SECONDS as f32;

    pub fn new() -> Self {
        Self {
            resources_manager: ResourcesManager::new(),
            global_renderer: GlobalRenderer::new(),

            world: World::new(),

            ui_manager: Rc::new(RefCell::new(UiManager::new())),

            flags: GameFlags::EMPTY,
            state: GameStates::None,
            player_state: PlayerStates::Menu,

            tick_accumulator: 0.0,
            world_tick_accumulator: 0.0,
            tick: 0,

            events_queue: VecDeque::new(),

            imgui_renderer: None,
        }
    }

    pub fn get_flags(&self) -> GameFlags { self.flags }


    pub fn start(&mut self, imgui: &mut imgui::Context) {
        self.global_renderer.start(&self.resources_manager.shader_path);
        self.resources_manager.start(&mut self.global_renderer);

        self.ui_manager.clone().borrow_mut().start(self);
        self.add_event(GameEvents::ChangeScreen(ScreensId::StartScreen));

        self.world.start(&mut self.resources_manager, &mut self.global_renderer);

        //let now = std::time::Instant::now();
        //println!("{}", now.elapsed().as_micros());

        let app = vulkan_app::get();

        self.imgui_renderer = Some(imgui_rs_vulkan_renderer::Renderer::with_default_allocator(
            &app.ash.instance,
            app.physical_device,
            app.ash.device.clone(),
            app.graphics_queue,
            app.graphics_command_pool,
            app.render_pass,
            imgui,
            Some(imgui_rs_vulkan_renderer::Options {
                in_flight_frames: 2,
                ..Default::default()
            })
        ).unwrap());

        imgui.io_mut().display_size = [1050.0, 650.0];
    }

    pub fn update(&mut self, dt: f32, window: &mut Window, inputs: &mut Inputs) {
        // process events
        self.process_events(window);

        inputs.set_game_stage();

        let dt = dt.min(0.25);
        self.tick_accumulator += dt;

        while self.tick_accumulator >= Self::FIXED_DT {
            if inputs.key_pressed(inputs::Keys::Escape) {
                self.return_back_screen_logic();
            }

            if inputs.key_pressed(inputs::Keys::F3) {
                self.ui_manager.borrow_mut().toggle_debug_screen_visibily();
            }


            self.tick_accumulator -= Self::FIXED_DT;

            self.tick += 1;

            let ui_manager = self.ui_manager.clone();

            if self.flags.contains(GameFlags::IN_WORLD) || self.state == GameStates::Loading {
                let current_screen_id = ui_manager.borrow().get_current_screen_id();

                self.player_state = if current_screen_id == ScreensId::HudScreen {
                     PlayerStates::Active
                } else { PlayerStates::Menu };

                let mut tick_args = WorldTickArgs {
                    events_queue: &mut self.events_queue,
                    inputs,
                    tick: self.tick,
                    current_screen_id,
                    resources: &mut self.resources_manager,
                    game_state: self.state,
                    game_flags: self.flags,
                    player_state: self.player_state
                };

                self.world.tick(&mut tick_args);
            }


            inputs.consume_tick_frame();
        }

        // avoiding visual glitch when the game is paused
        if !self.flags.contains(GameFlags::PAUSED) {
            self.world_tick_accumulator = self.tick_accumulator;
        }

        inputs.set_ui_stage(self.ui_manager.borrow().pixel_scale);
        self.ui_manager.clone().borrow_mut().update(dt, self, inputs);
    }

    pub fn render(&mut self, dt: f32, imgui: &mut imgui::Context) {
        self.global_renderer.begin();

        if self.flags.contains(GameFlags::IN_WORLD) {
            let tick_alpha = self.world_tick_accumulator / Self::FIXED_DT;

            self.world.draw(tick_alpha, dt, &mut self.global_renderer);
        }

        self.ui_manager.clone().borrow_mut().draw(self);

        // update ubo
        let ubo = &mut self.global_renderer.global_ubo;

        // ui
        ubo.data.ui_proj.0 = self.ui_manager.borrow().projection;
        ubo.data.ui_pixel_scale = self.ui_manager.borrow().pixel_scale;

        self.global_renderer.end();

        // 1. Build the ImGui user interface
        //let ui = imgui.new_frame();

        //if let Some(wt) = ui.window("Debug Menu")
        //    .size([700.0, 500.0], imgui::Condition::FirstUseEver)
        //    .begin() {

        //    let first_person = &mut self.world.player.first_person;

        //    ui.slider("Position X", -5.0, 5.0, &mut first_person.item_transform_test.position.x);
        //    ui.slider("Position Y", -5.0, 5.0, &mut first_person.item_transform_test.position.y);
        //    ui.slider("Position Z", -5.0, 5.0, &mut first_person.item_transform_test.position.z);

        //    //ui.slider("Scale X", 0.0, 1.0, &mut first_person.item_transform_test.scale.x);
        //    //ui.slider("Scale Y", 0.0, 1.0, &mut first_person.item_transform_test.scale.y);
        //    //ui.slider("Scale Z", 0.0, 1.0, &mut first_person.item_transform_test.scale.z);

        //    ui.slider("Rotate X", -360.0, 360.0, &mut first_person.item_transform_test.rotation.x);
        //    ui.slider("Rotate Y", -360.0, 360.0, &mut first_person.item_transform_test.rotation.y);
        //    ui.slider("Rotate Z", -360.0, 360.0, &mut first_person.item_transform_test.rotation.z);

        //    wt.end();
        //}

        //self.imgui_renderer.as_mut().unwrap()
        //    .cmd_draw(vulkan_app::get().get_graphics_cmd(), &imgui.render())
        //    .expect("Failed to record ImGui draw commands");
    }

    pub fn cleanup(&mut self) {
        if self.flags.contains(GameFlags::IN_WORLD) {
            self.world.leave();
        }

        self.world.cleanup();

        self.resources_manager.cleanup();
        self.global_renderer.cleanup();
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.ui_manager.clone().borrow_mut().resize(width, height, self);
        self.world.player.camera.resize(width, height);
    }

    pub fn add_event(&mut self, event: GameEvents) {
        self.events_queue.push_back(event);
    }

    fn process_events(&mut self, window: &mut Window) {
        while let Some(event) = self.events_queue.pop_front() {
            match event {
                GameEvents::QuitGame => window.close(),
                GameEvents::SetCursorMode(mode) => window.set_cursor(mode),
                GameEvents::ChangeScreen(id) => self.ui_manager.clone().borrow_mut().change(id, self),
                GameEvents::LoadChunks => {
                    self.add_event(GameEvents::ChangeScreen(ScreensId::LoadingScreen));
                    self.state = GameStates::Loading;
                    self.world.load();
                }
                GameEvents::EnterToWorld => {
                    self.flags.turn_on(GameFlags::IN_WORLD);
                    self.flags.turn_on(GameFlags::PLAYABLE);
                    self.flags.turn_off(GameFlags::PAUSED);
                    self.state = GameStates::None;

                    self.ui_manager.clone().borrow_mut().enter_world(self);
                }
                GameEvents::LeaveToWorld => {
                    self.flags.turn_off(GameFlags::IN_WORLD);
                    self.world.leave();

                    self.ui_manager.clone().borrow_mut().leave_world(self);
                }
                GameEvents::PauseGame => { self.flags.turn_on(GameFlags::PAUSED); }
                GameEvents::UnpauseGame => { self.flags.turn_off(GameFlags::PAUSED); }
                GameEvents::ReturnBackScreen => self.return_back_screen_logic(),
            }
        }
    }

    fn return_back_screen_logic(&mut self) {
        let ui_manager = self.ui_manager.clone();

        if self.flags.contains(GameFlags::IN_WORLD) {
            if ui_manager.borrow().current_screen_is(ScreensId::HudScreen) {
                self.add_event(GameEvents::ChangeScreen(ScreensId::PauseScreen));
                self.add_event(GameEvents::PauseGame);
            }
            else {
                if ui_manager.borrow().current_screen_is(ScreensId::PauseScreen) {
                    self.add_event(GameEvents::UnpauseGame);
                }

                ui_manager.borrow_mut().return_back(self);
            }
        }
        else {
            ui_manager.borrow_mut().return_back(self);
        }
    }
}
