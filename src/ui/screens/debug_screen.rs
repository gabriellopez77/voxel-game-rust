use std::collections::VecDeque;
use std::fmt::Write;

use crate::{
    game::GameFlags, math::{self, Color3b, Color4b, KeyFrame, Vec3, Vec3i}, render::{GlobalRenderer, UiRenderer}, ui::{
        ScreenResizeArgs, ScreenStartArgs, ScreenUpdateArgs, tools::{
            Slice, Sprite, Text, UiElement, text::TextInfos
        }
    }, world::{
        Chunk, light_engine::{self, LightType}, sky::Sky,
    }
};


pub struct DebugScreen {
    player_chunk: Vec3i,

    fps_text: Text,

    player_chunk_pos_text: Text,
    player_chunk_block_text: Text,
    player_block_pos_text: Text,
    player_light_level_text: Text,

    day_time_text: Text,
    entities_count_text: Text,

    draw_count_text: Text,
    global_staging_buffer_used_mb_text: Text,
    global_staging_buffer_capacity_text: Text,

    // ms graph
    min_ms_text: Text,
    avg_ms_text: Text,
    max_ms_text: Text,

    background: Sprite,
    corner: Slice,
    avg_line: Sprite,

    fps_graphic_gradient: KeyFrame<Color3b>,
    fps_graphic_lines: VecDeque<(f32, Sprite)>,


    in_world: bool,
}

impl DebugScreen {
    pub fn new() -> Self {
        Self {
            player_chunk: Vec3i::ZERO,

            fps_text: Text::new(),

            player_chunk_pos_text: Text::new(),
            player_chunk_block_text: Text::new(),
            player_block_pos_text: Text::new(),
            player_light_level_text: Text::new(),

            day_time_text: Text::new(),
            entities_count_text: Text::new(),

            draw_count_text: Text::new(),
            global_staging_buffer_used_mb_text: Text::new(),
            global_staging_buffer_capacity_text: Text::new(),


            min_ms_text: Text::new(),
            avg_ms_text: Text::new(),
            max_ms_text: Text::new(),

            background: Sprite::new(),
            corner: Slice::new(),
            avg_line: Sprite::new(),

            fps_graphic_gradient: KeyFrame::new(|factor, current, next| {
                let r = current.r as f32 + (next.r as f32 - current.r as f32) * factor;
                let g = current.g as f32 + (next.g as f32 - current.g as f32) * factor;
                let b = current.b as f32 + (next.b as f32 - current.b as f32) * factor;

                return Color3b::new(r as u8, g as u8, b as u8);
            }),

            fps_graphic_lines: VecDeque::with_capacity(240),

            in_world: false,
        }
    }

    pub fn start(&mut self, args: &ScreenStartArgs) {
        self.fps_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.fps_text.set_info(TextInfos::Background(Color3b::new(48, 48, 52)));
        self.fps_text.set_pos(10.0, 9.0 * 1.0);

        self.player_chunk_pos_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.player_chunk_pos_text.set_info(TextInfos::Background(Color3b::new(48, 48, 52)));
        self.player_chunk_pos_text.set_pos(10.0, 9.0 * 3.0);

        self.player_chunk_block_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.player_chunk_block_text.set_info(TextInfos::Background(Color3b::new(48, 48, 52)));
        self.player_chunk_block_text.set_pos(10.0, 9.0 * 5.0);

        self.player_block_pos_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.player_block_pos_text.set_info(TextInfos::Background(Color3b::new(48, 48, 52)));
        self.player_block_pos_text.set_pos(10.0, 9.0 * 4.0);

        self.player_light_level_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.player_light_level_text.set_info(TextInfos::Background(Color3b::new(48, 48, 52)));
        self.player_light_level_text.set_pos(10.0, 9.0 * 6.0);


        self.day_time_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.day_time_text.set_info(TextInfos::Background(Color3b::new(48, 48, 52)));
        self.day_time_text.set_pos(10.0, 9.0 * 8.0);

        self.entities_count_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.entities_count_text.set_info(TextInfos::Background(Color3b::new(48, 48, 52)));
        self.entities_count_text.set_pos(10.0, 9.0 * 9.0);


        self.draw_count_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.draw_count_text.set_info(TextInfos::Background(Color3b::new(48, 48, 52)));
        self.draw_count_text.set_pos(10.0, 9.0 * 11.0);

        self.global_staging_buffer_used_mb_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.global_staging_buffer_used_mb_text.set_info(TextInfos::Background(Color3b::new(48, 48, 52)));
        self.global_staging_buffer_used_mb_text.set_pos(10.0, 9.0 * 12.0);

        self.global_staging_buffer_capacity_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.global_staging_buffer_capacity_text.set_info(TextInfos::Background(Color3b::new(48, 48, 52)));
        self.global_staging_buffer_capacity_text.set_pos(10.0, 9.0 * 13.0);



        self.min_ms_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.avg_ms_text.set_info(TextInfos::Font(args.resources.get_font("default")));
        self.max_ms_text.set_info(TextInfos::Font(args.resources.get_font("default")));

        self.min_ms_text.set_info(TextInfos::Shadow(true));
        self.avg_ms_text.set_info(TextInfos::Shadow(true));
        self.max_ms_text.set_info(TextInfos::Shadow(true));

        self.corner.set_texture(&args.resources.ui_sprites_texture, "debug_background", 2);
        self.corner.set_size(240.0, 60.0);

        self.background.color = Color4b::new(9, 13, 22, 192);
        self.background.set_size(240.0, 60.0);

        self.avg_line.set_size(240.0, 1.0);
        self.avg_line.color = Color4b::from1(255);

        self.fps_graphic_gradient.set_frames(vec![
            (10.0, Color3b::new(0, 255, 0)),
            (40.0, Color3b::new(255, 255, 0)),
            (100.0, Color3b::new(255, 0, 0)),
        ]);
    }

    pub fn update(&mut self, args: &mut ScreenUpdateArgs) {
        self.in_world = args.game.get_flags().contains(GameFlags::IN_WORLD);

        if self.in_world {
            self.player_chunk = math::get_chunk_pos(args.game.world.player.get_pos());

            self.player_chunk_pos_text.set_text_delayed(args.dt, 0.1, |text| {
                let chunk_pos = math::get_chunk_pos(args.game.world.player.get_pos());
                write!(text, "Chunk: {}, {}, {}", chunk_pos.x, chunk_pos.y, chunk_pos.z)
            });

            self.player_chunk_block_text.set_text_delayed(args.dt, 0.1, |text| {
                let block_pos = math::get_chunk_block(self.player_chunk, args.game.world.player.get_pos());
                write!(text, "Chunk Block: {}, {}, {}", block_pos.x, block_pos.y, block_pos.z)
            });

            self.player_block_pos_text.set_text_delayed(args.dt, 0.1, |text| {
                let block_pos = math::get_global_block(args.game.world.player.get_pos());
                write!(text, "Block: {}, {}, {}", block_pos.x, block_pos.y, block_pos.z)
            });

            self.player_light_level_text.set_text_delayed(args.dt, 0.1, |text| {
                let level = args.game.world.player.light_levels;

                write!(text, "Light: {} Sky, {} Block",
                    light_engine::get_level(level, LightType::Sky),
                    light_engine::get_level(level, LightType::Block)
                )
            });

            self.day_time_text.set_text_delayed(args.dt, 0.1, |text| {
                let sky = &args.game.world.sky;
                write!(text, "Day Time: {:02}:{:02} ({:.0})", sky.get_time_minutes() as i32, sky.get_time_seconds() as i32, sky.get_time())
            });

            self.entities_count_text.set_text_delayed(args.dt, 0.1, |text| {
                write!(text, "Entities Count: {}", args.game.world.entities_manager.get_entities_count())
            });
        }

        self.fps_text.set_text_delayed(args.dt, 0.5, |text| { write!(text, "Fps: {}", (1.0 / args.dt) as i32) });


        self.draw_count_text.set_text_delayed(args.dt, 0.1, |text| {
            write!(text, "Draw Count: {}", args.game.global_renderer.get_draw_count())
        });

        self.global_staging_buffer_used_mb_text.set_text_delayed(args.dt, 0.1, |text| {
            write!(text, "GSB Used MB: {:.1}", args.game.global_renderer.app.get_staging_buffer_used_mb())
        });

        self.global_staging_buffer_capacity_text.set_text_delayed(args.dt, 0.1, |text| {
            write!(text, "GSB Capacity MB: {:.1}", args.game.global_renderer.app.get_staging_buffer_capacity_mb())
        });


        if self.fps_graphic_lines.len() > 240 {
            self.fps_graphic_lines.pop_front();
        }

        let ms_count = args.dt * 1000.0;


        let height = (ms_count * 1.75).ceil();
        let color = self.fps_graphic_gradient.get(height);

        let mut line = Sprite::new();
        line.color = Color4b::from3(color, 255);
        line.set_size(1.0,  height);
        line.set_pos(240.0, 10.0);

        self.fps_graphic_lines.push_back((ms_count, line));

        let background_end = self.background.get_finaly();

        let mut avg_ms = 0.0;
        let mut max_ms = f32::MIN;
        let mut min_ms = f32::MAX;

        for (ms, line) in &mut self.fps_graphic_lines {
            avg_ms += *ms;
            max_ms = max_ms.max(*ms);
            min_ms = min_ms.min(*ms);

            line.set_pos(
                line.get_pos().x - 1.0,
                background_end - line.get_size().y - 1.0
            );
        }

        avg_ms /= self.fps_graphic_lines.len() as f32;

        self.min_ms_text.set_text_delayed(args.dt, 1.0, |text| { write!(text, "{:.1} ms min", min_ms) });
        self.avg_ms_text.set_text_delayed(args.dt, 1.0, |text| { write!(text, "{:.1} ms avg", avg_ms) });
        self.max_ms_text.set_text_delayed(args.dt, 1.0, |text| { write!(text, "{:.1} ms max", max_ms) });


        self.min_ms_text.set_pos(
            self.background.get_pos().x,
            self.background.get_pos().y - self.min_ms_text.get_size().y - 2.0
        );

        self.avg_ms_text.set_pos(
            self.avg_ms_text.get_centerx(&self.background),
            self.background.get_pos().y - self.avg_ms_text.get_size().y - 2.0
        );

        self.max_ms_text.set_pos(
            self.background.get_finalx() - self.max_ms_text.get_size().x,
            self.background.get_pos().y - self.max_ms_text.get_size().y - 2.0
        );
    }

    pub fn draw(&mut self, renderer: &mut UiRenderer, global_renderer: &mut GlobalRenderer) {
        if self.in_world {
            self.player_chunk_pos_text.draw(renderer);
            self.player_chunk_block_text.draw(renderer);
            self.player_block_pos_text.draw(renderer);
            self.player_light_level_text.draw(renderer);
            self.day_time_text.draw(renderer);
            self.entities_count_text.draw(renderer);


            // player chunk and subchunk indicator
            let player_chunk_pos = self.player_chunk.as_vec3() * Chunk::CHUNK_SIZEF;

            global_renderer.draw_outline_cube(
                Vec3::new(player_chunk_pos.x, 0.0, player_chunk_pos.z),
                Chunk::CHUNK_SIZEF,
                Color4b::WHITE
            );

            for i in 0..Chunk::SUB_CHUNK_COUNT {
                global_renderer.draw_outline_cube(
                    Vec3::new(player_chunk_pos.x, Chunk::SUB_CHUNK_SIZE.y as f32 * i as f32, player_chunk_pos.z),
                    Vec3::new(Chunk::CHUNK_SIZEF.x, 0.0, Chunk::CHUNK_SIZEF.z),
                    Color4b::new(0, 0, 230, 255)
                );
            }
        }

        self.fps_text.draw(renderer);

        self.draw_count_text.draw(renderer);
        self.global_staging_buffer_used_mb_text.draw(renderer);
        self.global_staging_buffer_capacity_text.draw(renderer);

        self.background.draw(renderer);

        for (_, line) in &mut self.fps_graphic_lines {
            line.draw(renderer);
        }

        self.corner.draw(renderer);
        self.avg_line.draw(renderer);

        self.min_ms_text.draw(renderer);
        self.avg_ms_text.draw(renderer);
        self.max_ms_text.draw(renderer);
    }

    pub fn resize(&mut self, args: &ScreenResizeArgs) {
        self.background.set_pos(0.0, args.screen_size.y - self.background.get_size().y);
        self.corner.set_posv(self.background.get_pos());
        self.avg_line.set_pos(0.0, self.avg_line.get_centery(&self.background));
    }
}
