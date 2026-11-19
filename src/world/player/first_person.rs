use std::{cell::RefCell, rc::Rc, sync::Arc};

use crate::{
    math::{InterporlatedTransform, Matrix4, Transform, Vec2, Vec3, math},
    render::{GlobalRenderer, Material, Mesh},
    resources::{
        AnimationFrame,
        ItemBlockModel,
        ResourcesManager,
        animation_frame::{
            AnimationRunMode,
            AnimationStatus,
        },
    },
    world::{
        blocks::{BlockIdState, block_registry},
        player::{ItemStack, player_inventory::ItemType},
        world::WorldTickArgs,
    }
};


pub struct FirstPerson {
    light_levels: u8,

    item_model_info: Option<(BlockIdState, Rc<RefCell<Mesh>>)>,
    hand_model_info: Option<(Arc<ItemBlockModel>, Rc<RefCell<Mesh>>)>,

    material: Option<Rc<RefCell<Material>>>,

    hand_transform: InterporlatedTransform,
    item_transform: InterporlatedTransform,

    swap_down_anim: AnimationFrame,
    swap_up_anim: AnimationFrame,
    interact_anim: AnimationFrame,
    need_play_interact_anim: bool,
    bobbing_anim: AnimationFrame,

    bobbing_translate: Vec3,
    camera_translate: Vec3,
    //idle_translate: Vec3,

    last_item: ItemType,

    //pub hand_transform_test: Transform,
    //pub item_transform_test: Transform,
}

impl FirstPerson {
    pub fn new() -> Self {
        Self {
            light_levels: 0,

            item_model_info: None,
            hand_model_info: None,

            material: None,

            hand_transform: InterporlatedTransform::new(),
            item_transform: InterporlatedTransform::new(),

            swap_down_anim: AnimationFrame::new(AnimationRunMode::Once),
            swap_up_anim: AnimationFrame::new(AnimationRunMode::Once),
            interact_anim: AnimationFrame::new(AnimationRunMode::Once),
            need_play_interact_anim: false,
            bobbing_anim: AnimationFrame::new(AnimationRunMode::Once),

            bobbing_translate: Vec3::ZERO,

            camera_translate: Vec3::ZERO,
            //idle_translate: Vec3::ZERO,

            last_item: ItemType::Item(0),

            //hand_transform_test: Transform { position: Vec3::new(0.175, -0.42, -0.35), rotation: Vec3::new(110.0, 0.0, 0.0), scale: Vec3::from1(0.35) },
            //item_transform_test: Transform { position: Vec3::new(-0.13, 0.05, -0.45), rotation: Vec3::new(-90.0, 0.0, 0.0), scale: Vec3::from1(0.5) },
        }
    }

    pub fn start(&mut self, global_renderer: &mut GlobalRenderer, resources: &mut ResourcesManager) {
        self.swap_down_anim.start(1, vec![
            (0, None, None, Some(Vec3::ZERO)),
            (5, None, None, Some(Vec3::new(-90.0, 0.0, 0.0))),
        ]);
        self.swap_up_anim.start(1, vec![
            (0, None, None, Some(Vec3::new(-90.0, 0.0, 0.0))),
            (5, None, None, Some(Vec3::ZERO)),
        ]);

        self.interact_anim.start(4, vec![
            (0, Some(Vec3::ZERO), None, Some(Vec3::ZERO)),
            (10, Some(Vec3::new(-0.1, 0.075, 0.0)), None, Some(Vec3::new(20.0, 50.0, 0.0))),
            (20, Some(Vec3::new(-0.1, -0.2, 0.0)), None, None),
            (30, Some(Vec3::ZERO), None, Some(Vec3::ZERO)),
        ]);

        self.bobbing_anim.start(1, vec![
            (0, Some(Vec3::new(0.0, 0.0, 0.0)), None, None),
            (10, Some(Vec3::new(-0.04, 0.02, 0.0)), None, None),
            (20, Some(Vec3::new(0.0, 0.0, 0.0)), None, None),
            (30, Some(Vec3::new(0.04, 0.02, 0.0)), None, None),
            (40, Some(Vec3::new(0.0, 0.0, 0.0)), None, None),
        ]);

        let material = global_renderer.get_material("firstPerson");
        material.borrow_mut().texture_idx = resources.world_texture.get_idx();

        self.material = Some(material);

        let hand_model = resources.models_manager.get_hand_model();
        self.hand_model_info = Some((hand_model.clone(), resources.models_manager.get_hand_model().get_mesh().1));
    }

    pub fn update(&mut self,
        args: &mut WorldTickArgs,
        hand_item: ItemStack,
        action: bool,
        walking: bool,
        player_vel: Vec3,
        camera_delta: Vec2,
        light_levels: u8,
    ) {
        self.light_levels = light_levels;

        let mut swap_down_anim_transform = Transform::new();
        let mut swap_up_anim_transform = Transform::new();
        let mut interact_anim_transform = Transform::new();

        let new_item = hand_item.get_item_type().unwrap_or(ItemType::Item(0));

        if self.last_item != new_item {
            self.swap_down_anim.play();
        }
        self.last_item = new_item;


        if let Some((result, status)) = self.swap_down_anim.update() {
            if status == AnimationStatus::Finished {
                if let Some((item, _)) = hand_item.get_as_block() {
                    let item_model = item.get_default_model();

                    self.item_model_info = Some((
                        BlockIdState::new(item.get_properties().id, item.get_default_state()),
                        item_model.get_mesh().1
                    ));
                }
                else {
                    self.item_model_info = None;
                }

                self.swap_up_anim.play();
            }

            swap_down_anim_transform = result;
        }

        if let Some((result, _)) = self.swap_up_anim.update() {
            swap_up_anim_transform = result;
        }



        if action {
            if self.interact_anim.is_running() {
                self.need_play_interact_anim = true;

                self.interact_anim.speed = 8;
            }

            self.interact_anim.play();
        }

        if let Some((result, status)) = self.interact_anim.update() {
            if status == AnimationStatus::Finished {
                if self.need_play_interact_anim {
                    self.interact_anim.play();
                    self.interact_anim.speed = 4;
                }

                self.need_play_interact_anim = false;
            }

            interact_anim_transform = result;
        }



        // camera translate
        if camera_delta != Vec2::ZERO {
            self.camera_translate.x -= (camera_delta.y * 0.05).clamp(-0.25, 0.25);
            self.camera_translate.y += (camera_delta.x * 0.05).clamp(-0.25, 0.25);

            self.camera_translate.x = self.camera_translate.x.clamp(-5.0, 5.0);
            self.camera_translate.y = self.camera_translate.y.clamp(-5.0, 5.0);
        }
        else {
            self.camera_translate.x -= self.camera_translate.x * 0.5;
            self.camera_translate.y -= self.camera_translate.y * 0.5;

            if self.camera_translate.x.abs() < math::EPSILON { self.camera_translate.x = 0.0 }
            if self.camera_translate.y.abs() < math::EPSILON { self.camera_translate.y = 0.0 }
        }


        // walking animation
        let velo_len = (Vec2::new(player_vel.x, player_vel.z).length().abs() * 0.4).min(4.0);

        if walking && velo_len > 0.0 {
            self.bobbing_anim.play();
            self.bobbing_anim.speed = velo_len as u32;
        }
        else {
            self.bobbing_anim.reset();
        }

        if let Some((result, status)) = self.bobbing_anim.update() {
            if status == AnimationStatus::Running {
                self.bobbing_translate = result.position;
            }
        }
        else {
            self.bobbing_translate.x -= self.bobbing_translate.x * 0.5;
            self.bobbing_translate.y -= self.bobbing_translate.y * 0.5;

            if self.bobbing_translate.x.abs() < math::EPSILON { self.bobbing_translate.x = 0.0 }
            if self.bobbing_translate.y.abs() < math::EPSILON { self.bobbing_translate.y = 0.0 }
        }

        // idle animation
        //self.idle_translate.z = (args.tick as f32).cos() * Game::FIXED_DT * 50.0;



        let mut hand_mat = Matrix4::IDENTITY;
        hand_mat.rotatev_xyz(self.camera_translate);

        //hand_mat.rotatev_xyz(self.idle_translate);

        let hand_transform = args.resources.models_manager.get_right_hand_transform();

        hand_mat.translatev(hand_transform.position);
        hand_mat.translatev(swap_down_anim_transform.position);
        hand_mat.translatev(swap_up_anim_transform.position);
        hand_mat.translatev(interact_anim_transform.position);
        hand_mat.translatev(self.bobbing_translate);

        hand_mat.translatev(hand_transform.scale * 0.5);
        hand_mat.rotatev_xyz(swap_down_anim_transform.rotation);
        hand_mat.rotatev_xyz(swap_up_anim_transform.rotation);
        hand_mat.translatev(hand_transform.scale * -0.5);

        hand_mat.translatev((Vec3::new(2.0, 6.0, 2.0) / 16.0)  * 0.5);
        hand_mat.rotatev_xyz(interact_anim_transform.rotation);
        hand_mat.rotatev_xyz(hand_transform.rotation);
        hand_mat.translatev((Vec3::new(2.0, 6.0, 2.0) / 16.0) * -0.5);

        hand_mat.scalev(hand_transform.scale);

        self.hand_transform.new_frame();
        self.hand_transform.set_from_matrix(&hand_mat);

        if let Some((id_state, _)) = &self.item_model_info {
            let item_model = block_registry::get().get(*id_state).get_default_model();

            let item_mat = hand_mat * item_model.display_info.firstperson.to_matrix_origin_center();

            self.item_transform.new_frame();
            self.item_transform.set_from_matrix(&item_mat);
        }
    }

    pub fn draw(&mut self, tick_alpha: f32, global_renderer: &mut GlobalRenderer) {
        let light_levels = self.light_levels as u32;

        if let Some((_, mesh)) = &self.hand_model_info {
            let material = self.material.as_mut().unwrap();

            let hand_mat = self.hand_transform.get_transform(tick_alpha).to_matrix();

            global_renderer.set_push_constant(&hand_mat);
            global_renderer.set_push_constant(&light_levels);
            global_renderer.set_push_constant(&material.borrow().texture_idx);
            global_renderer.draw(&mesh.borrow(), &mut material.borrow_mut());

            if let Some((_, mesh)) = &self.item_model_info {
                let item_transform = self.item_transform.get_transform(tick_alpha);
                let item_mat = item_transform.to_matrix();

                global_renderer.set_push_constant(&item_mat);
                global_renderer.set_push_constant(&light_levels);
                global_renderer.set_push_constant(&material.borrow().texture_idx);
                global_renderer.draw(&mesh.borrow(), &mut material.borrow_mut());
            }
        }
    }
}
