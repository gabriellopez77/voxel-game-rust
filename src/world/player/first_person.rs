use std::{cell::RefCell, rc::Rc, sync::Arc};

use crate::{
    game::Game, math::{InterporlatedTransform, Matrix4, Transform, Vec2, Vec3, math}, render::{GlobalRenderer, Material, Mesh}, resources::{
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

    swap_down_anim_transform: Transform,
    swap_up_anim_transform: Transform,
    interact_anim_transform: Transform,

    bobbing_translate: Vec3,
    camera_translate: Vec3,
    idle_translate: Vec3,

    last_item: ItemType,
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

            swap_down_anim_transform: Transform::new(),
            swap_up_anim_transform: Transform::new(),
            interact_anim_transform: Transform::new(),

            bobbing_translate: Vec3::ZERO,

            camera_translate: Vec3::ZERO,
            idle_translate: Vec3::ZERO,

            last_item: ItemType::Item(0),

            //test_pos: Vec3::new(0.325, 0.6, 0.05),
        }
    }

    pub fn start(&mut self, global_renderer: &mut GlobalRenderer, resources: &mut ResourcesManager) {
        self.swap_down_anim.start(1.0, vec![
            (0.0, None, None, Some(Vec3::ZERO)),
            (0.2, None, None, Some(Vec3::new(-90.0, 0.0, 0.0))),
        ]);
        self.swap_up_anim.start(1.0, vec![
            (0.0, None, None, Some(Vec3::new(-90.0, 0.0, 0.0))),
            (0.2, None, None, Some(Vec3::ZERO)),
        ]);

        self.interact_anim.start(4.0, vec![
            (0.0, Some(Vec3::ZERO), None, Some(Vec3::ZERO)),
            (0.5, Some(Vec3::new(-0.14, 0.075, 0.0)), None, Some(Vec3::new(20.0, 55.0, 0.0))),
            (1.0, Some(Vec3::new(-0.14, -0.2, 0.0)), None, None),
            (1.5, Some(Vec3::ZERO), None, Some(Vec3::ZERO)),
        ]);

        self.bobbing_anim.start(1.0, vec![
            (0.0, Some(Vec3::new(0.0, 0.0, 0.0)), None, None),
            (0.5, Some(Vec3::new(-0.04, 0.03, 0.0)), None, None),
            (1.0, Some(Vec3::new(0.0, 0.0, 0.0)), None, None),
            (1.5, Some(Vec3::new(0.04, 0.03, 0.0)), None, None),
            (2.0, Some(Vec3::new(0.0, 0.0, 0.0)), None, None),
        ]);

        self.material = Some(global_renderer.get_material("firstPerson"));

        let hand_model = resources.get_model("playerHand");
        self.hand_model_info = Some((hand_model.clone(), resources.get_or_load_model_mesh("playerHand", &hand_model)));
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

        self.swap_down_anim_transform = Transform::new();
        self.swap_up_anim_transform = Transform::new();
        self.interact_anim_transform = Transform::new();

        let mut new_item = ItemType::Item(0);

        if let Some(item) = hand_item.get_item_type() {
            new_item = item;
        }

        if self.last_item != new_item {
            self.swap_down_anim.play();
        }
        self.last_item = new_item;


        if let Some((result, status)) = self.swap_down_anim.update(Game::FIXED_DT) {
            if status == AnimationStatus::Finished {
                if let Some((item, _)) = hand_item.get_as_block() {
                    let item_model = item.get_model(item.get_default_state());
                    self.item_model_info = Some((
                        BlockIdState::new(item.get_properties().id, item.get_default_state()),
                        args.resources.get_or_load_model_mesh(
                            item.get_properties().internal_name,
                            &item_model
                        )
                    ));
                }
                else {
                    self.item_model_info = None;
                }

                self.swap_up_anim.play();
            }
            else {
                self.swap_down_anim_transform = result;
            }
        }

        if let Some((result, status)) = self.swap_up_anim.update(Game::FIXED_DT) {
            if status == AnimationStatus::Running {
                self.swap_down_anim_transform = result;
            }
        }



        if action {
            if self.interact_anim.is_running() {
                self.need_play_interact_anim = true;

                self.interact_anim.speed = 8.0;
            }

            self.interact_anim.play();
        }

        if let Some((result, status)) = self.interact_anim.update(Game::FIXED_DT) {
            if status == AnimationStatus::Finished {
                if self.need_play_interact_anim {
                    self.interact_anim.play();
                    self.interact_anim.speed = 4.0;
                }

                self.need_play_interact_anim = false;
            }
            else {
                self.interact_anim_transform = result;
            }
        }



        // camera translate
        if camera_delta != Vec2::ZERO {
            self.camera_translate.x -= (camera_delta.y * 0.05).clamp(-0.25, 0.25);
            self.camera_translate.y += (camera_delta.x * 0.05).clamp(-0.25, 0.25);

            self.camera_translate.x = self.camera_translate.x.clamp(-5.0, 5.0);
            self.camera_translate.y = self.camera_translate.y.clamp(-5.0, 5.0);
        }
        else {
            self.camera_translate.x -= self.camera_translate.x * (math::FRICTION * Game::FIXED_DT);
            self.camera_translate.y -= self.camera_translate.y * (math::FRICTION * Game::FIXED_DT);

            if self.camera_translate.x.abs() < math::EPSILON { self.camera_translate.x = 0.0 }
            if self.camera_translate.y.abs() < math::EPSILON { self.camera_translate.y = 0.0 }
        }


        // walking animation
        let velo_len = (Vec2::new(player_vel.x, player_vel.z).length().abs() * 0.4).min(4.0);
        if walking && velo_len > 0.0 {
            self.bobbing_anim.play();
            self.bobbing_anim.speed = velo_len;
        }
        else {
            self.bobbing_anim.reset();
        }

        if let Some((result, status)) = self.bobbing_anim.update(Game::FIXED_DT) {
            if status == AnimationStatus::Running {
                self.bobbing_translate = result.position;
            }
        }
        else {
            self.bobbing_translate.x -= self.bobbing_translate.x * (math::FRICTION * Game::FIXED_DT);
            self.bobbing_translate.y -= self.bobbing_translate.y * (math::FRICTION * Game::FIXED_DT);

            if self.bobbing_translate.x.abs() < math::EPSILON { self.bobbing_translate.x = 0.0 }
            if self.bobbing_translate.y.abs() < math::EPSILON { self.bobbing_translate.y = 0.0 }
        }

        // idle animation
        self.idle_translate.z = (args.tick as f32).cos() * Game::FIXED_DT * 50.0;



        if let Some((hand_model, _)) = &self.hand_model_info {
            let mut hand_mat = Matrix4::IDENTITY;
            hand_mat.rotatev_xyz(self.camera_translate);

            //hand_mat.rotatev_xyz(self.idle_translate);

            hand_mat.translatev(hand_model.first_person_display_pos);
            hand_mat.translatev(self.swap_down_anim_transform.position);
            hand_mat.translatev(self.swap_up_anim_transform.position);
            hand_mat.translatev(self.interact_anim_transform.position);
            hand_mat.translatev(self.bobbing_translate);

            let interact_anim_rot_origin = Vec3::new(
                hand_model.first_person_display_scale.x * 0.5,
                hand_model.first_person_display_scale.y * 0.5,
                hand_model.first_person_display_scale.z
            );
            hand_mat.translatev(interact_anim_rot_origin);
            hand_mat.rotatev_xyz(self.swap_down_anim_transform.rotation);
            hand_mat.rotatev_xyz(self.swap_up_anim_transform.rotation);
            hand_mat.translatev(-interact_anim_rot_origin);

            hand_mat.translatev(hand_model.first_person_display_scale * 0.5);
            hand_mat.rotatev_xyz(self.interact_anim_transform.rotation);
            hand_mat.rotatev_xyz(hand_model.first_person_display_rot);
            hand_mat.translatev(hand_model.first_person_display_scale * -0.5);

            hand_mat.scalev(hand_model.first_person_display_scale);

            self.hand_transform.new_frame();
            self.hand_transform.set_from_matrix(&hand_mat);

            if let Some((id_state, _)) = &self.item_model_info {
                let behaviors = block_registry::get().get(*id_state);
                let item_model = behaviors.get_model(behaviors.get_default_state());

                hand_mat.translatev(item_model.first_person_display_pos);

                hand_mat.translatev(item_model.first_person_display_scale * 0.5);
                hand_mat.rotatev_xyz(item_model.first_person_display_rot);
                hand_mat.translatev(item_model.first_person_display_scale * -0.5);

                hand_mat.scalev(item_model.first_person_display_scale);

                self.item_transform.new_frame();
                self.item_transform.set_from_matrix(&hand_mat);
            }
        }
    }

    pub fn draw(&mut self, tick_alpha: f32, global_renderer: &mut GlobalRenderer) {
        let light_levels = self.light_levels as u32;

        if let Some((_, mesh)) = &self.hand_model_info {
            let hand_transform = self.hand_transform.get_transform(tick_alpha);
            let hand_mat = hand_transform.to_matrix();

            global_renderer.set_push_constant(0, &hand_mat);
            global_renderer.set_push_constant(Matrix4::SIZEOF, &light_levels);
            global_renderer.draw(&mesh.borrow(), &mut self.material.as_mut().unwrap().borrow_mut());

            if let Some((_, mesh)) = &self.item_model_info {
                let item_transform = self.item_transform.get_transform(tick_alpha);
                let item_mat = item_transform.to_matrix();

                global_renderer.set_push_constant(0, &item_mat);
                global_renderer.set_push_constant(Matrix4::SIZEOF, &light_levels);
                global_renderer.draw(&mesh.borrow(), &mut self.material.as_mut().unwrap().borrow_mut());
            }
        }
    }
}
