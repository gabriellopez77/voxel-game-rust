use std::collections::HashMap;
use serde::Deserialize;
use crate::math::Vec4;
use crate::render::Texture;


pub struct FontInfo {
    characters_info: HashMap<char, CharacterInfo>,
    texture_idx: u32,

    unknown_character_info: CharacterInfo,
}

impl FontInfo {
    pub fn create_from_file(path: &str, font_name: &str, fonts_atlas: &Texture) -> Self {
        let file_content = match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) => panic!("Error reading file: {e}")
        };

        let json_info: JsonFontInfo = serde_json::from_str(&file_content).unwrap();


        let font_tex_coords = fonts_atlas.get_coords(font_name).denormalized();


        let unknown_char_coords = fonts_atlas.get_coords("error_404");
        let unknown_char_size = unknown_char_coords.denormalized().get_size();

        let unknown_char_info = CharacterInfo {
            uv: unknown_char_coords.to_uv(),
            advance: [8, 8],
            size: [unknown_char_size.x as u8, unknown_char_size.y as u8]
        };


        let mut chars_info: HashMap<char, CharacterInfo> = HashMap::with_capacity(json_info.characters.len());

        for (ch, info) in &json_info.characters {
            // no supports no ascii characters
            if !ch.is_ascii() { continue }

            let advance = info.advance.unwrap_or(json_info.default_info.advance);

            let sub_tex_coords = font_tex_coords.get_sub_coords(
                info.uv[0] as f32,
                info.uv[1] as f32,
                info.uv[2] as f32,
                info.uv[3] as f32
            );

            let ch_size = sub_tex_coords.get_size();

            let ch_info = CharacterInfo {
                uv: sub_tex_coords.normalized().to_uv(),
                advance,
                size: [ch_size.x as u8, ch_size.y as u8]
            };

            if ch.is_ascii_digit() {
                chars_info.insert(*ch, ch_info);
            }
            else {
                let case_sensitive = match info.case_sensitive {
                    Some(case_sensitive) => case_sensitive,
                    None => json_info.default_info.case_sensitive
                };

                if case_sensitive {
                    chars_info.insert(ch.to_ascii_lowercase(), ch_info);
                    chars_info.insert(ch.to_ascii_uppercase(), ch_info);
                }
                else {
                    chars_info.insert(*ch, ch_info);
                }
            }
        }


        return FontInfo {
            characters_info: chars_info,
            texture_idx: fonts_atlas.get_idx(),
            unknown_character_info: unknown_char_info
        };
    }

    pub fn get_info(&self, ch: char) -> &CharacterInfo {
        self.characters_info.get(&ch).unwrap_or(&self.unknown_character_info)
    }

    pub fn get_texture_idx(&self) -> u32 { self.texture_idx }
}

#[derive(Copy, Clone)]
pub struct CharacterInfo {
    pub uv: Vec4,
    pub size: [u8; 2],
    pub advance: [i16; 2],
}


#[derive(Deserialize, Copy, Clone)]
struct DefaultCharacterInfo {
    advance: [i16; 2],

    #[serde(rename = "caseSensitive")]
    case_sensitive: bool,
}

#[derive(Deserialize, Copy, Clone)]
struct JsonCharacterInfo {
    uv: [i32; 4],
    advance: Option<[i16; 2]>,

    #[serde(rename = "caseSensitive")]
    case_sensitive: Option<bool>,
}

#[derive(Deserialize)]
struct JsonFontInfo {
    #[serde(rename = "defaultInfo")]
    default_info: DefaultCharacterInfo,

    characters: HashMap<char, JsonCharacterInfo>,
}
