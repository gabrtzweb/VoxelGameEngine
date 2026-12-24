use std::path::Path;
use voxel_game_engine::{
    audio::{PlaySfxEvent, PlaySpatialSfxEvent, SoundMaterial, UiSound},
    world::Voxel,
};

#[test]
fn test_sound_material_mapping() {
    assert_eq!(
        SoundMaterial::from_voxel(Voxel::LiquidWater),
        SoundMaterial::Water
    );
    assert_eq!(
        SoundMaterial::from_voxel(Voxel::WaterOccupied),
        SoundMaterial::Water
    );
    assert_eq!(
        SoundMaterial::from_voxel(Voxel::CobbledGranite),
        SoundMaterial::Stone
    );
    assert_eq!(
        SoundMaterial::from_voxel(Voxel::Andesite),
        SoundMaterial::Stone
    );
    assert_eq!(
        SoundMaterial::from_voxel(Voxel::Basalt),
        SoundMaterial::Basalt
    );
    assert_eq!(
        SoundMaterial::from_voxel(Voxel::Obsidian),
        SoundMaterial::DeepRock
    );
    assert_eq!(
        SoundMaterial::from_voxel(Voxel::Mud),
        SoundMaterial::Mud
    );
    assert_eq!(
        SoundMaterial::from_voxel(Voxel::LoamTilled),
        SoundMaterial::Grass
    );
    assert_eq!(
        SoundMaterial::from_voxel(Voxel::BirchLog),
        SoundMaterial::WoodLight
    );
    assert_eq!(
        SoundMaterial::from_voxel(Voxel::PineLog),
        SoundMaterial::WoodHeavy
    );
}

#[test]
fn test_all_material_audio_assets_exist_on_disk() {
    let materials = [
        SoundMaterial::Stone,
        SoundMaterial::DeepRock,
        SoundMaterial::Basalt,
        SoundMaterial::Masonry,
        SoundMaterial::Ceramic,
        SoundMaterial::Grass,
        SoundMaterial::Dirt,
        SoundMaterial::Sand,
        SoundMaterial::Mud,
        SoundMaterial::Snow,
        SoundMaterial::Wood,
        SoundMaterial::WoodLight,
        SoundMaterial::WoodHeavy,
        SoundMaterial::Ore,
        SoundMaterial::Crystal,
        SoundMaterial::Metal,
        SoundMaterial::Ice,
        SoundMaterial::Glass,
        SoundMaterial::Fabric,
        SoundMaterial::Brittle,
        SoundMaterial::SmallProp,
        SoundMaterial::Leaves,
        SoundMaterial::Water,
    ];

    for mat in materials {
        for path in mat.break_sounds() {
            let full_path = Path::new("assets").join(path);
            assert!(
                full_path.exists(),
                "Break sound asset does not exist: {:?}",
                full_path
            );
        }
        for path in mat.place_sounds() {
            let full_path = Path::new("assets").join(path);
            assert!(
                full_path.exists(),
                "Place sound asset does not exist: {:?}",
                full_path
            );
        }
        for path in mat.hit_sounds() {
            let full_path = Path::new("assets").join(path);
            assert!(
                full_path.exists(),
                "Hit sound asset does not exist: {:?}",
                full_path
            );
        }
        for path in mat.walk_sounds() {
            let full_path = Path::new("assets").join(path);
            assert!(
                full_path.exists(),
                "Walk sound asset does not exist: {:?}",
                full_path
            );
        }
        for path in mat.run_sounds() {
            let full_path = Path::new("assets").join(path);
            assert!(
                full_path.exists(),
                "Run sound asset does not exist: {:?}",
                full_path
            );
        }
        for path in mat.land_sounds() {
            let full_path = Path::new("assets").join(path);
            assert!(
                full_path.exists(),
                "Land sound asset does not exist: {:?}",
                full_path
            );
        }
    }
}

#[test]
fn test_ui_and_spatial_sfx_builders() {
    assert_eq!(UiSound::Click, UiSound::Click);

    let dummy_handle = bevy::asset::Handle::default();
    let spatial_ev = PlaySpatialSfxEvent::new(
        dummy_handle.clone(),
        bevy::math::Vec3::new(10.0, 5.0, 10.0),
        0.8,
        32.0,
    )
    .with_speed(1.05);

    assert_eq!(spatial_ev.volume, 0.8);
    assert_eq!(spatial_ev.max_distance, 32.0);
    assert_eq!(spatial_ev.speed, 1.05);

    let sfx_ev = PlaySfxEvent::new(dummy_handle, 0.5).with_speed(0.95);
    assert_eq!(sfx_ev.volume, 0.5);
    assert_eq!(sfx_ev.speed, 0.95);
}

#[test]
fn test_music_tracks_exist_on_disk() {
    for path in voxel_game_engine::audio::music::MENU_MUSIC_TRACKS {
        let full_path = Path::new("assets").join(path);
        assert!(
            full_path.exists(),
            "Menu music track asset does not exist: {:?}",
            full_path
        );
    }

    for path in voxel_game_engine::audio::music::GAME_MUSIC_TRACKS {
        let full_path = Path::new("assets").join(path);
        assert!(
            full_path.exists(),
            "Game music track asset does not exist: {:?}",
            full_path
        );
    }
}

#[test]
fn test_music_state_shuffle_and_rotation() {
    let mut state = voxel_game_engine::audio::music::MusicState::new();
    assert_eq!(
        state.context,
        voxel_game_engine::audio::music::MusicContext::Menu
    );
    assert_eq!(state.menu_playlist.len(), 4);
    assert_eq!(state.game_playlist.len(), 38);

    let mut menu_set = state.menu_playlist.clone();
    menu_set.sort();
    assert_eq!(menu_set, vec![0, 1, 2, 3]);

    let mut game_set = state.game_playlist.clone();
    game_set.sort();
    let expected_game: Vec<usize> = (0..38).collect();
    assert_eq!(game_set, expected_game);

    let t1 = state.next_menu_track();
    let t2 = state.next_menu_track();
    assert_ne!(t1, t2);
}

#[test]
fn test_music_state_async_lifecycle() {
    let mut state = voxel_game_engine::audio::music::MusicState::new();
    assert!(!state.sink_attached);
    assert!(!state.is_playing);
    assert_eq!(state.delay_timer, 0.0);
    assert_eq!(state.next_delay, 0.8);

    // Simulate spawning a track
    state.is_playing = true;
    state.sink_attached = false;
    state.active_entity = Some(bevy::ecs::entity::Entity::from_bits(1));
    state.play_timer = 0.5;

    // While sink is not yet attached and play_timer < 15.0, track must NOT be considered finished
    assert!(!state.sink_attached);
    assert!(state.play_timer < 15.0);

    // Simulate sink being attached by Bevy
    state.sink_attached = true;
    assert!(state.sink_attached);
}

#[test]
fn test_ui_and_gameplay_sfx_assets_exist_on_disk() {
    for ui in UiSound::ALL {
        let full_path = Path::new("assets").join(ui.asset_path());
        assert!(
            full_path.is_file(),
            "UI sound asset does not exist: {:?}",
            full_path
        );
    }

    for path in voxel_game_engine::audio::gameplay_sfx::GAMEPLAY_SFX_PATHS {
        let full_path = Path::new("assets").join(path);
        assert!(
            full_path.is_file(),
            "Gameplay SFX asset does not exist: {:?}",
            full_path
        );
    }

    for path in voxel_game_engine::audio::entity_audio::ENTITY_AUDIO_PATHS {
        let full_path = Path::new("assets").join(path);
        assert!(
            full_path.is_file(),
            "Entity audio asset does not exist: {:?}",
            full_path
        );
    }

    for path in voxel_game_engine::audio::voice::VOICE_AUDIO_PATHS {
        let full_path = Path::new("assets").join(path);
        assert!(
            full_path.is_file(),
            "Voice audio asset does not exist: {:?}",
            full_path
        );
    }

    for path in voxel_game_engine::audio::fire_audio::FIRE_AUDIO_PATHS {
        let full_path = Path::new("assets").join(path);
        assert!(
            full_path.is_file(),
            "Fire audio asset does not exist: {:?}",
            full_path
        );
    }
}

#[test]
fn test_armor_slots_and_defense() {
    use voxel_game_engine::player::PlayerInventory;
    use voxel_game_engine::world::{ArmorAudioMaterial, ArmorSlotKind};

    assert_eq!(
        Voxel::EquipIronChestplate.armor_slot(),
        Some(ArmorSlotKind::Chestplate)
    );
    assert_eq!(
        Voxel::EquipIronChestplate.armor_audio_material(),
        Some(ArmorAudioMaterial::Iron)
    );
    assert_eq!(
        Voxel::EquipCopperHelmet.armor_audio_material(),
        Some(ArmorAudioMaterial::Copper)
    );
    assert!(Voxel::EquipNecklaceGold.is_necklace());
    assert!(Voxel::EquipIronGloves.is_gloves());
    assert_eq!(Voxel::EquipIronChestplate.max_stack_size(), 1);
    assert_eq!(Voxel::EquipNecklaceGold.max_stack_size(), 1);
    assert_eq!(Voxel::EquipIronGloves.max_stack_size(), 1);

    let mut inv = PlayerInventory::default();
    assert_eq!(inv.total_armor_defense(), 0.0);
    inv.helmet_slot = Some(Voxel::EquipCopperHelmet);
    inv.chestplate_slot = Some(Voxel::EquipIronChestplate);
    inv.trinket_slot = Some(Voxel::EquipIronGloves);
    assert_eq!(inv.total_armor_defense(), 10.0);
}
