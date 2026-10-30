use std::collections::VecDeque;

use crate::{
    game::{GameEvents, GameFlags, GameStates, PlayerStates},
    inputs::Inputs,
    render::{ChunksRenderer, GlobalRenderer},
    resources::ResourcesManager,
    ui::ui_manager::ScreensId,
    world::{
        Planet,
        Player,
        blocks::block_registry,
        entities::EntitiesManager,
        particles::ParticlesManager,
        sky::Sky,
    }
};


pub struct WorldUpdateArgs<'a> {
    pub events_queue: &'a mut VecDeque<GameEvents>,
    pub inputs: &'a mut Inputs,
    pub dt: f32,
    pub tick: u32,
    pub current_screen_id: ScreensId,
    pub resources: &'a mut ResourcesManager,
    pub game_state: GameStates,
    pub game_flags: GameFlags,
}

pub struct WorldTickArgs<'a> {
    pub events_queue: &'a mut VecDeque<GameEvents>,
    pub inputs: &'a mut Inputs,
    pub tick: u32,
    pub current_screen_id: ScreensId,
    pub resources: &'a mut ResourcesManager,
    pub game_state: GameStates,
    pub game_flags: GameFlags,
}

pub struct World {
    pub player: Player,

    pub planet: Planet,
    pub sky: Sky,
    pub particles_manager: ParticlesManager,
    pub entities_manager: EntitiesManager,

    pub chunks_renderer: ChunksRenderer,
}

impl World {
    pub fn new() -> Self {
        Self {
            player: Player::new(),

            planet: Planet::new(),
            sky: Sky::new(),
            particles_manager: ParticlesManager::new(),
            entities_manager: EntitiesManager::new(),

            chunks_renderer: ChunksRenderer::new(),
        }
    }

    pub fn start(&mut self, resources: &mut ResourcesManager, global_renderer: &mut GlobalRenderer) {
        block_registry::init(resources, &mut self.player.inventory);

        self.player.start(resources, global_renderer);
        self.planet.start();

        self.sky.start(resources, global_renderer);
        self.particles_manager.start(global_renderer);

        self.chunks_renderer.start(global_renderer);
        self.entities_manager.start(global_renderer);
    }

    pub fn update(&mut self, args: &mut WorldUpdateArgs) {
        if args.game_flags.contains(GameFlags::PAUSED) {
            return;
        }

        self.sky.update(args.dt, &self.player.camera, self.planet.render_distance);
    }

    pub fn tick(&mut self, args: &mut WorldTickArgs) {
        if args.game_state == GameStates::Loading {
            self.planet.chunks_manager.process_load_chunks();

            if self.planet.chunks_manager.get_pendings_chunks_count() == 0 {
                args.events_queue.push_back(GameEvents::EnterToWorld);
            }

            return;
        }

        if self.player.state == PlayerStates::Menu {
            args.inputs.reset_camera_delta();
        }

        if args.game_flags.contains(GameFlags::PAUSED) {
            return;
        }

        self.player.tick(args, &self.planet, &mut self.particles_manager, &mut self.entities_manager);
        self.planet.tick(self.player.get_pos(), &mut self.entities_manager);
        self.entities_manager.tick(args.tick, args.resources, &mut self.planet, &mut self.particles_manager);
        self.particles_manager.tick(args.resources, &self.planet);
    }

    pub fn draw(&mut self, tick_alpha: f32, dt: f32, global_renderer: &mut GlobalRenderer) {
        self.chunks_renderer.process_mesh_gen();

        self.sky.draw(global_renderer);

        self.player.draw(tick_alpha, &mut self.entities_manager.renderer, global_renderer);

        self.planet.draw(dt, &self.player.camera, &mut self.chunks_renderer);
        self.particles_manager.draw(tick_alpha, global_renderer, self.player.camera.get_rot());

        self.player.camera.view_changed = false;

        self.chunks_renderer.draw(global_renderer);
        self.entities_manager.draw(tick_alpha, &self.planet.chunks_manager, global_renderer);



        let ubo = &mut global_renderer.global_ubo;

        // cam matrix
        ubo.data.cam_view.0 = self.player.camera.view_matrix;
        ubo.data.cam_viewproj.0 = self.player.camera.viewproj_matrix;
        ubo.data.cam_view_no_translate.0 = self.player.camera.view_no_translate_matrix;
        ubo.data.cam_proj.0 = self.player.camera.projection_matrix;

        ubo.data.first_person_proj.0 = self.player.camera.first_person_projection_matrix;

        // sky
        ubo.data.sun_azimuty_color.0 = self.sky.sun_azimuty_color.normalized();
        ubo.data.sky_color.0 = self.sky.sky_color.normalized();
        ubo.data.light_color.0 = self.sky.light_color.normalized();
        ubo.data.darkness_color.0 = self.sky.darkness_color.normalized();
        ubo.data.ambient_color.0 = self.sky.ambient_color.normalized();

        // clouds
        ubo.data.clouds_color.0 = self.sky.clouds.color.normalized();
        ubo.data.clouds_distance = self.sky.clouds.distance;
        ubo.data.clouds_fog_density = self.sky.clouds.fog_density;

        ubo.data.fog_color.0 = self.sky.fog_color.normalized();
        ubo.data.fog_distance = self.sky.fog_norm_distance;
        ubo.data.fog_density = self.sky.fog_density;
        ubo.data.fog_enable = self.sky.fog_enabled as u32;

        // world
        ubo.data.render_distance = self.planet.render_distance as f32;
    }

    pub fn cleanup(&mut self, global_renderer: &mut GlobalRenderer) {
        self.planet.stop();

        self.chunks_renderer.stop_mesh_worker();
        self.chunks_renderer.cleanup(global_renderer);
    }

    pub fn leave(&mut self) {
        self.player.reset();

        self.entities_manager.clear_entities();
        self.planet.cleanup(&mut self.chunks_renderer, &mut self.entities_manager);
        self.chunks_renderer.clean_worker();

        self.particles_manager.reset();
    }

    pub fn load(&mut self) {
        self.planet.load_chunks(self.player.get_pos(), &mut self.entities_manager);
    }
}
