// Side-effect imports must retain this order and only be loaded after runtime
// configuration and the auth adapter exist (see bootGameEngine.ts).
import './01_core_config_and_realms.js';
import './02_items_skills_and_quests.js';
import './03_cultivation_and_game_systems.js';
import './04_character_and_weapon_sprites.js';
import './05_world_maps_and_environment_art.js';
import './06_tilemap_audio_and_combat_vfx.js';
import './07_cutscenes_and_dao_animations.js';
import './08_entities_network_and_gateway.js';
import './09_hud_and_modal_controllers.js';
import './10_scenes_and_game_bootstrap.js';
import './11_local_activities.js';

export {};
